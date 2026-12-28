//! Stores that share one [`Env`]: admission, reclamation, cache sharing, and concurrent calls.
#![allow(
    clippy::unwrap_used,
    clippy::cast_possible_truncation,
    reason = "a test fails by panicking"
)]

use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};
use std::thread;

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

fn tight_env(stores: u64, options: LocalOptions) -> Result<Env, Error> {
    let one = EnvConfig::for_store(CONFIG, options)?;
    Env::new(EnvConfig {
        slab_bytes: one.slab_bytes,
        memtable_bytes_max: one.memtable_bytes_max * stores,
        snapshot_slab_bytes_max: one.snapshot_slab_bytes_max,
        cache_bytes_max: one.cache_bytes_max,
        prefault: false,
    })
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
