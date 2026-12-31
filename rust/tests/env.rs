//! Stores that share one [`Env`]: admission, reclamation, cache sharing, and concurrent calls.
#![allow(
    clippy::unwrap_used,
    clippy::cast_possible_truncation,
    reason = "a test fails by panicking"
)]

use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Barrier, mpsc};
use std::thread;
use std::time::Duration;

use xf::{
    Config, Env, EnvConfig, Error, LocalOptions, LogRange, Operators, Output, Root, Stop, Store,
    Write,
};

/// Small, so that a few thousand records go through many compactions.
const CONFIG: Config = Config {
    memtable_bytes_max: 8192,
    cycle_records_max: 128,
    record_bytes_max: 2048,
    table_bytes_target: 4096,
    block_bytes_target: 512,
    level_1_bytes_max: 32_768,
    level_growth: 4,
    levels: 4,
};

/// A directory that is deleted at the end.
struct Dir(PathBuf);

impl Dir {
    fn new(name: &str) -> Dir {
        let dir = std::env::temp_dir().join(format!("xf-env-{}-{name}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        Dir(dir)
    }
}

impl Drop for Dir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

const OPTIONS: LocalOptions = LocalOptions {
    snapshot_disk_bytes_max: u64::MAX,
    snapshot_memory_bytes_max: u64::MAX,
    cache_bytes_max: 65_536,
    open_files_max: 4,
};

const TRIGGER_KEY: &[u8] = b"trigger-key";

/// Merge operators that panic when they meet the trigger key.
#[derive(Clone, Copy, Default)]
struct TriggerOps;

fn merge_into(older: &[u8], newer: &[u8], out: &mut Output<'_>) {
    let joined = [older, newer].concat();
    let from = joined.len().saturating_sub(12);
    out.extend_from_slice(&joined[from..]);
}

impl Operators for TriggerOps {
    fn id(&self) -> u64 {
        1
    }

    fn apply(&self, key: &[u8], value: Option<&[u8]>, operand: &[u8], out: &mut Output<'_>) {
        assert!(key != TRIGGER_KEY, "the operator met its trigger");
        merge_into(value.unwrap_or_default(), operand, out);
    }

    fn combine(&self, key: &[u8], older: &[u8], newer: &[u8], out: &mut Output<'_>) {
        assert!(key != TRIGGER_KEY, "the operator met its trigger");
        merge_into(older, newer, out);
    }

    fn keep(&self, key: &[u8], _value: &[u8]) -> bool {
        assert!(key != TRIGGER_KEY, "the operator met its trigger");
        true
    }
}

fn log_to(lsn: u64) -> LogRange {
    LogRange {
        trimmed: 0,
        highest: lsn,
    }
}

fn env_with_scans(stores: u64, options: LocalOptions, scans_max: u64) -> Result<Env, Error> {
    let one = EnvConfig::for_store(CONFIG, options)?;
    Env::new(EnvConfig {
        memtable_bytes_max: one.memtable_bytes_max * stores,
        snapshot_slab_bytes_max: one.snapshot_slab_bytes_max,
        cache_bytes_max: one.cache_bytes_max,
        scans_max,
        snapshots_max: one.snapshots_max,
        oversize_bytes_max: one.oversize_bytes_max,
        metadata_bytes_max: one.metadata_bytes_max,
        prefault: false,
        shared_memtables: false,
    })
}

fn tight_env(stores: u64, options: LocalOptions) -> Result<Env, Error> {
    let one = EnvConfig::for_store(CONFIG, options)?;
    env_with_scans(stores, options, one.scans_max)
}

/// Writes one record with the same keys on every run. `with_trigger` adds the trigger key, and
/// every hundredth record is a checkpoint.
fn apply_record(store: &mut Store, lsn: u64, with_trigger: bool) -> Result<(), Error> {
    let key = format!("key-{:03}", lsn % 80).into_bytes();
    let value = vec![(lsn % 251) as u8; 80];
    let mut writes = vec![
        Write::Put {
            key: &key,
            value: &value,
        },
        Write::Merge {
            key: b"shared-key",
            operand: b"tail",
        },
    ];
    if lsn == 1 {
        writes.push(Write::Put {
            key: b"old-key",
            value: b"old-value",
        });
    }
    if with_trigger {
        writes.push(Write::Put {
            key: TRIGGER_KEY,
            value: b"triggered",
        });
    }
    store.apply(lsn, &writes, lsn.is_multiple_of(100))
}

fn root_of(store: &mut Store) -> Result<Root, Error> {
    let progress = store.progress()?;
    Ok(Root {
        lsn: progress.root_lsn,
        id: progress.root,
    })
}

fn apply_range(store: &mut Store, from: u64, to: u64) -> Result<(), Error> {
    for lsn in from..=to {
        apply_record(store, lsn, false)?;
    }
    Ok(())
}

fn write_value(store: &mut Store, lsn: u64, key: &[u8], value: &[u8]) -> Result<(), Error> {
    store.apply(lsn, &[Write::Put { key, value }], false)
}

/// Creates a store, reads a table block into the shared cache, closes the store, and checks that
/// the cache outlives it and follows `resize_cache`.
fn fill_and_resize_cache(env: &Env, dir: &Dir, one: &EnvConfig) -> (Root, LogRange) {
    let path = dir.0.join("a");
    let log = log_to(300);
    let mut store = Store::create_in(env, &path, log, CONFIG, OPTIONS, TriggerOps).unwrap();
    apply_range(&mut store, 1, 300).unwrap();
    store.publish().unwrap();
    let root = root_of(&mut store).unwrap();
    {
        let mut snapshot = store.snapshot().unwrap();
        assert_eq!(
            snapshot.get(b"old-key").unwrap(),
            Some(b"old-value".as_slice())
        );
    }
    let stats = env.stats().unwrap();
    assert_eq!(stats.stores_open, 1);
    assert_eq!(stats.reserved_memtable_bytes, one.memtable_bytes_max);
    assert!(stats.cache_bytes > 0, "{stats:?}");
    assert_eq!(stats.cache_bytes_max, OPTIONS.cache_bytes_max);
    drop(store);

    let after = env.stats().unwrap();
    assert_eq!(after.stores_open, 0);
    assert!(after.cache_bytes > 0, "{after:?}");
    env.resize_cache(0).unwrap();
    assert_eq!(env.stats().unwrap().cache_bytes, 0);
    env.resize_cache(131_072).unwrap();
    assert_eq!(env.stats().unwrap().cache_bytes_max, 131_072);
    env.resize_cache(OPTIONS.cache_bytes_max).unwrap();
    (root, log)
}

#[test]
fn shared_env_lifecycle_cache_and_admission() {
    let dir = Dir::new("env-shared");
    let env = tight_env(2, OPTIONS).unwrap();
    let one = EnvConfig::for_store(CONFIG, OPTIONS).unwrap();
    let (path_a, path_b, path_c) = (dir.0.join("a"), dir.0.join("b"), dir.0.join("c"));
    let (root_a, log_a) = fill_and_resize_cache(&env, &dir, &one);

    let log_200 = log_to(200);
    let mut b = Store::create_in(&env, &path_b, log_200, CONFIG, OPTIONS, TriggerOps).unwrap();
    apply_range(&mut b, 1, 100).unwrap();
    b.publish().unwrap();
    let export_dir = dir.0.join("exports");
    let root_b1 = {
        let mut export = b.export().unwrap();
        let root = export.root();
        export.copy_to(&export_dir).unwrap();
        root
    };
    apply_range(&mut b, 101, 200).unwrap();
    b.publish().unwrap();
    let root_b2 = root_of(&mut b).unwrap();

    // Import the earlier root into the second slot and replay to the same final root.
    let mut c = Store::import_in(
        &env,
        &export_dir,
        root_b1,
        &path_c,
        log_200,
        OPTIONS,
        TriggerOps,
    )
    .unwrap();
    apply_range(&mut c, 101, 200).unwrap();
    c.publish().unwrap();
    assert_eq!(root_of(&mut c).unwrap(), root_b2);

    // Both slots are taken: create, open and import all fail with the same typed error.
    let reserved = env.stats().unwrap().reserved_memtable_bytes;
    assert_eq!(reserved, 2 * one.memtable_bytes_max);
    let refused_create =
        Store::create_in(&env, &dir.0.join("d"), log_a, CONFIG, OPTIONS, TriggerOps);
    assert!(matches!(refused_create, Err(Error::MemoryFull)));
    assert_eq!(env.stats().unwrap().reserved_memtable_bytes, reserved);
    let refused_open = Store::open_in(&env, &path_a, log_a, OPTIONS, TriggerOps);
    assert!(matches!(refused_open, Err(Error::MemoryFull)));
    assert_eq!(env.stats().unwrap().reserved_memtable_bytes, reserved);
    let refused_import = Store::import_in(
        &env,
        &export_dir,
        root_b1,
        &dir.0.join("d2"),
        log_200,
        OPTIONS,
        TriggerOps,
    );
    assert!(matches!(refused_import, Err(Error::MemoryFull)));
    assert_eq!(env.stats().unwrap().reserved_memtable_bytes, reserved);
    assert_eq!(env.stats().unwrap().stores_open, 2);

    // Closing one store returns its slot, and open_in restores its root.
    drop(c);
    let mut reopened = Store::open_in(&env, &path_a, log_a, OPTIONS, TriggerOps).unwrap();
    assert_eq!(root_of(&mut reopened).unwrap(), root_a);
    apply_record(&mut reopened, 301, false).unwrap();
    drop(reopened);
    drop(b);
    assert_eq!(env.stats().unwrap().stores_open, 0);
}

#[test]
fn concurrent_open_in_stats_and_apply_never_hit_busy() {
    let dir = Dir::new("env-concurrent");
    const STORES: u64 = 3;
    let env = tight_env(STORES + 1, OPTIONS).unwrap();
    let log = log_to(100);
    let paths: Vec<_> = (0..STORES)
        .map(|i| dir.0.join(format!("store-{i}")))
        .collect();
    for path in &paths {
        let mut store = Store::create_in(&env, path, log, CONFIG, OPTIONS, TriggerOps).unwrap();
        apply_range(&mut store, 1, 100).unwrap();
        store.publish().unwrap();
    }
    assert_eq!(env.stats().unwrap().stores_open, 0);
    let started = AtomicU64::new(0);
    let stats_runs = AtomicU64::new(0);
    thread::scope(|scope| {
        for path in &paths {
            let env = &env;
            let started = &started;
            scope.spawn(move || {
                let log = log_to(200);
                let mut store = Store::open_in(env, path, log, OPTIONS, TriggerOps).unwrap();
                started.fetch_add(1, Ordering::Relaxed);
                apply_range(&mut store, 101, 200).unwrap();
                store.publish().unwrap();
                let _ = env.stats().unwrap();
            });
        }
        let env = &env;
        let stats_runs = &stats_runs;
        scope.spawn(move || {
            for i in 0..500u64 {
                let _ = env.stats().unwrap();
                env.resize_cache(if i % 2 == 0 { 32_768 } else { 65_536 })
                    .unwrap();
                stats_runs.fetch_add(1, Ordering::Relaxed);
            }
        });
    });
    assert_eq!(started.load(Ordering::Relaxed), STORES);
    assert_eq!(stats_runs.load(Ordering::Relaxed), 500);
    assert_eq!(env.stats().unwrap().stores_open, 0);
}

#[test]
fn panic_reclaims_stopped_store_for_sibling_and_new_store() {
    let dir = Dir::new("env-panic");
    let env = tight_env(2, OPTIONS).unwrap();
    let one = EnvConfig::for_store(CONFIG, OPTIONS).unwrap();
    let (path_a, path_b, path_c) = (dir.0.join("a"), dir.0.join("b"), dir.0.join("c"));
    let log = log_to(500);
    let mut a = Store::create_in(&env, &path_a, log, CONFIG, OPTIONS, TriggerOps).unwrap();
    let mut b = Store::create_in(&env, &path_b, log, CONFIG, OPTIONS, TriggerOps).unwrap();

    write_value(&mut b, 1, b"b-key", b"before").unwrap();
    {
        let mut snapshot = b.snapshot().unwrap();
        assert_eq!(snapshot.get(b"b-key").unwrap(), Some(b"before".as_slice()));
    }

    let error = (1..=1000)
        .find_map(|lsn| apply_record(&mut a, lsn, true).err())
        .expect("the trigger key reaches the operator");
    assert!(
        matches!(error, Error::Stopped(Stop::OperatorPanicked(_))),
        "{error:?}"
    );
    assert_eq!(env.stats().unwrap().stores_open, 2);
    assert_eq!(
        env.stats().unwrap().reserved_memtable_bytes,
        2 * one.memtable_bytes_max
    );

    // While the stopped store is still alive, its slot is still reserved.
    let refused = Store::create_in(&env, &path_c, log, CONFIG, OPTIONS, TriggerOps);
    assert!(matches!(refused, Err(Error::MemoryFull)));
    assert_eq!(env.stats().unwrap().stores_open, 2);
    assert_eq!(
        env.stats().unwrap().reserved_memtable_bytes,
        2 * one.memtable_bytes_max
    );

    // The sibling continues cleanly while the stopped store is still alive.
    write_value(&mut b, 2, b"b-key", b"during").unwrap();
    {
        let mut snapshot = b.snapshot().unwrap();
        assert_eq!(snapshot.get(b"b-key").unwrap(), Some(b"during".as_slice()));
    }

    // Dropping the stopped store reclaims its reservation.
    drop(a);
    assert_eq!(env.stats().unwrap().stores_open, 1);
    assert_eq!(
        env.stats().unwrap().reserved_memtable_bytes,
        one.memtable_bytes_max
    );

    let mut c = Store::create_in(&env, &path_c, log, CONFIG, OPTIONS, TriggerOps).unwrap();
    write_value(&mut c, 1, b"c-key", b"c-value").unwrap();
    {
        let mut snapshot = c.snapshot().unwrap();
        assert_eq!(snapshot.get(b"c-key").unwrap(), Some(b"c-value".as_slice()));
    }
    assert_eq!(env.stats().unwrap().stores_open, 2);
    assert_eq!(
        env.stats().unwrap().reserved_memtable_bytes,
        2 * one.memtable_bytes_max
    );

    write_value(&mut b, 3, b"b-key", b"after").unwrap();
    b.publish().unwrap();
    {
        let mut snapshot = b.snapshot().unwrap();
        assert_eq!(snapshot.get(b"b-key").unwrap(), Some(b"after".as_slice()));
    }
}

#[test]
fn shared_snapshot_slots_cap_readers_while_the_writer_keeps_its_own() {
    let dir = Dir::new("env-snapshots");
    let env = Env::new(EnvConfig {
        snapshots_max: 1,
        ..EnvConfig::for_store(CONFIG, OPTIONS).unwrap()
    })
    .unwrap();
    let path = dir.0.join("a");
    let mut store = Store::create_in(&env, &path, log_to(1), CONFIG, OPTIONS, TriggerOps).unwrap();
    let reader = store.reader().unwrap();
    let first = reader.snapshot().unwrap();
    assert_eq!(env.stats().unwrap().snapshots_open, 1);
    assert!(matches!(reader.snapshot(), Err(Error::TooBusy)));
    let writer = store.snapshot().unwrap();
    assert_eq!(env.stats().unwrap().snapshots_open, 1);
    // The reserved slot is taken, and readers have the shared one.
    assert!(matches!(store.snapshot(), Err(Error::TooBusy)));
    drop(writer);
    drop(store.snapshot().unwrap());
    drop(store);
    // A closed store says so, even while no slot is free.
    assert_eq!(reader.snapshot().err(), Some(Error::StoreClosed));
    drop(first);
    assert_eq!(env.stats().unwrap().snapshots_open, 0);
}

#[test]
fn a_reader_gets_what_is_in_memory_while_every_snapshot_slot_is_taken() {
    let dir = Dir::new("env-reader-get");
    let env = Env::new(EnvConfig {
        snapshots_max: 1,
        ..EnvConfig::for_store(CONFIG, OPTIONS).unwrap()
    })
    .unwrap();
    let path = dir.0.join("a");
    let mut store = Store::create_in(&env, &path, log_to(9), CONFIG, OPTIONS, TriggerOps).unwrap();
    let put = |key, value| [Write::Put { key, value }];
    store.apply(1, &put(b"cold", b"in a table"), true).unwrap();
    // The table is visible once the next record has made it.
    store.apply(2, &put(b"warm", b"in memory"), false).unwrap();
    let reader = store.reader().unwrap();
    let held = reader.snapshot().unwrap();
    assert_eq!(reader.snapshot().err(), Some(Error::TooBusy));

    let (cold, warm) = (Some(b"in a table".to_vec()), Some(b"in memory".to_vec()));
    assert_eq!(reader.get(b"warm").unwrap(), warm);
    assert_eq!(reader.get_in_memory(b"warm").unwrap(), warm);
    // Only a read of a file needs a slot, and `get_in_memory` never gets that far.
    assert_eq!(reader.get(b"cold"), Err(Error::TooBusy));
    assert_eq!(reader.get_in_memory(b"cold"), Err(Error::WouldBlock));
    assert_eq!(env.stats().unwrap().snapshots_open, 1);
    drop(held);
    assert_eq!(reader.get_in_memory(b"cold"), Err(Error::WouldBlock));
    assert_eq!(reader.get(b"cold").unwrap(), cold);
    assert_eq!(env.stats().unwrap().snapshots_open, 0);

    // Now the block is in the cache.
    let held = reader.snapshot().unwrap();
    assert_eq!(reader.get(b"cold").unwrap(), cold);
    assert_eq!(reader.get_in_memory(b"cold").unwrap(), cold);
    assert_eq!(reader.get(b"none").unwrap(), None);
    drop(store);
    // A closed store says so, even while no slot is free.
    assert_eq!(reader.get(b"warm"), Err(Error::StoreClosed));
    assert_eq!(reader.get_in_memory(b"cold"), Err(Error::StoreClosed));
    drop(held);
}

/// Record `lsn` puts `lsn` at the key `lsn % RACE_KEYS`. So what a key holds after any record is
/// known, and a value says which record wrote it.
const RACE_KEYS: u64 = 40;

fn race_key(n: u64) -> Vec<u8> {
    format!("race-{n:03}").into_bytes()
}

/// Checks a read of key `n` that began after record `from` was applied, and ended before any after
/// `to` was begun.
fn check_race(n: u64, value: Option<&[u8]>, from: u64, to: u64) {
    let found = value.map_or(0, |v| u64::from_be_bytes(v[..8].try_into().unwrap()));
    // The newest record up to `from` that wrote the key, or 0.
    let oldest = from.saturating_sub((from + RACE_KEYS - n) % RACE_KEYS);
    assert!(
        (oldest..=to).contains(&found),
        "{found} is not in {oldest}..={to}"
    );
    assert!(found == 0 || found % RACE_KEYS == n, "{found} at key {n}");
}

#[test]
fn threads_that_share_a_reader_agree_with_the_log_while_the_store_writes() {
    const THREADS: u64 = 8;
    const RECORDS: u64 = 6000;
    let dir = Dir::new("reader-race");
    let env = tight_env(1, OPTIONS).unwrap();
    let path = dir.0.join("a");
    let mut store =
        Store::create_in(&env, &path, log_to(RECORDS), CONFIG, OPTIONS, TriggerOps).unwrap();
    store.start_helper().unwrap();
    let reader = store.reader().unwrap();
    let (begun, applied) = (AtomicU64::new(0), AtomicU64::new(0));
    let barrier = Barrier::new(THREADS as usize + 1);
    let (blocked, found) = (AtomicU64::new(0), AtomicU64::new(0));
    thread::scope(|scope| {
        for thread in 0..THREADS {
            let reader = reader.clone();
            let (begun, applied, barrier) = (&begun, &applied, &barrier);
            let (blocked, found) = (&blocked, &found);
            scope.spawn(move || {
                barrier.wait();
                let mut i = thread;
                while applied.load(Ordering::SeqCst) < RECORDS {
                    i += 1;
                    let n = i * 7 % RACE_KEYS;
                    let from = applied.load(Ordering::SeqCst);
                    match i % 3 {
                        0 => {
                            let value = reader.get(&race_key(n)).unwrap();
                            check_race(n, value.as_deref(), from, begun.load(Ordering::SeqCst));
                        }
                        1 => match reader.get_in_memory(&race_key(n)) {
                            Ok(value) => {
                                found.fetch_add(1, Ordering::Relaxed);
                                check_race(n, value.as_deref(), from, begun.load(Ordering::SeqCst));
                            }
                            Err(error) => {
                                assert_eq!(error, Error::WouldBlock);
                                blocked.fetch_add(1, Ordering::Relaxed);
                            }
                        },
                        _ => {
                            let mut snapshot = reader.snapshot().unwrap();
                            let lsn = snapshot.lsn();
                            assert!((from..=begun.load(Ordering::SeqCst)).contains(&lsn));
                            check_race(n, snapshot.get(&race_key(n)).unwrap(), lsn, lsn);
                        }
                    }
                }
            });
        }
        barrier.wait();
        for lsn in 1..=RECORDS {
            begun.store(lsn, Ordering::SeqCst);
            let mut value = vec![0; 80];
            value[..8].copy_from_slice(&lsn.to_be_bytes());
            write_value(&mut store, lsn, &race_key(lsn % RACE_KEYS), &value).unwrap();
            applied.store(lsn, Ordering::SeqCst);
        }
    });
    assert!(found.load(Ordering::Relaxed) > 0);
    println!("{blocked:?} of the reads in memory needed a file");
    for n in 0..RACE_KEYS {
        check_race(
            n,
            reader.get(&race_key(n)).unwrap().as_deref(),
            RECORDS,
            RECORDS,
        );
    }
    assert_eq!(env.stats().unwrap().snapshots_open, 0);
}

#[test]
fn an_operator_that_panics_during_a_reader_get_stops_only_its_store() {
    let dir = Dir::new("reader-panic");
    let env = tight_env(2, OPTIONS).unwrap();
    let (path_a, path_b) = (dir.0.join("a"), dir.0.join("b"));
    let mut a = Store::create_in(&env, &path_a, log_to(9), CONFIG, OPTIONS, TriggerOps).unwrap();
    let mut b = Store::create_in(&env, &path_b, log_to(9), CONFIG, OPTIONS, TriggerOps).unwrap();
    let merge = Write::Merge {
        key: TRIGGER_KEY,
        operand: b"1",
    };
    a.apply(1, &[merge], false).unwrap();
    write_value(&mut a, 2, b"key", b"a").unwrap();
    write_value(&mut b, 1, b"key", b"b").unwrap();
    let (of_a, of_b) = (a.reader().unwrap(), b.reader().unwrap());
    assert_eq!(of_a.get(b"key").unwrap(), Some(b"a".to_vec()));
    let stopped = of_a.get(TRIGGER_KEY).unwrap_err();
    assert!(matches!(stopped, Error::Stopped(Stop::OperatorPanicked(_))));
    // Every later call says why, and none finds a handle that is busy for good.
    for _ in 0..3 {
        assert_eq!(of_a.get(b"key"), Err(stopped.clone()));
        assert_eq!(of_a.get_in_memory(b"key"), Err(stopped.clone()));
        assert_eq!(of_a.snapshot().err(), Some(stopped.clone()));
        assert_eq!(of_b.get(b"key").unwrap(), Some(b"b".to_vec()));
    }
    drop(a);
    assert_eq!(of_a.get(b"key"), Err(stopped));
    drop(of_a);
    let mut again = Store::open_in(&env, &path_a, log_to(9), OPTIONS, TriggerOps).unwrap();
    write_value(&mut again, 1, b"key", b"again").unwrap();
    let reader = again.reader().unwrap();
    assert_eq!(reader.get(b"key").unwrap(), Some(b"again".to_vec()));
}

#[test]
fn cloned_snapshots_read_the_same_point_while_the_store_writes() {
    let dir = Dir::new("snapshot-clone-read");
    let env = tight_env(1, OPTIONS).unwrap();
    let path = dir.0.join("a");
    let mut store =
        Store::create_in(&env, &path, log_to(200), CONFIG, OPTIONS, TriggerOps).unwrap();
    apply_range(&mut store, 1, 50).unwrap();
    let first = store.snapshot().unwrap();
    let second = first.try_clone().unwrap();
    assert_eq!(first.lsn(), second.lsn());
    let expected_key = b"key-001";
    let expected_value = vec![1u8; 80];
    let barrier = Barrier::new(3);
    thread::scope(|scope| {
        let readers: Vec<_> = [first, second]
            .into_iter()
            .map(|mut snapshot| {
                let (barrier, expected_value) = (&barrier, &expected_value);
                scope.spawn(move || {
                    barrier.wait();
                    for _ in 0..500 {
                        assert_eq!(
                            snapshot.get(expected_key).unwrap(),
                            Some(expected_value.as_slice())
                        );
                    }
                })
            })
            .collect();
        barrier.wait();
        apply_range(&mut store, 51, 200).unwrap();
        for reader in readers {
            reader.join().unwrap();
        }
    });
}

#[test]
fn concurrent_clones_of_one_snapshot_all_succeed_and_keep_the_point() {
    const THREADS: usize = 8;
    const CLONES_EACH: usize = 500;
    let dir = Dir::new("snapshot-clone-concurrent");
    let env = Env::new(EnvConfig {
        snapshots_max: (THREADS * 2) as u64,
        ..EnvConfig::for_store(CONFIG, OPTIONS).unwrap()
    })
    .unwrap();
    let path = dir.0.join("a");
    let mut store = Store::create_in(&env, &path, log_to(2), CONFIG, OPTIONS, TriggerOps).unwrap();
    write_value(&mut store, 1, b"key", b"before").unwrap();
    let source = store.snapshot().unwrap();
    write_value(&mut store, 2, b"key", b"after").unwrap();
    let barrier = Barrier::new(THREADS + 1);
    thread::scope(|scope| {
        let workers: Vec<_> = (0..THREADS)
            .map(|_| {
                let (source, barrier) = (&source, &barrier);
                scope.spawn(move || {
                    barrier.wait();
                    for _ in 0..CLONES_EACH {
                        let mut clone = source.try_clone().unwrap();
                        assert_eq!(clone.get(b"key").unwrap(), Some(b"before".as_slice()));
                    }
                    CLONES_EACH
                })
            })
            .collect();
        barrier.wait();
        let total: usize = workers.into_iter().map(|w| w.join().unwrap()).sum();
        assert_eq!(total, THREADS * CLONES_EACH);
    });
}

#[test]
fn cloning_a_writer_snapshot_uses_the_shared_snapshot_pool() {
    let dir = Dir::new("snapshot-clone-writer");
    let env = Env::new(EnvConfig {
        snapshots_max: 1,
        ..EnvConfig::for_store(CONFIG, OPTIONS).unwrap()
    })
    .unwrap();
    let path = dir.0.join("a");
    let mut store = Store::create_in(&env, &path, log_to(1), CONFIG, OPTIONS, TriggerOps).unwrap();
    let writer = store.snapshot().unwrap();
    assert_eq!(env.stats().unwrap().snapshots_open, 0);
    let first = writer.try_clone().unwrap();
    assert_eq!(env.stats().unwrap().snapshots_open, 1);
    assert_eq!(first.lsn(), writer.lsn());
    // The writer's reserved slot is still the writer's, and the shared pool is full.
    assert!(matches!(store.snapshot(), Err(Error::TooBusy)));
    assert_eq!(writer.try_clone().err(), Some(Error::TooBusy));
    drop(first);
    assert_eq!(env.stats().unwrap().snapshots_open, 0);
    drop(store);
    drop(writer);

    // Zero shared slots refuses every clone, and the writer's own slot still works.
    let env0 = Env::new(EnvConfig {
        snapshots_max: 0,
        ..EnvConfig::for_store(CONFIG, OPTIONS).unwrap()
    })
    .unwrap();
    let path0 = dir.0.join("b");
    let mut store0 =
        Store::create_in(&env0, &path0, log_to(1), CONFIG, OPTIONS, TriggerOps).unwrap();
    let writer0 = store0.snapshot().unwrap();
    assert_eq!(writer0.try_clone().err(), Some(Error::TooBusy));
    assert_eq!(env0.stats().unwrap().snapshots_open, 0);
    drop(writer0);
    let writer0 = store0.snapshot().unwrap();
    assert_eq!(env0.stats().unwrap().snapshots_open, 0);
    drop(writer0);
}

#[test]
fn dropping_a_clone_returns_its_slot_and_leaves_the_other_readable() {
    let dir = Dir::new("snapshot-clone-drop");
    let env = Env::new(EnvConfig {
        snapshots_max: 2,
        ..EnvConfig::for_store(CONFIG, OPTIONS).unwrap()
    })
    .unwrap();
    let path = dir.0.join("a");
    let mut store = Store::create_in(&env, &path, log_to(2), CONFIG, OPTIONS, TriggerOps).unwrap();
    write_value(&mut store, 1, b"key", b"value").unwrap();
    let mut original = store.snapshot().unwrap();
    let mut first = original.try_clone().unwrap();
    let mut second = original.try_clone().unwrap();
    assert_eq!(env.stats().unwrap().snapshots_open, 2);
    assert_eq!(original.get(b"key").unwrap(), Some(b"value".as_slice()));
    assert_eq!(first.get(b"key").unwrap(), Some(b"value".as_slice()));
    assert_eq!(second.get(b"key").unwrap(), Some(b"value".as_slice()));
    drop(first);
    assert_eq!(env.stats().unwrap().snapshots_open, 1);
    assert_eq!(second.get(b"key").unwrap(), Some(b"value".as_slice()));
    assert_eq!(original.get(b"key").unwrap(), Some(b"value".as_slice()));
    drop(second);
    assert_eq!(env.stats().unwrap().snapshots_open, 0);
    assert_eq!(original.get(b"key").unwrap(), Some(b"value".as_slice()));
    let third = original.try_clone().unwrap();
    assert_eq!(env.stats().unwrap().snapshots_open, 1);
    drop(third);
    assert_eq!(env.stats().unwrap().snapshots_open, 0);
}

#[test]
fn cloning_a_snapshot_of_an_expired_or_closed_store_is_too_old() {
    let brief = LocalOptions {
        snapshot_disk_bytes_max: 0,
        snapshot_memory_bytes_max: 0,
        cache_bytes_max: 0,
        open_files_max: 0,
    };
    let dir = Dir::new("snapshot-clone-too-old");
    let mut store = Store::create(
        &dir.0.join("expired"),
        log_to(10),
        CONFIG,
        brief,
        TriggerOps,
    )
    .unwrap();
    write_value(&mut store, 1, b"key", b"old").unwrap();
    let expired = store.snapshot().unwrap();
    write_value(&mut store, 2, b"key", b"middle").unwrap();
    store
        .apply(
            3,
            &[Write::Put {
                key: b"key",
                value: b"new",
            }],
            true,
        )
        .unwrap();
    write_value(&mut store, 4, b"key", b"newer").unwrap();
    store.publish().unwrap();
    assert_eq!(expired.try_clone().err(), Some(Error::SnapshotTooOld));
    drop(expired);
    drop(store);

    let env = tight_env(1, OPTIONS).unwrap();
    let mut closed_store = Store::create_in(
        &env,
        &dir.0.join("closed"),
        log_to(1),
        CONFIG,
        OPTIONS,
        TriggerOps,
    )
    .unwrap();
    write_value(&mut closed_store, 1, b"key", b"value").unwrap();
    let closed = closed_store.snapshot().unwrap();
    drop(closed_store);
    assert_eq!(closed.try_clone().err(), Some(Error::SnapshotTooOld));
}

#[test]
fn shared_reader_scan_pool_caps_readers_while_writer_scans_succeed() {
    let dir = Dir::new("env-scans");
    let env = env_with_scans(1, OPTIONS, 2).unwrap();
    let path = dir.0.join("a");
    let mut store = Store::create_in(&env, &path, log_to(1), CONFIG, OPTIONS, TriggerOps).unwrap();
    let reader = store.reader().unwrap();
    let mut snap_a = reader.snapshot().unwrap();
    let mut snap_b = reader.snapshot().unwrap();
    let mut snap_c = reader.snapshot().unwrap();
    let a = snap_a.scan(b"", b"\xff").unwrap();
    assert_eq!(env.stats().unwrap().scans_open, 1);
    let b = snap_b.scan(b"", b"\xff").unwrap();
    assert_eq!(env.stats().unwrap().scans_open, 2);
    assert!(matches!(snap_c.scan(b"", b"\xff"), Err(Error::TooBusy)));
    let mut writer1 = store.snapshot().unwrap();
    let w1 = writer1.scan(b"", b"\xff").unwrap();
    assert_eq!(env.stats().unwrap().scans_open, 2);
    let mut writer2 = store.snapshot().unwrap();
    assert!(matches!(writer2.scan(b"", b"\xff"), Err(Error::TooBusy)));
    drop(w1);
    drop(writer1);
    // A transaction uses the writer's reserved slot too, while the reader pool is full.
    let tx = store.begin().unwrap();
    let tx_scan = tx.scan(b"", b"\xff").unwrap();
    assert_eq!(env.stats().unwrap().scans_open, 2);
    drop(tx_scan);
    drop(tx);
    drop(a);
    assert_eq!(env.stats().unwrap().scans_open, 1);
    let c = snap_c.scan(b"", b"\xff").unwrap();
    assert_eq!(env.stats().unwrap().scans_open, 2);
    drop(b);
    drop(c);
    assert_eq!(env.stats().unwrap().scans_open, 0);
    drop(reader);
    drop(store);
    assert_eq!(env.stats().unwrap().stores_open, 0);
}

#[test]
fn closing_a_store_frees_its_scan_slot_and_closed_snapshots_are_too_old() {
    let dir = Dir::new("env-scan-close");
    let env = env_with_scans(2, OPTIONS, 1).unwrap();
    let mut first = Store::create_in(
        &env,
        &dir.0.join("a"),
        log_to(1),
        CONFIG,
        OPTIONS,
        TriggerOps,
    )
    .unwrap();
    let reader_a = first.reader().unwrap();
    let mut snap_a = reader_a.snapshot().unwrap();
    let old_scan = snap_a.scan(b"", b"\xff").unwrap();
    assert_eq!(env.stats().unwrap().scans_open, 1);
    drop(first);
    assert_eq!(env.stats().unwrap().scans_open, 0);
    assert_eq!(snap_a.scan(b"", b"\xff").err(), Some(Error::SnapshotTooOld));
    let mut second = Store::create_in(
        &env,
        &dir.0.join("b"),
        log_to(1),
        CONFIG,
        OPTIONS,
        TriggerOps,
    )
    .unwrap();
    let reader_b = second.reader().unwrap();
    let mut snap_b = reader_b.snapshot().unwrap();
    let scan_b = snap_b.scan(b"", b"\xff").unwrap();
    assert_eq!(env.stats().unwrap().scans_open, 1);
    drop(old_scan);
    drop(scan_b);
    assert_eq!(env.stats().unwrap().scans_open, 0);
    drop(reader_a);
    drop(snap_a);
    drop(reader_b);
    drop(snap_b);
    drop(second);
    assert_eq!(env.stats().unwrap().stores_open, 0);
}

#[test]
fn a_closed_snapshot_scan_is_too_old_even_with_no_shared_slots() {
    let dir = Dir::new("env-scan-zero-closed");
    let env = env_with_scans(1, OPTIONS, 0).unwrap();
    let mut store = Store::create_in(
        &env,
        &dir.0.join("a"),
        log_to(1),
        CONFIG,
        OPTIONS,
        TriggerOps,
    )
    .unwrap();
    let mut writer = store.snapshot().unwrap();
    let writer_scan = writer.scan(b"", b"\xff").unwrap();
    assert_eq!(env.stats().unwrap().scans_open, 0);
    drop(writer_scan);
    drop(writer);
    let reader = store.reader().unwrap();
    let mut snapshot = reader.snapshot().unwrap();
    assert!(matches!(snapshot.scan(b"", b"\xff"), Err(Error::TooBusy)));
    drop(store);
    assert_eq!(
        snapshot.scan(b"", b"\xff").err(),
        Some(Error::SnapshotTooOld)
    );
    assert_eq!(env.stats().unwrap().scans_open, 0);
}

#[test]
fn panic_reclaims_a_stopped_stores_scan_slot_for_a_sibling() {
    let dir = Dir::new("env-scan-panic");
    let env = env_with_scans(2, OPTIONS, 1).unwrap();
    let (path_a, path_b) = (dir.0.join("a"), dir.0.join("b"));
    let log = log_to(500);
    let mut a = Store::create_in(&env, &path_a, log, CONFIG, OPTIONS, TriggerOps).unwrap();
    let mut b = Store::create_in(&env, &path_b, log, CONFIG, OPTIONS, TriggerOps).unwrap();
    let reader_a = a.reader().unwrap();
    let mut snap_a = reader_a.snapshot().unwrap();
    let scan_a = snap_a.scan(b"", b"\xff").unwrap();
    assert_eq!(env.stats().unwrap().scans_open, 1);
    let error = (1..=1000)
        .find_map(|lsn| apply_record(&mut a, lsn, true).err())
        .expect("the trigger key reaches the operator");
    assert!(
        matches!(error, Error::Stopped(Stop::OperatorPanicked(_))),
        "{error:?}"
    );
    let reader_b = b.reader().unwrap();
    let mut snap_b = reader_b.snapshot().unwrap();
    assert!(matches!(snap_b.scan(b"", b"\xff"), Err(Error::TooBusy)));
    drop(a);
    assert_eq!(env.stats().unwrap().scans_open, 0);
    let scan_b = snap_b.scan(b"", b"\xff").unwrap();
    assert_eq!(env.stats().unwrap().scans_open, 1);
    drop(scan_b);
    assert_eq!(env.stats().unwrap().scans_open, 0);
    drop(scan_a);
    drop(snap_a);
    drop(reader_a);
    drop(snap_b);
    drop(reader_b);
    drop(b);
    assert_eq!(env.stats().unwrap().stores_open, 0);
}

/// Room for records of up to 3 MiB, of which a few make a cycle.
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

/// An environment for `stores` stores with `LARGE`, where only one large step runs at a time.
fn tight_large_env(stores: u64) -> Env {
    let one = EnvConfig::for_store(LARGE, OPTIONS).unwrap();
    Env::new(EnvConfig {
        memtable_bytes_max: one.memtable_bytes_max * stores,
        oversize_bytes_max: 1 << 20,
        ..one
    })
    .unwrap()
}

/// Bytes that do not compress.
fn noise(seed: u64, len: usize) -> Vec<u8> {
    let mut state = seed;
    (0..len)
        .map(|_| {
            state = state
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1);
            (state >> 56) as u8
        })
        .collect()
}

/// Writes 30 records, of which each has a value of more than 1 MiB.
fn write_large(env: &Env, dir: &Dir, name: &str, seed: u64) -> Root {
    let path = dir.0.join(name);
    let mut store = Store::create_in(env, &path, log_to(30), LARGE, OPTIONS, TriggerOps).unwrap();
    for lsn in 1..=30 {
        let value = noise(seed * 100 + lsn, 1_100_000 + lsn as usize);
        let key = format!("key-{}", lsn % 7);
        write_value(&mut store, lsn, key.as_bytes(), &value).unwrap();
    }
    store.publish().unwrap();
    root_of(&mut store).unwrap()
}

#[test]
fn the_oversize_budget_has_bounds_and_a_default_for_one_store() {
    let small = EnvConfig::for_store(CONFIG, OPTIONS).unwrap();
    assert_eq!(small.oversize_bytes_max, 1 << 20);
    let large = EnvConfig::for_store(LARGE, OPTIONS).unwrap();
    assert_eq!(large.oversize_bytes_max, 7 * ((3 << 20) + 4096));
    for oversize_bytes_max in [0, (1 << 20) - 1, u64::MAX] {
        let refused = Env::new(EnvConfig {
            oversize_bytes_max,
            ..small
        });
        assert_eq!(refused.err(), Some(Error::BadConfig));
    }
    assert_eq!(
        Env::new(small)
            .unwrap()
            .stats()
            .unwrap()
            .oversize_bytes_in_use,
        0
    );
}

#[test]
fn stores_with_large_records_take_turns_and_write_the_same_roots() {
    let dir = Dir::new("env-large");
    let alone: Vec<Root> = (0..3)
        .map(|seed| write_large(&tight_large_env(1), &dir, &format!("alone-{seed}"), seed))
        .collect();
    let env = tight_large_env(3);
    let together: Vec<Root> = thread::scope(|scope| {
        let (env, dir) = (&env, &dir);
        let threads: Vec<_> = (0..3)
            .map(|seed| scope.spawn(move || write_large(env, dir, &format!("tight-{seed}"), seed)))
            .collect();
        threads.into_iter().map(|t| t.join().unwrap()).collect()
    });
    assert_eq!(together, alone);
    let stats = env.stats().unwrap();
    assert_eq!((stats.oversize_bytes_in_use, stats.stores_open), (0, 0));
}

/// Says when it meets the trigger key, and then panics.
struct SignalOps(mpsc::Sender<()>);

impl Operators for SignalOps {
    fn id(&self) -> u64 {
        1
    }

    fn apply(&self, key: &[u8], value: Option<&[u8]>, operand: &[u8], out: &mut Output<'_>) {
        if key == TRIGGER_KEY {
            let _ = self.0.send(());
        }
        TriggerOps.apply(key, value, operand, out);
    }

    fn combine(&self, key: &[u8], older: &[u8], newer: &[u8], out: &mut Output<'_>) {
        if key == TRIGGER_KEY {
            let _ = self.0.send(());
        }
        TriggerOps.combine(key, older, newer, out);
    }

    fn keep(&self, _key: &[u8], _value: &[u8]) -> bool {
        true
    }
}

/// A store in `env` whose operator has panicked in a large step, and what the calls returned until
/// then. It is not dropped.
fn stop_in_large_step(env: &Env, dir: &Dir, has_helper: bool) -> (Store, Result<(), Error>) {
    let (sender, met) = mpsc::channel();
    let path = dir.0.join("stops");
    let operators = SignalOps(sender);
    let mut store = Store::create_in(env, &path, log_to(99), LARGE, OPTIONS, operators).unwrap();
    if has_helper {
        store.start_helper().unwrap();
    }
    let operand = noise(1, 1_200_000);
    let write = Write::Merge {
        key: TRIGGER_KEY,
        operand: &operand,
    };
    // The seventh fills the memtable, so the first cycle ends and its flush begins. Without a
    // helper, the next ones have to do some of that.
    let records = if has_helper { 7 } else { 50 };
    let result = (1..=records).try_for_each(|lsn| store.apply(lsn, &[write], false));
    met.recv_timeout(Duration::from_secs(60))
        .expect("the trigger key reaches the operator");
    (store, result)
}

/// Fails, instead of hanging, if a store in `env` cannot write large records.
fn write_large_in_time(env: &Env, dir: &Dir, seed: u64) -> Root {
    let (sender, root) = mpsc::channel();
    let (env, path) = (env.clone(), dir.0.clone());
    thread::spawn(move || {
        // `dir` is deleted by its owner.
        let dir = std::mem::ManuallyDrop::new(Dir(path));
        let _ = sender.send(write_large(&env, &dir, "goes-on", seed));
    });
    root.recv_timeout(Duration::from_secs(60))
        .expect("nobody holds up the store")
}

/// Another store goes on although one that stopped in a large step is still there.
fn check_others_go_on(name: &str, has_helper: bool) {
    let dir = Dir::new(name);
    let expected = write_large(&tight_large_env(1), &dir, "alone", 9);
    let env = tight_large_env(2);
    let (mut stopped, result) = stop_in_large_step(&env, &dir, has_helper);
    // The host has not heard of it yet if that was the helper.
    assert_eq!(result.is_ok(), has_helper, "{result:?}");
    assert_eq!(write_large_in_time(&env, &dir, 9), expected);

    // It gave back its turn, and nothing else.
    let error = stopped.publish().unwrap_err();
    assert!(
        matches!(error, Error::Stopped(Stop::OperatorPanicked(_))),
        "{error:?}"
    );
    let one = EnvConfig::for_store(LARGE, OPTIONS).unwrap();
    let stats = env.stats().unwrap();
    assert_eq!((stats.oversize_bytes_in_use, stats.stores_open), (0, 1));
    assert_eq!(stats.reserved_memtable_bytes, one.memtable_bytes_max);
    drop(stopped);
    let stats = env.stats().unwrap();
    assert_eq!((stats.oversize_bytes_in_use, stats.stores_open), (0, 0));
    assert_eq!(stats.reserved_memtable_bytes, 0);
}

#[test]
fn a_helper_that_panics_in_a_large_step_holds_up_no_other_store() {
    check_others_go_on("env-large-helper", true);
}

#[test]
fn a_writer_that_panics_in_a_large_step_holds_up_no_other_store() {
    check_others_go_on("env-large-writer", false);
}

/// Operator that breaks the non-growing law on `TRIGGER_KEY`, triggering a Blood trap.
#[derive(Clone)]
struct OvergrowOnTrigger {
    met: mpsc::Sender<()>,
}

impl Operators for OvergrowOnTrigger {
    fn id(&self) -> u64 {
        0x5452_4150_454E_5601
    }

    fn combine(&self, key: &[u8], older: &[u8], newer: &[u8], out: &mut Output<'_>) {
        if key == TRIGGER_KEY {
            let _ = self.met.send(());
            out.extend_from_slice(&vec![0; older.len() + newer.len() + 1]);
            return;
        }
        out.extend_from_slice(newer);
    }

    fn apply(&self, key: &[u8], base: Option<&[u8]>, operand: &[u8], out: &mut Output<'_>) {
        if key == TRIGGER_KEY {
            let _ = self.met.send(());
            let extra = base.map_or(0, <[u8]>::len) + operand.len() + 1;
            out.extend_from_slice(&vec![0; extra]);
            return;
        }
        out.extend_from_slice(operand);
    }

    fn keep(&self, _key: &[u8], _value: &[u8]) -> bool {
        true
    }
}

/// A Blood trap in a shared `Env` preserves its non-empty message and frees its oversize turn.
fn check_trap_keeps_message(name: &str, has_helper: bool) {
    let dir = Dir::new(name);
    let expected = write_large(&tight_large_env(1), &dir, "alone", 11);
    let env = tight_large_env(2);
    let (sender, met) = mpsc::channel();
    let ops = OvergrowOnTrigger { met: sender };
    let mut stopped =
        Store::create_in(&env, &dir.0.join("trapped"), log_to(1), LARGE, OPTIONS, ops).unwrap();
    if has_helper {
        stopped.start_helper().unwrap();
    }
    let operand = noise(2, 1_200_000);
    let write = Write::Merge {
        key: TRIGGER_KEY,
        operand: &operand,
    };
    let records = if has_helper { 7 } else { 50 };
    let result = (1..=records).try_for_each(|lsn| stopped.apply(lsn, &[write], false));
    met.recv_timeout(Duration::from_secs(60))
        .expect("the trigger key reaches the operator");
    assert_eq!(result.is_ok(), has_helper, "{result:?}");
    assert_eq!(write_large_in_time(&env, &dir, 11), expected);

    let error = stopped.publish().unwrap_err();
    match error {
        Error::Stopped(Stop::Trapped(message)) => {
            assert!(!message.is_empty(), "trap message was cleared");
        }
        other => panic!("expected Stop::Trapped with message, got {other:?}"),
    }
    assert_eq!(env.stats().unwrap().oversize_bytes_in_use, 0);
}

#[test]
fn a_helper_trap_in_shared_env_keeps_its_message_and_frees_oversize() {
    check_trap_keeps_message("env-trap-helper", true);
}

#[test]
fn a_writer_trap_in_shared_env_keeps_its_message_and_frees_oversize() {
    check_trap_keeps_message("env-trap-writer", false);
}

/// An environment for two stores whose blocks have no cache, so that nothing can be lent.
fn env_without_cache() -> Env {
    let env = tight_env(2, OPTIONS).unwrap();
    env.resize_cache(0).unwrap();
    env
}

/// The root of a store after `records` records, with an environment of its own.
fn root_alone(dir: &Dir, records: u64) -> Root {
    let path = dir.0.join("alone");
    let mut store = Store::create(&path, log_to(records), CONFIG, OPTIONS, TriggerOps).unwrap();
    apply_range(&mut store, 1, records).unwrap();
    root_of(&mut store).unwrap()
}

#[test]
fn table_indexes_borrow_from_the_cache_and_give_it_back() {
    let dir = Dir::new("metadata-cache");
    let env = tight_env(1, OPTIONS).unwrap();
    let whole = OPTIONS.cache_bytes_max;
    assert_eq!(env.stats().unwrap().metadata_bytes, 0);
    let path = dir.0.join("a");
    let mut store = Store::create_in(&env, &path, log_to(300), CONFIG, OPTIONS, TriggerOps);
    apply_range(store.as_mut().unwrap(), 1, 300).unwrap();
    let in_use = env.stats().unwrap().metadata_bytes;
    assert!(in_use > 100, "{in_use}");
    env.resize_metadata(in_use - 100).unwrap();
    let stats = env.stats().unwrap();
    assert_eq!(stats.metadata_bytes_max, in_use - 100);
    assert_eq!(stats.cache_bytes_max, whole - 100);
    env.resize_cache(50).unwrap();
    assert_eq!(env.stats().unwrap().cache_bytes_max, 0);
    env.resize_cache(whole).unwrap();
    assert_eq!(env.stats().unwrap().cache_bytes_max, whole - 100);
    drop(store);
    let stats = env.stats().unwrap();
    assert_eq!((stats.metadata_bytes, stats.cache_bytes_max), (0, whole));
}

#[test]
fn a_store_opens_only_if_its_table_indexes_fit() {
    let dir = Dir::new("metadata-open");
    let env = tight_env(2, OPTIONS).unwrap();
    let (path, log) = (dir.0.join("a"), log_to(300));
    let mut store = Store::create_in(&env, &path, log, CONFIG, OPTIONS, TriggerOps).unwrap();
    apply_range(&mut store, 1, 300).unwrap();
    store.publish().unwrap();
    drop(store);
    env.resize_metadata(100).unwrap();
    let refused = Store::open_in(&env, &path, log, OPTIONS, TriggerOps);
    assert!(matches!(refused, Err(Error::MemoryFull)));
    assert_eq!(env.stats().unwrap().stores_open, 0);

    env.resize_metadata(1 << 20).unwrap();
    let store = Store::open_in(&env, &path, log, OPTIONS, TriggerOps).unwrap();
    // It has the whole budget now, so there is no room beside it.
    env.resize_metadata(env.stats().unwrap().metadata_bytes)
        .unwrap();
    let beside = dir.0.join("b");
    let refused = Store::create_in(&env, &beside, log, CONFIG, OPTIONS, TriggerOps);
    assert!(matches!(refused, Err(Error::MemoryFull)));
    assert!(!beside.exists());
    drop(store);
    Store::open_in(&env, &path, log, OPTIONS, TriggerOps).unwrap();
}

#[test]
fn a_snapshot_that_keeps_old_tables_expires_before_a_record_is_refused() {
    let dir = Dir::new("metadata-snapshot");
    let env = env_without_cache();
    let path = dir.0.join("a");
    let mut store =
        Store::create_in(&env, &path, log_to(700), CONFIG, OPTIONS, TriggerOps).unwrap();
    apply_range(&mut store, 1, 300).unwrap();
    let mut old = store.snapshot().unwrap();
    apply_range(&mut store, 301, 600).unwrap();
    assert!(old.get(b"old-key").unwrap().is_some());
    env.resize_metadata(env.stats().unwrap().metadata_bytes - 1)
        .unwrap();
    apply_record(&mut store, 601, false).unwrap();
    assert_eq!(old.get(b"old-key"), Err(Error::SnapshotTooOld));
    let stats = env.stats().unwrap();
    assert!(
        stats.metadata_bytes <= stats.metadata_bytes_max,
        "{stats:?}"
    );
}

/// Checks a store that refuses record `lsn`: it can still be read and published.
fn check_refused(store: &mut Store, lsn: u64) {
    for _ in 0..3 {
        assert_eq!(apply_record(store, lsn, false), Err(Error::MemoryFull));
    }
    assert_eq!(store.progress().unwrap().applied, lsn - 1);
    let mut snapshot = store.snapshot().unwrap();
    assert_eq!(
        snapshot.get(b"old-key").unwrap(),
        Some(b"old-value".as_slice())
    );
    let mut scan = snapshot.scan(b"key-", b"key-~").unwrap();
    let mut keys = 0;
    while scan.next().unwrap().is_some() {
        keys += 1;
    }
    assert_eq!(keys, 80);
    store.publish().unwrap();
}

fn check_refused_record_is_retried(name: &str, has_helper: bool) {
    let dir = Dir::new(name);
    let wanted = root_alone(&dir, 600);
    let env = env_without_cache();
    let (path_a, path_b, log) = (dir.0.join("a"), dir.0.join("b"), log_to(600));
    let mut a = Store::create_in(&env, &path_a, log, CONFIG, OPTIONS, TriggerOps).unwrap();
    let mut b = Store::create_in(&env, &path_b, log, CONFIG, OPTIONS, TriggerOps).unwrap();
    if has_helper {
        a.start_helper().unwrap();
    }
    apply_range(&mut a, 1, 250).unwrap();
    apply_range(&mut b, 1, 250).unwrap();
    env.resize_metadata(1).unwrap();
    check_refused(&mut a, 251);
    env.resize_metadata(1 << 20).unwrap();
    apply_range(&mut a, 251, 400).unwrap();

    // What `a` has fits, but not with `b` beside it.
    env.resize_metadata(1).unwrap();
    check_refused(&mut a, 401);
    drop(b);
    env.resize_metadata(env.stats().unwrap().metadata_bytes)
        .unwrap();
    apply_record(&mut a, 401, false).unwrap();
    env.resize_metadata(1 << 20).unwrap();
    apply_range(&mut a, 402, 600).unwrap();
    assert_eq!(root_of(&mut a).unwrap(), wanted);
}

#[test]
fn a_refused_record_is_applied_again_with_the_same_root() {
    check_refused_record_is_retried("metadata-retry", false);
}

#[test]
fn a_refused_record_is_applied_again_with_a_helper() {
    check_refused_record_is_retried("metadata-retry-helper", true);
}

const SLAB_BYTES: u64 = 1 << 20;

/// An environment whose stores share `slabs` slabs for their memtables.
fn sharing_env(slabs: u64) -> Env {
    let one = EnvConfig::for_store(CONFIG, OPTIONS).unwrap();
    let config = EnvConfig {
        memtable_bytes_max: slabs * SLAB_BYTES,
        ..one
    };
    Env::new(config.shared_memtables(true)).unwrap()
}

/// Checks that the stores of `env` have what it says, and no more than `slabs` slabs.
fn check_memtable_bytes(env: &Env, stores: &[Store], slabs: u64) {
    let sum: u64 = stores.iter().map(|s| s.memtable_bytes().unwrap()).sum();
    let stats = env.stats().unwrap();
    assert_eq!(stats.active_memtable_bytes, sum);
    assert_eq!(stats.reserved_memtable_bytes, 0);
    assert!(sum <= slabs * SLAB_BYTES, "{sum}");
}

#[test]
fn stores_that_share_memtables_fit_beside_each_other() {
    let dir = Dir::new("shared-memtables-many");
    let large = Config {
        memtable_bytes_max: 68 << 20,
        level_1_bytes_max: 128 << 20, // No less than a memtable.
        record_bytes_max: 68 << 20,
        ..Config::default()
    };
    let one = EnvConfig::for_store(large, OPTIONS).unwrap();
    assert!(!one.shared_memtables);
    assert!(one.memtable_bytes_max > 256 * SLAB_BYTES);
    let env = sharing_env(256);
    let mut stores = Vec::new();
    for i in 0..48 {
        let path = dir.0.join(format!("s{i}"));
        let store = Store::create_in(&env, &path, log_to(1), large, OPTIONS, TriggerOps);
        stores.push(store.unwrap());
        apply_record(&mut stores[i], 1, false).unwrap();
    }
    check_memtable_bytes(&env, &stores, 96);
    // Any thread may ask, also at the same time.
    thread::scope(|scope| {
        for _ in 0..4 {
            scope.spawn(|| check_memtable_bytes(&env, &stores, 96));
        }
    });
}

/// Lets three stores share memory that is enough for two. One that is refused has not changed, and
/// goes on once others gave memory back, up to the root that it reaches alone.
fn check_shared_memtables(name: &str, has_helper: bool) {
    let dir = Dir::new(name);
    let wanted = root_alone(&dir, 300);
    let env = sharing_env(5);
    let mut stores = Vec::new();
    for i in 0..3 {
        let path = dir.0.join(format!("s{i}"));
        let store = Store::create_in(&env, &path, log_to(300), CONFIG, OPTIONS, TriggerOps);
        stores.push(store.unwrap());
        if has_helper {
            stores[i].start_helper().unwrap();
        }
    }
    let (mut applied, mut refusals) = ([0; 3], 0);
    for round in 0..3000 {
        let i = round % 3;
        if applied[i] == 300 {
            continue;
        }
        let before = stores[i].memtable_bytes().unwrap();
        match apply_record(&mut stores[i], applied[i] + 1, false) {
            Ok(()) => applied[i] += 1,
            Err(e) => {
                assert_eq!(e, Error::MemoryFull);
                refusals += 1;
                assert_eq!(stores[i].memtable_bytes().unwrap(), before);
                stores.iter_mut().for_each(|s| s.trim_free_slabs().unwrap());
            }
        }
        assert_eq!(stores[i].progress().unwrap().applied, applied[i]);
        check_memtable_bytes(&env, &stores, 5);
    }
    assert_eq!(applied, [300; 3]);
    assert!(refusals > 0);
    for store in &mut stores {
        assert_eq!(root_of(store).unwrap(), wanted);
        store.trim_free_slabs().unwrap();
        assert_eq!(store.memtable_bytes().unwrap(), 0);
    }
    assert_eq!(env.stats().unwrap().active_memtable_bytes, 0);
}

#[test]
fn stores_that_share_memtables_go_on_after_a_refusal() {
    check_shared_memtables("shared-memtables", false);
}

#[test]
fn stores_that_share_memtables_go_on_after_a_refusal_with_helpers() {
    check_shared_memtables("shared-memtables-helper", true);
}
