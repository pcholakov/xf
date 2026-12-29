//! What an [`Env`] still does once the process has few handles left, or none. The limit is for the
//! whole process, so these tests take turns, and no others belong in this file. A store that stops
//! never gives back its handles, nor those of its snapshots, so no test may stop one with many.
#![allow(clippy::unwrap_used, reason = "a test fails by panicking")]

use std::fs::File;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::thread;
use std::time::Duration;

use xf::{
    Config, Env, EnvConfig, Error, LocalOptions, LogRange, Operators, Output, Snapshot, Stop,
    Store, Write,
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

fn create(env: &Env, path: &Path, config: Config, operators: Failing) -> Result<Store, Error> {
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
