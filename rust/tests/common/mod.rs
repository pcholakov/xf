//! What the tests share: a small store, merge operators, and random writes for a sorted map.
#![allow(dead_code, reason = "each file of tests uses some of these")]

use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::{env, fs, process};

use xf::{Config, LocalOptions, LogRange, Operators, Output, Transaction, Write};

pub const RECORD_BYTES_MAX: usize = 2048;

/// Small, so that a few thousand records go through many compactions.
pub const CONFIG: Config = Config {
    memtable_bytes_max: 8192,
    cycle_records_max: 128,
    record_bytes_max: RECORD_BYTES_MAX as u64,
    table_bytes_target: 4096,
    block_bytes_target: 512,
    level_1_bytes_max: 32_768,
    level_growth: 4,
    levels: 4,
    first_cycle_from: 0,
};

/// Never too little for a snapshot.
pub const OPTIONS: LocalOptions = LocalOptions {
    snapshot_disk_bytes_max: u64::MAX,
    snapshot_memory_bytes_max: u64::MAX,
    cache_bytes_max: 65_536,
    open_files_max: 4,
};

/// The log of a store that may have records up to `lsn`, with nothing trimmed.
pub fn log_to(lsn: u64) -> LogRange {
    LogRange {
        trimmed: 0,
        highest: lsn,
    }
}

/// Keeps the last bytes ever merged, so that a wrong order shows. Rejects empty values, which
/// merges with an empty operand make. Once armed, it panics.
#[derive(Clone, Default)]
pub struct Tail(pub Arc<AtomicBool>);

pub fn tail_of(older: &[u8], newer: &[u8]) -> Vec<u8> {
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
pub struct Dir(pub PathBuf);

impl Dir {
    pub fn new(name: &str) -> Dir {
        let dir = env::temp_dir().join(format!("xf-tests-{}-{name}", process::id()));
        fs::create_dir_all(&dir).unwrap();
        Dir(dir)
    }
}

impl Drop for Dir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

/// SplitMix64.
pub struct Random(pub u64);

impl Random {
    pub fn below(&mut self, limit: u64) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        (z ^ (z >> 31)) % limit
    }
    pub fn bytes(&mut self, limit: u64) -> Vec<u8> {
        (0..self.below(limit))
            .map(|_| self.below(256) as u8)
            .collect()
    }
    /// Few keys, so that writes meet. Some are the start of others.
    pub fn key(&mut self) -> Vec<u8> {
        let key = format!("{:03}", self.below(300)).into_bytes();
        key[..key.len() - usize::from(self.below(8) == 0)].to_vec()
    }
}

pub type Model = BTreeMap<Vec<u8>, Vec<u8>>;

#[derive(Clone)]
pub enum Change {
    Put(Vec<u8>, Vec<u8>),
    Delete(Vec<u8>),
    Merge(Vec<u8>, Vec<u8>),
}

impl Change {
    pub fn random(random: &mut Random) -> Change {
        let key = random.key();
        match random.below(10) {
            0..3 => Change::Put(key, random.bytes(60)),
            3..5 => Change::Delete(key),
            _ => Change::Merge(key, random.bytes(8)),
        }
    }
    pub fn write(&self) -> Write<'_> {
        match self {
            Change::Put(key, value) => Write::Put { key, value },
            Change::Delete(key) => Write::Delete { key },
            Change::Merge(key, operand) => Write::Merge { key, operand },
        }
    }
    pub fn add_to(&self, transaction: &mut Transaction) {
        match self {
            Change::Put(key, value) => transaction.put(key, value),
            Change::Delete(key) => transaction.delete(key),
            Change::Merge(key, operand) => transaction.merge(key, operand),
        }
    }
    pub fn update(&self, model: &mut Model) {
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
