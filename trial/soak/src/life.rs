//! One process that opens a store, applies records and reads, until it is told to stop or killed.
//!
//! It writes these lines to its output, for the supervisor:
//!
//! - `root LSN ID`: a root that was defined, or found when the store was opened.
//! - `exported LSN ID`: an export is complete.
//!
//! With `disk_fails=1`, a store that stops because of its disk is no failure. The process then ends
//! with status 5: see `trial/flakey.sh`.

use crate::Args;
use crate::check::{self, Problem};
use crate::files::{self, TableId};
use crate::gauge;
use crate::model::{
    Area, Change, OPERAND_BYTES, SCALE, hash, is_checkpoint, is_kept, merged_number, record,
};
use crate::state::{Kept, append, now, read};
use std::collections::HashSet;
use std::io::{BufRead, Write as _};
use std::os::unix::fs::MetadataExt;
use std::path::{Path, PathBuf};
use std::process::exit;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering::Relaxed};
use std::sync::{Arc, Mutex};
use std::thread::{JoinHandle, sleep, spawn};
use std::time::{Duration, Instant};
use xf::{
    Config, Error, LocalOptions, LogRange, Operators, Output, Reader, Root, Stop, Store, Write,
};

/// How many records may be applied before the log must be told again.
const RESERVE: u64 = 20_000 / SCALE;
/// The compactions that this many bytes of reading may slow down are what the soak is about.
const SWEEP_BYTES_PER_SECOND: u64 = 50 << 20;
const READERS: u64 = 3;
const SAMPLE_EVERY: Duration = Duration::from_secs(if SCALE == 1 { 20 } else { 1 });

/// Tells the supervisor. If that is gone, the soak is over.
macro_rules! say {
    ($($what:tt)*) => {
        if writeln!(std::io::stdout(), $($what)*).is_err() {
            exit(0);
        }
    };
}

pub struct Affine;

impl Operators for Affine {
    fn id(&self) -> u64 {
        1
    }

    fn apply(&self, _key: &[u8], value: Option<&[u8]>, operand: &[u8], out: &mut Output<'_>) {
        let value = value.filter(|v| is_kept(v)).unwrap_or(&[0; 16]);
        let number = u64::from_le_bytes(value[..8].try_into().expect("eight bytes"));
        out.extend_from_slice(&merged_number(number, operand).to_le_bytes());
        out.extend_from_slice(&value[8..]);
    }

    fn combine(&self, _key: &[u8], older: &[u8], newer: &[u8], out: &mut Output<'_>) {
        let part = |o: &[u8], at: usize| u64::from_le_bytes(o[at..at + 8].try_into().expect("8"));
        let factor = part(older, 0).wrapping_mul(part(newer, 0));
        out.extend_from_slice(&factor.to_le_bytes());
        out.extend_from_slice(&merged_number(part(older, 8), newer).to_le_bytes());
        debug_assert_eq!(out.len(), OPERAND_BYTES);
    }

    fn keep(&self, _key: &[u8], value: &[u8]) -> bool {
        is_kept(value)
    }
}

/// What the threads of one life share.
#[derive(Default)]
struct Shared {
    name: String,
    state: PathBuf,
    is_over: AtomicBool,
    /// Whether the disk may fail.
    disk_fails: bool,
    gets: AtomicU64,
    scans: AtomicU64,
    bytes: AtomicU64,
    expired: AtomicU64,
    sweeps: AtomicU64,
    /// The last request for an export.
    export_to: Mutex<Option<PathBuf>>,
}

impl Shared {
    fn fail(&self, what: &str) -> ! {
        let line = format!("{} {}: {what}", now(), self.name);
        append(&self.state.join("FAILED"), &line);
        eprintln!("FAILED {line}");
        exit(9);
    }

    /// Counts what was read. Only a snapshot that expired is no failure.
    fn note(&self, result: Result<u64, Problem>) -> Option<u64> {
        match result {
            Ok(bytes) => {
                self.bytes.fetch_add(bytes, Relaxed);
                Some(bytes)
            }
            Err(Problem::Failed(Error::SnapshotTooOld)) => {
                self.expired.fetch_add(1, Relaxed);
                None
            }
            Err(Problem::Failed(Error::Io | Error::Stopped(Stop::DiskFailed(_))))
                if self.disk_fails =>
            {
                None
            }
            Err(Problem::Failed(error)) => self.fail(&format!("a read failed: {error}")),
            Err(Problem::Wrong(what)) => self.fail(&what),
        }
    }

    fn must<T>(&self, what: &str, result: Result<T, Error>) -> T {
        result.unwrap_or_else(|e| {
            if self.disk_fails && matches!(e, Error::Stopped(Stop::DiskFailed(_)) | Error::Io) {
                say!("stopped by {what}: {e}");
                exit(5);
            }
            self.fail(&format!("{what}: {e}"))
        })
    }
}

pub fn run(args: &Args) {
    let shared = Arc::new(Shared {
        name: args.need("name").into(),
        state: args.need("state").into(),
        disk_fails: args.number("disk_fails", 0) == 1,
        ..Shared::default()
    });
    let for_hook = shared.clone();
    std::panic::set_hook(Box::new(move |info| {
        for_hook.fail(&format!("panicked: {info}"))
    }));

    let mut applier = Applier::open(args, &shared);
    let extra = files::not_needed(&applier.path).len();
    if extra > 0 {
        shared.fail(&format!("opening left {extra} tables that no root has"));
    }
    if args.number("helper", 1) == 1 {
        applier.store.start_helper().expect("a thread");
    }
    spawn_commands(&shared);
    let reader = shared.must("reader", applier.store.reader());
    let seed = args.number("seed", 0);
    let mut threads = Vec::new();
    let is_profiled = args.number("profile", 0) == 1;
    let readers = if is_profiled { 0 } else { READERS };
    for number in 0..readers {
        let (shared, reader) = (shared.clone(), reader.clone());
        threads.push(spawn(move || {
            read_at_random(&shared, &reader, hash(seed, number, 10))
        }));
    }
    if !is_profiled {
        let (shared2, reader2) = (shared.clone(), reader.clone());
        threads.push(spawn(move || sweep(&shared2, &reader2, hash(seed, 0, 11))));
    }

    if is_profiled {
        applier.rest();
    }
    applier.go();
    if is_profiled && args.number("close", 0) == 0 {
        // Without closing the store, so that Blood reports what is live in it.
        exit(0);
    }

    shared.is_over.store(true, Relaxed);
    for thread in threads {
        thread.join().expect("it exits instead of panicking");
    }
    drop(reader);
    if args.number("audit", 0) == 1 {
        applier.audit();
    }
    applier.finish(args.number("verify", 0) == 1);
    if is_profiled {
        let file = shared.state.join("written");
        std::fs::write(file, gauge::written().to_string()).expect("the state");
    }
}

/// Follows the supervisor. The end of the input asks for an orderly end.
fn spawn_commands(shared: &Arc<Shared>) {
    let shared = shared.clone();
    spawn(move || {
        for line in std::io::stdin().lock().lines() {
            let line = line.expect("a pipe");
            let to = line.strip_prefix("export ").expect("the only command");
            *shared.export_to.lock().expect("no panics") = Some(to.into());
        }
        shared.is_over.store(true, Relaxed);
    });
}

struct Applier {
    shared: Arc<Shared>,
    store: Store,
    path: PathBuf,
    /// The log may be trimmed up to here. The store must never come back with less.
    durable: Kept,
    /// The log holds no record above this.
    reserved: Kept,
    applied: u64,
    root_lsn: u64,
    until: u64,
    /// Applies this many records a second, once the store is full.
    rate: u64,
    full_from: u64,
    /// Goes flat out while behind the replica that keeps its progress here.
    follow: Option<PathBuf>,
    is_in_transactions: bool,
    drop_at: u64,
    is_profiled: bool,
    /// How many roots this process has defined.
    cycles: u64,
    dice: u64,
    export: Option<JoinHandle<()>>,
}

impl Applier {
    fn open(args: &Args, shared: &Arc<Shared>) -> Applier {
        let path = PathBuf::from(args.need("dir"));
        let kept = |what: &str| Kept::open(&shared.state.join(format!("{what}-{}", shared.name)));
        let (durable, reserved) = (kept("durable"), kept("reserved"));
        let log = LogRange {
            trimmed: durable.value,
            highest: reserved.value,
        };
        // A memtable takes two slabs of 1 MiB at least, so this does not scale like the rest.
        let snapshot_memory = LocalOptions::default().snapshot_memory_bytes_max / SCALE;
        let options = LocalOptions {
            cache_bytes_max: (args.number("cache_mib", 64) << 20) / SCALE,
            snapshot_disk_bytes_max: (args.number("snapshot_mib", 32 << 10) << 20) / SCALE,
            snapshot_memory_bytes_max: snapshot_memory.max(16 << 20),
            ..LocalOptions::default()
        };

        let began = Instant::now();
        let mut store = match (
            args.text("import"),
            Store::open(&path, log, options, Affine),
        ) {
            (Some(import), Err(Error::NoManifest)) => {
                let mut parts = import.split(',');
                let mut part = || parts.next().expect("DIR,LSN,ID");
                let from = PathBuf::from(part());
                let root = Root {
                    lsn: part().parse().expect("an LSN"),
                    id: id_of(part()),
                };
                let made = Store::import(&from, root, &path, log, options, Affine);
                shared.must("import", made)
            }
            (None, Err(Error::NoManifest)) if durable.value == 0 => shared.must(
                "create",
                Store::create(&path, log, config(), options, Affine),
            ),
            (_, opened) => shared.must("open", opened),
        };
        let progress = shared.must("progress", store.progress());
        // A store that is lost from now on is a fault.
        if args.text("import").is_some() {
            let file = shared.state.join(format!("import-{}", shared.name));
            std::fs::remove_file(file).expect("the state");
        }
        say!(
            "opened {} in {} ms",
            progress.applied,
            began.elapsed().as_millis()
        );
        if progress.applied > 0 {
            say!("root {} {}", progress.root_lsn, text_of(&progress.root));
        }
        Applier {
            shared: shared.clone(),
            store,
            path,
            durable,
            reserved,
            applied: progress.applied,
            root_lsn: progress.root_lsn,
            until: args.number("until", u64::MAX),
            rate: args.number("rate", 5000),
            full_from: args.number("fill", 0),
            follow: args.text("follow").map(PathBuf::from),
            is_in_transactions: args.number("transactions", 0) == 1,
            drop_at: args.number("drop", 0),
            is_profiled: args.number("profile", 0) == 1,
            cycles: 0,
            dice: args.number("seed", 0),
            export: None,
        }
    }

    fn go(&mut self) {
        let mut latency = Latency::default();
        let mut sampled = Instant::now();
        let mut looked = Instant::now();
        let mut others = 0;
        let mut due = Instant::now();
        let progress_file = self
            .shared
            .state
            .join(format!("applied-{}", self.shared.name));
        while !self.shared.is_over.load(Relaxed) && self.applied < self.until {
            let count = if self.is_in_transactions {
                1 + self.roll() % 50
            } else {
                1
            };
            let last = (self.applied + count).min(self.until);
            if last > self.reserved.value {
                self.reserved.set(last + RESERVE);
            }
            if self.is_in_transactions {
                self.commit(last, &mut latency);
            } else {
                self.apply(last, &mut latency);
            }
            self.note_progress();

            if looked.elapsed() >= Duration::from_secs(1) {
                looked = Instant::now();
                std::fs::write(&progress_file, self.applied.to_string()).expect("the state");
                others = self.follow.as_deref().and_then(read).unwrap_or(0);
                self.serve_export();
            }
            if sampled.elapsed() >= SAMPLE_EVERY {
                self.sample(&std::mem::take(&mut latency), sampled.elapsed());
                sampled = Instant::now();
            }
            let is_behind = self.applied < self.full_from || self.applied < others;
            if self.until == u64::MAX && !is_behind {
                due += Duration::from_nanos(1_000_000_000 * count / self.rate);
                sleep(due.saturating_duration_since(Instant::now()));
                // Makes up for at most a second.
                due = due.max(
                    Instant::now()
                        .checked_sub(Duration::from_secs(1))
                        .unwrap_or(due),
                );
            } else {
                due = Instant::now();
            }
        }
        self.sample(&latency, sampled.elapsed());
    }

    fn roll(&mut self) -> u64 {
        self.dice = hash(self.dice, 0, 12);
        self.dice
    }

    /// The writes of a record, or nearly all if it is where a fault was planted.
    fn writes_of(&self, lsn: u64) -> Vec<(Vec<u8>, Change)> {
        let mut writes = record(lsn);
        if lsn == self.drop_at {
            // One of the hot keys, a key of the bulk of the data, and an item.
            writes.retain(
                |(key, change)| !matches!(change, Change::Put(v) if is_kept(v) && key[0] != b'q'),
            );
        }
        writes
    }

    fn apply(&mut self, lsn: u64, latency: &mut Latency) {
        let changes = self.writes_of(lsn);
        let writes: Vec<Write> = changes
            .iter()
            .map(|(key, change)| match change {
                Change::Put(value) => Write::Put { key, value },
                Change::Merge(operand) => Write::Merge { key, operand },
                Change::Delete => Write::Delete { key },
            })
            .collect();
        let began = Instant::now();
        let is_checkpoint = is_checkpoint(lsn);
        let written = if is_checkpoint { gauge::written() } else { 0 };
        let applied = self.store.apply(lsn, &writes, is_checkpoint);
        latency.add(began.elapsed());
        if is_checkpoint {
            let written = gauge::written() - written;
            let line = format!("{lsn},{},{written}", began.elapsed().as_micros());
            append(
                &self
                    .shared
                    .state
                    .join(format!("checkpoints-{}", self.shared.name)),
                &line,
            );
        }
        self.shared.must("apply", applied);
        self.applied = lsn;
        if self.is_profiled && is_checkpoint {
            self.rest();
        }
    }

    /// Waits until everything that was applied is durable. The last record must be a checkpoint.
    fn settle(&mut self) {
        while self.durable.value < self.applied {
            let published = self.store.publish();
            self.shared.must("publish", published);
            self.note_progress();
            sleep(Duration::from_micros(200));
        }
    }

    /// Notes what Rust code holds once the store has nothing left to do, which is the same point
    /// of a cycle each time.
    fn rest(&mut self) {
        self.settle();
        let row = format!("{},{},{}", self.applied, self.cycles, gauge::rust_live());
        append(&self.shared.state.join("rests"), &row);
    }

    /// Counts the tables that nothing will ever delete, and the open files of deleted ones. Nobody
    /// may read any more.
    fn audit(&mut self) {
        let mut lost: Option<HashSet<TableId>> = None;
        // Whatever waits to be deleted at the first checkpoint, or belongs to a root to come, does
        // not at the last one.
        for _ in 0..4 {
            self.go_to_checkpoint();
            let extra = files::not_needed(&self.path);
            lost = Some(match lost {
                Some(lost) => lost.intersection(&extra).copied().collect(),
                None => extra,
            });
        }
        let lost = lost.map_or(0, |lost| lost.len());
        let open = files::open_tables();
        let row = format!("{},{lost},{},{}", self.applied, open.deleted, open.all);
        append(
            &self
                .shared
                .state
                .join(format!("audit-{}", self.shared.name)),
            &row,
        );
    }

    fn go_to_checkpoint(&mut self) {
        let mut latency = Latency::default();
        loop {
            let lsn = self.applied + 1;
            if lsn > self.reserved.value {
                self.reserved.set(lsn + RESERVE);
            }
            self.apply(lsn, &mut latency);
            self.note_progress();
            if is_checkpoint(lsn) {
                break;
            }
        }
        self.settle();
    }

    /// Applies the records up to `last` at once, and reads some of them back first.
    fn commit(&mut self, last: u64, latency: &mut Latency) {
        let shared = self.shared.clone();
        let mut transaction = shared.must("begin", self.store.begin());
        for lsn in self.applied + 1..=last {
            let changes = self.writes_of(lsn);
            for (key, change) in &changes {
                match change {
                    Change::Put(value) => transaction.put(key, value),
                    Change::Merge(operand) => transaction.merge(key, operand),
                    Change::Delete => transaction.delete(key),
                }
            }
            shared.must(
                "end_record",
                transaction.end_record(lsn, is_checkpoint(lsn)),
            );
            assert!(!changes.is_empty(), "every record adds items to the queue");
            let at = usize::try_from(self.roll()).expect("64 bits") % changes.len();
            if lsn % 8 == 0 {
                let (key, _) = &changes[at];
                let (area, index) = Area::of(key);
                let expected = area.value_after(index, lsn);
                let read = match transaction.get(key) {
                    Ok(found) if found.as_deref() == expected.as_deref() => {
                        Ok(found.map_or(0, |value| value.len() as u64))
                    }
                    Ok(_) => Err(Problem::Wrong(format!(
                        "a transaction at LSN {lsn} misreads {key:02x?}"
                    ))),
                    Err(e) => Err(Problem::Failed(e)),
                };
                if shared.note(read).is_some() {
                    shared.gets.fetch_add(1, Relaxed);
                }
            }
        }
        let began = Instant::now();
        let done = transaction.commit(&mut self.store);
        latency.add(began.elapsed());
        shared.must("commit", done);
        self.applied = last;
    }

    fn note_progress(&mut self) {
        let progress = self.store.progress();
        let progress = self.shared.must("progress", progress);
        if progress.applied != self.applied {
            self.shared.fail(&format!(
                "applied {}, not {}",
                progress.applied, self.applied
            ));
        }
        if progress.root_lsn != self.root_lsn {
            self.root_lsn = progress.root_lsn;
            self.cycles += 1;
            say!("root {} {}", progress.root_lsn, text_of(&progress.root));
        }
        if progress.durable > self.durable.value {
            self.durable.set(progress.durable);
        }
    }

    fn serve_export(&mut self) {
        if self.export.as_ref().is_some_and(|e| !e.is_finished()) {
            return;
        }
        let Some(to) = self.shared.export_to.lock().expect("no panics").take() else {
            return;
        };
        let began = Instant::now();
        let export = self.store.export();
        let mut export = self.shared.must("export", export);
        let shared = self.shared.clone();
        self.export = Some(spawn(move || {
            let count = shared.must("export", export.copy_to(&to));
            let root = export.root();
            say!("exporting took {} s: {count:?}", began.elapsed().as_secs());
            say!("exported {} {}", root.lsn, text_of(&root.id));
        }));
    }

    fn sample(&self, latency: &Latency, over: Duration) {
        let (files, bytes) = disk_use(&self.path);
        let status = std::fs::read_to_string("/proc/self/status").expect("Linux");
        let field = |name: &str| {
            let line = status
                .lines()
                .find(|l| l.starts_with(name))
                .expect("the field");
            line.split_whitespace().nth(1).expect("a value").to_string()
        };
        let open_files = std::fs::read_dir("/proc/self/fd").expect("Linux").count();
        self.check_open_tables();
        let slabs = gauge::slabs();
        let s = &self.shared;
        let row = [
            now().to_string(),
            std::process::id().to_string(),
            self.applied.to_string(),
            self.durable.value.to_string(),
            format!("{:.0}", latency.count as f64 / over.as_secs_f64()),
            latency.at_most(0.5).to_string(),
            latency.at_most(0.99).to_string(),
            latency.at_most(0.999).to_string(),
            latency.most.to_string(),
            s.gets.load(Relaxed).to_string(),
            s.scans.load(Relaxed).to_string(),
            (s.bytes.load(Relaxed) >> 20).to_string(),
            s.sweeps.load(Relaxed).to_string(),
            s.expired.load(Relaxed).to_string(),
            field("RssAnon:"),
            open_files.to_string(),
            field("Threads:"),
            files.to_string(),
            (bytes >> 20).to_string(),
            slabs.held.to_string(),
            slabs.live.to_string(),
            gauge::heap_used().to_string(),
        ];
        append(
            &s.state.join(format!("samples-{}.csv", s.name)),
            &row.join(","),
        );
    }

    /// `open_files_max` stay open between reads, and each thread that reads may have one more.
    fn check_open_tables(&self) {
        // The readers, the sweep, the helper, an export and this thread.
        let most = LocalOptions::default().open_files_max + READERS + 4;
        // Files come and go during the count, so one count can be too high.
        let is_over = |_| files::open_tables().all > most;
        if (0..5).all(is_over) {
            let open = files::open_tables().all;
            self.shared
                .fail(&format!("{open} tables are open, at most {most} may be"));
        }
    }

    fn finish(mut self, must_verify: bool) {
        if let Some(export) = self.export.take() {
            export.join().expect("it exits instead of panicking");
        }
        if self.applied == self.until && is_checkpoint(self.until) {
            let began = Instant::now();
            while self.durable.value < self.until {
                if began.elapsed() > Duration::from_secs(600) {
                    self.shared.fail("the last root does not become durable");
                }
                let published = self.store.publish();
                self.shared.must("publish", published);
                self.note_progress();
                sleep(Duration::from_millis(10));
            }
        }
        if must_verify {
            let snapshot = self.store.snapshot();
            let mut snapshot = self.shared.must("snapshot", snapshot);
            let bytes = self.shared.note(check::everything(&mut snapshot));
            let Some(bytes) = bytes else {
                self.shared.fail("the last snapshot expired")
            };
            say!("verified {} with {} MiB", snapshot.lsn(), bytes >> 20);
        }
        drop(self.store);
        say!("closed {}", self.applied);
    }
}

/// Counts applies by how long they took, in steps of an eighth.
#[derive(Default)]
struct Latency {
    count: u64,
    most: u64,
    steps: Vec<u64>,
}

impl Latency {
    fn add(&mut self, took: Duration) {
        let micros = u64::try_from(took.as_micros()).expect("not that long");
        self.count += 1;
        self.most = self.most.max(micros);
        self.steps
            .resize(self.steps.len().max(Latency::step(micros) + 1), 0);
        self.steps[Latency::step(micros)] += 1;
    }

    fn step(micros: u64) -> usize {
        let bits = (micros | 8).ilog2();
        let eighth = (micros >> (bits - 3)) & 7;
        usize::try_from(u64::from(bits - 3) * 8 + eighth + if micros < 8 { 0 } else { 8 })
            .expect("few")
    }

    /// The end of the step in which the `part`th apply is.
    fn at_most(&self, part: f64) -> u64 {
        let mut left = (self.count as f64 * part) as u64;
        for (step, count) in self.steps.iter().enumerate() {
            if *count > left {
                let step = step as u64;
                return if step < 8 {
                    step
                } else {
                    ((8 + step % 8) + 1) << (step / 8 - 1)
                };
            }
            left -= count;
        }
        self.most
    }
}

fn disk_use(path: &Path) -> (u64, u64) {
    let (mut files, mut bytes) = (0, 0);
    for entry in std::fs::read_dir(path).into_iter().flatten().flatten() {
        // Files may go in between.
        let Ok(data) = entry.metadata() else { continue };
        let (f, b) = if data.is_dir() {
            disk_use(&entry.path())
        } else {
            (1, data.blocks() * 512)
        };
        (files, bytes) = (files + f, bytes + b);
    }
    (files, bytes)
}

pub fn text_of(id: &[u8; 32]) -> String {
    id.iter().map(|b| format!("{b:02x}")).collect()
}

fn id_of(text: &str) -> [u8; 32] {
    std::array::from_fn(|i| u8::from_str_radix(&text[2 * i..2 * i + 2], 16).expect("hex"))
}

fn read_at_random(shared: &Shared, reader: &Reader, seed: u64) {
    // Snapshots that go on being read while the store goes on.
    let mut held: Vec<(xf::Snapshot, Instant)> = Vec::new();
    let mut dice = seed;
    let mut roll = |below: u64| {
        dice = hash(dice, 0, 13);
        (dice >> 8) % below
    };
    while !shared.is_over.load(Relaxed) {
        held.retain(|(_, end)| *end > Instant::now());
        // Most reads use a new snapshot.
        let at = usize::try_from(roll(8)).expect("few");
        let mut fresh = None;
        let snapshot = match held.get_mut(at) {
            Some((snapshot, _)) => snapshot,
            None => fresh.insert(shared.must("snapshot", reader.snapshot())),
        };
        let mut has_expired = false;
        let lsn = snapshot.lsn();
        for _ in 0..=roll(8) {
            let area = Area::new(usize::try_from(roll(Area::COUNT as u64)).expect("few"));
            let range = area.range(lsn);
            let index = range.start + roll(range.end - range.start);
            let kind = roll(100);
            let result = match kind {
                0..45 => check::get(snapshot, area, index),
                45..70 if lsn > 0 => {
                    // One that was written not long ago.
                    let back = 1 << roll(20);
                    let writes = record(lsn - roll(lsn.min(back)));
                    let at = usize::try_from(roll(writes.len() as u64)).expect("few");
                    let (area, index) = Area::of(&writes[at].0);
                    check::get(snapshot, area, index)
                }
                45..75 => check::get_absent(snapshot, area, index),
                _ => {
                    let count = 1 << roll(if area.tag() == b'd' { 4 } else { 10 });
                    let range = index..(index + count).min(range.end);
                    check::scan(snapshot, area, range, kind % 2 == 0)
                }
            };
            let counter = if kind < 75 {
                &shared.gets
            } else {
                &shared.scans
            };
            counter.fetch_add(1, Relaxed);
            has_expired = shared.note(result).is_none();
            if has_expired {
                break;
            }
        }
        if has_expired && fresh.is_none() {
            held.remove(at);
        }
        if let Some(snapshot) = fresh
            && held.len() < 4
            && roll(20) == 0
        {
            // Up to four minutes.
            let end = Instant::now()
                + Duration::from_millis(1 << roll(19 - u64::from(SCALE.trailing_zeros())));
            held.push((snapshot, end));
        }
        sleep(Duration::from_millis(1));
    }
}

/// Reads all of the store, over and over.
fn sweep(shared: &Shared, reader: &Reader, seed: u64) {
    // Short lives must not always check the same part.
    let mut number = usize::try_from(seed % Area::COUNT as u64).expect("few");
    let mut part = (seed >> 8) % 1000;
    loop {
        let area = Area::new(number);
        let all = area.range(shared.must("snapshot", reader.snapshot()).lsn());
        let mut at = all.start + (all.end - all.start) / 1000 * part;
        part = 0;
        while at < all.end {
            if shared.is_over.load(Relaxed) {
                return;
            }
            let began = Instant::now();
            let mut snapshot = shared.must("snapshot", reader.snapshot());
            let step = if area.tag() == b'd' { 64 } else { 20_000 };
            let to = (at + step).min(all.end);
            let Some(bytes) = shared.note(check::scan(&mut snapshot, area, at..to, false)) else {
                continue;
            };
            at = to;
            let least = Duration::from_micros(bytes * 1_000_000 / SWEEP_BYTES_PER_SECOND);
            sleep(least.saturating_sub(began.elapsed()));
        }
        number += 1;
        if number % Area::COUNT == 0 {
            shared.sweeps.fetch_add(1, Relaxed);
        }
    }
}

/// The preset, at the scale of the soak.
fn config() -> Config {
    let mut c = Config::default();
    c.memtable_bytes_max /= SCALE;
    c.cycle_records_max /= SCALE;
    c.record_bytes_max /= SCALE;
    c.table_bytes_target /= SCALE;
    c.block_bytes_target /= SCALE;
    c.level_1_bytes_max /= SCALE;
    c
}
