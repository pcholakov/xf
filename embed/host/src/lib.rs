//! An `xf` store for Rust programs.
//!
//! One thread at a time writes, through [`Store`]. Any thread reads, through a [`Snapshot`] of its
//! own. The merge operators are written in Rust: see [`Operators`].
//!
//! A trap in the store, or a panic in an operator, stops the store and everything that came from
//! it. The call that met it returns [`Error::Stopped`], and so does every later one. Other stores
//! go on. The files stay locked until the process ends, so this process cannot open them again.

mod ffi;

use std::path::Path;
use std::sync::{Arc, OnceLock};

/// The merge operators and the compaction filter. The laws are in `entry.blood`.
///
/// Every replica must get the same bytes, so a result may depend on nothing but the arguments. The
/// compiler does not check that.
pub trait Operators: Send + Sync + 'static {
    /// Changes with anything that the other functions return.
    fn id(&self) -> u64;
    /// No longer than `value` and `operand` together. The store stops if it is.
    fn apply(&self, key: &[u8], value: Option<&[u8]>, operand: &[u8]) -> Vec<u8>;
    /// No longer than `older` and `newer` together. The store stops if it is.
    fn combine(&self, key: &[u8], older: &[u8], newer: &[u8]) -> Vec<u8>;
    fn keep(&self, key: &[u8], value: &[u8]) -> bool;
}

/// Why a store stopped for good.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Stop {
    /// An operator panicked, with this message.
    OperatorPanicked(String),
    /// An assertion or another check in the store failed. If several threads met it at once, this
    /// may describe what the others saw of it.
    Trapped(String),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Error {
    /// The store must not be used again in this process.
    Stopped(Stop),
    /// Any other refusal: one of the negative `XF_` statuses in `store.blood`.
    Refused(i32),
}

/// Positions in the caller's log: see `LogRange` in `disk/store.blood`.
#[derive(Clone, Copy, Debug, Default)]
pub struct LogRange {
    pub trimmed: u64,
    pub highest: u64,
}

/// `xf.Config`. The fields are explained there.
#[derive(Clone, Copy, Debug)]
pub struct Config {
    pub memtable_bytes_max: u64,
    pub cycle_records_max: u64,
    pub record_bytes_max: u64,
    pub table_bytes_target: u64,
    pub block_bytes_target: u64,
    pub level_1_bytes_max: u64,
    pub level_growth: u64,
    pub levels: u64,
}

/// `xf.LocalOptions`. The fields are explained there.
#[derive(Clone, Copy, Debug)]
pub struct LocalOptions {
    pub snapshot_cycles_max: u64,
    pub cache_bytes_max: u64,
}

pub enum Write<'a> {
    Put { key: &'a [u8], value: &'a [u8] },
    Delete { key: &'a [u8] },
    Merge { key: &'a [u8], operand: &'a [u8] },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Progress {
    pub applied: u64,
    pub durable: u64,
    /// The newest defined root. Equal at the same LSN on every replica.
    pub root_lsn: u64,
    pub root: [u8; 32],
}

/// What a store shares with its snapshots and scans. The store gets its address as `context`.
struct Shared {
    operators: Box<dyn Operators>,
    stop: OnceLock<Stop>,
}

pub struct Store {
    raw: u64,
    shared: Arc<Shared>,
}

/// The state after one record. Reads the same however far the store has gone on.
pub struct Snapshot {
    raw: u64,
    lsn: u64,
    shared: Arc<Shared>,
}

/// A key and its value.
pub type Pair = (Vec<u8>, Vec<u8>);

pub struct Scan {
    raw: u64,
    shared: Arc<Shared>,
    buffer: Vec<u8>,
}

impl Store {
    pub fn create(
        path: &Path,
        log: LogRange,
        config: Config,
        options: LocalOptions,
        operators: impl Operators,
    ) -> Result<Store, Error> {
        let shared = Shared::new(operators);
        let raw = ffi::create(&shared, path, log, config, options)?;
        Ok(Store { raw, shared })
    }

    pub fn open(
        path: &Path,
        log: LogRange,
        options: LocalOptions,
        operators: impl Operators,
    ) -> Result<Store, Error> {
        let shared = Shared::new(operators);
        let raw = ffi::open(&shared, path, log, options)?;
        Ok(Store { raw, shared })
    }

    pub fn apply(&mut self, lsn: u64, writes: &[Write], is_checkpoint: bool) -> Result<(), Error> {
        ffi::apply(&self.shared, self.raw, lsn, writes, is_checkpoint)
    }

    pub fn publish(&mut self) -> Result<(), Error> {
        ffi::publish(&self.shared, self.raw)
    }

    pub fn progress(&mut self) -> Result<Progress, Error> {
        ffi::progress(&self.shared, self.raw)
    }

    pub fn snapshot(&mut self) -> Result<Snapshot, Error> {
        let (raw, lsn) = ffi::snapshot(&self.shared, self.raw)?;
        Ok(Snapshot {
            raw,
            lsn,
            shared: self.shared.clone(),
        })
    }
}

impl Snapshot {
    pub fn lsn(&self) -> u64 {
        self.lsn
    }

    pub fn get(&mut self, key: &[u8]) -> Result<Option<Vec<u8>>, Error> {
        ffi::snapshot_get(&self.shared, self.raw, key)
    }

    pub fn scan(&mut self, from: &[u8], to: &[u8]) -> Result<Scan, Error> {
        let raw = ffi::scan(&self.shared, self.raw, from, to)?;
        Ok(Scan {
            raw,
            shared: self.shared.clone(),
            buffer: Vec::new(),
        })
    }
}

impl Scan {
    /// The next pairs, about `bytes_max` bytes of them, or none at the end.
    pub fn next_batch(&mut self, bytes_max: u64) -> Result<Vec<Pair>, Error> {
        ffi::scan_next(&self.shared, self.raw, bytes_max, &mut self.buffer)
    }
}

impl Drop for Store {
    fn drop(&mut self) {
        ffi::close(&self.shared, self.raw);
    }
}

impl Drop for Snapshot {
    fn drop(&mut self) {
        ffi::snapshot_release(&self.shared, self.raw);
    }
}

impl Drop for Scan {
    fn drop(&mut self) {
        ffi::scan_close(&self.shared, self.raw);
    }
}

impl Shared {
    fn new(operators: impl Operators) -> Arc<Shared> {
        Arc::new(Shared {
            operators: Box::new(operators),
            stop: OnceLock::new(),
        })
    }
}
