//! Milestone 2.5, item 1: whether a multithreaded Rust program can run `xf`.
#![allow(
    clippy::unwrap_used,
    clippy::cast_possible_truncation,
    reason = "a test fails by panicking"
)]

use std::collections::BTreeMap;
use std::os::unix::process::ExitStatusExt;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering};
use std::sync::{Arc, mpsc};
use std::thread;
use std::time::Duration;

use xf::{
    Config, Error, ExportCount, LocalOptions, LogRange, Operators, Output, Progress, Root,
    Snapshot, Stop, Store, Write, exports_in,
};

const KEYS: u64 = 400;
const READERS: u64 = 6;
const NO_LOG: LogRange = LogRange {
    trimmed: 0,
    highest: 0,
};
const OPTIONS: LocalOptions = LocalOptions {
    snapshot_disk_bytes_max: u64::MAX,
    snapshot_memory_bytes_max: u64::MAX,
    cache_bytes_max: 65_536,
    open_files_max: 4,
};

/// Small, so that a few thousand records go through many compactions.
const CONFIG: Config = Config {
    memtable_bytes_max: 16_384,
    cycle_records_max: 256,
    record_bytes_max: 4096,
    table_bytes_target: 4096,
    block_bytes_target: 512,
    level_1_bytes_max: 32_768,
    level_growth: 4,
    levels: 4,
    first_cycle_from: 0,
};

/// Keeps the last bytes ever merged, so that a wrong order shows. Rejects empty values.
///
/// Once armed, it panics on the operand `PANIC`, and breaks its laws on `OVERGROW`.
#[derive(Clone, Default)]
struct Tail {
    calls: Arc<AtomicU64>,
    armed: Arc<AtomicBool>,
}

const TAIL_BYTES: usize = 24;
const PANIC: &[u8] = b"panic!";
const OVERGROW: &[u8] = b"grow!!";

fn tail_of(older: &[u8], newer: &[u8]) -> Vec<u8> {
    let joined = [older, newer].concat();
    joined[joined.len().saturating_sub(TAIL_BYTES)..].to_vec()
}

impl Tail {
    fn merge(&self, older: &[u8], newer: &[u8], out: &mut Output<'_>) {
        self.calls.fetch_add(1, Ordering::Relaxed);
        if self.armed.load(Ordering::SeqCst) {
            assert!(newer != PANIC, "the operator met its fate");
            if newer == OVERGROW {
                out.extend_from_slice(&vec![0; older.len() + newer.len() + 1]);
                return;
            }
        }
        out.extend_from_slice(&tail_of(older, newer));
    }
}

impl Operators for Tail {
    fn id(&self) -> u64 {
        1
    }
    fn apply(&self, _key: &[u8], value: Option<&[u8]>, operand: &[u8], out: &mut Output<'_>) {
        self.merge(value.unwrap_or_default(), operand, out);
    }
    fn combine(&self, _key: &[u8], older: &[u8], newer: &[u8], out: &mut Output<'_>) {
        self.merge(older, newer, out);
    }
    fn keep(&self, _key: &[u8], value: &[u8]) -> bool {
        !value.is_empty()
    }
}

/// A directory that is deleted at the end.
struct Dir(PathBuf);

impl Dir {
    fn new(name: &str) -> Dir {
        let dir = std::env::temp_dir().join(format!("xf-embedding-{}-{name}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        Dir(dir)
    }
    fn store(&self) -> PathBuf {
        self.0.join("store")
    }
}

impl Drop for Dir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// SplitMix64.
struct Random(u64);

impl Random {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }
    fn below(&mut self, limit: u64) -> u64 {
        self.next() % limit
    }
    fn bytes(&mut self, len: u64) -> Vec<u8> {
        (0..len).map(|_| self.next() as u8).collect()
    }
}

fn key_of(n: u64) -> Vec<u8> {
    format!("key-{n:05}").into_bytes()
}

type Model = BTreeMap<Vec<u8>, Vec<u8>>;

enum Change {
    Put(Vec<u8>, Vec<u8>),
    Delete(Vec<u8>),
    Merge(Vec<u8>, Vec<u8>),
}

/// The changes of the record at `lsn`. The same on every run.
fn record(lsn: u64) -> Vec<Change> {
    let mut r = Random(lsn.wrapping_mul(7919));
    let count = 1 + r.below(8);
    (0..count)
        .map(|_| {
            let key = key_of(r.below(KEYS));
            match r.below(10) {
                0..4 => {
                    let len = r.below(200);
                    Change::Put(key, r.bytes(len))
                }
                4 => Change::Delete(key),
                _ => {
                    let len = 1 + r.below(16);
                    Change::Merge(key, r.bytes(len))
                }
            }
        })
        .collect()
}

fn update(model: &mut Model, changes: &[Change]) {
    for change in changes {
        let (key, value) = match change {
            Change::Put(key, value) => (key, value.clone()),
            Change::Delete(key) => (key, Vec::new()),
            Change::Merge(key, operand) => (
                key,
                tail_of(model.get(key).map_or(&[], Vec::as_slice), operand),
            ),
        };
        // `Tail` rejects empty values.
        if value.is_empty() {
            model.remove(key);
        } else {
            model.insert(key.clone(), value);
        }
    }
}

fn write(store: &mut Store, lsn: u64, changes: &[Change]) -> Result<(), Error> {
    let writes: Vec<Write> = changes
        .iter()
        .map(|change| match change {
            Change::Put(key, value) => Write::Put { key, value },
            Change::Delete(key) => Write::Delete { key },
            Change::Merge(key, operand) => Write::Merge { key, operand },
        })
        .collect();
    store.apply(lsn, &writes, false)
}

fn scanned(snapshot: &mut Snapshot, bytes_max: u64) -> Result<Model, Error> {
    let mut scan = snapshot.scan(b"", b"\xff")?;
    if bytes_max.is_multiple_of(2) {
        scan.expect()?; // It changes nothing.
    }
    let mut all = Model::new();
    loop {
        let pairs = scan.next_batch(bytes_max)?;
        if pairs.is_empty() {
            return Ok(all);
        }
        for (key, value) in pairs {
            let last = all.last_key_value();
            assert!(last.is_none_or(|(last, _)| last.as_slice() < key));
            all.insert(key.to_vec(), value.to_vec());
        }
    }
}

fn slices<'a>((key, value): (&'a Vec<u8>, &'a Vec<u8>)) -> (&'a [u8], &'a [u8]) {
    (key, value)
}

/// Reads a snapshot in every way, and returns how many reads that took.
fn check(snapshot: &mut Snapshot, model: &Model, random: &mut Random) -> u64 {
    for _ in 0..50 {
        let key = key_of(random.below(KEYS + 10));
        let expected = model.get(&key).map(Vec::as_slice);
        assert_eq!(snapshot.get(&key).unwrap(), expected);
    }
    let bytes_max = 1 + random.below(20_000);
    assert_eq!(scanned(snapshot, bytes_max).unwrap(), *model);
    let (a, b) = (key_of(random.below(KEYS)), key_of(random.below(KEYS)));
    let (from, to) = if a < b { (a, b) } else { (b, a) };
    let mut expected = model.range(from.clone()..to.clone()).rev();
    let mut scan = snapshot.scan_back(&from, &to).unwrap();
    loop {
        let is_blocked = match scan.next_batch_in_memory(bytes_max) {
            Err(Error::WouldBlock) => true,
            pairs => {
                let pairs = pairs.unwrap();
                if pairs.is_empty() {
                    break;
                }
                // The same pairs again, as a copy of a batch starts where it was copied.
                assert!(pairs.eq(pairs));
                for pair in pairs {
                    assert_eq!(Some(pair), expected.next().map(slices));
                }
                false
            }
        };
        // One at a time, and then the rest of the batch that this began.
        if is_blocked {
            assert_eq!(scan.next().unwrap(), expected.next().map(slices));
            for pair in scan.next_batch(bytes_max).unwrap() {
                assert_eq!(Some(pair), expected.next().map(slices));
            }
        }
    }
    assert_eq!(expected.next(), None);
    assert_eq!(scan.next().unwrap(), None);
    let last = snapshot.last(&from, &to).unwrap();
    let expected = model.range(from..to).next_back();
    assert_eq!(last.as_ref().map(|(k, v)| (k, v)), expected);
    53
}

/// Applies `lsns` while other threads check a snapshot of every tenth record.
fn run(store: &mut Store, model: &mut Model, lsns: std::ops::RangeInclusive<u64>) -> u64 {
    let reads = AtomicU64::new(0);
    thread::scope(|scope| {
        let mut to_readers = Vec::new();
        for reader in 0..READERS {
            let (sender, receiver) = mpsc::sync_channel::<(Snapshot, Model)>(4);
            to_readers.push(sender);
            let reads = &reads;
            scope.spawn(move || {
                let mut random = Random(reader);
                for (mut snapshot, model) in receiver {
                    reads.fetch_add(check(&mut snapshot, &model, &mut random), Ordering::Relaxed);
                }
            });
        }
        for lsn in lsns {
            let changes = record(lsn);
            write(store, lsn, &changes).unwrap();
            update(model, &changes);
            if lsn % 10 == 0 {
                let snapshot = store.snapshot().unwrap();
                assert_eq!(snapshot.lsn(), lsn);
                let reader = (lsn / 10 % READERS) as usize;
                to_readers[reader].send((snapshot, model.clone())).unwrap();
            }
            if lsn % 97 == 0 {
                store.publish().unwrap();
            }
        }
    });
    reads.into_inner()
}

#[test]
fn readers_agree_with_a_model_while_records_are_applied() {
    const LSN_MAX: u64 = 12_000;
    let dir = Dir::new("model");
    let operators = Tail::default();
    let mut model = Model::new();
    let mut store =
        Store::create(&dir.store(), NO_LOG, CONFIG, OPTIONS, operators.clone()).unwrap();
    // The replica below has none.
    store.start_helper().unwrap();
    let replica = thread::spawn(|| {
        let dir = Dir::new("replica");
        let mut replica =
            Store::create(&dir.store(), NO_LOG, CONFIG, OPTIONS, Tail::default()).unwrap();
        for lsn in 1..=LSN_MAX {
            write(&mut replica, lsn, &record(lsn)).unwrap();
        }
        let Progress { root_lsn, root, .. } = replica.progress().unwrap();
        (root_lsn, root)
    });
    let reads = run(&mut store, &mut model, 1..=LSN_MAX);
    let before = store.progress().unwrap();
    assert_eq!(before.applied, LSN_MAX);
    assert!(before.durable > 0);
    drop(store);

    // The caller replays what was not durable. The store may move to another thread for it.
    let path = dir.store();
    let again = operators.clone();
    let expected = model.clone();
    let after = thread::spawn(move || {
        let log = LogRange {
            trimmed: before.durable,
            highest: LSN_MAX,
        };
        let mut store = Store::open(&path, log, OPTIONS, again).unwrap();
        assert_eq!(store.progress().unwrap().applied, before.durable);
        for lsn in before.durable + 1..=LSN_MAX {
            write(&mut store, lsn, &record(lsn)).unwrap();
        }
        let mut snapshot = store.snapshot().unwrap();
        check(&mut snapshot, &expected, &mut Random(99));
        store.progress().unwrap()
    })
    .join()
    .unwrap();
    assert_eq!((after.root_lsn, after.root), (before.root_lsn, before.root));

    // Another replica, with nobody reading, gets the same root.
    let (root_lsn, root) = replica.join().unwrap();
    assert_eq!((root_lsn, root), (before.root_lsn, before.root));

    let calls = operators.calls.load(Ordering::Relaxed);
    assert!(calls > 10_000);
    println!(
        "{reads} reads, {calls} operator calls, {} entries at the end",
        model.len()
    );
}

/// Appends operands, and counts how often it does.
#[derive(Clone, Default)]
struct Append(Arc<AtomicU64>);

impl Operators for Append {
    fn id(&self) -> u64 {
        2
    }
    fn apply(&self, _key: &[u8], value: Option<&[u8]>, operand: &[u8], out: &mut Output<'_>) {
        self.0.fetch_add(1, Ordering::Relaxed);
        out.extend_from_slice(value.unwrap_or_default());
        out.extend_from_slice(operand);
    }
    fn combine(&self, _key: &[u8], older: &[u8], newer: &[u8], out: &mut Output<'_>) {
        out.extend_from_slice(older);
        out.extend_from_slice(newer);
    }
    fn keep(&self, _key: &[u8], _value: &[u8]) -> bool {
        true
    }
}

/// No further record has to come for it, as the log may stay quiet.
#[test]
fn a_helper_publishes_without_being_asked() {
    let roots = in_time(|| {
        let dir = Dir::new("publishes");
        let mut store =
            Store::create(&dir.store(), NO_LOG, CONFIG, OPTIONS, Tail::default()).unwrap();
        store.start_helper().unwrap();
        let (mut roots, mut last) = (0, 0);
        for lsn in 1..=5000 {
            write(&mut store, lsn, &record(lsn)).unwrap();
            let root = store.progress().unwrap().root_lsn;
            roots += u64::from(root > last);
            last = root;
            while store.progress().unwrap().durable < root {
                thread::yield_now();
            }
        }
        roots
    });
    assert!(roots > 1);
}

#[test]
fn a_value_of_any_size_is_looked_up_once() {
    let dir = Dir::new("sizes");
    let applied = Append::default();
    let config = Config {
        record_bytes_max: 16_384,
        ..CONFIG
    };
    let mut store = Store::create(&dir.store(), NO_LOG, config, OPTIONS, applied.clone()).unwrap();
    let sizes = [0, 1, 255, 256, 257, 4095, 4096, 4097, 10_000];
    for (n, size) in (0..).zip(sizes) {
        let merge = Change::Merge(key_of(n), vec![n as u8; size]);
        write(&mut store, n + 1, &[merge]).unwrap();
    }
    for order in [[0, 1, 2, 3, 4, 5, 6, 7, 8], [8, 7, 6, 5, 4, 3, 2, 1, 0]] {
        let mut snapshot = store.snapshot().unwrap();
        for n in order {
            let before = applied.0.load(Ordering::Relaxed);
            let value = snapshot.get(&key_of(n)).unwrap().unwrap();
            assert_eq!(value, vec![n as u8; sizes[n as usize]]);
            assert_eq!(applied.0.load(Ordering::Relaxed), before + 1);
        }
    }
}

/// The store lends a value before it moves what owns the value: see `Host.lend` in
/// `embed/operators.blood`. A version of Blood that keeps short ones inside of their owner breaks
/// that.
#[test]
fn the_shortest_values_stay_where_they_were_lent() {
    let dir = Dir::new("shortest");
    let mut store =
        Store::create(&dir.store(), NO_LOG, CONFIG, OPTIONS, Append::default()).unwrap();
    for n in 1..=32 {
        let put = Change::Put(vec![n], vec![n; usize::from(n)]);
        write(&mut store, n.into(), &[put]).unwrap();
    }
    let [mut snapshot, mut other] = [store.snapshot().unwrap(), store.snapshot().unwrap()];
    for n in 1..=32 {
        let (key, value) = ([n], vec![n; usize::from(n)]);
        let mut scan = snapshot.scan(&key, &[n + 1]).unwrap();
        let pair = scan.next().unwrap();
        let found = snapshot.get(&key).unwrap();
        // This uses the same stack, and memory of the same sizes.
        for m in 1..=32 {
            other.get(&[m]).unwrap();
            other.last(&[m], &[m + 1]).unwrap();
        }
        assert_eq!(found, Some(&value[..]));
        assert_eq!(pair, Some((&key[..], &value[..])));
    }
}

#[test]
fn any_thread_takes_snapshots_between_records() {
    const LSN_MAX: u64 = 6000;
    let dir = Dir::new("any-thread");
    let mut store = Store::create(&dir.store(), NO_LOG, CONFIG, OPTIONS, Tail::default()).unwrap();
    let shared = store.reader().unwrap();
    let taken = AtomicU64::new(0);
    thread::scope(|scope| {
        for n in 0..READERS {
            let (reader, taken) = (shared.clone(), &taken);
            scope.spawn(move || {
                let mut random = Random(n);
                // What the log says about the record that the snapshot was taken after.
                let (mut model, mut lsn) = (Model::new(), 0);
                while lsn < LSN_MAX {
                    let mut snapshot = reader.snapshot().unwrap();
                    assert!(snapshot.lsn() >= lsn);
                    for lsn in lsn + 1..=snapshot.lsn() {
                        update(&mut model, &record(lsn));
                    }
                    lsn = snapshot.lsn();
                    check(&mut snapshot, &model, &mut random);
                    taken.fetch_add(1, Ordering::Relaxed);
                }
            });
        }
        for lsn in 1..=LSN_MAX {
            write(&mut store, lsn, &record(lsn)).unwrap();
        }
    });
    println!("{} snapshots", taken.into_inner());
    let mut snapshot = shared.snapshot().unwrap();
    drop(store);
    let too_old = snapshot.get(b"key").unwrap_err();
    assert_eq!(too_old, Error::SnapshotTooOld);
    let closed = shared.snapshot().err();
    assert_eq!(closed, Some(Error::StoreClosed));
}

/// While the store goes on, another one is made from its export, and gets to the same root.
#[test]
fn an_export_makes_the_same_store_elsewhere() {
    const END: u64 = 6000;
    let (dir, other) = (Dir::new("exporter"), Dir::new("importer"));
    let to = other.0.join("exports");
    let mut store = Store::create(&dir.store(), NO_LOG, CONFIG, OPTIONS, Tail::default()).unwrap();
    let mut model = Model::new();
    let mut roots = Vec::new();
    for (from, to_lsn) in [(1, 2000), (2001, 4000)] {
        run(&mut store, &mut model, from..=to_lsn);
        store.publish().unwrap();
        let mut export = store.export().unwrap();
        assert_eq!(store.export().err(), Some(Error::ExportUnderway));
        let Progress { root_lsn, root, .. } = store.progress().unwrap();
        assert_eq!((export.root().lsn, export.root().id), (root_lsn, root));
        roots.push(export.root());
        // Compaction replaces the tables meanwhile, and the export still has them.
        let count = thread::scope(|scope| {
            let copying = scope.spawn(|| export.copy_to(&to).unwrap());
            run(&mut store, &mut model, to_lsn + 1..=to_lsn);
            copying.join().unwrap()
        });
        assert!(count.tables_copied > 0);
        let again = export.copy_to(&to).unwrap();
        let expected = ExportCount {
            tables_kept: count.tables_copied + count.tables_kept,
            bytes_kept: count.bytes_copied + count.bytes_kept,
            ..ExportCount::default()
        };
        assert_eq!(again, expected);
    }
    run(&mut store, &mut model, 4001..=END);
    assert_eq!(exports_in(&to).unwrap(), roots);

    let log = LogRange {
        trimmed: 0,
        highest: END,
    };
    let import = |root, path: &Path| Store::import(&to, root, path, log, OPTIONS, Tail::default());
    let unknown = Root {
        id: [7; 32],
        ..roots[1]
    };
    let path = other.store();
    assert_eq!(import(unknown, &path).err(), Some(Error::NoManifest));
    let mut imported = import(roots[1], &path).unwrap();
    assert_eq!(imported.progress().unwrap().durable, roots[1].lsn);
    for lsn in roots[1].lsn + 1..=END {
        write(&mut imported, lsn, &record(lsn)).unwrap();
    }
    store.publish().unwrap();
    imported.publish().unwrap();
    assert_eq!(imported.progress(), store.progress());
    check(&mut imported.snapshot().unwrap(), &model, &mut Random(7));

    // Once the store is closed, nothing keeps the tables of an export.
    let mut late = store.export().unwrap();
    drop(store);
    std::fs::remove_dir_all(dir.store()).unwrap();
    let nowhere = other.0.join("late");
    assert_eq!(late.copy_to(&nowhere), Err(Error::StoreClosed));
}

/// A store with `operand` merged into one key, on top of enough records to have tables.
fn store_with(dir: &Dir, operators: &Tail, operand: &[u8]) -> (Store, u64) {
    let mut store =
        Store::create(&dir.store(), NO_LOG, CONFIG, OPTIONS, operators.clone()).unwrap();
    for lsn in 1..=1000 {
        write(&mut store, lsn, &record(lsn)).unwrap();
    }
    write(
        &mut store,
        1001,
        &[Change::Merge(key_of(0), operand.to_vec())],
    )
    .unwrap();
    operators.armed.store(true, Ordering::SeqCst);
    (store, 1001)
}

/// Whether `error` is what `operand` should lead to.
fn assert_stopped(error: Error, operand: &[u8]) {
    let Error::Stopped(stop) = error else {
        panic!("{error:?}")
    };
    match stop {
        Stop::OperatorPanicked(message) => {
            assert_eq!(operand, PANIC);
            assert_eq!(message, "the operator met its fate");
        }
        Stop::Trapped(message) => {
            assert_eq!(operand, OVERGROW);
            println!("trap: {message}");
            assert!(!message.is_empty());
        }
        other => panic!("{other:?}"),
    }
}

/// Fails the test, instead of hanging it, if `f` waits forever.
fn in_time<R: Send + 'static>(f: impl FnOnce() -> R + Send + 'static) -> R {
    let (sender, receiver) = mpsc::channel();
    let thread = thread::spawn(move || sender.send(f()));
    let result = receiver
        .recv_timeout(Duration::from_secs(120))
        .expect("it hangs or panicked");
    thread.join().unwrap().unwrap();
    result
}

/// The log of a store that merges `operand` with every record after 1000. No other record writes
/// the key, so nothing drops its operands.
fn record_with(lsn: u64, operand: &[u8]) -> Vec<Change> {
    match lsn {
        ..=1000 => record(lsn),
        1001 => vec![Change::Merge(key_of(0), operand.to_vec())],
        _ => {
            let mut changes = record(lsn);
            changes.push(Change::Merge(key_of(KEYS + 1), operand.to_vec()));
            changes
        }
    }
}

/// Opens a store that has stopped, with sound operators, and checks that replay takes it to the
/// same root as one that never failed. `has_helper` keeps the sound directory unique per case.
fn check_reopened(path: &Path, operand: &[u8], has_helper: bool) {
    const END: u64 = 5000;
    let log = LogRange {
        trimmed: 0,
        highest: END,
    };
    let other = Dir::new(&format!("sound-{}-{has_helper}", operand[0]));
    let stores = [
        Store::open(path, log, OPTIONS, Tail::default()),
        Store::create(&other.store(), NO_LOG, CONFIG, OPTIONS, Tail::default()),
    ];
    let [reopened, sound] = stores.map(|store| {
        let mut store = store.unwrap();
        for lsn in store.progress().unwrap().applied + 1..=END {
            write(&mut store, lsn, &record_with(lsn, operand)).unwrap();
        }
        store.publish().unwrap();
        store.progress().unwrap()
    });
    assert_eq!(reopened, sound);
}

/// `apply` meets the operator while it compacts, or the helper does.
#[test]
fn a_failure_while_writing_stops_the_store() {
    let cases = [PANIC, OVERGROW].map(|operand| [(operand, false), (operand, true)]);
    thread::scope(|scope| {
        for (operand, has_helper) in cases.into_iter().flatten() {
            let dir = Dir::new(&format!("writer-{}-{has_helper}", operand[0]));
            let path = dir.store();
            scope.spawn(move || {
                in_time(move || {
                    let (mut store, last) = store_with(&dir, &Tail::default(), operand);
                    if has_helper {
                        store.start_helper().unwrap();
                    }
                    let mut old = store.snapshot().unwrap();
                    let failed = (last + 1..last + 2000)
                        .find_map(|lsn| write(&mut store, lsn, &record_with(lsn, operand)).err())
                        .expect("two operands meet within a few cycles");
                    assert_stopped(failed, operand);
                    assert_stopped(store.publish().unwrap_err(), operand);
                    assert_stopped(old.get(b"key").unwrap_err(), operand);
                    assert_stopped(store.snapshot().err().unwrap(), operand);
                    drop(store);
                    // The same process can open it again, while a snapshot of the lost one is
                    // still held.
                    check_reopened(&path, operand, has_helper);
                    assert_stopped(old.get(b"key").unwrap_err(), operand);
                });
            });
        }
    });
}

/// An operator panics and the store is opened again while another thread copies exports of it. The
/// new store may delete tables that a copy needs. That must not look like damage, nor leave an
/// export that cannot be imported.
#[test]
fn an_export_stops_with_its_store_and_leaves_whole_copies() {
    let dir = Dir::new("export-reopened");
    let path = dir.store();
    in_time(move || {
        let (mut store, last) = store_with(&dir, &Tail::default(), PANIC);
        store.publish().unwrap();
        let mut export = store.export().unwrap();
        let root = export.root();
        let to = dir.0.join("exports");
        std::fs::create_dir(&to).unwrap();
        let (copied, first) = mpsc::channel();
        let target = to.clone();
        let copying = thread::spawn(move || {
            (0..)
                .find_map(|n| {
                    let result = export.copy_to(&target.join(format!("{n}")));
                    let _ = copied.send(());
                    result.err().map(|error| (n, error))
                })
                .unwrap()
        });
        first.recv().unwrap();
        let failed = (last + 1..last + 2000)
            .find_map(|lsn| write(&mut store, lsn, &record_with(lsn, PANIC)).err())
            .unwrap();
        assert_stopped(failed, PANIC);
        drop(store);
        let log = LogRange {
            trimmed: 0,
            highest: u64::MAX,
        };
        drop(Store::open(&path, log, OPTIONS, Tail::default()).unwrap());
        let (copies, error) = copying.join().unwrap();
        assert_stopped(error, PANIC);
        for n in 0..=copies {
            let from = to.join(format!("{n}"));
            // The last one may have been cut short, or done just before the panic.
            let listed = exports_in(&from).unwrap_or_default();
            assert!(listed == [root] || n == copies);
            for root in listed {
                let into = dir.0.join(format!("imported-{n}"));
                Store::import(&from, root, &into, log, OPTIONS, Tail::default()).unwrap();
            }
        }
    });
}

/// A reader meets the operator while others read and write. Nobody hangs, and all are told.
#[test]
fn a_failure_while_reading_stops_every_thread() {
    let cases: Vec<(&[u8], u64)> = [PANIC, OVERGROW]
        .into_iter()
        .flat_map(|operand| (0..20).map(move |iter| (operand, iter)))
        .collect();
    let next = AtomicUsize::new(0);
    thread::scope(|scope| {
        for _ in 0..8 {
            let (cases, next) = (&cases, &next);
            scope.spawn(move || {
                loop {
                    let index = next.fetch_add(1, Ordering::Relaxed);
                    if index >= cases.len() {
                        break;
                    }
                    let (operand, iter) = cases[index];
                    in_time(move || {
                        let dir = Dir::new(&format!("reader-{}-{iter}", operand[0]));
                        let (mut store, last) = store_with(&dir, &Tail::default(), operand);
                        let snapshots: Vec<_> = (0..4).map(|_| store.snapshot().unwrap()).collect();
                        thread::scope(|scope| {
                            for mut snapshot in snapshots {
                                scope.spawn(move || {
                                    let error = (0..KEYS)
                                        .rev()
                                        .cycle()
                                        .find_map(|n| snapshot.get(&key_of(n)).err())
                                        .unwrap();
                                    assert!(matches!(error, Error::Stopped(_)), "{error:?}");
                                });
                            }
                            scope.spawn(move || {
                                // Records that leave the operand alone.
                                let error = (last + 1..)
                                    .find_map(|lsn| store.apply(lsn, &[], false).err())
                                    .unwrap();
                                assert!(matches!(error, Error::Stopped(_)), "{error:?}");
                            });
                        });
                        let log = LogRange {
                            trimmed: 0,
                            highest: u64::MAX,
                        };
                        let mut store =
                            Store::open(&dir.store(), log, OPTIONS, Tail::default()).unwrap();
                        store.snapshot().unwrap().get(&key_of(0)).unwrap();
                    });
                }
            });
        }
    });
}

/// A failure is the matter of one store. This thread, and other stores, go on.
/// Harms the files of a store after `records` records with `harm`, and returns why it stops.
fn stopped_by(name: &str, records: u64, harm: impl FnOnce(&Path)) -> Stop {
    let dir = Dir::new(name);
    let options = LocalOptions {
        cache_bytes_max: 0,
        open_files_max: 1,
        ..OPTIONS
    };
    let mut store = Store::create(&dir.store(), NO_LOG, CONFIG, options, Tail::default()).unwrap();
    for lsn in 1..=records {
        write(&mut store, lsn, &record(lsn)).unwrap();
    }
    harm(&dir.store());
    let error = (records + 1..records + 2000)
        .find_map(|lsn| write(&mut store, lsn, &record(lsn)).err())
        .unwrap();
    assert_eq!(store.publish().unwrap_err(), error);
    // The memtable can still be read.
    let newest = store.progress().unwrap().applied;
    assert_eq!(store.snapshot().unwrap().lsn(), newest);
    let Error::Stopped(stop) = error else {
        panic!("{error:?}")
    };
    stop
}

#[test]
fn a_store_says_why_it_stopped() {
    let tables = |path: &Path| {
        let entries = std::fs::read_dir(path).unwrap().map(|e| e.unwrap().path());
        entries.filter(|p| p.extension().is_some_and(|e| e == "table"))
    };
    let stop = stopped_by("damaged", 1000, |path| {
        for table in tables(path) {
            let len = std::fs::metadata(&table).unwrap().len() as usize;
            std::fs::write(&table, vec![7; len]).unwrap();
        }
    });
    assert!(
        matches!(&stop, Stop::Damaged(text) if text.contains("hash")),
        "{stop:?}"
    );
    // The first cycle has no tables to miss, so what fails is the flush that writes the first.
    let stop = stopped_by("failed", 10, |path| std::fs::remove_dir_all(path).unwrap());
    assert!(
        matches!(&stop, Stop::DiskFailed(text) if text.contains("store")),
        "{stop:?}"
    );
}

#[test]
fn other_stores_go_on() {
    in_time(|| {
        let (broken_dir, sound_dir) = (Dir::new("broken"), Dir::new("sound"));
        let mut sound =
            Store::create(&sound_dir.store(), NO_LOG, CONFIG, OPTIONS, Tail::default()).unwrap();
        let mut model = Model::new();
        run(&mut sound, &mut model, 1..=1000);
        let (mut broken, _) = store_with(&broken_dir, &Tail::default(), PANIC);
        let mut snapshot = broken.snapshot().unwrap();
        assert_stopped(snapshot.get(&key_of(0)).unwrap_err(), PANIC);
        run(&mut sound, &mut model, 1001..=3000);
        check(&mut sound.snapshot().unwrap(), &model, &mut Random(5));
    });
}

/// The signals that this process handles, as the kernel sees them.
fn signals_caught() -> String {
    let status = std::fs::read_to_string("/proc/self/status").unwrap();
    status
        .lines()
        .find(|line| line.starts_with("SigCgt"))
        .unwrap()
        .to_owned()
}

const BROKEN_STORE: &str = "XF_HOST_BROKEN_STORE";

/// Run by the test below, and does nothing by itself.
#[test]
fn child_dies_with_a_trapped_store() {
    let Some(path) = std::env::var_os(BROKEN_STORE) else {
        return;
    };
    let dir = Dir(PathBuf::from(path));
    let signals = signals_caught();
    let (mut store, _) = store_with(&dir, &Tail::default(), OVERGROW);
    let mut snapshot = store.snapshot().unwrap();
    assert_stopped(snapshot.get(&key_of(0)).unwrap_err(), OVERGROW);
    // The host keeps its own signal handlers.
    assert_eq!(signals_caught(), signals);
    std::process::abort();
}

#[test]
fn a_new_process_recovers_the_store() {
    let dir = Dir::new("reborn");
    let status = Command::new(std::env::current_exe().unwrap())
        .args(["--exact", "child_dies_with_a_trapped_store"])
        .env(BROKEN_STORE, &dir.0)
        .status()
        .unwrap();
    assert_eq!(status.signal(), Some(6));

    let log = LogRange {
        trimmed: 0,
        highest: 1001,
    };
    let mut store = Store::open(&dir.store(), log, OPTIONS, Tail::default()).unwrap();
    let durable = store.progress().unwrap().durable;
    assert!(durable > 0);
    let mut model = Model::new();
    for lsn in 1..=1000 {
        let changes = record(lsn);
        update(&mut model, &changes);
        if lsn > durable {
            write(&mut store, lsn, &changes).unwrap();
        }
    }
    check(&mut store.snapshot().unwrap(), &model, &mut Random(3));
}

#[test]
fn scan_peek_matches_next_and_batches_both_directions() {
    let dir = Dir::new("scan-peek");
    let mut store = Store::create(&dir.store(), NO_LOG, CONFIG, OPTIONS, xf::NoOperators).unwrap();
    // Enough pairs to cross the 4 KiB first scan batch boundary.
    let pairs: Vec<(Vec<u8>, Vec<u8>)> = (0..180u32)
        .map(|i| (format!("k-{i:04}").into_bytes(), vec![(i % 251) as u8; 40]))
        .collect();
    for (i, chunk) in pairs.chunks(60).enumerate() {
        let writes: Vec<Write<'_>> = chunk
            .iter()
            .map(|(k, v)| Write::Put { key: k, value: v })
            .collect();
        store.apply((i + 1) as u64, &writes, i == 2).unwrap();
    }
    store.publish().unwrap();

    let mut snap = store.snapshot().unwrap();

    // Empty range: peek stays None.
    let mut empty = snap.scan(b"z", b"z").unwrap();
    assert_eq!(empty.peek().unwrap(), None);
    assert_eq!(empty.peek().unwrap(), None);
    assert_eq!(empty.next().unwrap(), None);

    // Forward: repeated peek, then next, across multiple refills.
    let mut fwd = snap.scan(b"", b"~").unwrap();
    for (k, v) in &pairs {
        let expected = Some((k.as_slice(), v.as_slice()));
        assert_eq!(fwd.peek().unwrap(), expected);
        assert_eq!(fwd.peek().unwrap(), expected);
        assert_eq!(fwd.next().unwrap(), expected);
    }
    assert_eq!(fwd.peek().unwrap(), None);
    assert_eq!(fwd.next().unwrap(), None);

    // Backward: repeated peek, then next, across multiple refills.
    let mut back = snap.scan_back(b"", b"~").unwrap();
    for (k, v) in pairs.iter().rev() {
        let expected = Some((k.as_slice(), v.as_slice()));
        assert_eq!(back.peek().unwrap(), expected);
        assert_eq!(back.next().unwrap(), expected);
    }
    assert_eq!(back.peek().unwrap(), None);

    // Peek followed by next_batch yields the peeked pair first without skipping.
    let mut mixed = snap.scan(b"", b"~").unwrap();
    let first = mixed.peek().unwrap().unwrap();
    assert_eq!(first, (pairs[0].0.as_slice(), pairs[0].1.as_slice()));
    let mut seen = Vec::new();
    loop {
        let batch = mixed.next_batch(512).unwrap();
        if batch.is_empty() {
            break;
        }
        seen.extend(batch.map(|(k, v)| (k.to_vec(), v.to_vec())));
    }
    assert_eq!(seen, pairs);
    assert_eq!(mixed.peek().unwrap(), None);
}

#[test]
fn scan_peek_reports_expired_snapshot() {
    let dir = Dir::new("scan-peek-expired");
    let tight = LocalOptions {
        snapshot_disk_bytes_max: 0,
        snapshot_memory_bytes_max: 0,
        ..OPTIONS
    };
    let mut store = Store::create(&dir.store(), NO_LOG, CONFIG, tight, xf::NoOperators).unwrap();
    store
        .apply(
            1,
            &[Write::Put {
                key: b"k-0000",
                value: b"first",
            }],
            true,
        )
        .unwrap();
    store.publish().unwrap();
    let mut expiring = store.snapshot().unwrap();
    let mut expiring_scan = expiring.scan(b"", b"~").unwrap();
    drop(expiring);
    store
        .apply(
            2,
            &[Write::Put {
                key: b"k-0000",
                value: b"newer",
            }],
            true,
        )
        .unwrap();
    store.publish().unwrap();
    store.apply(3, &[], true).unwrap();
    store.publish().unwrap();
    assert_eq!(expiring_scan.peek().unwrap_err(), Error::SnapshotTooOld);
}

#[test]
fn store_config_round_trips_across_create_open_import_and_env_sizing() {
    let dir = Dir::new("store-config");
    let custom = Config {
        memtable_bytes_max: 32_768,
        cycle_records_max: 64,
        record_bytes_max: 8_192,
        table_bytes_target: 8_192,
        block_bytes_target: 2_048,
        level_1_bytes_max: 32_768,
        level_growth: 4,
        levels: 4,
        first_cycle_from: 0,
    }
    .staggered(7, 48)
    .unwrap();
    let log = LogRange {
        trimmed: 0,
        highest: u64::MAX,
    };

    let mut store = Store::create(&dir.store(), log, custom, OPTIONS, xf::NoOperators).unwrap();
    assert_eq!(store.config(), custom);
    store
        .apply(
            1,
            &[Write::Put {
                key: b"a",
                value: b"1",
            }],
            true,
        )
        .unwrap();
    store.publish().unwrap();

    // Export so we can verify Store::import too.
    let export_dir = dir.0.join("exports");
    std::fs::create_dir_all(&export_dir).unwrap();
    let mut export = store.export().unwrap();
    let root = export.root();
    export.copy_to(&export_dir).unwrap();
    drop(export);
    drop(store);

    // Read config from disk without opening, size a custom Env, and open in one pass.
    let on_disk = Store::read_config(&dir.store()).unwrap();
    assert_eq!(on_disk, custom);
    let env_cfg = xf::EnvConfig::for_store(on_disk, OPTIONS).unwrap();
    let env = xf::Env::new(env_cfg).unwrap();
    let reopened = Store::open_in(&env, &dir.store(), log, OPTIONS, xf::NoOperators).unwrap();
    assert_eq!(reopened.config(), custom);
    // Also works while the store is open and locked.
    assert_eq!(Store::read_config(&dir.store()).unwrap(), custom);
    drop(reopened);
    drop(env);

    let imported_dir = dir.0.join("imported");
    let imported = Store::import(
        &export_dir,
        root,
        &imported_dir,
        log,
        OPTIONS,
        xf::NoOperators,
    )
    .unwrap();
    assert_eq!(imported.config(), custom);
}

#[test]
fn read_config_reports_missing_corrupt_and_old_format() {
    let dir = Dir::new("read-config-errors");
    assert_eq!(
        Store::read_config(&dir.0.join("missing")).unwrap_err(),
        Error::NoManifest
    );
    let empty_dir = dir.0.join("empty");
    std::fs::create_dir_all(&empty_dir).unwrap();
    assert_eq!(
        Store::read_config(&empty_dir).unwrap_err(),
        Error::NoManifest
    );
    let plain_file = dir.0.join("not-a-dir");
    std::fs::write(&plain_file, b"file").unwrap();
    assert_eq!(
        Store::read_config(&plain_file).unwrap_err(),
        Error::NoManifest
    );

    let corrupt_dir = dir.0.join("corrupt");
    std::fs::create_dir_all(&corrupt_dir).unwrap();
    std::fs::write(corrupt_dir.join("manifest"), b"not a manifest").unwrap();
    assert_eq!(
        Store::read_config(&corrupt_dir).unwrap_err(),
        Error::Corrupt
    );
    let old_golden = Path::new(env!("CARGO_MANIFEST_DIR")).join("../disk/golden/XFM7-XFT4/store");
    assert_eq!(Store::read_config(&old_golden).unwrap_err(), Error::Corrupt);
}
