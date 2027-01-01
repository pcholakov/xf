//! Whether both engines give the same answers. If they do, their times are for the same work.

use std::path::PathBuf;
use std::{env, fs, process};

use crate::engine::{Digest, Engine};
use crate::script::{Kind, session};
use crate::workload::{Random, Record, Shape, Workload};
use crate::{gauge, group, rocks, xf};

/// A directory that goes away with the test.
struct Scratch(PathBuf);

impl Scratch {
    fn new(name: &str) -> Scratch {
        let dir = env::temp_dir().join(format!("xf-compare-{name}-{}", process::id()));
        fs::create_dir(&dir).expect("a new directory");
        Scratch(dir)
    }

    fn engines(&self) -> (xf::Xf, rocks::Rocks) {
        let options = xf::options(4);
        let env = xf::env_for([(xf::CONFIG, options)], 1 << 20, false).expect("is valid");
        let xf =
            xf::Xf::create(&env, &self.0.join("xf"), xf::CONFIG, options, true, 0).expect("opens");
        (xf, self.rocks(rocks::Layout::Shared))
    }

    /// A store that reserves no memory for its memtables.
    fn sharing(&self) -> xf::Xf {
        let options = xf::options(4);
        let env = xf::env_for([(xf::CONFIG, options)], 1 << 20, true).expect("is valid");
        let xf = xf::Xf::create(&env, &self.0.join("sharing"), xf::CONFIG, options, true, 0)
            .expect("opens");
        let stats = env.stats().expect("answers");
        assert_eq!((stats.stores_open, stats.reserved_memtable_bytes), (1, 0));
        xf
    }

    /// The second of two partitions, which share a database unless it is split.
    fn rocks(&self, layout: rocks::Layout) -> rocks::Rocks {
        let settings = rocks::Settings {
            partitions: 2,
            memory_bytes: 64 << 20,
            memtable_bytes: 32 << 20,
            is_compressed: true,
            layout,
        };
        let dir = self.0.join(format!("rocksdb-{layout:?}"));
        let shared = rocks::Shared::create(&dir, &settings).expect("opens");
        rocks::Rocks::new(shared, 1)
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

/// Runs the workload in transactions of `batch` records. Returns what was read, then the contents.
fn digests(engine: &mut impl Engine, batch: usize) -> (Digest, Digest) {
    let shape = Shape {
        active: 16,
        retained: 300,
        objects: 200,
        random: 50,
        tenants: 7,
        burst: 0,
    };
    let mut workload = Workload::new(session(true), shape, 7);
    let (mut read, mut contents) = (Digest::default(), Digest::default());
    let mut record = Record::default();
    for _ in 0..40_000 / batch {
        engine.begin().expect("begins");
        for _ in 0..batch {
            workload.next(&mut record);
            for action in &record.actions {
                let (key, value) = (record.key(action), record.value(action));
                engine.turn_to(action.is_of_object.then_some(record.object));
                match action.kind {
                    Kind::Get => engine.get(key, &mut read).expect("reads"),
                    Kind::Scan => engine.scan(key, &mut read).expect("reads"),
                    kind => engine.write(kind, key, value),
                }
            }
            engine.end_record();
        }
        engine.commit().expect("commits");
    }
    engine.settle().expect("settles");
    engine.begin().expect("begins");
    engine.scan(&[], &mut contents).expect("reads");
    (read, contents)
}

#[test]
fn the_workload_reads_the_same_from_every_engine_and_in_any_batches() {
    let mut seen = Vec::new();
    for batch in [1, 50] {
        let scratch = Scratch::new(&format!("workload-{batch}"));
        let (mut xf, mut rocks) = scratch.engines();
        seen.push(digests(&mut xf, batch));
        seen.push(digests(&mut rocks, batch));
        seen.push(digests(&mut scratch.rocks(rocks::Layout::Split), batch));
        seen.push(digests(&mut scratch.sharing(), batch));
        for (tenants, skew, is_shared) in
            [(1, 0, false), (7, 0, false), (7, 80, false), (7, 80, true)]
        {
            let settings = group::Settings {
                tenants,
                skew,
                is_scaled: true,
                table_bytes_min: 256 << 10,
            };
            let options = xf::options(group::OPEN_FILES_MAX);
            let configs = settings.configs();
            let stores = configs.len() as u64;
            let limits = configs.into_iter().map(|config| (config, options));
            let env = xf::env_for(limits, 1 << 20, is_shared).expect("is valid");
            let dir = scratch
                .0
                .join(format!("group-{tenants}-{skew}-{is_shared}"));
            let mut group = group::Group::create(&env, &dir, settings).expect("opens");
            assert_eq!(env.stats().expect("answers").stores_open, stores);
            seen.push(digests(&mut group, batch));
        }
    }
    assert!(seen[0].0.found > 0 && seen[0].0.missing > 0 && seen[0].1.found > 0);
    assert!(seen.iter().all(|digests| *digests == seen[0]), "{seen:?}");
}

/// The workload never reads a statistic, or a key that it merged into in the same transaction.
#[test]
fn a_transaction_reads_its_own_writes_as_in_rocksdb() {
    let scratch = Scratch::new("own-writes");
    let (mut xf, mut rocks) = scratch.engines();
    let mut random = Random::new(3);
    for transaction in 0..3000 {
        xf.begin().expect("begins");
        rocks.begin().expect("begins");
        for _ in 0..random.below(30) {
            let key = format!("zR-long-enough-to-have-a-prefix-{:02}", random.below(40));
            let key = &key.as_bytes()[..key.len() - usize::from(random.below(9) == 0)];
            // Counts add up to zero often.
            let count = random.below(3) as i64 - 1;
            let entry = [&[0, random.below(2) as u8][..], &count.to_be_bytes()].concat();
            let operand = gauge::sorted(&entry);
            let (mut a, mut b) = (Digest::default(), Digest::default());
            match random.below(8) {
                0..=2 => {
                    xf.get(key, &mut a).expect("reads");
                    rocks.get(key, &mut b).expect("reads");
                }
                3 => {
                    // Both of prefixes that the filters know, and of shorter ones.
                    let prefix = &key[..[2, 19, 20, 25, key.len() - 1][random.below(5) as usize]];
                    xf.scan(prefix, &mut a).expect("reads");
                    rocks.scan(prefix, &mut b).expect("reads");
                }
                n => {
                    let kind = [Kind::Put, Kind::Delete, Kind::Merge, Kind::Merge][n as usize - 4];
                    let value = if kind == Kind::Delete {
                        &[][..]
                    } else {
                        &operand
                    };
                    xf.write(kind, key, value);
                    rocks.write(kind, key, value);
                }
            }
            assert_eq!(a, b, "in transaction {transaction}, key {key:?}");
            if random.below(3) == 0 {
                xf.end_record();
                rocks.end_record();
            }
        }
        xf.end_record();
        rocks.end_record();
        xf.commit().expect("commits");
        rocks.commit().expect("commits");
    }
}

#[test]
fn joining_tallies_keeps_the_overall_slowest_transactions() {
    use std::time::Duration;

    let mut first = crate::Tally::default();
    let mut second = crate::Tally::default();
    // Interleaved durations so the joined top SLOWEST must retain entries from both partitions.
    for i in 0..crate::SLOWEST {
        let base = (crate::SLOWEST - i) as u64 * 2;
        first
            .slowest
            .push((Duration::from_secs(1), Duration::from_millis(base)));
        second
            .slowest
            .push((Duration::from_secs(2), Duration::from_millis(base + 1)));
    }
    first.join(second);
    assert_eq!(first.slowest.len(), crate::SLOWEST);
    let top = (crate::SLOWEST as u64) * 2 + 1;
    assert_eq!(first.slowest[0].1, Duration::from_millis(top));
    assert_eq!(
        first.slowest[crate::SLOWEST - 1].1,
        Duration::from_millis(top - crate::SLOWEST as u64 + 1)
    );
    assert!(
        first
            .slowest
            .iter()
            .any(|(at, _)| *at == Duration::from_secs(1))
    );
    assert!(
        first
            .slowest
            .iter()
            .any(|(at, _)| *at == Duration::from_secs(2))
    );
    assert!(first.slowest.windows(2).all(|w| w[0].1 >= w[1].1));
}

#[test]
fn stagger_cycles_option_parses() {
    let args = |extra: &[&str]| {
        ["xf", "/tmp/dir"]
            .into_iter()
            .chain(extra.iter().copied())
            .map(String::from)
            .collect::<Vec<_>>()
    };
    let default = crate::options(&args(&[])).expect("default options");
    assert!(!default.stagger_cycles);
    let staggered = crate::options(&args(&["stagger_cycles=1"])).expect("stagger_cycles=1");
    assert!(staggered.stagger_cycles);
    let off = crate::options(&args(&["stagger_cycles=0"])).expect("stagger_cycles=0");
    assert!(!off.stagger_cycles);
}
