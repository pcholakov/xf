//! Real operating system faults across the Blood, C and Rust seams, and clean drop order.
#![allow(
    clippy::unwrap_used,
    clippy::cast_possible_truncation,
    reason = "a test fails by panicking"
)]

#[allow(dead_code, reason = "the tests use different helpers of the module")]
mod common;

use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{Duration, Instant};

use common::{CONFIG, Dir, Tail};
use xf::{Env, EnvConfig, Error, LocalOptions, LogRange, Reader, Root, Stop, Store, Write};

const OPTIONS: LocalOptions = LocalOptions {
    snapshot_disk_bytes_max: u64::MAX,
    snapshot_memory_bytes_max: u64::MAX,
    cache_bytes_max: 65_536,
    open_files_max: 4,
};

fn options() -> LocalOptions {
    OPTIONS
}

fn log_to(lsn: u64) -> LogRange {
    LogRange {
        trimmed: 0,
        highest: lsn,
    }
}

fn env_for(stores: u64) -> Env {
    let one = EnvConfig::for_store(CONFIG, options()).unwrap();
    Env::new(EnvConfig {
        memtable_bytes_max: one.memtable_bytes_max * stores,
        snapshot_slab_bytes_max: one.snapshot_slab_bytes_max,
        cache_bytes_max: one.cache_bytes_max,
        scans_max: one.scans_max,
        snapshots_max: one.snapshots_max,
        oversize_bytes_max: one.oversize_bytes_max,
        metadata_bytes_max: one.metadata_bytes_max,
        prefault: false,
        shared_memtables: false,
    })
    .unwrap()
}

fn put_record(store: &mut Store, lsn: u64, is_checkpoint: bool) -> Result<(), Error> {
    let key = format!("key-{:03}", lsn % 80).into_bytes();
    let value = vec![(lsn % 251) as u8; 80];
    store.apply(
        lsn,
        &[Write::Put {
            key: &key,
            value: &value,
        }],
        is_checkpoint,
    )
}

fn root_of(store: &mut Store) -> Root {
    let progress = store.progress().unwrap();
    Root {
        lsn: progress.root_lsn,
        id: progress.root,
    }
}

/// Puts `path` back to writable when it leaves scope.
struct Restore(PathBuf);

impl Restore {
    /// Makes `path` read-only. Returns `None` when the OS does not enforce that for us, so that a
    /// test can skip instead of failing for lack of permission denial (root, `CAP_DAC_OVERRIDE`).
    fn read_only(path: &Path) -> Option<Restore> {
        std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o555)).unwrap();
        let guard = Restore(path.to_path_buf());
        let probe = path.join(".xf-write-probe");
        match std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&probe)
        {
            Ok(file) => {
                drop(file);
                drop(guard);
                std::fs::remove_file(&probe).unwrap();
                None
            }
            Err(_) => Some(guard),
        }
    }
}

impl Drop for Restore {
    fn drop(&mut self) {
        let _ = std::fs::set_permissions(&self.0, std::fs::Permissions::from_mode(0o755));
    }
}

fn check_env_empty(env: &Env) {
    let stats = env.stats().unwrap();
    assert_eq!(stats.stores_open, 0);
    assert_eq!(stats.reserved_memtable_bytes, 0);
    assert_eq!(stats.active_memtable_bytes, 0);
    assert_eq!(stats.snapshot_slab_bytes, 0);
    assert_eq!(stats.metadata_bytes, 0);
    assert_eq!(stats.scans_open, 0);
    assert_eq!(stats.snapshots_open, 0);
}

#[test]
fn a_read_only_directory_stops_the_store_and_releases_its_env() {
    let dir = Dir::new("os-faults-ro");
    let env = env_for(2);
    let path = dir.0.join("store");
    let mut store = Store::create_in(
        &env,
        &path,
        log_to(1000),
        CONFIG,
        options(),
        Tail::default(),
    )
    .unwrap();
    for lsn in 1..=100 {
        put_record(&mut store, lsn, lsn % 10 == 0).unwrap();
    }
    store.publish().unwrap();
    let Some(_ro) = Restore::read_only(&path) else {
        println!(
            "skipping a_read_only_directory_stops_the_store_and_releases_its_env: \
             directory permissions are not enforced"
        );
        return;
    };
    let error = (101..=1010)
        .find_map(|lsn| put_record(&mut store, lsn, true).err())
        .expect("the read-only directory stops the store");
    match &error {
        Error::Stopped(Stop::DiskFailed(message)) => {
            assert!(message.contains("permission denied"), "{message}");
        }
        other => panic!("expected DiskFailed, got {other:?}"),
    }
    assert!(matches!(
        store.publish(),
        Err(Error::Stopped(Stop::DiskFailed(_)))
    ));
    drop(store);
    check_env_empty(&env);
    // The slot and the metadata came back: another store is admitted.
    let mut again = Store::create_in(
        &env,
        &dir.0.join("again"),
        log_to(10),
        CONFIG,
        options(),
        Tail::default(),
    )
    .unwrap();
    put_record(&mut again, 1, true).unwrap();
    drop(again);
    assert_eq!(env.stats().unwrap().reserved_memtable_bytes, 0);
    assert_eq!(env.stats().unwrap().stores_open, 0);
    drop(env);
}

const CHILD_PATH: &str = "XF_OS_FAULTS_EMFILE_STORE";
const RLIMIT_NOFILE: i32 = 7;

#[repr(C)]
struct RLimit {
    cur: u64,
    max: u64,
}

unsafe extern "C" {
    fn getrlimit(resource: i32, rlimit: *mut RLimit) -> i32;
    fn setrlimit(resource: i32, rlimit: *const RLimit) -> i32;
}

#[test]
fn child_opens_a_table_until_emfile() {
    let Some(path) = std::env::var_os(CHILD_PATH) else {
        return;
    };
    let path = PathBuf::from(path);
    let mut store = Store::open(&path, log_to(1000), options(), Tail::default()).unwrap();
    let mut old = RLimit { cur: 0, max: 0 };
    // SAFETY: `getrlimit` writes one `RLimit` to `old`, which is live.
    let got = unsafe { getrlimit(RLIMIT_NOFILE, &mut old) };
    assert_eq!(got, 0, "getrlimit failed");
    let low = RLimit {
        cur: 3,
        max: old.max,
    };
    // SAFETY: `setrlimit` reads one `RLimit` from `low`, which is live.
    let set = unsafe { setrlimit(RLIMIT_NOFILE, &low) };
    assert_eq!(set, 0, "setrlimit failed");
    let error = (101..=1000)
        .find_map(|lsn| put_record(&mut store, lsn, true).err())
        .expect("no new table file fits without descriptors");
    match &error {
        Error::Stopped(Stop::DiskFailed(message)) => {
            assert!(
                message.contains("OS error 24:")
                    || message.to_ascii_lowercase().contains("too many open files"),
                "{message}"
            );
        }
        other => panic!("expected DiskFailed with EMFILE, got {other:?}"),
    }
    drop(store);
    let restore = RLimit {
        cur: old.cur,
        max: old.max,
    };
    // SAFETY: `setrlimit` reads one `RLimit` from `restore`, which is live.
    let restored = unsafe { setrlimit(RLIMIT_NOFILE, &restore) };
    assert_eq!(restored, 0, "could not restore the descriptor limit");
}

#[test]
fn emfile_in_a_child_does_not_corrupt_the_store() {
    let dir = Dir::new("os-faults-emfile");
    let path = dir.0.join("store");
    let expected_path = dir.0.join("expected");
    let log = log_to(1000);
    let mut expected =
        Store::create(&expected_path, log, CONFIG, options(), Tail::default()).unwrap();
    let mut store = Store::create(&path, log, CONFIG, options(), Tail::default()).unwrap();
    for lsn in 1..=100 {
        put_record(&mut expected, lsn, lsn % 10 == 0).unwrap();
        put_record(&mut store, lsn, lsn % 10 == 0).unwrap();
    }
    expected.publish().unwrap();
    store.publish().unwrap();
    drop(store);
    let status = Command::new(std::env::current_exe().unwrap())
        .args(["--exact", "child_opens_a_table_until_emfile"])
        .env(CHILD_PATH, &path)
        .status()
        .unwrap();
    assert!(status.success(), "the child failed: {status:?}");
    let mut store = Store::open(&path, log, options(), Tail::default()).unwrap();
    let applied = store.progress().unwrap().applied;
    for lsn in applied + 1..=1000 {
        put_record(&mut store, lsn, lsn % 10 == 0).unwrap();
    }
    for lsn in 101..=1000 {
        put_record(&mut expected, lsn, lsn % 10 == 0).unwrap();
    }
    store.publish().unwrap();
    expected.publish().unwrap();
    assert_eq!(root_of(&mut store), root_of(&mut expected));
    for n in [0u64, 17, 53] {
        let key = format!("key-{:03}", n).into_bytes();
        assert_eq!(
            store.snapshot().unwrap().get(&key).unwrap(),
            expected.snapshot().unwrap().get(&key).unwrap()
        );
    }
}

const MOVING_CHILD_PATH: &str = "XF_OS_FAULTS_CHDIR";

/// Writes to three stores that it found by a relative path, but from another directory, where the
/// same paths lead to other stores. In a process of its own, since all threads share the directory.
#[test]
fn child_changes_directory_under_its_stores() {
    let Some(dir) = std::env::var_os(MOVING_CHILD_PATH) else {
        return;
    };
    let dir = PathBuf::from(dir);
    let (log, tail) = (log_to(1000), Tail::default);
    std::env::set_current_dir(dir.join("here")).unwrap();
    let created = Path::new("created");
    let created = Store::create(created, log, CONFIG, options(), tail()).unwrap();
    let mut opened = Store::open(Path::new("opened"), log, options(), tail()).unwrap();
    let exports = Path::new("exports");
    let mut export = opened.export().unwrap();
    let root = export.root();
    export.copy_to(exports).unwrap();
    let imported = Path::new("imported");
    let imported = Store::import(exports, root, imported, log, options(), tail()).unwrap();
    std::env::set_current_dir(dir.join("there")).unwrap();
    for mut store in [created, opened, imported] {
        for lsn in 101..=400 {
            put_record(&mut store, lsn, lsn % 10 == 0).unwrap();
        }
        store.publish().unwrap();
    }
}

/// The names and contents of all files in the directories of `dir`.
fn files_in(dir: &Path) -> Vec<(PathBuf, Vec<u8>)> {
    let mut files = Vec::new();
    for store in std::fs::read_dir(dir).unwrap() {
        for file in std::fs::read_dir(store.unwrap().path()).unwrap() {
            let path = file.unwrap().path();
            files.push((path.clone(), std::fs::read(path).unwrap()));
        }
    }
    files.sort();
    files
}

#[test]
fn a_store_keeps_its_directory_when_the_process_changes_its_own() {
    let dir = Dir::new("os-faults-chdir");
    let (here, there, log) = (dir.0.join("here"), dir.0.join("there"), log_to(1000));
    let at = [
        here.join("opened"),
        there.join("created"),
        there.join("opened"),
        there.join("imported"),
    ];
    for (n, path) in (0..).zip(&at) {
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        let mut store = Store::create(path, log, CONFIG, options(), Tail::default()).unwrap();
        for lsn in 1..=10 + n {
            put_record(&mut store, lsn, lsn == 10 + n).unwrap();
        }
        store.publish().unwrap();
    }
    let before = files_in(&there);
    let status = Command::new(std::env::current_exe().unwrap())
        .args(["--exact", "child_changes_directory_under_its_stores"])
        .env(MOVING_CHILD_PATH, &dir.0)
        .status()
        .unwrap();
    assert!(status.success(), "the child failed: {status:?}");
    assert!(files_in(&there) == before, "it changed another store");
    for name in ["created", "opened", "imported"] {
        let mut store = Store::open(&here.join(name), log, options(), Tail::default()).unwrap();
        assert_eq!(store.progress().unwrap().durable, 400, "{name}");
    }
}

#[test]
fn dropping_store_and_env_with_live_handles_is_clean() {
    let dir = Dir::new("os-faults-drop");
    let env = env_for(2);
    let one = EnvConfig::for_store(CONFIG, options()).unwrap();
    let log = log_to(1000);
    let healthy_path = dir.0.join("healthy");
    let failing_path = dir.0.join("failing");
    let mut healthy =
        Store::create_in(&env, &healthy_path, log, CONFIG, options(), Tail::default()).unwrap();
    let mut failing =
        Store::create_in(&env, &failing_path, log, CONFIG, options(), Tail::default()).unwrap();
    for lsn in 1..=100 {
        put_record(&mut healthy, lsn, lsn % 10 == 0).unwrap();
        put_record(&mut failing, lsn, lsn % 10 == 0).unwrap();
    }
    healthy.publish().unwrap();
    failing.publish().unwrap();
    let mut snapshot = failing.snapshot().unwrap();
    let mut scan = snapshot.scan(b"", b"\xff").unwrap();
    let reader = failing.reader().unwrap();
    let mut export = failing.export().unwrap();
    let Some(ro) = Restore::read_only(&failing_path) else {
        println!(
            "skipping dropping_store_and_env_with_live_handles_is_clean: \
             directory permissions are not enforced"
        );
        return;
    };
    let error = (101..=1010)
        .find_map(|lsn| put_record(&mut failing, lsn, true).err())
        .expect("the read-only directory stops the store");
    assert!(matches!(error, Error::Stopped(Stop::DiskFailed(_))));
    assert!(matches!(
        failing.publish(),
        Err(Error::Stopped(Stop::DiskFailed(_)))
    ));
    drop(failing);
    assert!(matches!(
        snapshot.get(b"key-001"),
        Err(Error::SnapshotTooOld) | Err(Error::StoreClosed)
    ));
    assert!(matches!(
        scan.next_batch(100),
        Err(Error::SnapshotTooOld) | Err(Error::StoreClosed)
    ));
    assert_eq!(reader.get(b"key-001"), Err(Error::StoreClosed));
    assert_eq!(reader.get_in_memory(b"key-001"), Err(Error::StoreClosed));
    drop(ro);
    std::fs::remove_dir_all(&failing_path).unwrap();
    assert_eq!(
        export.copy_to(&dir.0.join("exports")).err(),
        Some(Error::StoreClosed)
    );
    assert_eq!(env.stats().unwrap().stores_open, 1);
    assert_eq!(
        env.stats().unwrap().reserved_memtable_bytes,
        one.memtable_bytes_max
    );
    for lsn in 101..=300 {
        put_record(&mut healthy, lsn, lsn % 10 == 0).unwrap();
    }
    healthy.publish().unwrap();
    drop(scan);
    drop(snapshot);
    drop(reader);
    drop(export);
    drop(healthy);
    check_env_empty(&env);
    drop(env);
}

#[test]
fn handles_outlive_store_and_env() {
    let dir = Dir::new("os-faults-env-last");
    let env = env_for(1);
    let log = log_to(10);
    let path = dir.0.join("holds");
    let mut store = Store::create_in(&env, &path, log, CONFIG, options(), Tail::default()).unwrap();
    put_record(&mut store, 1, true).unwrap();
    store.publish().unwrap();
    let mut snapshot = store.snapshot().unwrap();
    let mut scan = snapshot.scan(b"", b"\xff").unwrap();
    let reader = store.reader().unwrap();
    let mut export = store.export().unwrap();
    drop(store);
    drop(env);
    assert!(matches!(
        snapshot.get(b"key-001"),
        Err(Error::SnapshotTooOld) | Err(Error::StoreClosed)
    ));
    assert!(matches!(
        scan.next_batch(100),
        Err(Error::SnapshotTooOld) | Err(Error::StoreClosed)
    ));
    assert_eq!(reader.get(b"key-001"), Err(Error::StoreClosed));
    std::fs::remove_dir_all(&path).unwrap();
    assert_eq!(
        export.copy_to(&dir.0.join("exports")).err(),
        Some(Error::StoreClosed)
    );
    drop(scan);
    drop(snapshot);
    drop(reader);
    drop(export);
}

const PAUSE_WORK: &str = "XF_PAUSE_FSYNC_WORK";
const PAUSE_ARM: &str = "XF_PAUSE_FSYNC_ARM";
const PAUSE_LOG: &str = "XF_PAUSE_FSYNC_LOG";

fn pause_probe(store: &mut Store, reader: &Reader, span: Duration) -> (u64, Duration, Duration) {
    let start = Instant::now();
    let (mut lsn, mut rounds) = (2u64, 0u64);
    let (mut max_store, mut max_reader) = (Duration::ZERO, Duration::ZERO);
    while start.elapsed() < span {
        let store_start = Instant::now();
        let key = format!("key-{}", rounds % 20).into_bytes();
        let value = vec![rounds as u8; 64];
        let put = Write::Put {
            key: &key,
            value: &value,
        };
        store.apply(lsn, &[put], true).unwrap();
        lsn += 1;
        store.publish().unwrap();
        let warm = Write::Put {
            key: b"warm",
            value: b"warm-now",
        };
        store.apply(lsn, &[warm], false).unwrap();
        lsn += 1;
        max_store = max_store.max(store_start.elapsed());
        for _ in 0..20 {
            let read_start = Instant::now();
            let found = reader.get_in_memory(b"warm").unwrap();
            assert_eq!(found.as_deref(), Some(b"warm-now".as_slice()));
            max_reader = max_reader.max(read_start.elapsed());
        }
        rounds += 1;
    }
    (rounds, max_store, max_reader)
}

fn wait_paused(log_path: &Path) -> bool {
    let deadline = Instant::now() + Duration::from_secs(10);
    while Instant::now() < deadline {
        if std::fs::read_to_string(log_path).is_ok_and(|text| text.contains("paused")) {
            return true;
        }
        std::thread::sleep(Duration::from_millis(5));
    }
    false
}

fn check_pause(
    mut a: Store,
    mut b: Store,
    reader: Reader,
    elapsed: Duration,
    rounds: u64,
    max_store: Duration,
    max_reader: Duration,
) {
    assert!(
        elapsed >= Duration::from_millis(1500),
        "store A took {elapsed:?}"
    );
    assert!(rounds > 0, "store B did no work");
    assert!(
        max_store < Duration::from_millis(500),
        "store B waited {max_store:?}"
    );
    assert!(
        max_reader < Duration::from_millis(50),
        "reader waited {max_reader:?}"
    );
    assert_eq!(
        a.snapshot().unwrap().get(b"a-key").unwrap(),
        Some(b"a-value".as_slice())
    );
    assert!(b.snapshot().unwrap().get(b"warm").unwrap().is_some());
    drop(a);
    drop(b);
    drop(reader);
}

#[test]
fn pause_fsync_stalls_only_one_store() {
    let Some(work) = std::env::var_os(PAUSE_WORK) else {
        return;
    };
    let work = PathBuf::from(work);
    let arm = PathBuf::from(std::env::var_os(PAUSE_ARM).expect("the arm file is set"));
    let log_path = PathBuf::from(std::env::var_os(PAUSE_LOG).expect("the log file is set"));
    std::fs::create_dir_all(&work).unwrap();
    let env = env_for(2);
    let log = log_to(100_000);
    let mut a = Store::create_in(
        &env,
        &work.join("a"),
        log,
        CONFIG,
        options(),
        Tail::default(),
    )
    .unwrap();
    let mut b = Store::create_in(
        &env,
        &work.join("b"),
        log,
        CONFIG,
        options(),
        Tail::default(),
    )
    .unwrap();
    let warm = Write::Put {
        key: b"warm",
        value: b"value",
    };
    b.apply(1, &[warm], false).unwrap();
    let reader = b.reader().unwrap();
    assert_eq!(
        reader.get_in_memory(b"warm").unwrap(),
        Some(b"value".to_vec())
    );
    std::fs::write(&arm, b"go").unwrap();
    let a_thread = std::thread::spawn(move || {
        let start = Instant::now();
        let put = Write::Put {
            key: b"a-key",
            value: b"a-value",
        };
        a.apply(2, &[put], true).unwrap();
        a.publish().unwrap();
        let elapsed = start.elapsed();
        (a, elapsed)
    });
    assert!(wait_paused(&log_path), "the shim did not pause fsync");
    let (rounds, max_store, max_reader) = pause_probe(&mut b, &reader, Duration::from_millis(400));
    let (a, elapsed) = a_thread.join().unwrap();
    check_pause(a, b, reader, elapsed, rounds, max_store, max_reader);
    check_env_empty(&env);
    drop(env);
    println!(
        "pause_fsync: A paused {elapsed:?}; B {rounds} rounds, slowest {max_store:?}; \
         reader slowest {max_reader:?}; clean shutdown"
    );
}
