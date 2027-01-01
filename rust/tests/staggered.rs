//! Stores that share a disk, whose first cycles [`Config::staggered`] ends at different records.
#![allow(
    clippy::unwrap_used,
    clippy::cast_possible_truncation,
    reason = "a test fails by panicking"
)]

mod common;

use common::{CONFIG, Dir, OPTIONS, log_to};
use xf::{Config, Env, EnvConfig, Error, NoOperators, Root, Store, Write};

const PARTITIONS: u64 = 4;
const CYCLE: u64 = 64;
const RECORDS: u64 = 5 * CYCLE;

/// Room for all stores of a test.
fn env() -> Env {
    let one = EnvConfig::for_store(config(), OPTIONS).unwrap();
    Env::new(EnvConfig {
        memtable_bytes_max: one.memtable_bytes_max * PARTITIONS,
        ..one
    })
    .unwrap()
}

/// Its cycles end by the number of their records.
fn config() -> Config {
    Config {
        memtable_bytes_max: 1 << 20,
        cycle_records_max: CYCLE,
        level_1_bytes_max: 1 << 20,
        ..CONFIG
    }
}

/// The durable roots of a partition that gets `RECORDS` records, and the last one again once the
/// store was closed and opened at every `reopened_every`th record.
fn roots(env: &Env, name: &str, partition: u64, reopened_every: u64) -> Vec<Root> {
    let dir = Dir::new(name);
    let path = dir.0.join("s");
    let config = config().staggered(partition, PARTITIONS).unwrap();
    let log = log_to(RECORDS);
    let mut store = Store::create_in(env, &path, log, config, OPTIONS, NoOperators).unwrap();
    let mut roots = Vec::new();
    let (mut lsn, mut reopened) = (0, 0);
    while lsn < RECORDS {
        lsn += 1;
        let key = (lsn * 7 % 100).to_le_bytes();
        let put = Write::Put {
            key: &key,
            value: b"1",
        };
        store.apply(lsn, &[put], false).unwrap();
        store.publish().unwrap();
        let root = store.export().unwrap().root();
        if root.lsn > 0 && !roots.contains(&root) {
            roots.push(root);
        }
        if lsn % reopened_every == 0 && lsn > reopened {
            reopened = lsn;
            drop(store);
            // No configuration goes in here, so this one has it from the manifest.
            store = Store::open_in(env, &path, log, OPTIONS, NoOperators).unwrap();
            lsn = store.progress().unwrap().applied;
        }
    }
    roots
}

#[test]
fn partitions_flush_at_different_records_and_replicas_at_the_same() {
    let env = env();
    for partition in 0..PARTITIONS {
        let one = roots(&env, &format!("one-{partition}"), partition, u64::MAX);
        let other = roots(&env, &format!("other-{partition}"), partition, 10);
        assert_eq!(one, other);
        let first = CYCLE / PARTITIONS * (partition + 1);
        let ends: Vec<_> = (first..RECORDS).step_by(CYCLE as usize).collect();
        let got: Vec<_> = one.iter().map(|root| root.lsn).collect();
        assert_eq!(got[..ends.len()], ends, "partition {partition}");
    }
}

#[test]
fn a_partition_that_there_is_not_is_refused() {
    let default = Config::default();
    assert_eq!(default.first_cycle_from, 0);
    for (partition, partitions) in [(0, 0), (4, 4), (u64::MAX, 4), (0, (1 << 32) + 1)] {
        let refused = default.staggered(partition, partitions);
        assert_eq!(refused, Err(Error::BadConfig));
    }
    assert_eq!(default.staggered(0, 1), Ok(default));
    assert_eq!(default.staggered(0, 4).unwrap().first_cycle_from, 49_152);
    // Non-power-of-two partition counts must produce distinct first_cycle_from values.
    for n in [3_u64, 24, 48] {
        let mut seen = std::collections::BTreeSet::new();
        for p in 0..n {
            let from = default.staggered(p, n).unwrap().first_cycle_from;
            assert!(
                seen.insert(from),
                "partition {p}/{n} duplicated first_cycle_from {from}"
            );
        }
        assert_eq!(seen.len(), n as usize);
        assert_eq!(default.staggered(n - 1, n).unwrap().first_cycle_from, 0);
    }
    // Nor does a store take a first cycle that would be over before it began.
    let over = Config {
        first_cycle_from: 65_536,
        ..default
    };
    let dir = Dir::new("over");
    let made = Store::create(&dir.0.join("s"), log_to(0), over, OPTIONS, NoOperators);
    assert_eq!(made.err(), Some(Error::BadConfig));
}
