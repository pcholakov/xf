//! Transactions against a sorted map, and against a store that gets the records without them.
#![allow(
    clippy::unwrap_used,
    clippy::cast_possible_truncation,
    reason = "a test fails by panicking"
)]

mod common;

use std::sync::atomic::Ordering;
use std::thread;

use common::{CONFIG, Change, Dir, Model, RECORD_BYTES_MAX, Random, Tail};
use xf::{Error, LocalOptions, LogRange, Stop, Store, Transaction, Write};

const OPTIONS: LocalOptions = LocalOptions {
    snapshot_disk_bytes_max: u64::MAX,
    snapshot_memory_bytes_max: u64::MAX,
    cache_bytes_max: 65_536,
    open_files_max: 4,
};

fn create(dir: &Dir, operators: &Tail) -> Store {
    let (path, log) = (dir.0.join("store"), LogRange::default());
    Store::create(&path, log, CONFIG, OPTIONS, operators.clone()).unwrap()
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
    let [mut store, mut other] = dirs.each_ref().map(|dir| create(dir, &Tail::default()));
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
    thread::scope(|scope| {
        for seed in 1..=3 {
            for records_max in [1, 5, 60] {
                scope.spawn(move || run(seed, records_max));
            }
        }
    });
}

#[test]
fn a_record_is_refused_before_later_ones_can_read_it() {
    let dir = Dir::new("refused");
    let mut store = create(&dir, &Tail::default());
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
    let mut store = create(&dir, &Tail::default());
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
    let mut store = create(&dir, &operators);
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
        let mut store = create(&dir, &operators);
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
