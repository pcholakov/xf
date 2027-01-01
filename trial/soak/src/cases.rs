//! Many small stores. Settings, records, and how its processes end follow from a seed for each.
//!
//! The soak has one configuration and one kind of log. Here every store has others: records as
//! large as the limit and one byte larger, tables of a few entries, cycles of one record. One
//! process applies the whole log. Others do the same to a second store, one after another, and each
//! is killed in the middle of a call to the system. Both stores must define the same roots, come
//! back with what they called durable, and return what a map holds: see `short`.

use crate::Args;
use crate::model::{OPERAND_BYTES, hash};
use crate::state::append;
use std::collections::HashMap;
use std::io::{BufRead, BufReader};
use std::os::unix::process::ExitStatusExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio, exit};
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering::Relaxed};
use std::time::{Duration, Instant};
use xf::{Config, LocalOptions, Write};

/// `ENTRY_HEADER_BYTES` in `engine/config.blood`.
const HEADER_BYTES: u64 = 9;
/// Files hold a case up when there are too many.
const TABLES_OF_A_MEMTABLE: u64 = 32;
const SIGKILL: i32 = 9;

pub struct Dice(u64);

impl Dice {
    pub fn new(seed: u64, part: u64) -> Dice {
        Dice(hash(seed, part, 20))
    }

    pub fn roll(&mut self) -> u64 {
        self.0 = hash(self.0, 0, 21);
        self.0 >> 8
    }

    pub fn below(&mut self, end: u64) -> u64 {
        self.roll() % end
    }

    /// From `least` to `most`, and as likely between 10 and 20 as between 1000 and 2000.
    fn spread(&mut self, least: u64, most: u64) -> u64 {
        let doublings = (most / least).ilog2() + 1;
        let low = least << self.below(u64::from(doublings));
        (low + self.below(low)).min(most)
    }
}

pub enum Entry {
    Put(Vec<u8>, Vec<u8>),
    Merge(Vec<u8>, [u8; OPERAND_BYTES]),
    Delete(Vec<u8>),
}

impl Entry {
    pub fn key(&self) -> &[u8] {
        let (Entry::Put(key, _) | Entry::Merge(key, _) | Entry::Delete(key)) = self;
        key
    }

    pub fn as_write(&self) -> Write<'_> {
        match self {
            Entry::Put(key, value) => Write::Put { key, value },
            Entry::Merge(key, operand) => Write::Merge { key, operand },
            Entry::Delete(key) => Write::Delete { key },
        }
    }

    fn bytes(&self) -> u64 {
        let body = match self {
            Entry::Put(_, value) => value.len(),
            Entry::Merge(..) => OPERAND_BYTES,
            Entry::Delete(_) => 0,
        };
        HEADER_BYTES + (self.key().len() + body) as u64
    }
}

pub struct Record {
    pub lsn: u64,
    pub is_checkpoint: bool,
    pub entries: Vec<Entry>,
}

impl Record {
    pub fn bytes(&self) -> u64 {
        self.entries.iter().map(Entry::bytes).sum()
    }
}

/// How often things happen in a log, each as one in so many.
struct Habits {
    keys: u64,
    key_len: u64,
    checkpoint: u64,
    full: u64,
    gap: u64,
    writes: u64,
    value_len: u64,
}

/// What a seed stands for. The same seed always gives the same.
pub struct Case {
    pub config: Config,
    pub log: Vec<Record>,
}

impl Case {
    pub fn new(seed: u64) -> Case {
        let (mut dice, mut first) = (Dice::new(seed, 0), Dice::new(seed, 4));
        // Most are quick. The others reach what only happens above 1 MiB, or in a table with
        // thousands of entries.
        let is_large = dice.below(12) == 0;
        let memtable = if is_large {
            dice.spread(1 << 20, 8 << 20)
        } else {
            dice.spread(256, 128 << 10)
        };
        let record = if dice.below(3) == 0 {
            memtable
        } else {
            dice.spread(if is_large { 64 << 10 } else { 128 }, memtable)
        };
        let least = (memtable / TABLES_OF_A_MEMTABLE).max(32);
        let table = dice.spread(least, memtable * 2);
        let config = Config {
            memtable_bytes_max: memtable,
            cycle_records_max: dice.spread(1, 4096),
            record_bytes_max: record,
            table_bytes_target: table,
            block_bytes_target: dice.spread(32, table),
            level_1_bytes_max: dice.spread(memtable, memtable * 8),
            level_growth: 2 + dice.below(7),
            levels: 2 + dice.below(5),
            // Of its own, so that the seeds still stand for the same logs. Half have none.
            first_cycle_from: first.below(2) * first.below(65_536),
        };
        let habits = Habits {
            keys: dice.spread(1, 5000),
            // A merge needs 16 bytes beside its key.
            key_len: dice.spread(1, (record - 32).min(300)),
            checkpoint: dice.spread(1, 2000),
            full: dice.spread(1, 500),
            gap: dice.spread(1, 1000),
            writes: dice.spread(1, if is_large { 600 } else { 30 }),
            value_len: dice.spread(8, record.min(4096)),
        };
        // About as much as fills all levels of the smallest stores and three of the largest.
        let bytes_most = (memtable * 60).min(if is_large { 48 << 20 } else { 3 << 20 });
        let records_most = 200 + dice.below(4000);
        let (mut log, mut bytes, mut lsn) = (Vec::new(), 0, 0);
        while bytes < bytes_most && (log.len() as u64) < records_most {
            lsn += if dice.below(habits.gap) == 0 {
                1 + dice.below(1000)
            } else {
                1
            };
            let entries = Case::entries(&config, &habits, &mut dice);
            let is_checkpoint = dice.below(habits.checkpoint) == 0;
            let record = Record {
                lsn,
                is_checkpoint,
                entries,
            };
            bytes += record.bytes();
            log.push(record);
        }
        Case { config, log }
    }

    fn entries(config: &Config, habits: &Habits, dice: &mut Dice) -> Vec<Entry> {
        let most = config.record_bytes_max;
        let (mut out, mut left): (Vec<Entry>, u64) = (Vec::new(), most);
        for _ in 0..dice.below(habits.writes + 1) {
            let entry = Case::entry(habits, dice);
            if entry.bytes() > left {
                break;
            }
            left -= entry.bytes();
            out.push(entry);
        }
        if dice.below(habits.full) > 0 {
            return out;
        }
        // One more value fills the record to the last byte. Or it is one too large, or one less.
        let key = Case::key(habits, dice);
        let room = left.checked_sub(HEADER_BYTES + key.len() as u64);
        if let Some(room) = room.filter(|room| *room > 8) {
            let len = room + 1 - dice.below(3);
            out.push(Entry::Put(key, Case::value(len, dice)));
        }
        out
    }

    fn entry(habits: &Habits, dice: &mut Dice) -> Entry {
        let key = Case::key(habits, dice);
        match dice.below(10) {
            0..5 => {
                let len = 8 + dice.below(habits.value_len);
                Entry::Put(key, Case::value(len, dice))
            }
            // The filter drops it.
            5 => {
                let len = dice.below(8);
                Entry::Put(key, Case::value(len, dice))
            }
            6..9 => {
                let mut operand = [0; OPERAND_BYTES];
                operand[..8].copy_from_slice(&(dice.roll() | 1).to_le_bytes());
                operand[8..].copy_from_slice(&dice.roll().to_le_bytes());
                Entry::Merge(key, operand)
            }
            _ => Entry::Delete(key),
        }
    }

    /// Never begins with 0xff, so that a scan can go past the last. The first may be empty.
    fn key(habits: &Habits, dice: &mut Dice) -> Vec<u8> {
        let number = dice.below(habits.keys);
        let mut own = Dice::new(number, 1);
        let len = usize::try_from(own.below(habits.key_len + 1)).expect("short");
        // Many keys share their first bytes, or are the start of another one.
        let mut key = vec![(number % 200) as u8; len];
        let end = len.min(4);
        key[len - end..].copy_from_slice(&own.roll().to_le_bytes()[..end]);
        if let Some(first) = key.first_mut() {
            *first %= 0xff;
        }
        key
    }

    fn value(len: u64, dice: &mut Dice) -> Vec<u8> {
        // Some compress well, and others not at all.
        let kinds = 1 << dice.below(9);
        let mut own = Dice::new(dice.roll(), 2);
        (0..len).map(|_| (own.roll() % kinds) as u8).collect()
    }

    /// Those of one life. They change no root.
    pub fn options(&self, dice: &mut Dice) -> LocalOptions {
        let some = |dice: &mut Dice, most: u64| [0, dice.spread(1, most), most][most_of(dice)];
        LocalOptions {
            snapshot_disk_bytes_max: some(dice, 64 << 20),
            snapshot_memory_bytes_max: some(dice, 64 << 20),
            cache_bytes_max: some(dice, 4 << 20),
            open_files_max: some(dice, 64),
        }
    }
}

fn most_of(dice: &mut Dice) -> usize {
    usize::try_from(dice.below(3)).expect("below 3")
}

/// The calls in which a process is killed. Those that change files come more often.
const CALLS: [&str; 8] = [
    "pwrite64", "fsync", "fsync", "rename", "rename", "unlink", "openat", "write",
];

/// What the lives of a store have said.
#[derive(Default)]
struct Told {
    roots: HashMap<u64, String>,
    durable: u64,
    highest: u64,
}

#[derive(Default)]
struct Count {
    cases: AtomicU64,
    lives: AtomicU64,
    killed: AtomicU64,
    records: AtomicU64,
    roots: AtomicU64,
}

pub fn run(args: &Args) {
    let dir = PathBuf::from(args.need("dir"));
    std::fs::create_dir(&dir).expect("a new directory");
    let first = args.number("seed", 1);
    let count = args.number("count", u64::MAX - first);
    // Threads and strace take turns as they like, so a failure may take a few times to come back.
    let repeat = args.number("repeat", 1);
    let jobs = args.number("jobs", 4);
    let ends = Instant::now() + Duration::from_secs(args.number("seconds", 1 << 30));
    let next = AtomicU64::new(first);
    // The roots of every case, to compare with those of another commit.
    let roots = args.text("roots").map(PathBuf::from);
    let (total, has_failed) = (Count::default(), AtomicBool::new(false));
    let out = Mutex::new(());
    std::thread::scope(|scope| {
        for _ in 0..jobs {
            scope.spawn(|| {
                while !has_failed.load(Relaxed) && Instant::now() < ends {
                    let seed = next.fetch_add(1, Relaxed);
                    if seed - first >= count * repeat {
                        break;
                    }
                    let name = seed.to_string();
                    let seed = first + (seed - first) / repeat;
                    let own = dir.join(name);
                    std::fs::create_dir(&own).expect("a new directory");
                    if let Err(what) = try_case(seed, &own, roots.as_deref(), &total) {
                        has_failed.store(true, Relaxed);
                        let _turn = out.lock().expect("no panics");
                        println!("FAILED: seed {seed}: {what}");
                        println!(
                            "its stores are in {}, and this does it again:",
                            own.display()
                        );
                        println!("  xf-soak cases seed={seed} count=1 repeat=20 dir=DIR");
                        continue;
                    }
                    std::fs::remove_dir_all(&own).expect("its files go");
                    total.cases.fetch_add(1, Relaxed);
                }
            });
        }
    });
    let of = |count: &AtomicU64| count.load(Relaxed);
    println!(
        "{} cases from seed {first}: {} lives, {} of them killed, {} records, {} equal roots",
        of(&total.cases),
        of(&total.lives),
        of(&total.killed),
        of(&total.records),
        of(&total.roots),
    );
    if has_failed.load(Relaxed) {
        exit(1);
    }
    std::fs::remove_dir(&dir).expect("it is empty");
}

fn try_case(seed: u64, dir: &Path, roots: Option<&Path>, total: &Count) -> Result<(), String> {
    let case = Case::new(seed);
    let last = case.log.last().map_or(0, |r| r.lsn);
    let mut dice = Dice::new(seed, 3);

    let mut sound = Told::default();
    let helper = dice.below(2);
    live(
        seed,
        0,
        helper,
        &dir.join("sound"),
        None,
        u64::MAX,
        &mut sound,
    )
    .map_err(|e| format!("{e}, without a disturbance, helper={helper}"))?;
    if let Some(file) = roots {
        let mut all: Vec<_> = sound.roots.iter().collect();
        all.sort();
        let lines: Vec<_> = all
            .iter()
            .map(|(lsn, id)| format!("{seed}/{lsn} {id}"))
            .collect();
        append(file, &lines.join("\n"));
    }

    let mut told = Told::default();
    let store = dir.join("store");
    for life in 1.. {
        // At last it may go on to the end.
        let is_last = life > 8;
        let kill = (!is_last && dice.below(8) > 0).then(|| {
            let call = CALLS[usize::try_from(dice.below(CALLS.len() as u64)).expect("few")];
            (call, dice.spread(1, 1000))
        });
        let until = if is_last || dice.below(3) > 0 {
            u64::MAX
        } else {
            1 + dice.below(last)
        };
        let helper = dice.below(3).min(1);
        let is_killed = live(seed, life, helper, &store, kill, until, &mut told)
            .map_err(|e| format!("{e}, in life {life}: helper={helper} {kill:?} until={until}"))?;
        total.lives.fetch_add(1, Relaxed);
        total.killed.fetch_add(u64::from(is_killed), Relaxed);
        for (lsn, id) in &told.roots {
            // One call can define two roots, and only shows the second.
            if sound.roots.get(lsn).is_some_and(|other| other != id) {
                return Err(format!("another root at {lsn}, in life {life}"));
            }
        }
        if !is_killed && until == u64::MAX {
            break;
        }
    }
    let equal = told
        .roots
        .keys()
        .filter(|lsn| sound.roots.contains_key(lsn));
    total.roots.fetch_add(equal.count() as u64, Relaxed);
    total.records.fetch_add(case.log.len() as u64, Relaxed);
    Ok(())
}

/// Runs `short` on a store. Returns whether it was killed, or what went wrong.
fn live(
    seed: u64,
    life: u64,
    helper: u64,
    dir: &Path,
    kill: Option<(&str, u64)>,
    until: u64,
    told: &mut Told,
) -> Result<bool, String> {
    let program = std::env::current_exe().expect("this program");
    let mut command = if let Some((call, when)) = kill {
        let mut strace = Command::new("strace");
        strace
            .args(["-f", "-qqq", "-o", "/dev/null", "-e"])
            .arg(format!("trace={call}"))
            .args(["-e", &format!("inject={call}:signal=KILL:when={when}")])
            .arg(program);
        strace
    } else {
        Command::new(program)
    };
    let mut child = command
        .args(["short", &format!("seed={seed}"), &format!("life={life}")])
        .arg(format!("dir={}", dir.display()))
        .arg(format!("durable={}", told.durable))
        .arg(format!("highest={}", told.highest))
        .arg(format!("helper={helper}"))
        .arg(format!("until={until}"))
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .spawn()
        .expect("a process");
    let mut wrong = None;
    let mut is_over = false;
    for line in BufReader::new(child.stdout.take().expect("a pipe")).lines() {
        let line = line.expect("text");
        let (word, rest) = line.split_once(' ').unwrap_or((&line, ""));
        let number = |text: &str| text.parse::<u64>().ok();
        match word {
            "root" => {
                if let Some((lsn, id)) = rest.split_once(' ')
                    && id.len() == 64
                    && let Some(known) = told.roots.insert(number(lsn).unwrap_or(0), id.into())
                    && known != id
                {
                    wrong = Some(format!("two roots at {lsn}"));
                }
            }
            "durable" => told.durable = told.durable.max(number(rest).unwrap_or(0)),
            "applied" => told.highest = told.highest.max(number(rest).unwrap_or(0)),
            "over" => is_over = true,
            _ => wrong = Some(rest.to_string()),
        }
    }
    let status = child.wait().expect("a child");
    match wrong {
        Some(what) => Err(what),
        None if status.success() && is_over => Ok(false),
        None if status.signal() == Some(SIGKILL) && kill.is_some() => Ok(true),
        None => Err(format!("it ended with {status}")),
    }
}
