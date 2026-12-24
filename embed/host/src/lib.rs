//! An `xf` store for Rust programs.
//!
//! One thread at a time writes, through [`Store`]. Any thread reads, through a [`Snapshot`] of its
//! own. The merge operators are written in Rust: see [`Operators`]. A caller that must read what it
//! has not applied yet uses a [`Transaction`].
//!
//! A trap in the store, or a panic in an operator, stops the store and everything that came from
//! it. The call that met it returns [`Error::Stopped`], and so does every later one. Other stores
//! go on. Once it is dropped, this process can open its directory again.

mod ffi;
mod group;
mod helper;
mod transaction;

use std::os::fd::{FromRawFd, OwnedFd, RawFd};
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::Path;
use std::sync::{Arc, Mutex, OnceLock, PoisonError};

use ffi::Wait;
pub use group::Group;
use helper::Helper;
pub use transaction::{PairRef, SavePoint, Transaction, TransactionScan};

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
    /// Whether the value stays. One that does not reads as absent.
    fn keep(&self, key: &[u8], value: &[u8]) -> bool;
}

/// Why a store stopped. Drop it, open it again and replay from its root. Never skip a record.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Stop {
    /// An operator panicked, with this message.
    OperatorPanicked(String),
    /// An assertion or another check in the store failed. If several threads met it at once, this
    /// may describe what the others saw of it.
    Trapped(String),
    /// The disk is full. Reads go on. Make room before replaying, or it stops in the same place.
    DiskFull,
    /// The disk did not do what it was asked, and what reached it is unknown. Reads go on.
    DiskFailed(String),
    /// A table is damaged or missing. Opening the store again does not help: it needs a copy of its
    /// root from another machine.
    Damaged(String),
}

/// Why a call failed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Error {
    /// The store takes no more records. After a panic or a trap, it does not answer reads either.
    Stopped(Stop),
    /// Any other refusal: one of the negative `XF_` statuses in `store.blood`.
    Refused(i32),
    /// The store has applied records since the [`Transaction`] began. The store goes on.
    Outdated,
    /// A read that must not wait for the disk would have to. Nothing was lost: the same read may
    /// be tried again with the call that waits.
    WouldBlock,
}

/// The `Error::Refused` for an LSN that is not above the last one.
pub const OUT_OF_ORDER: i32 = -12;
/// The `Error::Refused` for a record that writes more than `Config.record_bytes_max`. Every replica
/// refuses it. Apply one without writes at its LSN instead.
pub const RECORD_TOO_LARGE: i32 = -13;

/// The `Error::Refused` for a read of a snapshot that kept more than `LocalOptions` allows, or
/// whose store is closed.
pub const SNAPSHOT_TOO_OLD: i32 = -15;
/// The `Error::Refused` for a [`Reader`] whose store is closed.
pub const STORE_CLOSED: i32 = -18;

/// Positions in the caller's log: see `LogRange` in `disk/store.blood`.
#[derive(Clone, Copy, Debug, Default)]
pub struct LogRange {
    /// The highest LSN that the log has trimmed, or 0.
    pub trimmed: u64,
    /// The highest LSN that the log has ever held, or 0.
    pub highest: u64,
}

/// `xf.Config`. The fields are explained there.
#[allow(missing_docs, reason = "documented in `config.blood`")]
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
#[allow(missing_docs, reason = "documented in `config.blood`")]
#[derive(Clone, Copy, Debug)]
pub struct LocalOptions {
    pub snapshot_disk_bytes_max: u64,
    pub snapshot_memory_bytes_max: u64,
    pub cache_bytes_max: u64,
}

/// One change to a key: see `xf.Write`.
#[allow(missing_docs, reason = "the names say it all")]
pub enum Write<'a> {
    Put { key: &'a [u8], value: &'a [u8] },
    Delete { key: &'a [u8] },
    Merge { key: &'a [u8], operand: &'a [u8] },
}

/// How far a store is, in LSNs of the log.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Progress {
    /// The last record applied.
    pub applied: u64,
    /// The last record that survives a crash. The log may be trimmed up to it.
    pub durable: u64,
    /// The last record that the newest defined root covers. It may not be published yet.
    pub root_lsn: u64,
    /// The newest defined root. Equal at the same LSN on every replica.
    pub root: [u8; 32],
}

/// What a store shares with its snapshots and scans. The store gets its address as `context`.
struct Shared {
    operators: Box<dyn Operators>,
    /// What `operators` says, asked once.
    id: u64,
    stop: OnceLock<Stop>,
}

/// A store in a directory that it has locked. Dropping it closes it.
pub struct Store {
    raw: u64,
    /// What locks the directory. The store closes it, unless it has stopped for good.
    lock: RawFd,
    shared: Arc<Shared>,
    record_bytes_max: u64,
    /// For the next transaction.
    spare: transaction::Buffer,
    helper: Option<Helper>,
}

/// The state after one record. Reads the same however far the store has gone on.
pub struct Snapshot {
    raw: u64,
    lsn: u64,
    shared: Arc<Shared>,
    buffer: Vec<u8>,
}

/// Takes snapshots of a store from any thread, while another one applies records. It can outlive
/// the store, but only to find that it is closed.
#[derive(Clone)]
pub struct Reader(Arc<HostReader>);

struct HostReader {
    raw: u64,
    /// Held during a call, since only one thread at a time may use `raw`.
    turn: Mutex<()>,
    shared: Arc<Shared>,
}

/// A key and its value.
pub type Pair = (Vec<u8>, Vec<u8>);

/// Goes through a range of keys in batches. It holds its own share of the snapshot.
pub struct Scan {
    raw: u64,
    shared: Arc<Shared>,
    buffer: Vec<u8>,
}

impl Store {
    /// Makes a new store in `path`, whose parent must exist and be durable.
    pub fn create(
        path: &Path,
        log: LogRange,
        config: Config,
        options: LocalOptions,
        operators: impl Operators,
    ) -> Result<Store, Error> {
        let shared = Shared::new(operators);
        let (raw, lock) = ffi::create(&shared, path, log, config, options)?;
        Store::new(raw, lock, shared)
    }

    /// Opens a store at its published root. Replay the records after [`Progress::durable`].
    pub fn open(
        path: &Path,
        log: LogRange,
        options: LocalOptions,
        operators: impl Operators,
    ) -> Result<Store, Error> {
        let shared = Shared::new(operators);
        let (raw, lock) = ffi::open(&shared, path, log, options)?;
        Store::new(raw, lock, shared)
    }

    fn new(raw: u64, lock: RawFd, shared: Arc<Shared>) -> Result<Store, Error> {
        let mut store = Store {
            raw,
            lock,
            shared,
            record_bytes_max: 0,
            spare: transaction::Buffer::default(),
            helper: None,
        };
        store.record_bytes_max = ffi::record_bytes_max(&store.shared, raw)?;
        Ok(store)
    }

    /// Applies the record at `lsn`, and does a share of compaction. The record is not durable yet.
    pub fn apply(&mut self, lsn: u64, writes: &[Write], is_checkpoint: bool) -> Result<(), Error> {
        let mut encoded = Vec::new();
        for write in writes {
            ffi::encode(write, &mut encoded);
        }
        self.apply_encoded(lsn, &encoded, is_checkpoint)
    }

    fn apply_encoded(&mut self, lsn: u64, writes: &[u8], is_checkpoint: bool) -> Result<(), Error> {
        let mut must_wait = false;
        loop {
            if let Some(helper) = &mut self.helper {
                helper.turn(&self.shared, self.raw, must_wait)?;
            }
            match ffi::apply(&self.shared, self.raw, lsn, writes, is_checkpoint) {
                Err(e) if ffi::is_waiting(&e) => must_wait = true,
                result => return result,
            }
        }
    }

    /// Starts a thread that does the store's compaction, makes its tables and publishes its roots
    /// from now on. `apply` then only waits for it if it falls behind. This never changes a root.
    pub fn start_helper(&mut self) -> std::io::Result<()> {
        if self.helper.is_none() {
            self.helper = Some(Helper::start(&self.shared)?);
        }
        Ok(())
    }

    /// Begins a transaction after the last applied record. It holds a snapshot, so it may expire.
    pub fn begin(&mut self) -> Result<Transaction, Error> {
        let snapshot = self.snapshot()?;
        let buffer = std::mem::take(&mut self.spare);
        Ok(Transaction::new(snapshot, self.record_bytes_max, buffer))
    }

    /// Makes the newest defined root durable, if it is not yet. With a helper that happens by
    /// itself, soon after a record is applied, and [`Store::progress`] says when it has.
    pub fn publish(&mut self) -> Result<(), Error> {
        ffi::publish(&self.shared, self.raw)
    }

    /// What was applied, and what is durable.
    pub fn progress(&mut self) -> Result<Progress, Error> {
        ffi::progress(&self.shared, self.raw)
    }

    /// The state after the last applied record.
    pub fn snapshot(&mut self) -> Result<Snapshot, Error> {
        let taken = ffi::snapshot(&self.shared, self.raw)?;
        Ok(Snapshot::new(taken, &self.shared))
    }

    /// Takes snapshots on other threads.
    pub fn reader(&mut self) -> Result<Reader, Error> {
        let raw = ffi::reader(&self.shared, self.raw)?;
        Ok(Reader(Arc::new(HostReader {
            raw,
            turn: Mutex::new(()),
            shared: self.shared.clone(),
        })))
    }
}

impl Reader {
    /// The state after the last applied record. That may be a newer one by the time this returns.
    pub fn snapshot(&self) -> Result<Snapshot, Error> {
        let HostReader { raw, turn, shared } = &*self.0;
        let _turn = turn.lock().unwrap_or_else(PoisonError::into_inner);
        Ok(Snapshot::new(ffi::reader_snapshot(shared, *raw)?, shared))
    }
}

impl Snapshot {
    fn new((raw, lsn): (u64, u64), shared: &Arc<Shared>) -> Snapshot {
        Snapshot {
            raw,
            lsn,
            shared: shared.clone(),
            buffer: Vec::new(),
        }
    }

    /// The last record that the snapshot sees.
    pub fn lsn(&self) -> u64 {
        self.lsn
    }

    /// The value of `key`, if there is one. It may read files.
    pub fn get(&mut self, key: &[u8]) -> Result<Option<Vec<u8>>, Error> {
        ffi::snapshot_get(&self.shared, self.raw, key, Wait::ForDisk, &mut self.buffer)
    }

    /// The same as `get`, but fails with [`Error::WouldBlock`] instead of reading a file.
    pub fn get_in_memory(&mut self, key: &[u8]) -> Result<Option<Vec<u8>>, Error> {
        ffi::snapshot_get(&self.shared, self.raw, key, Wait::Never, &mut self.buffer)
    }

    /// The keys in `from..to`, from the first to the last.
    pub fn scan(&mut self, from: &[u8], to: &[u8]) -> Result<Scan, Error> {
        self.scan_towards(from, to, false)
    }

    /// The keys in `from..to`, from the last to the first.
    pub fn scan_back(&mut self, from: &[u8], to: &[u8]) -> Result<Scan, Error> {
        self.scan_towards(from, to, true)
    }

    /// The last key in `from..to`, and its value.
    pub fn last(&mut self, from: &[u8], to: &[u8]) -> Result<Option<Pair>, Error> {
        // A batch has at least one pair, unless there is none.
        Ok(self.scan_back(from, to)?.next_batch(0)?.into_iter().next())
    }

    fn scan_towards(&mut self, from: &[u8], to: &[u8], is_backward: bool) -> Result<Scan, Error> {
        let raw = ffi::scan(&self.shared, self.raw, from, to, is_backward)?;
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
        let buffer = &mut self.buffer;
        ffi::scan_next(&self.shared, self.raw, bytes_max, Wait::ForDisk, buffer)
    }

    /// The same as `next_batch`, but fails with [`Error::WouldBlock`] instead of reading a file.
    /// The scan then stays where it was, so `next_batch` goes on from there.
    pub fn next_batch_in_memory(&mut self, bytes_max: u64) -> Result<Vec<Pair>, Error> {
        let buffer = &mut self.buffer;
        ffi::scan_next(&self.shared, self.raw, bytes_max, Wait::Never, buffer)
    }
}

impl Drop for Store {
    fn drop(&mut self) {
        // First, because it writes files.
        if let Some(helper) = self.helper.take() {
            helper.stop(&self.shared, self.raw);
        }
        if !ffi::close(&self.shared, self.raw) {
            // The store can now be opened again. Its files are as after a crash, and nobody else
            // writes them: that takes `&mut Store`.
            // SAFETY: `lock` is open, since only `ffi::close` closes it, and nothing uses it now.
            drop(unsafe { OwnedFd::from_raw_fd(self.lock) });
        }
    }
}

impl Drop for HostReader {
    fn drop(&mut self) {
        ffi::reader_release(&self.shared, self.raw);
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
            id: operators.id(),
            operators: Box::new(operators),
            stop: OnceLock::new(),
        })
    }

    /// Runs operators for Rust code, unless the store has stopped. Stops it if one panics.
    fn operate<R>(&self, f: impl FnOnce(&dyn Operators) -> R) -> Result<R, Error> {
        if self.stop.get().is_none()
            && let Some(result) = self.catch(|| f(&*self.operators))
        {
            return Ok(result);
        }
        let stop = self.stop.get().expect("it has stopped");
        Err(Error::Stopped(stop.clone()))
    }

    /// Runs `f`, which calls operators. Returns nothing if it panics, and the store has stopped.
    fn catch<R>(&self, f: impl FnOnce() -> R) -> Option<R> {
        let caught = catch_unwind(AssertUnwindSafe(f));
        caught
            .map_err(|payload| {
                let message = payload
                    .downcast_ref::<&str>()
                    .map(|s| s.to_string())
                    .or_else(|| payload.downcast_ref::<String>().cloned())
                    .unwrap_or_else(|| "(no message)".into());
                let _ = self.stop.set(Stop::OperatorPanicked(message));
            })
            .ok()
    }
}
