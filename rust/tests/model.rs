//! Everything that the crate offers, in a random order, against a sorted map.
//!
//! `cargo test` runs a few seeds. `XF_MODEL_SEEDS=START:COUNT` runs others. A failure names its
//! seed.
#![allow(
    clippy::unwrap_used,
    clippy::cast_possible_truncation,
    reason = "a test fails by panicking"
)]

mod common;

use std::collections::BTreeMap;
use std::panic::{self, AssertUnwindSafe};
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};
use std::thread;
use std::time::{Duration, Instant};

use common::{CONFIG, Change, Dir, Model, RECORD_BYTES_MAX, Random, Tail};
use xf::{Error, LocalOptions, LogRange, PairRef, Progress, Reader, Snapshot, Store, Write};

const STEPS: u64 = 300;

struct Record {
    lsn: u64,
    changes: Vec<Change>,
    is_checkpoint: bool,
}

/// How often each thing happened that the seeds together should not miss.
type Seen = BTreeMap<&'static str, u64>;

/// A store, and what it should hold.
struct World {
    random: Random,
    dir: Dir,
    /// The store's directory. An import goes to another one.
    path: PathBuf,
    /// `None` only within a step.
    store: Option<Store>,
    reader: Reader,
    has_helper: bool,
    /// All records since the beginning, and what they make.
    log: Vec<Record>,
    model: Model,
    durable: u64,
    /// Every root that was ever seen, by its LSN.
    roots: BTreeMap<u64, [u8; 32]>,
    snapshots: Vec<(Snapshot, Model)>,
    seen: Seen,
}

fn options(random: &mut Random) -> LocalOptions {
    // With little room, snapshots expire.
    let limits = [(0, 0), (40_000, 4 << 20), (u64::MAX, u64::MAX)];
    let (disk, memory) = limits[random.below(3) as usize];
    LocalOptions {
        snapshot_disk_bytes_max: disk,
        snapshot_memory_bytes_max: memory,
        cache_bytes_max: random.below(2) * 65_536,
        open_files_max: random.below(4),
    }
}

fn slices<'a>((key, value): (&'a Vec<u8>, &'a Vec<u8>)) -> PairRef<'a> {
    (key, value)
}

fn update(model: &mut Model, changes: &[Change]) {
    changes.iter().for_each(|change| change.update(model));
}

fn apply_to(store: &mut Store, record: &Record) {
    let writes: Vec<Write> = record.changes.iter().map(Change::write).collect();
    let applied = store.apply(record.lsn, &writes, record.is_checkpoint);
    applied.unwrap();
}

/// Reads `snapshot` in every way. Fails only if it has expired.
fn read(
    snapshot: &mut Snapshot,
    model: &Model,
    random: &mut Random,
    seen: &mut Seen,
) -> Result<(), Error> {
    for _ in 0..10 {
        let key = random.key();
        let expected = model.get(&key).map(Vec::as_slice);
        match snapshot.get_in_memory(&key) {
            Err(Error::WouldBlock) => *seen.entry("get would block").or_default() += 1,
            found => assert_eq!(found?, expected),
        }
        assert_eq!(snapshot.get(&key)?, expected);
    }
    let (a, b) = (random.key(), random.key());
    let (from, to) = if a < b { (a, b) } else { (b, a) };
    let mut expected = model.range(from.clone()..to.clone()).map(slices);
    let mut scan = snapshot.scan(&from, &to)?;
    while let Some(pair) = scan.next()? {
        assert_eq!(Some(pair), expected.next());
    }
    assert_eq!(expected.next(), None);

    let mut expected = model.range(from.clone()..to.clone()).map(slices).rev();
    let mut scan = snapshot.scan_back(&from, &to)?;
    let bytes_max = random.below(3000);
    loop {
        let batch = match scan.next_batch_in_memory(bytes_max) {
            Err(Error::WouldBlock) => {
                *seen.entry("scan would block").or_default() += 1;
                scan.next_batch(bytes_max)?
            }
            batch => batch?,
        };
        if batch.is_empty() {
            break;
        }
        batch.for_each(|pair| assert_eq!(Some(pair), expected.next()));
    }
    assert_eq!(expected.next(), None);
    let last = snapshot.last(&from, &to)?;
    let last = last.as_ref().map(|(key, value)| (&key[..], &value[..]));
    assert_eq!(last, model.range(from..to).next_back().map(slices));
    Ok(())
}

impl World {
    fn new(seed: u64) -> World {
        let mut random = Random(seed);
        let dir = Dir::new(&format!("model-{seed}"));
        let path = dir.0.join("store");
        let (log, options) = (LogRange::default(), options(&mut random));
        let mut store = Store::create(&path, log, CONFIG, options, Tail::default()).unwrap();
        let mut world = World {
            random,
            dir,
            path,
            reader: store.reader().unwrap(),
            store: Some(store),
            has_helper: false,
            log: Vec::new(),
            model: Model::new(),
            durable: 0,
            roots: BTreeMap::new(),
            snapshots: Vec::new(),
            seen: Seen::new(),
        };
        world.look(0);
        world
    }

    fn step(&mut self) {
        match self.random.below(100) {
            0..40 => (0..=self.random.below(30)).for_each(|_| self.apply(false)),
            40..55 => self.transact(),
            55..65 => self.scan_beside_the_store(),
            65..73 => self.take_snapshot(),
            73..85 => self.read_an_old_snapshot(),
            85..88 => self.refuse(),
            88..92 => self.wait_for_the_disk(),
            92..94 => self.store().publish().unwrap(),
            94..96 => self.start_helper(),
            96..98 => self.reopen(),
            _ => self.export(),
        }
    }

    fn saw(&mut self, what: &'static str) {
        *self.seen.entry(what).or_default() += 1;
    }

    fn store(&mut self) -> &mut Store {
        self.store.as_mut().unwrap()
    }

    fn lsn(&self) -> u64 {
        self.log.last().map_or(0, |record| record.lsn)
    }

    /// A new record after `lsn`. LSNs may skip some.
    fn record_after(&mut self, lsn: u64) -> Record {
        let random = &mut self.random;
        let changes = (0..random.below(7)).map(|_| match random.below(4) {
            // Large, so that a scan takes several batches.
            0 => Change::Put(random.key(), random.bytes(300)),
            _ => Change::random(random),
        });
        Record {
            changes: changes.collect(),
            lsn: lsn + 1 + random.below(2),
            is_checkpoint: random.below(150) == 0,
        }
    }

    /// Checks what the store says of itself.
    fn look(&mut self, applied: u64) {
        let progress = self.store().progress().unwrap();
        self.check(progress, applied);
    }

    fn check(&mut self, progress: Progress, applied: u64) {
        assert_eq!(progress.applied, applied);
        assert!(self.durable <= progress.durable);
        assert!(progress.durable <= progress.root_lsn);
        assert!(progress.root_lsn <= applied);
        self.durable = progress.durable;
        // The same after a reopen or an import, and with a helper or without.
        let root = self.roots.entry(progress.root_lsn).or_insert(progress.root);
        assert_eq!(*root, progress.root);
    }

    fn apply(&mut self, is_checkpoint: bool) {
        let mut record = self.record_after(self.lsn());
        record.is_checkpoint |= is_checkpoint;
        apply_to(self.store(), &record);
        update(&mut self.model, &record.changes);
        self.log.push(record);
        self.look(self.lsn());
    }

    fn transact(&mut self) {
        let mut transaction = self.store().begin().unwrap();
        let (mut model, mut records) = (self.model.clone(), Vec::new());
        let mut lsn = self.lsn();
        for _ in 0..=self.random.below(8) {
            let point = transaction.save_point();
            Change::random(&mut self.random).add_to(&mut transaction);
            transaction.roll_back_to(point);
            let record = self.record_after(lsn);
            for change in &record.changes {
                change.add_to(&mut transaction);
                change.update(&mut model);
                let key = self.random.key();
                let expected = model.get(&key).map(Vec::as_slice);
                assert_eq!(transaction.get_ref(&key).unwrap(), expected);
            }
            lsn = record.lsn;
            transaction.end_record(lsn, record.is_checkpoint).unwrap();
            records.push(record);
        }
        if self.random.below(5) == 0 {
            self.apply(false);
            assert_eq!(transaction.commit(self.store()), Err(Error::Outdated));
            self.look(self.lsn());
            return;
        }
        let mut after_each = Vec::new();
        let committed = transaction.commit_with(self.store(), |store| {
            after_each.push(store.progress()?);
            Ok(())
        });
        committed.unwrap();
        assert_eq!(after_each.len(), records.len());
        for (progress, record) in after_each.into_iter().zip(&records) {
            self.check(progress, record.lsn);
        }
        self.model = model;
        self.log.extend(records);
    }

    /// Scans a transaction, while the store goes on or is closed.
    fn scan_beside_the_store(&mut self) {
        let mut transaction = self.store().begin().unwrap();
        let mut model = self.model.clone();
        for change in self.record_after(0).changes {
            change.add_to(&mut transaction);
            change.update(&mut model);
        }
        let mut expected = model.iter().map(slices);
        let mut scan = transaction.scan(b"", &[0xff]).unwrap();
        let turn = self.random.below(1 + model.len() as u64);
        for n in 0.. {
            if n == turn {
                match self.random.below(3) {
                    0 => self.store = None,
                    _ => (0..self.random.below(300)).for_each(|_| self.apply(false)),
                }
            }
            match scan.next() {
                Ok(pair) => {
                    let (is_over, expected) = (pair.is_none(), expected.next());
                    assert_eq!(pair, expected);
                    assert_eq!(scan.current(), expected);
                    if is_over {
                        break;
                    }
                }
                Err(e) => {
                    assert_eq!(e, Error::SnapshotTooOld);
                    assert!(n >= turn);
                    assert_eq!(scan.current(), None);
                    self.saw("scan too old");
                    break;
                }
            }
        }
        if self.store.is_none() {
            self.reopen();
        }
    }

    fn take_snapshot(&mut self) {
        let mut snapshot = match self.random.below(2) {
            0 => self.store().snapshot().unwrap(),
            _ => self.reader.snapshot().unwrap(),
        };
        assert_eq!(snapshot.lsn(), self.lsn());
        // It cannot expire before the next record.
        let (random, seen) = (&mut self.random, &mut self.seen);
        read(&mut snapshot, &self.model, random, seen).unwrap();
        self.snapshots.push((snapshot, self.model.clone()));
    }

    fn read_an_old_snapshot(&mut self) {
        if self.snapshots.is_empty() {
            return;
        }
        let at = self.random.below(self.snapshots.len() as u64) as usize;
        let (mut snapshot, model) = self.snapshots.swap_remove(at);
        match read(&mut snapshot, &model, &mut self.random, &mut self.seen) {
            Ok(()) => {
                self.saw("old snapshot");
                self.snapshots.push((snapshot, model));
            }
            Err(e) => {
                assert_eq!(e, Error::SnapshotTooOld);
                assert_eq!(snapshot.get(b"0"), Err(Error::SnapshotTooOld));
                self.saw("snapshot too old");
            }
        }
    }

    /// Nothing changes when a record is refused.
    fn refuse(&mut self) {
        let lsn = self.lsn();
        let value = &vec![0; RECORD_BYTES_MAX];
        let put = Write::Put { key: b"0", value };
        let refused = self.store().apply(lsn + 1, &[put], true);
        assert_eq!(refused, Err(Error::RecordTooLarge));
        let refused = self.store().apply(lsn, &[], true);
        assert_eq!(refused, Err(Error::OutOfOrder));
        self.look(lsn);
    }

    /// The log goes quiet after a checkpoint record, or any other.
    fn wait_for_the_disk(&mut self) {
        let is_checkpoint = self.random.below(2) == 0;
        self.apply(is_checkpoint);
        let lsn = self.lsn();
        let root_lsn = self.store().progress().unwrap().root_lsn;
        assert!(!is_checkpoint || root_lsn == lsn);
        if self.has_helper {
            let start = Instant::now();
            while self.durable < root_lsn {
                assert!(start.elapsed() < Duration::from_secs(60), "no root");
                thread::yield_now();
                self.look(lsn);
            }
            self.saw("published by the helper");
        } else {
            self.store().publish().unwrap();
            self.look(lsn);
        }
        assert_eq!(self.durable, root_lsn);
    }

    fn start_helper(&mut self) {
        self.store().start_helper().unwrap();
        self.has_helper = true;
    }

    fn log_range(&self) -> LogRange {
        LogRange {
            trimmed: self.durable,
            highest: self.lsn(),
        }
    }

    fn reopen(&mut self) {
        // What came from the store may outlive it.
        self.store = None;
        assert_eq!(self.reader.snapshot().err(), Some(Error::StoreClosed));
        for (mut snapshot, _) in std::mem::take(&mut self.snapshots) {
            assert_eq!(snapshot.get(b"0"), Err(Error::SnapshotTooOld));
        }
        let (log, options) = (self.log_range(), options(&mut self.random));
        let store = Store::open(&self.path, log, options, Tail::default()).unwrap();
        self.saw("reopened");
        self.replay(store);
    }

    /// Goes on with `store`, which lacks the end of the log.
    fn replay(&mut self, store: Store) {
        self.store = Some(store);
        self.reader = self.store().reader().unwrap();
        self.has_helper = false;
        if self.random.below(2) == 0 {
            self.start_helper();
        }
        let start = self.store().progress().unwrap().durable;
        self.look(start);
        let log = std::mem::take(&mut self.log);
        for record in log.iter().filter(|record| record.lsn > start) {
            apply_to(self.store(), record);
            self.look(record.lsn);
        }
        self.log = log;
        self.take_snapshot();
    }

    /// Exports a root while the store goes on. Then may go on with a store that is made from it.
    fn export(&mut self) {
        let mut export = self.store().export().unwrap();
        let root = export.root();
        // A checkpoint record can define two roots, so this one may be new.
        assert_eq!(*self.roots.entry(root.lsn).or_insert(root.id), root.id);
        let to = self.dir.0.join("exports");
        thread::scope(|scope| {
            scope.spawn(|| export.copy_to(&to).unwrap());
            (0..self.random.below(200)).for_each(|_| self.apply(false));
        });
        if self.random.below(2) == 0 {
            return;
        }
        self.store = None;
        self.snapshots.clear();
        self.path = self.dir.0.join(format!("import-{}", self.lsn()));
        // The new store may be behind what the old one made durable.
        self.durable = root.lsn;
        let (log, options) = (self.log_range(), options(&mut self.random));
        let store = Store::import(&to, root, &self.path, log, options, Tail::default()).unwrap();
        self.saw("imported");
        self.replay(store);
    }
}

#[test]
fn every_call_agrees_with_a_model() {
    let chosen = std::env::var("XF_MODEL_SEEDS").ok();
    let (start, count): (u64, u64) = chosen.as_ref().map_or((0, 6), |text| {
        let (start, count) = text.split_once(':').expect("START:COUNT");
        (start.parse().unwrap(), count.parse().unwrap())
    });
    assert!(
        count == 0 || start.checked_add(count - 1).is_some(),
        "XF_MODEL_SEEDS overflows u64"
    );
    let workers = thread::available_parallelism()
        .map_or(4, std::num::NonZeroUsize::get)
        .min(usize::try_from(count).unwrap_or(usize::MAX))
        .max(1);
    let next = AtomicU64::new(0);
    let mut seen = Seen::new();
    thread::scope(|scope| {
        let runs: Vec<_> = (0..workers)
            .map(|_| {
                let next = &next;
                scope.spawn(move || -> Result<Seen, u64> {
                    let mut seen = Seen::new();
                    loop {
                        let offset = next.fetch_add(1, Ordering::Relaxed);
                        if offset >= count {
                            return Ok(seen);
                        }
                        let seed = start + offset;
                        let outcome = panic::catch_unwind(AssertUnwindSafe(|| {
                            let mut world = World::new(seed);
                            (0..STEPS).for_each(|_| world.step());
                            world.reopen();
                            world.seen
                        }));
                        let Ok(new) = outcome else {
                            return Err(seed);
                        };
                        new.into_iter()
                            .for_each(|(what, n)| *seen.entry(what).or_default() += n);
                    }
                })
            })
            .collect();
        let mut failed = None;
        for run in runs {
            let Ok(new) = run.join() else {
                panic!("a model worker panicked");
            };
            match new {
                Ok(new) => new
                    .into_iter()
                    .for_each(|(what, n)| *seen.entry(what).or_default() += n),
                Err(seed) => failed = Some(seed),
            }
        }
        if let Some(seed) = failed {
            panic!("seed {seed} failed");
        }
    });
    println!("{seen:?}");
    assert!(chosen.is_some() || seen.len() == 8, "{seen:?}");
}
