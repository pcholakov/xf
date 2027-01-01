//! What an [`Env`] still does once the process has few handles left, or none. The limit is for the
//! whole process, so these tests take turns, and no others belong in this file. A store that stops
//! never gives back its handle, nor those of its snapshots, so no test may stop one with many.
//! Those of its readers do come back.
#![allow(clippy::unwrap_used, reason = "a test fails by panicking")]

use std::fs::File;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::{Barrier, Mutex, MutexGuard, PoisonError};
use std::thread;
use std::time::{Duration, Instant};

use xf::{
    Config, Env, EnvConfig, Error, LocalOptions, LogRange, Operators, Output, Reader, Snapshot,
    Stop, Store, Write,
};

const KEY: &[u8] = b"key";

const LOG: LogRange = LogRange {
    trimmed: 0,
    highest: 99,
};

/// Values of more than 1 MiB fit, and need the budget for large steps.
const LARGE: Config = Config {
    memtable_bytes_max: 8 << 20,
    cycle_records_max: 8,
    record_bytes_max: 3 << 20,
    table_bytes_target: 1 << 20,
    block_bytes_target: 4096,
    level_1_bytes_max: 8 << 20,
    level_growth: 4,
    levels: 3,
    first_cycle_from: 0,
};

/// A directory of its own for one test, which has all handles of the process to itself.
struct Alone {
    dir: PathBuf,
    _turn: MutexGuard<'static, ()>,
}

impl Alone {
    fn new(name: &str) -> Alone {
        static TURN: Mutex<()> = Mutex::new(());
        let turn = TURN.lock().unwrap_or_else(PoisonError::into_inner);
        let dir = std::env::temp_dir().join(format!("xf-handles-{}-{name}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        Alone { dir, _turn: turn }
    }
}

impl Drop for Alone {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.dir);
    }
}

/// Panics as soon as somebody needs the value of a key that has an operand. If it has channels, it
/// first says so on one, and waits for the other.
#[derive(Default)]
struct Failing(Option<Mutex<(Sender<()>, Receiver<()>)>>);

impl Failing {
    fn fail(&self) -> ! {
        if let Some(channels) = &self.0 {
            let (met, go) = &*channels.lock().unwrap();
            let _ = met.send(());
            let _ = go.recv();
        }
        panic!("as the test wants");
    }
}

impl Operators for Failing {
    fn id(&self) -> u64 {
        1
    }
    fn apply(&self, _: &[u8], _: Option<&[u8]>, _: &[u8], _: &mut Output<'_>) {
        self.fail();
    }
    fn combine(&self, _: &[u8], _: &[u8], _: &[u8], _: &mut Output<'_>) {
        self.fail();
    }
    fn keep(&self, _: &[u8], _: &[u8]) -> bool {
        true
    }
}

/// Lets the calls that need the value of `MEET` go on once all of them are there. Panics at any
/// other key that has an operand.
struct Meeting(Barrier);

const MEET: &[u8] = b"meet";

impl Operators for Meeting {
    fn id(&self) -> u64 {
        1
    }
    fn apply(&self, key: &[u8], _: Option<&[u8]>, operand: &[u8], out: &mut Output<'_>) {
        assert_eq!(key, MEET, "as the test wants");
        self.0.wait();
        out.extend_from_slice(operand);
    }
    fn combine(&self, _: &[u8], _: &[u8], _: &[u8], _: &mut Output<'_>) {
        panic!("no key has two operands");
    }
    fn keep(&self, _: &[u8], _: &[u8]) -> bool {
        true
    }
}

/// Room for `stores` stores with `config`, and for as many snapshots as there can be handles. Only
/// one large step runs at a time.
fn env_for(stores: u64, config: Config) -> Env {
    let one = EnvConfig::for_store(config, LocalOptions::default()).unwrap();
    Env::new(EnvConfig {
        memtable_bytes_max: stores * one.memtable_bytes_max,
        snapshots_max: 1 << 16,
        oversize_bytes_max: 1 << 20,
        ..one
    })
    .unwrap()
}

fn create(
    env: &Env,
    path: &Path,
    config: Config,
    operators: impl Operators,
) -> Result<Store, Error> {
    Store::create_in(env, path, LOG, config, LocalOptions::default(), operators)
}

/// Takes all handles that are left.
fn take_all(store: &mut Store) -> Vec<Snapshot> {
    let mut taken = Vec::new();
    loop {
        match store.snapshot() {
            Ok(snapshot) => taken.push(snapshot),
            Err(error) => {
                assert_eq!(error, Error::TooMany);
                return taken;
            }
        }
    }
}

/// What `f` returns, on a thread of its own. Fails, instead of hanging, if that takes too long.
fn in_time<R: Send + 'static>(f: impl FnOnce() -> R + Send + 'static) -> R {
    let (sender, result) = channel();
    thread::spawn(move || sender.send(f()));
    result
        .recv_timeout(Duration::from_secs(60))
        .expect("nobody holds it up")
}

#[test]
fn an_env_works_and_takes_a_stopped_store_back_without_a_handle_to_spare() {
    let alone = Alone::new("none");
    let config = Config::default();
    let env = env_for(3, config);
    let mut filler = create(&env, &alone.dir.join("filler"), config, Failing::default()).unwrap();
    let mut store = create(&env, &alone.dir.join("stops"), config, Failing::default()).unwrap();
    let merge = Write::Merge {
        key: KEY,
        operand: b"1",
    };
    store.apply(1, &[merge], false).unwrap();
    let mut snapshot = store.snapshot().unwrap();
    let snapshots = take_all(&mut filler);

    env.resize_cache(1 << 20).unwrap();
    env.resize_metadata(1 << 30).unwrap();
    let stats = env.stats().unwrap();
    assert_eq!(stats.cache_bytes_max, 1 << 20);
    assert_eq!(stats.metadata_bytes_max, 1 << 30);

    let stopped = snapshot.get(KEY).unwrap_err();
    assert!(matches!(stopped, Error::Stopped(Stop::OperatorPanicked(_))));
    let path = alone.dir.join("new");
    let refused = create(&env, &path, config, Failing::default());
    assert_eq!(refused.err(), Some(Error::TooMany));
    assert!(!path.exists(), "what is refused leaves nothing behind");
    assert_eq!(env.stats().unwrap().stores_open, 2);
    drop(store);
    assert_eq!(env.stats().unwrap().stores_open, 1);
    drop(snapshots);
}

#[test]
fn a_store_starts_with_the_last_handle() {
    let alone = Alone::new("last");
    let (config, options) = (Config::default(), LocalOptions::default());
    let env = env_for(2, config);
    let mut store = create(&env, &alone.dir.join("a"), config, Failing::default()).unwrap();
    let put = Write::Put {
        key: KEY,
        value: b"1",
    };
    store.apply(1, &[put], true).unwrap();
    store.publish().unwrap();
    let exports = alone.dir.join("exports");
    let mut export = store.export().unwrap();
    let root = export.root();
    export.copy_to(&exports).unwrap();
    drop(export);

    let mut snapshots = take_all(&mut store);
    // With one handle left, and with two. The store gives its handle back each time.
    for left in 1..=2 {
        drop(snapshots.pop().unwrap());
        let path = alone.dir.join(format!("new-{left}"));
        drop(create(&env, &path, config, Failing::default()).unwrap());
        drop(Store::open_in(&env, &path, LOG, options, Failing::default()).unwrap());
        let path = alone.dir.join(format!("import-{left}"));
        let failing = Failing::default();
        drop(Store::import_in(&env, &exports, root, &path, LOG, options, failing).unwrap());
    }
    assert_eq!(take_all(&mut store).len(), 2);
    assert_eq!(env.stats().unwrap().stores_open, 1);
}

/// The helper has its handle from the start. If there is none, it does not start.
#[test]
fn a_helper_makes_a_root_durable_after_another_store_took_all_handles() {
    let alone = Alone::new("helper");
    let config = Config::default();
    let env = env_for(2, config);
    let mut filler = create(&env, &alone.dir.join("filler"), config, Failing::default()).unwrap();
    let mut store = create(&env, &alone.dir.join("a"), config, Failing::default()).unwrap();
    let mut snapshots = take_all(&mut filler);
    let refused = store.start_helper().unwrap_err();
    assert_eq!(refused.to_string(), Error::TooMany.to_string());

    drop(snapshots.pop().unwrap());
    store.start_helper().unwrap();
    assert_eq!(take_all(&mut filler).len(), 0);
    let put = Write::Put {
        key: KEY,
        value: b"1",
    };
    // More than one cycle, so that it needs its handle again after it gave work back.
    for lsn in 1..=3 {
        store.seal(lsn, &[put]).unwrap();
        let start = Instant::now();
        while store.progress().unwrap().durable < lsn {
            assert!(start.elapsed() < Duration::from_secs(60), "it has stalled");
            thread::yield_now();
        }
    }
    drop(store);
    assert_eq!(
        take_all(&mut filler).len(),
        2,
        "the store's and its helper's"
    );
    drop(snapshots);
}

/// Threads that use one reader at once, so that it wants more than one handle.
fn read_at_once(reader: &Reader) {
    const THREADS: usize = 8;
    let barrier = Barrier::new(THREADS);
    thread::scope(|scope| {
        for _ in 0..THREADS {
            scope.spawn(|| {
                barrier.wait();
                for _ in 0..500 {
                    assert_eq!(reader.get(KEY).unwrap(), Some(b"1".to_vec()));
                    assert_eq!(reader.get_in_memory(KEY).unwrap(), Some(b"1".to_vec()));
                }
            });
        }
    });
}

#[test]
fn a_reader_works_without_a_handle_to_spare_and_gives_back_what_it_took() {
    let alone = Alone::new("reader");
    let config = Config::default();
    let env = env_for(1, config);
    let mut store = create(&env, &alone.dir.join("a"), config, Failing::default()).unwrap();
    let large = vec![7; (1 << 20) + 1];
    let puts = [(KEY, b"1".as_slice()), (b"large", &large)];
    let puts = puts.map(|(key, value)| Write::Put { key, value });
    store.apply(1, &puts, false).unwrap();
    let free = take_all(&mut store).len();

    let reader = store.reader().unwrap();
    read_at_once(&reader);
    assert!(take_all(&mut store).len() < free);
    let clone = reader.clone();
    drop(reader);
    read_at_once(&clone);
    drop(clone);
    assert_eq!(take_all(&mut store).len(), free);

    // This one never gets a second handle, so its threads take turns.
    let reader = store.reader().unwrap();
    let mut snapshots = take_all(&mut store);
    assert_eq!(snapshots.len(), free - 1);
    read_at_once(&reader);
    assert_eq!(reader.snapshot().err(), Some(Error::TooMany));
    // Nor can another take its place after a large value, so it stays and works.
    for _ in 0..2 {
        assert_eq!(reader.get(b"large").unwrap().as_ref(), Some(&large));
        read_at_once(&reader);
    }
    // Once there is one, the reader takes it for itself and keeps it.
    drop(snapshots.pop().unwrap());
    read_at_once(&reader);
    assert_eq!(take_all(&mut store).len(), 0);
    drop(snapshots);
    let mut snapshot = reader.snapshot().unwrap();
    assert_eq!(snapshot.get(KEY).unwrap(), Some(b"1".as_slice()));
    drop(snapshot);
    drop(reader);
    assert_eq!(take_all(&mut store).len(), free);
}

#[test]
fn a_reader_takes_a_snapshot_with_the_last_handle() {
    let alone = Alone::new("snapshot");
    let config = Config::default();
    let env = env_for(1, config);
    let mut store = create(&env, &alone.dir.join("a"), config, Failing::default()).unwrap();
    let put = Write::Put {
        key: KEY,
        value: b"1",
    };
    store.apply(1, &[put], false).unwrap();
    let reader = store.reader().unwrap();
    let mut snapshots = take_all(&mut store);
    drop(snapshots.pop().unwrap());
    // The reader keeps none for itself, so the second one can have it, too.
    for _ in 0..2 {
        let mut snapshot = reader.snapshot().unwrap();
        assert_eq!(snapshot.get(KEY).unwrap(), Some(b"1".as_slice()));
        assert_eq!(take_all(&mut store).len(), 0);
    }
}

#[test]
fn a_reader_of_a_stopped_store_loses_only_the_handle_whose_call_trapped() {
    const THREADS: usize = 64;
    let alone = Alone::new("trapped");
    let config = Config::default();
    let env = env_for(2, config);
    let mut filler = create(&env, &alone.dir.join("filler"), config, Failing::default()).unwrap();
    // The operator panics in a call of the reader, and then in one of a snapshot.
    for is_reader in [true, false] {
        let path = alone.dir.join(format!("stops-{is_reader}"));
        let meeting = Meeting(Barrier::new(THREADS));
        let mut store = create(&env, &path, config, meeting).unwrap();
        let merges = [KEY, MEET].map(|key| Write::Merge { key, operand: b"1" });
        store.apply(1, &merges, false).unwrap();
        let free = take_all(&mut filler).len();

        let reader = store.reader().unwrap();
        thread::scope(|scope| {
            for _ in 0..THREADS {
                scope.spawn(|| assert_eq!(reader.get(MEET).unwrap(), Some(b"1".to_vec())));
            }
        });
        assert_eq!(take_all(&mut filler).len(), free - THREADS - 1);

        let stopped = if is_reader {
            reader.get(KEY).unwrap_err()
        } else {
            let mut snapshot = store.snapshot().unwrap();
            snapshot.get(KEY).unwrap_err()
        };
        assert!(matches!(stopped, Error::Stopped(Stop::OperatorPanicked(_))));
        if is_reader {
            // The pool is empty at once: the reader has its first handle, and the other is lost.
            assert_eq!(take_all(&mut filler).len(), free - 2);
        }
        // This order takes the store back before the reader lets go of it.
        drop(store);
        drop(reader);
        assert_eq!(take_all(&mut filler).len(), free - 1);
    }
}

#[test]
fn a_store_that_stops_holds_up_no_other_while_a_third_is_slow_to_start() {
    let alone = Alone::new("slow");
    let env = env_for(4, LARGE);
    let mut filler = create(&env, &alone.dir.join("filler"), LARGE, Failing::default()).unwrap();
    let mut healthy = create(&env, &alone.dir.join("healthy"), LARGE, Failing::default()).unwrap();
    let ((met_in, met), (go, go_in)) = (channel(), channel());
    let failing = Failing(Some(Mutex::new((met_in, go_in))));
    let mut stops = create(&env, &alone.dir.join("stops"), LARGE, failing).unwrap();

    // It waits in the middle of a large step, and has all of the budget for them.
    let stopping = thread::spawn(move || {
        let operand = vec![1; 1_200_000];
        let merge = Write::Merge {
            key: KEY,
            operand: &operand,
        };
        let result = (1..=50).try_for_each(|lsn| stops.apply(lsn, &[merge], false));
        (stops, result)
    });
    met.recv_timeout(Duration::from_secs(60)).unwrap();
    assert!(env.stats().unwrap().oversize_bytes_in_use > 0);

    // This leaves one handle, so the new store has the lock of the handle that calls share. It
    // waits for the directory above, as if somebody else made a store there.
    let mut snapshots = take_all(&mut filler);
    drop(snapshots.pop().unwrap());
    let above = alone.dir.join("above");
    std::fs::create_dir(&above).unwrap();
    let names = File::open(&above).unwrap();
    names.lock().unwrap();
    let slow = {
        let (env, path) = (env.clone(), above.join("slow"));
        thread::spawn(move || create(&env, &path, LARGE, Failing::default()).map(drop))
    };
    thread::sleep(Duration::from_millis(300));
    assert!(!slow.is_finished());

    go.send(()).unwrap();
    let stopped = in_time(move || {
        let (store, result) = stopping.join().unwrap();
        for lsn in 1..=30 {
            let value = vec![2; 1_100_000];
            let put = Write::Put {
                key: KEY,
                value: &value,
            };
            healthy.apply(lsn, &[put], false).unwrap();
        }
        // This gives back what it reserved.
        drop(store);
        result
    });
    assert!(matches!(
        stopped,
        Err(Error::Stopped(Stop::OperatorPanicked(_)))
    ));
    assert!(!slow.is_finished(), "it was slow all the time");
    names.unlock().unwrap();
    assert_eq!(in_time(move || slow.join().unwrap()), Ok(()));
    drop(snapshots);
    let stats = env.stats().unwrap();
    assert_eq!((stats.oversize_bytes_in_use, stats.stores_open), (0, 1));
}
