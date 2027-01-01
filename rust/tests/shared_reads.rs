//! Eight threads that read one store on a disk while it applies records, flushes, compacts,
//! publishes, takes snapshots, and closes under them.
#![allow(
    clippy::unwrap_used,
    clippy::cast_possible_truncation,
    reason = "a test fails by panicking"
)]

mod common;

use std::sync::Barrier;
use std::sync::atomic::{AtomicU64, Ordering::SeqCst};
use std::thread;

use common::{CONFIG, Dir, Random};
use xf::{
    Env, EnvConfig, Error, LocalOptions, LogRange, NoOperators, Reader, Root, Snapshot, Store,
    Write,
};

const THREADS: u64 = 8;
const RECORDS: u64 = 6000;

/// Every record writes its number to both, so a state that lacks one of them is half a record.
const HOT: [&[u8]; 2] = [b"hot-left", b"hot-right"];

/// Keys that the first records write, one each. Later they are in tables, and in the cache.
const SETTLED: u64 = 400;

/// A snapshot expires once all of them keep more than this, so that some do.
const OPTIONS: LocalOptions = LocalOptions {
    snapshot_disk_bytes_max: 100_000,
    snapshot_memory_bytes_max: 100_000,
    cache_bytes_max: 1 << 20,
    open_files_max: 64,
};

/// How far the writer is: the last record that it began, and the last that it finished.
#[derive(Default)]
struct Clocks {
    begun: AtomicU64,
    applied: AtomicU64,
}

/// What a reader saw. The test fails if there was nothing of a kind.
#[derive(Default)]
struct Seen {
    hot: u64,
    settled: u64,
    missing: u64,
    snapshots: u64,
}

fn settled_key(i: u64) -> Vec<u8> {
    format!("settled-{i:05}").into_bytes()
}

fn settled_value(i: u64) -> Vec<u8> {
    [i.to_le_bytes(); 5].concat()
}

fn number(value: Option<&[u8]>) -> u64 {
    value.map_or(0, |v| u64::from_le_bytes(v.try_into().unwrap()))
}

fn write(store: &mut Store, lsn: u64) {
    let now = lsn.to_le_bytes();
    let (key, value) = if lsn <= SETTLED {
        (settled_key(lsn - 1), settled_value(lsn - 1))
    } else {
        // Work for flushes and compaction.
        let key = format!("work-{:04}", lsn * 7 % 1000);
        (key.into_bytes(), vec![lsn as u8; 60])
    };
    let writes = [
        Write::Put {
            key: HOT[0],
            value: &now,
        },
        Write::Put {
            key: HOT[1],
            value: &now,
        },
        Write::Put {
            key: &key,
            value: &value,
        },
    ];
    store.apply(lsn, &writes, false).unwrap();
}

/// `None` if the answer says nothing: the store has expired a snapshot, or has no block in memory.
/// `Err` if the store is closed.
fn answer<T>(result: Result<T, Error>) -> Result<Option<T>, ()> {
    match result {
        Ok(value) => Ok(Some(value)),
        Err(Error::WouldBlock | Error::TooBusy | Error::SnapshotTooOld) => Ok(None),
        Err(Error::StoreClosed) => Err(()),
        Err(error) => panic!("{error:?}"),
    }
}

fn whole_record(snapshot: &mut Snapshot, last: u64) -> Result<Option<()>, ()> {
    let lsn = snapshot.lsn();
    assert!(lsn >= last);
    for key in HOT {
        let Some(found) = answer(snapshot.get(key).map(number))? else {
            return Ok(None);
        };
        assert_eq!(found, lsn);
    }
    Ok(Some(()))
}

/// Reads until the store is closed.
///
/// A hot key has the number of a record that had begun when the read ended, and none older than
/// the last that was applied when it started, or than this thread has seen in either key.
fn hammer(reader: &Reader, clocks: &Clocks, seed: u64) -> Seen {
    let mut random = Random(seed);
    let mut seen = Seen::default();
    let mut last = 0;
    let mut turn = || -> Result<(), ()> {
        let in_memory = random.below(2) == 0;
        let get = |key: &[u8]| {
            answer(if in_memory {
                reader.get_in_memory(key)
            } else {
                reader.get(key)
            })
        };
        let applied = clocks.applied.load(SeqCst);
        match random.below(8) {
            0..4 => {
                if let Some(value) = get(HOT[random.below(2) as usize])? {
                    let found = number(value.as_deref());
                    assert!(
                        found >= applied.max(last),
                        "{found} after {applied} and {last}"
                    );
                    assert!(found <= clocks.begun.load(SeqCst));
                    last = found;
                    seen.hot += 1;
                }
            }
            4 | 5 => {
                let i = random.below(SETTLED);
                match get(&settled_key(i))? {
                    Some(Some(value)) => {
                        assert_eq!(value, settled_value(i));
                        seen.settled += 1;
                    }
                    Some(None) => assert!(applied <= i, "{i} is lost at {applied}"),
                    None => {}
                }
            }
            6 => {
                // It sorts between keys that are there.
                let mut key = settled_key(random.below(SETTLED));
                key.push(0);
                if let Some(value) = get(&key)? {
                    assert_eq!(value, None);
                    seen.missing += 1;
                }
            }
            _ => {
                if let Some(mut snapshot) = answer(reader.snapshot())?
                    && whole_record(&mut snapshot, last)?.is_some()
                {
                    seen.snapshots += 1;
                }
            }
        }
        Ok(())
    };
    while turn().is_ok() {}
    assert_eq!(reader.get(HOT[0]), Err(Error::StoreClosed));
    assert_eq!(reader.get_in_memory(b"none"), Err(Error::StoreClosed));
    seen
}

/// Runs the log, with threads that read if `are_cloned` says how they get their readers. Returns
/// the last durable root.
fn run(name: &str, are_cloned: Option<bool>) -> Root {
    let dir = Dir::new(name);
    let env = Env::new(EnvConfig::for_store(CONFIG, OPTIONS).unwrap()).unwrap();
    let log = LogRange {
        trimmed: 0,
        highest: 0,
    };
    let path = dir.0.join("s");
    let mut store =
        Store::create_in(env.clone(), &path, log, CONFIG, OPTIONS, NoOperators).unwrap();
    store.start_helper().unwrap();
    let first = store.reader().unwrap();
    let readers: Vec<Reader> = match are_cloned {
        None => Vec::new(),
        Some(true) => (0..THREADS).map(|_| first.clone()).collect(),
        Some(false) => (0..THREADS).map(|_| store.reader().unwrap()).collect(),
    };
    drop(first);
    let clocks = Clocks::default();
    let start = Barrier::new(readers.len() + 1);
    let root = thread::scope(|scope| {
        let threads: Vec<_> = (1..)
            .zip(&readers)
            .map(|(seed, reader)| {
                let (clocks, start) = (&clocks, &start);
                scope.spawn(move || {
                    start.wait();
                    hammer(reader, clocks, seed)
                })
            })
            .collect();
        start.wait();
        for lsn in 1..=RECORDS {
            clocks.begun.store(lsn, SeqCst);
            write(&mut store, lsn);
            clocks.applied.store(lsn, SeqCst);
        }
        store.publish().unwrap();
        let root = store.export().unwrap().root();
        // The readers are still at it.
        drop(store);
        for thread in threads {
            let seen = thread.join().unwrap();
            assert!(seen.hot > 0 && seen.settled > 0 && seen.missing > 0 && seen.snapshots > 0);
        }
        root
    });
    drop(readers);
    let left = env.stats().unwrap();
    assert_eq!(
        (left.stores_open, left.snapshots_open, left.scans_open),
        (0, 0, 0)
    );
    assert_eq!(
        (left.active_memtable_bytes, left.snapshot_slab_bytes),
        (0, 0)
    );
    assert_eq!(left.metadata_bytes, 0);
    root
}

#[test]
fn eight_readers_see_whole_records_and_change_no_root() {
    let alone = run("alone", None);
    assert_eq!(run("own", Some(false)), alone);
    assert_eq!(run("clones", Some(true)), alone);
}

/// More threads than a reader has handles, each with a clone that it replaces now and then.
#[test]
fn many_clones_read_at_once_and_come_and_go() {
    const CLONES: u64 = 80;
    let dir = Dir::new("many");
    let log = LogRange {
        trimmed: 0,
        highest: 0,
    };
    let path = dir.0.join("s");
    let mut store = Store::create(&path, log, CONFIG, OPTIONS, NoOperators).unwrap();
    for lsn in 1..=SETTLED {
        write(&mut store, lsn);
    }
    let first = store.reader().unwrap();
    let start = Barrier::new(CLONES as usize);
    thread::scope(|scope| {
        for seed in 0..CLONES {
            let (start, mut reader) = (&start, first.clone());
            scope.spawn(move || {
                let mut random = Random(seed);
                start.wait();
                for turn in 0..2000 {
                    let i = random.below(SETTLED);
                    // Every handle has a buffer of its own, so no answer is that of another thread.
                    assert_eq!(reader.get(&settled_key(i)), Ok(Some(settled_value(i))));
                    if turn % 100 == seed {
                        reader = reader.clone();
                    }
                }
            });
        }
    });
    drop(store);
    assert_eq!(first.get(HOT[0]), Err(Error::StoreClosed));
}
