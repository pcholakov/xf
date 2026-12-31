//! Why calls fail, and why stores stop.

use std::fmt;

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
#[non_exhaustive]
pub enum Error {
    /// The store takes no more records. After a panic or a trap, it does not answer reads either.
    Stopped(Stop),
    /// The LSN is not above the last one. The store is as before.
    OutOfOrder,
    /// The record writes more than `Config::record_bytes_max`. Every replica refuses it. Apply one
    /// without writes at its LSN instead.
    RecordTooLarge,
    /// The shared [`Env`](crate::Env) has too little memory. Retry once there is room.
    ///
    /// A store that cannot be created, opened or imported finds no room for its memtables, or for
    /// the indexes and filters of its tables. Closing another store makes room for both, and
    /// [`Env::resize_metadata`](crate::Env::resize_metadata) for the second. A larger cache does
    /// not help. This can persist indefinitely if even an empty `Env` cannot fit the store.
    ///
    /// From [`Store::apply`](crate::Store::apply), it means that the tables of all stores need too
    /// much, or their memtables if they share them. The record is not applied: the applied LSN and
    /// all keys and values are as before, and the store can still be read. To make room for tables,
    /// the call may have expired snapshots, shrunk the shared cache, or published a root that was
    /// waiting. If it is memtables that lack memory, no root has changed.
    /// Other replicas may have taken the record, so never skip or replace it: apply the same one
    /// again.
    ///
    /// For memtables, which takes [`EnvConfig::shared_memtables`](crate::EnvConfig), there is room
    /// once other stores give memory back. That is when one writes the memtable of a cycle that has
    /// ended, for example at a checkpoint, calls
    /// [`Store::trim_free_slabs`](crate::Store::trim_free_slabs), or is closed or reclaimed.
    ///
    /// For tables, there is room once the store that has them lets go of them: as it applies a
    /// record, or publishes a root that waits, or once it is closed or reclaimed, which dropping a
    /// stopped [`Store`](crate::Store) does. Dropping a [`Snapshot`](crate::Snapshot) alone frees
    /// no table before that. Or raise a budget far enough, with
    /// [`Env::resize_metadata`](crate::Env::resize_metadata) or
    /// [`Env::resize_cache`](crate::Env::resize_cache).
    MemoryFull,
    /// Readers have as many scans or snapshots open as the [`Env`](crate::Env) allows. Retry once
    /// one of them is dropped. The one scan and the one snapshot that each store reserves for its
    /// writer are unaffected.
    TooBusy,
    /// The snapshot kept more than [`LocalOptions`](crate::LocalOptions) allows, or its store is
    /// closed.
    SnapshotTooOld,
    /// The store of a [`Reader`](crate::Reader) or an [`Export`](crate::Export) is closed.
    StoreClosed,
    /// The store has applied records since the [`Transaction`](crate::Transaction) began. The store
    /// goes on.
    Outdated,
    /// A read that must not wait for the disk would have to. Nothing was lost: the same read may
    /// be tried again with the call that waits.
    WouldBlock,
    /// The disk did not answer. The same call can be tried again.
    Io,
    /// A file holds the wrong bytes, or is missing.
    Corrupt,
    /// The [`Config`](crate::Config) breaks a rule.
    BadConfig,
    /// A path is not UTF-8.
    BadPath,
    /// Another store or process uses the directory.
    Locked,
    /// There is no store in the directory. For [`Store::import`](crate::Store::import): it does not
    /// hold that export.
    NoManifest,
    /// The directory holds a store already, or files that are not a store's.
    Exists,
    /// The log has trimmed records that the store does not have.
    LogTrimmed,
    /// The root is newer than anything the log has held. So this is not its log, or the log lost
    /// records.
    LogBehind,
    /// The root was written with other operators.
    WrongOperators,
    /// The directory for exports holds a store, or files that are not an export's.
    ExportTaken,
    /// The newest export in the directory is damaged, so a new one would share that. Use another
    /// directory.
    ExportDamaged,
    /// An earlier [`Export`](crate::Export) of this store has not been dropped yet.
    ExportUnderway,
    /// The process has too many stores, snapshots and scans open.
    TooMany,
    /// A status that this crate should never get. It is a bug in `xf`.
    Unexpected(i32),
}

impl fmt::Display for Stop {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Stop::OperatorPanicked(message) => write!(f, "an operator panicked: {message}"),
            Stop::Trapped(message) => write!(f, "a check in the store failed: {message}"),
            Stop::DiskFull => write!(f, "the disk is full"),
            Stop::DiskFailed(message) => write!(f, "the disk failed: {message}"),
            Stop::Damaged(message) => write!(f, "the store is damaged: {message}"),
        }
    }
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Error::Stopped(stop) => return write!(f, "the store has stopped: {stop}"),
            Error::Unexpected(status) => return write!(f, "unexpected status {status}"),
            Error::OutOfOrder => "the LSN is not above the last one",
            Error::RecordTooLarge => "the record is too large",
            Error::MemoryFull => "the shared environment has too little memory",
            Error::TooBusy => "readers hold as many scans or snapshots as the environment allows",
            Error::SnapshotTooOld => "the snapshot has expired",
            Error::StoreClosed => "the store is closed",
            Error::Outdated => "the store has applied records since the transaction began",
            Error::WouldBlock => "the read would have to wait for the disk",
            Error::Io => "the disk did not answer",
            Error::Corrupt => "a file is damaged or missing",
            Error::BadConfig => "the configuration is not valid",
            Error::BadPath => "the path is not UTF-8",
            Error::Locked => "the directory is in use",
            Error::NoManifest => "there is no such store or export",
            Error::Exists => "the directory is not empty",
            Error::LogTrimmed => "the log has trimmed records that the store lacks",
            Error::LogBehind => "the store is ahead of the log",
            Error::WrongOperators => "the store was written with other operators",
            Error::ExportTaken => "the directory holds files that are not an export's",
            Error::ExportDamaged => "the newest export in the directory is damaged",
            Error::ExportUnderway => "another export of the store is under way",
            Error::TooMany => "too many stores, snapshots and scans are open",
        })
    }
}

impl std::error::Error for Error {}
