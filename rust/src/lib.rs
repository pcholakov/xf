//! A deterministic, ordered key-value store that runs under a log of the caller.
//!
//! One thread at a time writes, through [`Store`]. Any thread reads, through a [`Snapshot`] of its
//! own, or one key at a time through a [`Reader`]. The merge operators are written in Rust: see
//! [`Operators`]. A caller that must read what it has not applied yet uses a [`Transaction`].
//!
//! A trap in the store, or a panic in an operator, stops the store and everything that came from
//! it. The call that met it returns [`Error::Stopped`], and so does every later one. Other stores
//! go on. Once it is dropped, this process can open its directory again; a trap during `create`,
//! `open`, or `import` before a store handle is returned leaves the directory locked until the
//! process exits.
//!
//! In a shared [`Env`], a stopped store never holds up another one. What it reserved there is free
//! once it is dropped.
//!
//! The store itself is written in Blood, and `docs/DESIGN.md` in its repository describes it. Reads
//! lend memory of the store instead of copying it, so they cost little more than from Blood.
//!
//! # Example
//!
#![doc = "```"]
#![doc = include_str!("../examples/words.rs")]
#![doc = "```"]

mod env;
mod error;
mod export;
mod ffi;
mod helper;
mod operators;
mod reader;
mod scan;
mod transaction;

use std::any::Any;
use std::os::fd::{FromRawFd, OwnedFd, RawFd};
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::Path;
use std::sync::{Arc, Mutex, OnceLock, PoisonError};

pub use env::{Env, EnvConfig, EnvStats};
pub use error::{Error, Stop};
pub use export::{Export, ExportCount, Root, exports_in};
use ffi::{Mode, Wait};
use helper::Helper;
pub use operators::{NoOperators, Operators, Output};
pub use reader::Reader;
pub use scan::{Batch, PairRef, Scan};
pub use transaction::{SavePoint, Transaction, TransactionScan};

/// Positions in the caller's log: see `LogRange` in `disk/store.blood`.
#[derive(Clone, Copy, Debug, Default)]
pub struct LogRange {
    /// The highest LSN that the log has trimmed, or 0.
    pub trimmed: u64,
    /// The highest LSN that the log has ever held, or 0.
    pub highest: u64,
}

/// Everything that decides which bytes are stored. Every replica must use the same values. They are
/// fixed when a store is created.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Config {
    /// A cycle ends once its records have written this many bytes, where each write counts for its
    /// key, its value and 26 more. At most 512 MiB.
    pub memtable_bytes_max: u64,
    /// A cycle ends once it has this many records.
    pub cycle_records_max: u64,
    /// The most bytes that one record may write, where each write counts for its key, its value and
    /// 9 more.
    pub record_bytes_max: u64,
    /// The size at which compaction cuts its output.
    pub table_bytes_target: u64,
    /// The most bytes of a block in memory, unless a single entry needs more and then has a block
    /// of its own. A read fetches and checks one block at a time.
    pub block_bytes_target: u64,
    /// The most bytes that level 1 holds at the end of a cycle.
    pub level_1_bytes_max: u64,
    /// Each level may hold this many times more than the one above it.
    pub level_growth: u64,
    /// How many levels there are. The deepest has no limit, so the others must be sized for the
    /// data.
    pub levels: u64,
    /// How far the first cycle is before its first record, in steps of 1/65,536 of a cycle. So it
    /// ends early, and every later one is whole. Zero for a store that is alone on its disk. With
    /// more, let [`Config::staggered`] choose it.
    pub first_cycle_from: u64,
}

impl Config {
    /// The same configuration for the store of `partition`, which is one of `partitions`, counted
    /// from zero. Use it whenever stores share a disk:
    ///
    /// ```
    /// # fn main() -> Result<(), xf::Error> {
    /// let config = xf::Config::default().staggered(7, 48)?;
    /// # assert_eq!(config.memtable_bytes_max, xf::Config::default().memtable_bytes_max);
    /// # Ok(())
    /// # }
    /// ```
    ///
    /// Stores that get records at the same rate would all end their cycles at the same time, and
    /// then all write at once. With `n` partitions, the first cycle of partition `p` now ends
    /// after `p + 1` parts in `n` of a cycle. All later ones are whole. So while the rates stay
    /// equal, the ends stay spread over one cycle. A store needs no more memory for it, and a
    /// cycle no more work.
    ///
    /// Every replica of a partition must pass the same numbers. So `partitions` is how many there
    /// are in all, and not how many this host has. Fails with [`Error::BadConfig`] if `partition`
    /// is not below `partitions`, or if there are more than 2^32.
    pub fn staggered(self, partition: u64, partitions: u64) -> Result<Config, Error> {
        ffi::config_staggered(self, partition, partitions)
    }
}

/// Settings of one machine. They never change which bytes are stored, so replicas may differ.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LocalOptions {
    /// The most that all snapshots together may keep on disk, and nothing else needs. The oldest
    /// ones expire when a cycle ends with more.
    pub snapshot_disk_bytes_max: u64,
    /// The same for memory. The writes of a cycle that a snapshot keeps in memory take at least
    /// 2 MiB, however few they are.
    pub snapshot_memory_bytes_max: u64,
    /// The memory for blocks that reads may need again. Zero keeps none. A store in a shared
    /// [`Env`] uses the environment's cache budget instead.
    pub cache_bytes_max: u64,
    /// The most files of tables that stay open while nobody reads them. Zero keeps none.
    pub open_files_max: u64,
}

impl Default for Config {
    /// Default configuration: 32 MiB memtable, 8 MiB tables, and five levels, sized for stores up
    /// to roughly 300 GiB.
    ///
    /// Another version of this crate may return other values, and replicas need equal ones. So
    /// agree on them when a store is created, for example through the log.
    fn default() -> Config {
        ffi::defaults().0
    }
}

impl Default for LocalOptions {
    /// What goes with [`Config::default`]: 32 GiB on disk and 256 MiB of memory for all snapshots,
    /// and 64 MiB of cache.
    fn default() -> LocalOptions {
        ffi::defaults().1
    }
}

/// One change to a key: see `xf.Write`.
#[allow(missing_docs, reason = "the names say it all")]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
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
    /// The store's place in its shared environment, if it has one. Set before it does any work.
    tenancy: OnceLock<env::Tenancy>,
}

/// A store in a directory that it has locked. Dropping it closes it.
pub struct Store {
    raw: u64,
    /// What locks the directory. The store closes it, unless it has stopped for good.
    lock: RawFd,
    shared: Arc<Shared>,
    config: Config,
    /// For the next transaction.
    spare: transaction::Buffer,
    /// For the next record that `apply` gets. Empty, and kept for its memory.
    encoded: Vec<u8>,
    /// Two calls may not use the store at the same moment. Only `memtable_bytes` can be called from
    /// several threads, so it takes this lock.
    asking: Mutex<()>,
    helper: Option<Helper>,
    /// The shared environment, when this store has one.
    env: Option<Env>,
    /// This store's name in `env`.
    store_id: u64,
}

/// The state after one record. Reads the same however far the store has gone on.
pub struct Snapshot {
    raw: Mutex<u64>,
    lsn: u64,
    shared: Arc<Shared>,
}

/// A key and its value.
pub type Pair = (Vec<u8>, Vec<u8>);

/// A buffer that grew beyond this is not kept.
const BUFFER_KEPT_BYTES: usize = 1 << 20;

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
        let (raw, lock, _) = ffi::create(0, &shared, path, log, config, options)?;
        Store::new(raw, lock, shared, None, 0)
    }

    /// Makes a new store in `path`, in the memory of `env`. Its parent must exist and be durable.
    ///
    /// Without room in `env`, this fails with [`Error::MemoryFull`] and makes nothing. But if the
    /// room goes while it makes a new directory, that stays with only a lock file in it (reusing
    /// an unfinished import directory keeps its unfinished marker too). The next `create`,
    /// `create_in`, `import` or `import_in` there clears it away.
    ///
    /// Stores that share `env` mostly share a disk too. Pass a `config` from [`Config::staggered`],
    /// so that they do not all write at once.
    pub fn create_in(
        env: impl Into<Env>,
        path: &Path,
        log: LogRange,
        config: Config,
        options: LocalOptions,
        operators: impl Operators,
    ) -> Result<Store, Error> {
        let env = env.into();
        let shared = Shared::new(operators);
        let (raw, lock, store_id) =
            env.start(|env| ffi::create(env, &shared, path, log, config, options))?;
        Store::new(raw, lock, shared, Some(env), store_id)
    }

    /// Opens a store at its published root. Replay the records after [`Progress::durable`].
    pub fn open(
        path: &Path,
        log: LogRange,
        options: LocalOptions,
        operators: impl Operators,
    ) -> Result<Store, Error> {
        let shared = Shared::new(operators);
        let (raw, lock, _) = ffi::open(0, &shared, path, log, options)?;
        Store::new(raw, lock, shared, None, 0)
    }

    /// Opens a store at its published root, in the memory of `env`.
    pub fn open_in(
        env: impl Into<Env>,
        path: &Path,
        log: LogRange,
        options: LocalOptions,
        operators: impl Operators,
    ) -> Result<Store, Error> {
        let env = env.into();
        let shared = Shared::new(operators);
        let (raw, lock, store_id) = env.start(|env| ffi::open(env, &shared, path, log, options))?;
        Store::new(raw, lock, shared, Some(env), store_id)
    }

    /// Makes a store in `path` from the export of `root` in the directory `from`: see
    /// [`Store::export`]. Then replay the records after [`Progress::durable`].
    ///
    /// Every byte is checked against `root`. So if that comes from a trusted source, such as
    /// another replica, the export need not be trusted. `path` is as for [`Store::create`].
    ///
    /// After a failure or a crash, call [`Store::open`]. If that finds no manifest, call this
    /// again.
    pub fn import(
        from: &Path,
        root: Root,
        path: &Path,
        log: LogRange,
        options: LocalOptions,
        operators: impl Operators,
    ) -> Result<Store, Error> {
        let shared = Shared::new(operators);
        let (raw, lock, _) = ffi::import(0, &shared, from, root, path, log, options)?;
        Store::new(raw, lock, shared, None, 0)
    }

    /// Makes a store in `path` from an export, in the memory of `env`.
    pub fn import_in(
        env: impl Into<Env>,
        from: &Path,
        root: Root,
        path: &Path,
        log: LogRange,
        options: LocalOptions,
        operators: impl Operators,
    ) -> Result<Store, Error> {
        let env = env.into();
        let shared = Shared::new(operators);
        let (raw, lock, store_id) =
            env.start(|env| ffi::import(env, &shared, from, root, path, log, options))?;
        Store::new(raw, lock, shared, Some(env), store_id)
    }

    fn new(
        raw: u64,
        lock: RawFd,
        shared: Arc<Shared>,
        env: Option<Env>,
        store_id: u64,
    ) -> Result<Store, Error> {
        if let Some(env) = &env {
            let _ = shared.tenancy.set(env.tenancy(store_id));
        }
        let mut store = Store {
            raw,
            lock,
            shared,
            config: Config {
                memtable_bytes_max: 0,
                cycle_records_max: 0,
                record_bytes_max: 0,
                table_bytes_target: 0,
                block_bytes_target: 0,
                level_1_bytes_max: 0,
                level_growth: 0,
                levels: 0,
                first_cycle_from: 0,
            },
            spare: transaction::Buffer::default(),
            encoded: Vec::new(),
            asking: Mutex::new(()),
            helper: None,
            env,
            store_id,
        };
        store.config = ffi::store_config(&store.shared, raw)?;
        Ok(store)
    }

    /// The configuration that the store was created with.
    ///
    /// Useful after [`Store::open`] or [`Store::import`] when inspecting limits or sizing an
    /// [`Env`] with [`EnvConfig::for_store`].
    pub fn config(&self) -> Config {
        self.config
    }

    /// Reads the verified [`Config`] from the manifest in `path` without locking or opening the
    /// store.
    ///
    /// Useful before [`Store::open_in`] when sizing a custom [`Env`] with
    /// [`EnvConfig::for_store`]. Fails with [`Error::NoManifest`] if `path` has no manifest,
    /// [`Error::Corrupt`] if the manifest is damaged or of another format, [`Error::Io`] on a
    /// disk read error, or [`Error::BadPath`] if `path` is not UTF-8.
    pub fn read_config(path: &Path) -> Result<Config, Error> {
        ffi::read_config(path)
    }

    /// Applies the record at `lsn`, and does a share of compaction. The record is not durable yet.
    ///
    /// LSNs rise, but may skip numbers. `is_checkpoint` ends the cycle, so that a root covers just
    /// this record. It changes what is stored, so every replica must pass the same.
    ///
    /// In a shared [`Env`], this can fail with [`Error::MemoryFull`]. Then apply the same record
    /// again once there is room: see [`EnvConfig::metadata_bytes_max`] and
    /// [`EnvConfig::shared_memtables`].
    pub fn apply(&mut self, lsn: u64, writes: &[Write], is_checkpoint: bool) -> Result<(), Error> {
        self.with_encoded(lsn, writes, |store, encoded| {
            store.apply_encoded(lsn, encoded, Mode::of(is_checkpoint))
        })
    }

    /// Applies a checkpoint record, but leaves the tables of its root to the helper. So the call
    /// does not wait for the disk to take the cycle's writes.
    ///
    /// This is the same record as [`Store::apply`] with `is_checkpoint`, and gives the same root.
    /// Replicas must agree on which records end a cycle, but each may choose either call for one.
    ///
    /// With a helper, the root becomes durable without another record, but not without another
    /// call. If no more records come, call [`Store::progress`] until [`Progress::durable`] has
    /// reached `lsn`. It takes at least two calls: one after the helper has made the tables, and
    /// one after it has published the root.
    ///
    /// The cycle's compaction still has to be over, as before every end of a cycle. The helper is
    /// usually done with it long before. If not, as when cycles end in quick succession, this waits
    /// for the helper, and [`Store::try_seal`] does not.
    ///
    /// Without a helper, this is [`Store::apply`] with `is_checkpoint`, since nobody else would
    /// make the tables. [`Store::progress`] then only says how far the store got, however often it
    /// is called. Call [`Store::publish`] to make the root durable.
    pub fn seal(&mut self, lsn: u64, writes: &[Write]) -> Result<(), Error> {
        let mode = if self.helper.is_some() {
            Mode::Seal
        } else {
            Mode::Checkpoint
        };
        self.with_encoded(lsn, writes, |store, encoded| {
            store.apply_encoded(lsn, encoded, mode)
        })
    }

    /// Applies the record at `lsn`, but only if that takes no wait for the helper and no call to
    /// the disk. Returns whether it did.
    ///
    /// `Ok(false)` means that the record is not applied: [`Progress::applied`] and all keys and
    /// values are as before. Try the same record again later, or pass it to [`Store::apply`], which
    /// may wait. With a helper that goes on, trying again is enough.
    ///
    /// Whatever it returns, this first takes back what the helper has finished and gives it what
    /// comes next, as [`Store::progress`] does. So even with `Ok(false)`, the newest root and
    /// [`Progress::durable`] can have moved on, for records that were applied before. Snapshots can
    /// have expired too, if they keep more than their budgets allow.
    ///
    /// It asks the store itself, so it works the same after [`Store::open`] and [`Store::import`],
    /// whatever `Config` the store has. With a helper that keeps up, it takes nearly every record.
    /// Without one, it declines while the store has tables to make, which is most of the time.
    ///
    /// It fails as `apply` does. [`Error::MemoryFull`] means that `apply` would be refused as well.
    /// If the memory is in the last cycle's writes, this returns `false`, since `apply` can wait
    /// for these to be in tables.
    pub fn try_apply(&mut self, lsn: u64, writes: &[Write]) -> Result<bool, Error> {
        self.try_as(lsn, writes, Mode::Try)
    }

    /// Applies the record of [`Store::seal`], but only on the terms of [`Store::try_apply`]: with
    /// no wait for the helper, and no call to the disk. Returns whether it did.
    ///
    /// `Ok(false)` means that the record is not applied, and the cycle goes on. That is so while
    /// the helper still has tables of the cycle before to write, to compact or to publish. `seal`
    /// would wait for these. With a helper that goes on, calling [`Store::progress`] and this again
    /// is enough. The record that goes in gives the same root as `seal` and as [`Store::apply`]
    /// with `is_checkpoint`.
    ///
    /// After `Ok(true)`, the helper has the tables to make, and the root becomes durable as after
    /// `seal`: call [`Store::progress`] until [`Progress::durable`] has reached `lsn`.
    ///
    /// Start the helper first. Without one, nobody else does the work that this would wait for, so
    /// it can decline for good. It can also return `Ok(true)`, and then [`Store::progress`] alone
    /// never makes the seal durable, and nor does [`Store::publish`], since the root has no tables
    /// yet: only later records do. Without a helper, use `seal`, which is then a checkpoint, and
    /// then `publish`.
    ///
    /// It fails as `try_apply` does.
    pub fn try_seal(&mut self, lsn: u64, writes: &[Write]) -> Result<bool, Error> {
        self.try_as(lsn, writes, Mode::TrySeal)
    }

    /// Applies a record in one of the modes that decline instead of waiting.
    fn try_as(&mut self, lsn: u64, writes: &[Write], mode: Mode) -> Result<bool, Error> {
        // Otherwise a record could be declined for work that is done.
        self.turn(false)?;
        let applied = self.with_encoded(lsn, writes, |store, encoded| {
            ffi::apply(&store.shared, store.raw, lsn, encoded, mode)
        });
        match applied {
            Err(e) if ffi::is_waiting(&e) => Ok(false),
            Err(e) => Err(e),
            Ok(()) => self.turn(false).map(|()| true),
        }
    }

    /// Lends `f` the writes as Blood reads them, in memory that is kept for the next record. Copies
    /// nothing of a record that is too large.
    fn with_encoded(
        &mut self,
        lsn: u64,
        writes: &[Write],
        f: impl FnOnce(&mut Store, &[u8]) -> Result<(), Error>,
    ) -> Result<(), Error> {
        let lengths = writes.iter().map(ffi::encoded_len);
        if lengths.fold(0, u64::saturating_add) > self.config.record_bytes_max {
            return Err(self.refuse_too_large(lsn));
        }
        let mut encoded = std::mem::take(&mut self.encoded);
        for write in writes {
            ffi::encode(write, &mut encoded);
        }
        let result = f(self, &encoded);
        if encoded.capacity() <= BUFFER_KEPT_BYTES {
            encoded.clear();
            self.encoded = encoded;
        }
        result
    }

    /// Why the store does not take a record that is too large. Another reason comes first, as it
    /// does in Blood.
    #[cold]
    fn refuse_too_large(&self, lsn: u64) -> Error {
        match ffi::stop_cause(&self.shared, self.raw) {
            Ok(None) => {}
            Ok(Some(stop)) => return Error::Stopped(stop),
            Err(error) => return error,
        }
        match ffi::progress(&self.shared, self.raw) {
            Ok(progress) if lsn <= progress.applied => Error::OutOfOrder,
            Ok(_) => Error::RecordTooLarge,
            Err(error) => error,
        }
    }

    fn apply_encoded(&mut self, lsn: u64, writes: &[u8], mode: Mode) -> Result<(), Error> {
        loop {
            match ffi::apply(&self.shared, self.raw, lsn, writes, mode) {
                Err(e) if ffi::is_waiting(&e) => self.turn(true)?,
                Err(e) => return Err(e),
                // Not before the next record: the log may stay quiet, and a root has to go out.
                Ok(()) => return self.turn(false),
            }
        }
    }

    fn turn(&mut self, must_wait: bool) -> Result<(), Error> {
        match &mut self.helper {
            Some(helper) => helper.turn(&self.shared, self.raw, must_wait),
            None => Ok(()),
        }
    }

    /// Starts a thread that does the store's compaction, makes its tables and publishes its roots
    /// from now on. `apply` then only waits for it if it falls behind. This never changes a root.
    ///
    /// It takes a place among the stores, snapshots and scans that the process can have, and keeps
    /// it until the store closes, so that none of those can hold it up later. If no place is free,
    /// or no thread, this fails and the store goes on without a helper.
    pub fn start_helper(&mut self) -> std::io::Result<()> {
        if self.helper.is_none() {
            let mut helper = Helper::start(&self.shared)?;
            // A root may wait already.
            if let Err(Error::TooMany) = helper.turn(&self.shared, self.raw, false) {
                helper.stop(&self.shared, self.raw);
                return Err(std::io::Error::other(Error::TooMany));
            }
            // After any other failure the store has stopped, as the next call says.
            self.helper = Some(helper);
        }
        Ok(())
    }

    /// Begins a transaction after the last applied record. It holds a snapshot, so it may expire.
    pub fn begin(&mut self) -> Result<Transaction, Error> {
        let snapshot = self.snapshot()?;
        let buffer = std::mem::take(&mut self.spare);
        Ok(Transaction::new(
            snapshot,
            self.config.record_bytes_max,
            buffer,
        ))
    }

    /// Makes the newest defined root durable, if it is not yet. With a helper that happens by
    /// itself, soon after a record is applied, and [`Store::progress`] says when it has.
    ///
    /// If it is durable already, this deletes the queued files: those of tables that nothing needed
    /// any more when that root was published. While the helper is changing files, it leaves them
    /// for a later call instead of waiting. Records delete queued files too, so call this again
    /// when no record is about to come.
    ///
    /// A table that a snapshot held when the root was published is not queued. Its file waits for
    /// the next published root, even if the snapshot is dropped before.
    pub fn publish(&mut self) -> Result<(), Error> {
        ffi::publish(&self.shared, self.raw)
    }

    /// What was applied, and what is durable. Never waits for the helper or the disk.
    ///
    /// With a helper, this also takes back what it has finished and gives it what comes next. So
    /// the root of a [`Store::seal`] becomes durable while nothing but this is called. Without a
    /// helper, this makes nothing durable: call [`Store::publish`].
    ///
    /// If the helper met a failure of the disk, the store stops, but this goes on to say how far it
    /// got. `durable` then never rises again. So if you wait for that, also ask
    /// [`Store::stop_cause`]. This fails with [`Error::Stopped`] only after a trap or a panic, when
    /// nothing can be asked of the store any more.
    pub fn progress(&mut self) -> Result<Progress, Error> {
        match self.turn(false) {
            // After a trap or a panic, the next line fails too.
            Ok(()) | Err(Error::Stopped(_)) => ffi::progress(&self.shared, self.raw),
            Err(e) => Err(e),
        }
    }

    /// Why the store takes no more records, or `None` while it does. This is what
    /// [`Error::Stopped`] says from [`Store::apply`], [`Store::try_apply`], [`Store::seal`],
    /// [`Store::try_seal`] and [`Store::publish`].
    ///
    /// A failure of the helper counts once a call has taken its work back, as [`Store::progress`]
    /// does.
    pub fn stop_cause(&self) -> Option<Stop> {
        let _turn = self.asking.lock().unwrap_or_else(PoisonError::into_inner);
        match ffi::stop_cause(&self.shared, self.raw) {
            Err(Error::Stopped(stop)) => Some(stop),
            other => other.expect("the store has a handle"),
        }
    }

    /// The memory that the store's own memtables take now, with the slabs that it keeps for the
    /// next one. What only snapshots need does not count. The sum over all stores of an [`Env`] is
    /// [`EnvStats::active_memtable_bytes`].
    pub fn memtable_bytes(&self) -> Result<u64, Error> {
        let _turn = self.asking.lock().unwrap_or_else(PoisonError::into_inner);
        ffi::store_memtable_bytes(&self.shared, self.raw)
    }

    /// Gives all slabs that no memtable has back to the [`Env`], so that other stores can have
    /// them. The next record that needs some takes them from there again. This changes nothing that
    /// is stored, and no root. The memory of a memtable itself comes free once its cycle has ended
    /// and it is in tables, for example after a checkpoint.
    pub fn trim_free_slabs(&mut self) -> Result<(), Error> {
        ffi::store_trim_free_slabs(&self.shared, self.raw)
    }

    /// The state after the last applied record.
    pub fn snapshot(&mut self) -> Result<Snapshot, Error> {
        let taken = ffi::snapshot(&self.shared, self.raw)?;
        Ok(Snapshot::new(taken, &self.shared))
    }

    /// Begins an export of the published root, from which another process can make the same store
    /// with [`Store::import`]. Copies nothing yet, so it returns at once. It works after the disk
    /// has stopped the store, too. There can be one export of a store at a time.
    pub fn export(&mut self) -> Result<Export, Error> {
        Export::new(ffi::export(&self.shared, self.raw)?, &self.shared)
    }

    /// Reads on other threads.
    pub fn reader(&mut self) -> Result<Reader, Error> {
        let raw = ffi::reader(&self.shared, self.raw)?;
        Ok(Reader::new(raw, self.shared.clone()))
    }
}

impl Snapshot {
    fn new((raw, lsn): (u64, u64), shared: &Arc<Shared>) -> Snapshot {
        Snapshot {
            raw: Mutex::new(raw),
            lsn,
            shared: shared.clone(),
        }
    }

    /// The last record that the snapshot sees.
    pub fn lsn(&self) -> u64 {
        self.lsn
    }

    /// Makes another handle on the same point in time. Each one has its own C handle and lent
    /// buffer, so two threads can read the clones at the same time with no lock in Rust. Concurrent
    /// calls to this method on one snapshot take turns, rather than failing with `XF_BUSY`.
    ///
    /// The new handle counts as another reader snapshot slot against [`EnvConfig::snapshots_max`].
    /// It never inherits a writer's reserved slot, even when this snapshot came from
    /// [`Store::snapshot`]. It fails with [`Error::TooBusy`] when every shared slot is in use,
    /// [`Error::SnapshotTooOld`] when this snapshot has expired or its store is closed, and
    /// [`Error::TooMany`] when the process has no handle left for it.
    pub fn try_clone(&self) -> Result<Snapshot, Error> {
        let raw = self.raw.lock().unwrap_or_else(PoisonError::into_inner);
        let copy = ffi::snapshot_share(&self.shared, *raw)?;
        Ok(Snapshot {
            raw: Mutex::new(copy),
            lsn: self.lsn,
            shared: self.shared.clone(),
        })
    }

    /// The value of `key`, if there is one. It may read files.
    ///
    /// The store lends the value until the next call, so this copies nothing. The compiler refuses
    /// to keep it for longer:
    ///
    /// ```compile_fail,E0499
    /// fn both(snapshot: &mut xf::Snapshot) -> Result<bool, xf::Error> {
    ///     let a = snapshot.get(b"a")?;
    ///     let b = snapshot.get(b"b")?;
    ///     Ok(a == b)
    /// }
    /// ```
    pub fn get(&mut self, key: &[u8]) -> Result<Option<&[u8]>, Error> {
        self.get_with(key, Wait::ForDisk)
    }

    /// The same as `get`, but fails with [`Error::WouldBlock`] instead of reading a file.
    pub fn get_in_memory(&mut self, key: &[u8]) -> Result<Option<&[u8]>, Error> {
        self.get_with(key, Wait::Never)
    }

    fn get_with(&mut self, key: &[u8], wait: Wait) -> Result<Option<&[u8]>, Error> {
        let raw = *self.raw.get_mut().unwrap_or_else(PoisonError::into_inner);
        let lent = ffi::snapshot_get(&self.shared, raw, key, wait)?;
        // SAFETY: only `ffi::snapshot_get` and `ffi::snapshot_release` for this snapshot take the
        // bytes back. Both need `&mut self`, which the result borrows from.
        Ok(lent.map(|value| unsafe { value.bytes() }))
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
        let mut scan = self.scan_back(from, to)?;
        let last = scan.next_batch(0)?.next();
        Ok(last.map(|(key, value)| (key.to_vec(), value.to_vec())))
    }

    fn scan_towards(&mut self, from: &[u8], to: &[u8], is_backward: bool) -> Result<Scan, Error> {
        let raw = *self.raw.get_mut().unwrap_or_else(PoisonError::into_inner);
        let scan = ffi::scan(&self.shared, raw, from, to, is_backward)?;
        Ok(Scan::new(scan, self.shared.clone()))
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
            // writes them: that takes `&mut Store`. An `Export` may still read them, but says that
            // the store has stopped, whatever it finds.
            // SAFETY: `lock` is open, since only `ffi::close` closes it, and nothing uses it now.
            drop(unsafe { OwnedFd::from_raw_fd(self.lock) });
            // A trap or operator panic did not reach `xf_close`, so return its reservation here.
            if let Some(env) = &self.env
                && self.store_id != 0
            {
                // It fails only if the handle is no environment, and then nothing is reserved.
                let _ = env.reclaim(self.store_id);
            }
        }
    }
}

impl Drop for Snapshot {
    fn drop(&mut self) {
        let raw = *self.raw.get_mut().unwrap_or_else(PoisonError::into_inner);
        ffi::snapshot_release(&self.shared, raw);
    }
}

impl Shared {
    fn new(operators: impl Operators) -> Arc<Shared> {
        Arc::new(Shared {
            id: operators.id(),
            operators: Box::new(operators),
            stop: OnceLock::new(),
            tenancy: OnceLock::new(),
        })
    }

    /// Ends the large step in which a call on the store trapped. No other store waits for it then.
    fn release_oversize(&self) {
        if let Some(tenancy) = self.tenancy.get() {
            tenancy.release_oversize();
        }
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
                let message = message_of(&*payload);
                // A payload whose `Drop` panics must not unwind into `extern "C"`.
                std::mem::forget(payload);
                let _ = self.stop.set(Stop::OperatorPanicked(message));
            })
            .ok()
    }
}

/// What a panic said.
fn message_of(payload: &(dyn Any + Send)) -> String {
    let text = payload.downcast_ref::<&str>().copied();
    let text = text.or_else(|| payload.downcast_ref::<String>().map(String::as_str));
    text.unwrap_or("(no message)").to_string()
}
