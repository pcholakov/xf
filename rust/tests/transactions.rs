//! Transactions against a sorted map, and against a store that gets the records without them.
#![allow(
    clippy::unwrap_used,
    clippy::cast_possible_truncation,
    reason = "a test fails by panicking"
)]

use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::{env, fs, process};

use xf::{
    Config, Error, LocalOptions, LogRange, Operators, Output, Stop, Store, Transaction, Write,
};

const OPTIONS: LocalOptions = LocalOptions {
    snapshot_disk_bytes_max: u64::MAX,
    snapshot_memory_bytes_max: u64::MAX,
    cache_bytes_max: 65_536,
};
const RECORD_BYTES_MAX: usize = 2048;

/// Small, so that a few thousand records go through many compactions.
const CONFIG: Config = Config {
    memtable_bytes_max: 8192,
    cycle_records_max: 128,
    record_bytes_max: RECORD_BYTES_MAX as u64,
    table_bytes_target: 4096,
    block_bytes_target: 512,
    level_1_bytes_max: 32_768,
    level_growth: 4,
    levels: 4,
};

/// Keeps the last bytes ever merged, so that a wrong order shows. Rejects empty values, which
/// merges with an empty operand make. Once armed, it panics.
#[derive(Clone, Default)]
struct Tail(Arc<AtomicBool>);

fn tail_of(older: &[u8], newer: &[u8]) -> Vec<u8> {
    let joined = [older, newer].concat();
    joined[joined.len().saturating_sub(12)..].to_vec()
}

impl Operators for Tail {
    fn id(&self) -> u64 {
        1
    }
    fn apply(&self, _key: &[u8], value: Option<&[u8]>, operand: &[u8], out: &mut Output<'_>) {
        assert!(!self.0.load(Ordering::SeqCst), "armed");
        out.extend_from_slice(&tail_of(value.unwrap_or_default(), operand));
    }
    fn combine(&self, _key: &[u8], older: &[u8], newer: &[u8], out: &mut Output<'_>) {
        out.extend_from_slice(&tail_of(older, newer));
    }
    fn keep(&self, _key: &[u8], value: &[u8]) -> bool {
        !value.is_empty()
    }
}

/// A directory that is deleted at the end.
struct Dir(PathBuf);

impl Dir {
    fn new(name: &str) -> Dir {
        let dir = env::temp_dir().join(format!("xf-transactions-{}-{name}", process::id()));
        fs::create_dir_all(&dir).unwrap();
        Dir(dir)
    }
    fn create(&self, operators: &Tail) -> Store {
        let path = self.0.join("store");
        Store::create(
            &path,
            LogRange::default(),
            CONFIG,
            OPTIONS,
            operators.clone(),
        )
        .unwrap()
    }
}

impl Drop for Dir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

/// SplitMix64.
struct Random(u64);

impl Random {
    fn below(&mut self, limit: u64) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        (z ^ (z >> 31)) % limit
    }
    fn bytes(&mut self, limit: u64) -> Vec<u8> {
        (0..self.below(limit))
            .map(|_| self.below(256) as u8)
            .collect()
    }
    /// Few keys, so that writes meet. Some are the start of others.
    fn key(&mut self) -> Vec<u8> {
        let key = format!("{:03}", self.below(300)).into_bytes();
        key[..key.len() - usize::from(self.below(8) == 0)].to_vec()
    }
}

type Model = BTreeMap<Vec<u8>, Vec<u8>>;

#[derive(Clone)]
enum Change {
    Put(Vec<u8>, Vec<u8>),
    Delete(Vec<u8>),
    Merge(Vec<u8>, Vec<u8>),
}

impl Change {
    fn random(random: &mut Random) -> Change {
        let key = random.key();
        match random.below(10) {
            0..3 => Change::Put(key, random.bytes(60)),
            3..5 => Change::Delete(key),
            _ => Change::Merge(key, random.bytes(8)),
        }
    }
    fn write(&self) -> Write<'_> {
        match self {
            Change::Put(key, value) => Write::Put { key, value },
            Change::Delete(key) => Write::Delete { key },
            Change::Merge(key, operand) => Write::Merge { key, operand },
        }
    }
    fn add_to(&self, transaction: &mut Transaction) {
        match self {
            Change::Put(key, value) => transaction.put(key, value),
            Change::Delete(key) => transaction.delete(key),
            Change::Merge(key, operand) => transaction.merge(key, operand),
        }
    }
    fn update(&self, model: &mut Model) {
        let (key, value) = match self {
            Change::Put(key, value) => (key, value.clone()),
            Change::Delete(key) => (key, Vec::new()),
            Change::Merge(key, operand) => {
                let old = model.get(key).map_or(&[][..], Vec::as_slice);
                (key, tail_of(old, operand))
            }
        };
        // `Tail` rejects empty values.
        if value.is_empty() {
            model.remove(key);
        } else {
            model.insert(key.clone(), value);
        }
    }
}

fn check(transaction: &mut Transaction, model: &Model, random: &mut Random) {
    let key = random.key();
    let found = transaction.get(&key).unwrap();
    let expected = model.get(&key).map(Vec::as_slice);
    assert_eq!(found.as_deref(), expected);
    assert_eq!(transaction.get_ref(&key).unwrap(), expected);

    if random.below(4) == 0 {
        let (from, to) = match random.below(3) {
            0 => (Vec::new(), vec![0xff]),
            _ => (random.key(), random.key()), // The wrong way around half of the time.
        };
        let mut expected = model.iter().filter(|(key, _)| (&from..&to).contains(key));
        // Often stops early, as callers do.
        let count = [1, 5, usize::MAX][random.below(3) as usize];
        let mut scan = transaction.scan(&from, &to).unwrap();
        for _ in 0..count {
            let expected = expected.next().map(|(k, v)| (k.as_slice(), v.as_slice()));
            assert_eq!(scan.next().unwrap(), expected);
            assert_eq!(scan.current(), expected);
            if expected.is_none() {
                assert_eq!(scan.next().unwrap(), None);
                break;
            }
        }
    }
}

/// Runs the log of `seed` in transactions of up to `records_max` records.
///
/// A second store gets the same records without transactions, and must define the same roots.
fn run(seed: u64, records_max: u64) {
    let dirs = ["one", "other"].map(|name| Dir::new(&format!("{name}-{seed}-{records_max}")));
    let [mut store, mut other] = dirs.each_ref().map(|dir| dir.create(&Tail::default()));
    // What is in the log depends on this one alone.
    let mut log = Random(seed);
    let mut random = Random(seed ^ records_max << 32);
    let mut model = Model::new();
    let mut lsn = 0;
    while lsn < 6000 {
        let mut transaction = store.begin().unwrap();
        let before = model.clone();
        let mut records = Vec::new();
        for _ in 0..1 + random.below(records_max) {
            lsn += 1;
            let changes: Vec<Change> = (0..log.below(8))
                .map(|_| Change::random(&mut log))
                .collect();
            let is_checkpoint = log.below(200) == 0;
            for change in &changes {
                if random.below(4) == 0 {
                    // Nested, so that one place is given up to twice.
                    let point = transaction.save_point();
                    for _ in 0..2 {
                        Change::random(&mut random).add_to(&mut transaction);
                        let inner = transaction.save_point();
                        Change::random(&mut random).add_to(&mut transaction);
                        transaction.roll_back_to(inner);
                        transaction.roll_back_to(point);
                    }
                }
                change.add_to(&mut transaction);
                change.update(&mut model);
                check(&mut transaction, &model, &mut random);
            }
            transaction.end_record(lsn, is_checkpoint).unwrap();
            check(&mut transaction, &model, &mut random);
            records.push((lsn, changes, is_checkpoint));
        }
        if random.below(10) == 0 {
            // Give it up, and make the same writes again without looking.
            transaction = store.begin().unwrap();
            check(&mut transaction, &before, &mut random);
            for (lsn, changes, is_checkpoint) in &records {
                changes.iter().for_each(|c| c.add_to(&mut transaction));
                transaction.end_record(*lsn, *is_checkpoint).unwrap();
            }
        }
        transaction.commit(&mut store).unwrap();
        for (lsn, changes, is_checkpoint) in &records {
            let writes: Vec<Write> = changes.iter().map(Change::write).collect();
            other.apply(*lsn, &writes, *is_checkpoint).unwrap();
        }
        let (a, b) = (store.progress().unwrap(), other.progress().unwrap());
        assert_eq!((a.applied, a.root_lsn, a.root), (lsn, b.root_lsn, b.root));
    }
    let mut transaction = store.begin().unwrap();
    (0..500).for_each(|_| check(&mut transaction, &model, &mut random));
    assert!(store.progress().unwrap().root_lsn > 5000);
}

#[test]
fn reads_agree_with_a_model_and_grouping_does_not_change_roots() {
    for seed in 1..=3 {
        for records_max in [1, 5, 60] {
            run(seed, records_max);
        }
    }
}

#[test]
fn a_record_is_refused_before_later_ones_can_read_it() {
    let dir = Dir::new("refused");
    let mut store = dir.create(&Tail::default());
    let mut transaction = store.begin().unwrap();
    transaction.put(b"a", b"kept");
    assert_eq!(transaction.end_record(0, false), Err(Error::OutOfOrder));
    transaction.end_record(1, false).unwrap();
    assert_eq!(transaction.end_record(1, false), Err(Error::OutOfOrder));

    // The largest record that the store takes, and one with a byte more.
    let header = 9;
    let largest = vec![b'x'; RECORD_BYTES_MAX - header - 1];
    let too_large = vec![b'x'; largest.len() + 1];
    transaction.put(b"b", &largest);
    transaction.end_record(2, false).unwrap();
    transaction.put(b"b", &too_large);
    assert_eq!(transaction.end_record(3, false), Err(Error::RecordTooLarge));
    let found = transaction.get(b"b").unwrap();
    assert_eq!(found.as_deref(), Some(&largest[..]));
    transaction.end_record(3, false).unwrap();
    assert_eq!(transaction.lsn(), 3);
    transaction.commit(&mut store).unwrap();

    let write = Write::Put {
        key: b"b",
        value: &too_large,
    };
    assert_eq!(store.apply(4, &[write], false), Err(Error::RecordTooLarge));
    assert_eq!(store.progress().unwrap().applied, 3);
}

#[test]
fn a_transaction_does_not_commit_over_records_that_it_did_not_see() {
    let dir = Dir::new("outdated");
    let mut store = dir.create(&Tail::default());
    let [mut first, mut second] = [store.begin().unwrap(), store.begin().unwrap()];
    first.put(b"a", b"first");
    first.end_record(1, false).unwrap();
    second.put(b"a", b"second");
    second.end_record(2, false).unwrap();
    first.commit(&mut store).unwrap();
    assert_eq!(second.commit(&mut store), Err(Error::Outdated));
    assert_eq!(store.progress().unwrap().applied, 1);
    let transaction = store.begin().unwrap();
    assert_eq!(
        transaction.get(b"a").unwrap().as_deref(),
        Some(&b"first"[..])
    );
}

#[test]
fn an_operator_that_panics_in_a_transaction_stops_the_store() {
    let dir = Dir::new("panic");
    let operators = Tail::default();
    let mut store = dir.create(&operators);
    let mut transaction = store.begin().unwrap();
    transaction.put(b"a", b"1");
    transaction.merge(b"b", b"2");
    transaction.end_record(1, false).unwrap();
    operators.0.store(true, Ordering::SeqCst);
    let stopped = Error::Stopped(Stop::OperatorPanicked("armed".into()));
    assert_eq!(transaction.get(b"b"), Err(stopped.clone()));
    // Also what the transaction could answer alone.
    assert_eq!(transaction.get(b"a"), Err(stopped.clone()));
    assert_eq!(transaction.commit(&mut store), Err(stopped.clone()));
    assert_eq!(store.publish(), Err(stopped));
}

/// The store closes, or an operator panics, when a scan needs its second batch.
#[test]
fn a_scan_has_no_current_pair_after_it_failed() {
    const KEYS: u64 = 500;
    let key = |n: u64| format!("{n:03}").into_bytes();
    for closes in [true, false] {
        let dir = Dir::new(&format!("current-{closes}"));
        let operators = Tail::default();
        let mut store = dir.create(&operators);
        for n in 0..KEYS {
            let (key, value) = (&key(n), &[n as u8; 30]);
            store
                .apply(n + 1, &[Write::Put { key, value }], false)
                .unwrap();
        }
        // One that is merged, after more than the first batch.
        let mut transaction = store.begin().unwrap();
        transaction.merge(&key(300), b"x");
        let mut scan = transaction.scan(b"", b"a").unwrap();
        let mut held = Some(store);
        let error = (0..)
            .find_map(|n| {
                if n == 1 && closes {
                    held = None;
                }
                operators.0.store(!closes, Ordering::SeqCst);
                let found = scan.next().map(|pair| pair.is_some());
                assert_ne!(found, Ok(false), "the scan must fail");
                found.err()
            })
            .unwrap();
        assert_eq!(scan.current(), None);
        if closes {
            assert_eq!(error, Error::SnapshotTooOld);
        } else {
            assert_eq!(
                error,
                Error::Stopped(Stop::OperatorPanicked("armed".into()))
            );
        }
    }
}

/// As `PartitionStoreTransaction` must be in Restate.
#[test]
fn a_transaction_can_move_and_be_shared_between_threads() {
    fn is_send_and_sync<T: Send + Sync>() {}
    is_send_and_sync::<Transaction>();
}
