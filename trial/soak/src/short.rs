//! One process with a store from a [`Case`], which applies its log and checks every read against a
//! map. It goes on to the end of the log, unless it is told to end before, or killed.
//!
//! Its output is for `cases`: `root LSN ID`, `durable LSN`, and `applied LSN` before each record.

use crate::Args;
use crate::cases::{Case, Dice, Entry};
use crate::files;
use crate::life::{Affine, text_of};
use crate::model::{is_kept, merged};
use std::collections::BTreeMap;
use std::io::Write as _;
use std::path::Path;
use std::process::exit;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
use std::sync::mpsc::{Receiver, sync_channel};
use std::thread::{sleep, spawn};
use std::time::Duration;
use xf::{Error, LogRange, Reader, Snapshot, Store, Write};

type Map = BTreeMap<Vec<u8>, Vec<u8>>;

/// Holds more than any key: see `Case::key`.
const LAST: [u8; 1] = [0xff];

fn fail(what: &str) -> ! {
    // Not a panic, whose message would come from another thread than the one that ends all.
    println!("wrong {what}");
    exit(9);
}

fn must<T>(what: &str, result: Result<T, Error>) -> T {
    result.unwrap_or_else(|e| fail(&format!("{what}: {e}")))
}

pub fn run(args: &Args) {
    std::panic::set_hook(Box::new(|info| fail(&format!("panicked: {info}"))));
    let number = |name: &str| args.number(name, 0);
    let case = Arc::new(Case::new(number("seed")));
    let mut dice = Dice::new(number("seed"), number("life") + 1);
    let options = case.options(&mut dice);
    let path = Path::new(args.need("dir"));
    let log = LogRange {
        trimmed: number("durable"),
        highest: number("highest"),
    };
    let mut store = match Store::open(path, log, options, Affine) {
        Err(Error::NoManifest) if log.trimmed == 0 => must(
            "create",
            Store::create(path, log, case.config, options, Affine),
        ),
        opened => must("open", opened),
    };
    let extra = files::not_needed(path).len();
    if extra > 0 {
        fail(&format!("opening left {extra} tables that no root has"));
    }
    if number("helper") == 1 {
        store.start_helper().expect("a thread");
    }

    let mut map = Map::new();
    let begins = must("progress", store.progress()).applied;
    let mut at = 0;
    while at < case.log.len() && case.log[at].lsn <= begins {
        change(&mut map, &case, at);
        at += 1;
    }
    check_all(&mut must("snapshot", store.snapshot()), &map, true);

    // One thread reads old states while this one goes on. It drops what it is slow for. Another one
    // takes snapshots of its own, at any moment.
    let (sender, receiver) = sync_channel(1);
    let (seed, reader) = (dice.roll(), must("reader", store.reader()));
    let old = spawn(move || read_old(&receiver, Dice::new(seed, 0)));
    let (is_over, theirs) = (Arc::new(AtomicBool::new(false)), case.clone());
    let flag = is_over.clone();
    let now = spawn(move || read_now(&reader, &theirs, &flag, Dice::new(seed, 1)));
    let read_every = 1 + dice.below(200);
    let ends = args.number("until", u64::MAX);
    let mut seen = Seen::default();
    seen.look(&mut store, begins);
    while at < case.log.len() && case.log[at].lsn <= ends {
        let lsn = case.log[at].lsn;
        println!("applied {lsn}");
        apply(&mut store, &case, at);
        change(&mut map, &case, at);
        at += 1;
        seen.look(&mut store, lsn);
        if dice.below(read_every) == 0 {
            let mut snapshot = must("snapshot", store.snapshot());
            for _ in 0..4 {
                must("a read of now", read_one(&mut snapshot, &map, &mut dice));
            }
            let _ = sender.try_send((snapshot, map.clone()));
        }
        if dice.below(50) == 0 {
            must("publish", store.publish());
            seen.look(&mut store, lsn);
        }
    }
    drop(sender);
    is_over.store(true, Relaxed);
    for thread in [old, now] {
        thread.join().expect("it exits instead of panicking");
    }
    must("publish", store.publish());
    let mut snapshot = must("snapshot", store.snapshot());
    check_all(&mut snapshot, &map, true);
    check_all(&mut snapshot, &map, false);
    for (key, value) in &map {
        if must("a get", snapshot.get(key)) != Some(value) {
            fail(&format!("get of [{}] at the end", name(key)));
        }
    }
    drop(snapshot);
    seen.look(&mut store, 0);
    // The helper may be about to close one.
    let is_left = |_| {
        sleep(Duration::from_millis(20));
        files::open_tables().deleted > 0
    };
    if files::open_tables().deleted > 0 && (0..10).all(is_left) {
        fail("a deleted table is still open");
    }
    drop(store);
    println!("over");
}

fn apply(store: &mut Store, case: &Case, at: usize) {
    let record = &case.log[at];
    let writes: Vec<Write> = record.entries.iter().map(Entry::as_write).collect();
    let applied = store.apply(record.lsn, &writes, record.is_checkpoint);
    if record.bytes() <= case.config.record_bytes_max {
        must("apply", applied);
        return;
    }
    // Every replica refuses it, and applies one without writes instead.
    match applied {
        Err(Error::RecordTooLarge) => {}
        Err(e) => fail(&format!("a record that is too large: {e}")),
        Ok(()) => fail("a record that is too large was applied"),
    }
    must("apply", store.apply(record.lsn, &[], record.is_checkpoint));
}

/// Does to `map` what the store does for a record.
fn change(map: &mut Map, case: &Case, at: usize) {
    if case.log[at].bytes() > case.config.record_bytes_max {
        return;
    }
    for entry in &case.log[at].entries {
        let key = entry.key();
        match entry {
            Entry::Put(_, value) if is_kept(value) => drop(map.insert(key.into(), value.clone())),
            Entry::Put(..) | Entry::Delete(_) => drop(map.remove(key)),
            Entry::Merge(_, operand) => {
                let value = merged(map.get(key).map(Vec::as_slice), operand);
                map.insert(key.into(), value);
            }
        }
    }
}

/// What the parent knows already.
#[derive(Default)]
struct Seen {
    root: u64,
    durable: u64,
}

impl Seen {
    fn look(&mut self, store: &mut Store, applied: u64) {
        let p = must("progress", store.progress());
        if applied > 0 && p.applied != applied {
            fail(&format!("applied {}, not {applied}", p.applied));
        }
        if p.root_lsn != self.root {
            self.root = p.root_lsn;
            println!("root {} {}", p.root_lsn, text_of(&p.root));
        }
        if p.durable != self.durable {
            self.durable = p.durable;
            println!("durable {}", p.durable);
        }
        std::io::stdout().flush().expect("a pipe");
    }
}

fn read_old(states: &Receiver<(Snapshot, Map)>, mut dice: Dice) {
    for (mut snapshot, map) in states {
        for _ in 0..1 + dice.below(40) {
            match read_one(&mut snapshot, &map, &mut dice) {
                Err(Error::SnapshotTooOld) => break,
                result => must("a read of an old state", result),
            }
        }
    }
}

fn read_now(reader: &Reader, case: &Case, is_over: &AtomicBool, mut dice: Dice) {
    let (mut map, mut at) = (Map::new(), 0);
    while !is_over.load(Relaxed) {
        let mut snapshot = must("a snapshot of now", reader.snapshot());
        let lsn = snapshot.lsn();
        let next = at + case.log[at..].partition_point(|record| record.lsn <= lsn);
        // The last write of a record is the last that may be missing, and only for microseconds.
        // So this reads it first, and finds out later what it should have been.
        let last = next.checked_sub(1).and_then(|i| case.log[i].entries.last());
        let first = last.map(|entry| {
            let found = snapshot.get(entry.key());
            (entry.key(), found.map(|value| value.map(<[u8]>::to_vec)))
        });
        for i in at..next {
            change(&mut map, case, i);
        }
        at = next;
        let mut results = Vec::new();
        if let Some((key, found)) = first {
            results.push(found.map(|found| check_found(lsn, key, found.as_deref(), &map)));
        }
        if dice.below(4) == 0 {
            results.push(read_one(&mut snapshot, &map, &mut dice));
        }
        for result in results {
            if !matches!(result, Err(Error::SnapshotTooOld)) {
                must("a read of another thread", result);
            }
        }
        // Otherwise it would hold up the store most of the time.
        sleep(Duration::from_micros(dice.below(200)));
    }
}

/// A key for a message: the start of it if it is long.
fn name(key: &[u8]) -> String {
    let start: String = key.iter().take(16).map(|b| format!("{b:02x}")).collect();
    format!("{start}, {} bytes", key.len())
}

/// A key that is there, or one near it.
fn some_key(map: &Map, dice: &mut Dice) -> Vec<u8> {
    let start = [dice.below(256) as u8, dice.below(256) as u8];
    let near = map.range(start.to_vec()..).next();
    let mut key = near.map_or(start.to_vec(), |(key, _)| key.clone());
    match dice.below(8) {
        0 => key.push(0),
        1 => drop(key.pop()),
        _ => {}
    }
    key
}

fn check_get(snapshot: &mut Snapshot, map: &Map, key: &[u8]) -> Result<(), Error> {
    let lsn = snapshot.lsn();
    check_found(lsn, key, snapshot.get(key)?, map);
    Ok(())
}

fn check_found(lsn: u64, key: &[u8], found: Option<&[u8]>, map: &Map) {
    let expected = map.get(key).map(Vec::as_slice);
    if found != expected {
        let len = |value: Option<&[u8]>| value.map(<[u8]>::len);
        let (expected, found) = (len(expected), len(found));
        fail(&format!(
            "get of [{}] at LSN {lsn}: expected {expected:?} bytes, found {found:?}",
            name(key)
        ));
    }
}

fn read_one(snapshot: &mut Snapshot, map: &Map, dice: &mut Dice) -> Result<(), Error> {
    let key = some_key(map, dice);
    if dice.below(3) > 0 {
        return check_get(snapshot, map, &key);
    }
    let to = some_key(map, dice);
    check_range(snapshot, map, &key, &to, dice.below(2) == 0)
}

fn check_all(snapshot: &mut Snapshot, map: &Map, is_forward: bool) {
    must("a scan", check_range(snapshot, map, &[], &LAST, is_forward));
}

fn check_range(
    snapshot: &mut Snapshot,
    map: &Map,
    from: &[u8],
    to: &[u8],
    is_forward: bool,
) -> Result<(), Error> {
    let lsn = snapshot.lsn();
    let range = map
        .range(from.to_vec()..)
        .take_while(|(key, _)| key.as_slice() < to);
    let mut expected: Vec<_> = range.collect();
    let mut scan = if is_forward {
        snapshot.scan(from, to)?
    } else {
        expected.reverse();
        snapshot.scan_back(from, to)?
    };
    for (key, value) in expected {
        let found = scan.next()?;
        if found != Some((key, value)) {
            let found = found.map(|(key, value)| (name(key), value.len()));
            fail(&format!(
                "scan at LSN {lsn}: expected [{}] with {} bytes, found {found:?}",
                name(key),
                value.len()
            ));
        }
    }
    if let Some((key, _)) = scan.next()? {
        fail(&format!("scan at LSN {lsn}: extra key [{}]", name(key)));
    }
    Ok(())
}
