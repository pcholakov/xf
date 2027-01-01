//! The calls between Rust and Blood. `store.blood`, `read.blood` and
//! `operators.blood` are the other side.

use std::ffi::{CStr, c_char};
use std::os::fd::RawFd;
use std::path::Path;
use std::slice;

use crate::operators::Output;
use crate::{
    Config, EnvConfig, EnvStats, Error, ExportCount, LocalOptions, LogRange, Progress, Root,
    Shared, Stop, Write,
};

#[cfg(test)]
#[path = "boundary_tests.rs"]
mod boundary_tests;

/// What `embed/` exports, without its `XF_`. `build.rs` takes it from the header that `blood`
/// writes.
#[allow(dead_code, reason = "not every status needs a name here")]
mod numbers {
    include!(concat!(env!("OUT_DIR"), "/numbers.rs"));
}
use numbers::*;

const HOST_OK: i32 = 0;

unsafe extern "C" {
    fn xf_create(
        env: u64,
        path: *const u8,
        path_len: usize,
        trimmed: u64,
        highest: u64,
        config: *const u64,
        config_len: usize,
        snapshot_disk_bytes_max: u64,
        snapshot_memory_bytes_max: u64,
        cache_bytes_max: u64,
        open_files_max: u64,
        context: u64,
        store: *mut u64,
        lock: *mut i32,
        out_store_id: *mut u64,
    ) -> i32;
    fn xf_open(
        env: u64,
        path: *const u8,
        path_len: usize,
        trimmed: u64,
        highest: u64,
        snapshot_disk_bytes_max: u64,
        snapshot_memory_bytes_max: u64,
        cache_bytes_max: u64,
        open_files_max: u64,
        context: u64,
        store: *mut u64,
        lock: *mut i32,
        out_store_id: *mut u64,
    ) -> i32;
    fn xf_env_share(env: u64, copy: *mut u64) -> i32;
    fn xf_env_new(
        memtable_bytes_max: u64,
        snapshot_slab_bytes_max: u64,
        cache_bytes_max: u64,
        scans_max: u64,
        snapshots_max: u64,
        oversize_bytes_max: u64,
        metadata_bytes_max: u64,
        prefault: u32,
        shared_memtables: u32,
        env: *mut u64,
    ) -> i32;
    fn xf_env_release(env: u64) -> i32;
    fn xf_env_resize_cache(env: u64, bytes_max: u64) -> i32;
    fn xf_env_resize_metadata(env: u64, bytes_max: u64) -> i32;
    fn xf_env_stats(env: u64, stats: *mut u64, stats_len: usize) -> i32;
    fn xf_env_reclaim(env: u64, store_id: u64) -> i32;
    fn xf_env_release_oversize(env: u64, store_id: u64) -> i32;
    fn xf_env_for_store(
        config: *const u64,
        config_len: usize,
        snapshot_memory_bytes_max: u64,
        cache_bytes_max: u64,
        out: *mut u64,
        out_len: usize,
    ) -> i32;
    fn xf_close(store: u64) -> i32;
    fn xf_apply(
        store: u64,
        context: u64,
        lsn: u64,
        writes: *const u8,
        writes_len: usize,
        mode: i32,
    ) -> i32;
    fn xf_lend(store: u64, loan: *mut u64, serial: *mut u64) -> i32;
    fn xf_loan_advance(loan: u64, serial: u64, context: u64, bytes: u64) -> i32;
    fn xf_take_back(store: u64, loan: u64, serial: u64, is_over: u32) -> i32;
    fn xf_publish(store: u64) -> i32;
    fn xf_stop_cause(
        store: u64,
        kind: *mut i32,
        out: *mut u8,
        out_len: usize,
        len: *mut u64,
    ) -> i32;
    fn xf_progress(
        store: u64,
        applied: *mut u64,
        durable: *mut u64,
        root_lsn: *mut u64,
        root: *mut u8,
        root_len: usize,
    ) -> i32;
    fn xf_store_config(store: u64, config: *mut u64, config_len: usize) -> i32;
    fn xf_read_config(path: *const u8, path_len: usize, config: *mut u64, config_len: usize)
    -> i32;
    fn xf_store_memtable_bytes(store: u64, bytes: *mut u64) -> i32;
    fn xf_store_trim_free_slabs(store: u64) -> i32;
    fn xf_snapshot(store: u64, snapshot: *mut u64, lsn: *mut u64) -> i32;
    fn xf_reader(store: u64, reader: *mut u64) -> i32;
    fn xf_reader_share(reader: u64, out: *mut u64) -> i32;
    fn xf_reader_release(reader: u64) -> i32;
    fn xf_reader_snapshot(reader: u64, snapshot: *mut u64, lsn: *mut u64) -> i32;
    fn xf_reader_get(
        reader: u64,
        context: u64,
        key: *const u8,
        key_len: usize,
        in_memory: u32,
        lent: u64,
    ) -> i32;
    fn xf_snapshot_release(snapshot: u64) -> i32;
    fn xf_snapshot_share(snapshot: u64, out: *mut u64) -> i32;
    fn xf_snapshot_get(
        snapshot: u64,
        context: u64,
        key: *const u8,
        key_len: usize,
        in_memory: u32,
        lent: u64,
    ) -> i32;
    fn xf_scan(
        snapshot: u64,
        from: *const u8,
        from_len: usize,
        to: *const u8,
        to_len: usize,
        is_backward: u32,
        scan: *mut u64,
    ) -> i32;
    fn xf_scan_next(scan: u64, context: u64, bytes_max: u64, in_memory: u32, lent: u64) -> i32;
    fn xf_scan_expect(scan: u64) -> i32;
    fn xf_scan_close(scan: u64) -> i32;
    fn xf_defaults(
        config: *mut u64,
        config_len: usize,
        options: *mut u64,
        options_len: usize,
    ) -> i32;
    fn xf_config_staggered(
        config: *mut u64,
        config_len: usize,
        partition: u64,
        partitions: u64,
    ) -> i32;
    fn xf_import(
        env: u64,
        from: *const u8,
        from_len: usize,
        root_lsn: u64,
        root_id: *const u8,
        root_id_len: usize,
        path: *const u8,
        path_len: usize,
        trimmed: u64,
        highest: u64,
        snapshot_disk_bytes_max: u64,
        snapshot_memory_bytes_max: u64,
        cache_bytes_max: u64,
        open_files_max: u64,
        context: u64,
        store: *mut u64,
        lock: *mut i32,
        out_store_id: *mut u64,
    ) -> i32;
    fn xf_export(store: u64, export: *mut u64) -> i32;
    fn xf_export_root(export: u64, lsn: *mut u64, id: *mut u8, id_len: usize) -> i32;
    fn xf_export_copy_to(
        export: u64,
        to: *const u8,
        to_len: usize,
        count: *mut u64,
        count_len: usize,
    ) -> i32;
    fn xf_export_release(export: u64) -> i32;
    fn xf_exports_in(
        path: *const u8,
        path_len: usize,
        out: *mut u8,
        out_len: usize,
        len: *mut u64,
    ) -> i32;
    fn blood_last_trap_msg() -> *const c_char;
}

/// Whether a read may wait for the disk.
#[derive(Clone, Copy)]
pub enum Wait {
    ForDisk,
    Never,
}

impl Wait {
    fn in_memory(self) -> u32 {
        matches!(self, Wait::Never).into()
    }
}

/// Bytes that belong to Blood. It says which with `xf_host_lend`, and takes them back in the next
/// call on the same snapshot or scan.
#[derive(Debug)]
pub struct Lent {
    at: *const u8,
    len: usize,
}

// SAFETY: it is only an address. Whoever reads from it answers for that.
unsafe impl Send for Lent {}
// SAFETY: as above.
unsafe impl Sync for Lent {}

impl Lent {
    pub const EMPTY: Lent = Lent {
        at: std::ptr::null(),
        len: 0,
    };

    #[inline]
    pub fn len(&self) -> usize {
        self.len
    }

    /// # Safety
    ///
    /// Blood must not have taken the bytes back, nor do so while the result is used.
    #[inline]
    pub unsafe fn bytes<'a>(&self) -> &'a [u8] {
        // SAFETY: Blood lent these, and the caller says that it still does.
        unsafe { bytes(self.at, self.len) }
    }

    /// What Blood passes back to `xf_host_lend`.
    fn address(&mut self) -> u64 {
        std::ptr::from_mut(self) as u64
    }
}

fn context_of(shared: &Shared) -> u64 {
    std::ptr::from_ref(shared) as u64
}

/// Makes one call, unless the store has stopped. Stops it if the call traps.
///
/// Returns the positive statuses. Every other function here goes through this one, except
/// `reader_release`.
#[inline]
fn call(shared: &Shared, f: impl FnOnce() -> i32) -> Result<i32, Error> {
    if let Some(stop) = shared.stop.get() {
        return Err(Error::Stopped(stop.clone()));
    }
    let status = f();
    // An operator may have panicked, here or on another thread.
    if status > 0 && shared.stop.get().is_none() {
        return Ok(status);
    }
    Err(failure(shared, status))
}

/// The same as `call`, for calls that may flush or compact, on any thread. If one traps in a step
/// with a large entry, other stores wait for that memory. The host may not know of it for long, as
/// nobody asks a helper thread. So this frees the memory at once.
fn work(shared: &Shared, f: impl FnOnce() -> i32) -> Result<i32, Error> {
    let mut trapped = false;
    let out = call(shared, || {
        let status = f();
        trapped = status == TRAPPED;
        status
    });
    if trapped {
        shared.release_oversize();
    }
    out
}

/// Why a call failed.
#[cold]
fn failure(shared: &Shared, status: i32) -> Error {
    if let Some(stop) = shared.stop.get() {
        return Error::Stopped(stop.clone());
    }
    if status == TRAPPED {
        let trap = Stop::Trapped(trap_message());
        return Error::Stopped(shared.stop.get_or_init(|| trap).clone());
    }
    error_of(status)
}

/// What the last trap on this thread was.
fn trap_message() -> String {
    // SAFETY: the message belongs to this thread, and stays until its next call.
    let message = unsafe { CStr::from_ptr(blood_last_trap_msg()) };
    message.to_string_lossy().into_owned()
}

/// What the negative statuses in `status.blood` mean.
fn error_of(status: i32) -> Error {
    match status {
        IO => Error::Io,
        CORRUPT => Error::Corrupt,
        CONFIG => Error::BadConfig,
        LOCKED => Error::Locked,
        NO_MANIFEST => Error::NoManifest,
        EXISTS => Error::Exists,
        LOG_TRIMMED => Error::LogTrimmed,
        LOG_BEHIND => Error::LogBehind,
        WRONG_OPERATORS => Error::WrongOperators,
        OUT_OF_ORDER => Error::OutOfOrder,
        RECORD_TOO_LARGE => Error::RecordTooLarge,
        MEMORY_FULL => Error::MemoryFull,
        TOO_BUSY => Error::TooBusy,
        SNAPSHOT_TOO_OLD => Error::SnapshotTooOld,
        TOO_MANY => Error::TooMany,
        WOULD_BLOCK => Error::WouldBlock,
        STORE_CLOSED => Error::StoreClosed,
        TAKEN => Error::ExportTaken,
        TARGET_DAMAGED => Error::ExportDamaged,
        EXPORT_UNDERWAY => Error::ExportUnderway,
        other => Error::Unexpected(other),
    }
}

/// The bytes of a path, which Blood wants in UTF-8.
fn path_bytes(path: &Path) -> Result<&[u8], Error> {
    path.to_str().map(str::as_bytes).ok_or(Error::BadPath)
}

/// The fields of a configuration, in the order of `config_of` in `embed/store.blood`.
pub fn fields_of(c: Config) -> [u64; 9] {
    [
        c.memtable_bytes_max,
        c.cycle_records_max,
        c.record_bytes_max,
        c.table_bytes_target,
        c.block_bytes_target,
        c.level_1_bytes_max,
        c.level_growth,
        c.levels,
        c.first_cycle_from,
    ]
}

/// The other way round.
fn config_of(fields: [u64; 9]) -> Config {
    Config {
        memtable_bytes_max: fields[0],
        cycle_records_max: fields[1],
        record_bytes_max: fields[2],
        table_bytes_target: fields[3],
        block_bytes_target: fields[4],
        level_1_bytes_max: fields[5],
        level_growth: fields[6],
        levels: fields[7],
        first_cycle_from: fields[8],
    }
}

/// `Config::staggered`.
pub fn config_staggered(c: Config, partition: u64, partitions: u64) -> Result<Config, Error> {
    let mut fields = fields_of(c);
    // SAFETY: the pointer covers the array.
    let status =
        unsafe { xf_config_staggered(fields.as_mut_ptr(), fields.len(), partition, partitions) };
    status_result(status)?;
    Ok(config_of(fields))
}

/// `Config::default` and `LocalOptions::default`.
pub fn defaults() -> (Config, LocalOptions) {
    let (mut c, mut o) = ([0; 9], [0; 4]);
    // SAFETY: the pointers cover the two arrays.
    let status = unsafe { xf_defaults(c.as_mut_ptr(), c.len(), o.as_mut_ptr(), o.len()) };
    assert_eq!(status, OK, "it only copies constants");
    let options = LocalOptions {
        snapshot_disk_bytes_max: o[0],
        snapshot_memory_bytes_max: o[1],
        cache_bytes_max: o[2],
        open_files_max: o[3],
    };
    (config_of(c), options)
}

/// Maps a status that takes no output to a result.
fn status_result(status: i32) -> Result<(), Error> {
    match status {
        OK => Ok(()),
        TRAPPED => Err(Error::Stopped(Stop::Trapped(trap_message()))),
        other => Err(error_of(other)),
    }
}

/// Makes another handle on an environment. Like every call here, it needs `env` to itself: see
/// `Env::call`.
pub fn env_share(env: u64) -> Result<u64, Error> {
    let mut copy = 0;
    // SAFETY: the pointer goes to `copy`.
    let status = unsafe { xf_env_share(env, &mut copy) };
    status_result(status)?;
    Ok(copy)
}

/// Makes an environment with these budgets.
pub fn env_new(config: EnvConfig) -> Result<u64, Error> {
    let mut raw = 0;
    // SAFETY: the pointer goes to `raw`.
    let status = unsafe {
        xf_env_new(
            config.memtable_bytes_max,
            config.snapshot_slab_bytes_max,
            config.cache_bytes_max,
            config.scans_max,
            config.snapshots_max,
            config.oversize_bytes_max,
            config.metadata_bytes_max,
            config.prefault.into(),
            config.shared_memtables.into(),
            &mut raw,
        )
    };
    status_result(status)?;
    Ok(raw)
}

pub fn env_release(env: u64) {
    // SAFETY: takes no pointers.
    let _ = unsafe { xf_env_release(env) };
}

pub fn env_resize_cache(env: u64, bytes_max: u64) -> Result<(), Error> {
    // SAFETY: takes no pointers.
    status_result(unsafe { xf_env_resize_cache(env, bytes_max) })
}

pub fn env_resize_metadata(env: u64, bytes_max: u64) -> Result<(), Error> {
    // SAFETY: takes no pointers.
    status_result(unsafe { xf_env_resize_metadata(env, bytes_max) })
}

pub fn env_stats(env: u64) -> Result<EnvStats, Error> {
    let mut fields = [0u64; 12];
    // SAFETY: the pointer covers the array.
    let status = unsafe { xf_env_stats(env, fields.as_mut_ptr(), fields.len()) };
    status_result(status)?;
    Ok(EnvStats {
        stores_open: fields[0],
        reserved_memtable_bytes: fields[1],
        active_memtable_bytes: fields[2],
        quiet_memtable_bytes: fields[3],
        snapshot_slab_bytes: fields[4],
        cache_bytes: fields[5],
        cache_bytes_max: fields[6],
        scans_open: fields[7],
        snapshots_open: fields[8],
        oversize_bytes_in_use: fields[9],
        metadata_bytes: fields[10],
        metadata_bytes_max: fields[11],
    })
}

pub fn env_reclaim(env: u64, store_id: u64) -> Result<(), Error> {
    // SAFETY: takes no pointers.
    status_result(unsafe { xf_env_reclaim(env, store_id) })
}

pub fn env_release_oversize(env: u64, store_id: u64) -> Result<(), Error> {
    // SAFETY: takes no pointers.
    status_result(unsafe { xf_env_release_oversize(env, store_id) })
}

pub fn env_for_store(config: Config, options: LocalOptions) -> Result<EnvConfig, Error> {
    let fields = fields_of(config);
    let mut out = [0u64; 7];
    // SAFETY: the pointers cover live arrays.
    let status = unsafe {
        xf_env_for_store(
            fields.as_ptr(),
            fields.len(),
            options.snapshot_memory_bytes_max,
            options.cache_bytes_max,
            out.as_mut_ptr(),
            out.len(),
        )
    };
    status_result(status)?;
    Ok(EnvConfig {
        memtable_bytes_max: out[0],
        snapshot_slab_bytes_max: out[1],
        cache_bytes_max: out[2],
        scans_max: out[3],
        snapshots_max: out[4],
        oversize_bytes_max: out[5],
        metadata_bytes_max: out[6],
        prefault: false,
        shared_memtables: false,
    })
}

/// Makes a store in `env`, or in memory of its own if that is 0. Returns the store, the descriptor
/// that locks it, and its id in `env` or 0.
pub fn create(
    env: u64,
    shared: &Shared,
    path: &Path,
    log: LogRange,
    c: Config,
    options: LocalOptions,
) -> Result<(u64, RawFd, u64), Error> {
    let path = path_bytes(path)?;
    let config = fields_of(c);
    let (mut store, mut lock, mut store_id) = (0, -1, 0);
    // SAFETY: the pointers cover live slices, and `shared` outlives the call as `context` must.
    call(shared, || unsafe {
        xf_create(
            env,
            path.as_ptr(),
            path.len(),
            log.trimmed,
            log.highest,
            config.as_ptr(),
            config.len(),
            options.snapshot_disk_bytes_max,
            options.snapshot_memory_bytes_max,
            options.cache_bytes_max,
            options.open_files_max,
            context_of(shared),
            &mut store,
            &mut lock,
            &mut store_id,
        )
    })?;
    Ok((store, lock, store_id))
}

/// Opens a store. The rest is as for `create`.
pub fn open(
    env: u64,
    shared: &Shared,
    path: &Path,
    log: LogRange,
    options: LocalOptions,
) -> Result<(u64, RawFd, u64), Error> {
    let path = path_bytes(path)?;
    let (mut store, mut lock, mut store_id) = (0, -1, 0);
    // SAFETY: the pointers cover live slices, and `shared` outlives the call as `context` must.
    call(shared, || unsafe {
        xf_open(
            env,
            path.as_ptr(),
            path.len(),
            log.trimmed,
            log.highest,
            options.snapshot_disk_bytes_max,
            options.snapshot_memory_bytes_max,
            options.cache_bytes_max,
            options.open_files_max,
            context_of(shared),
            &mut store,
            &mut lock,
            &mut store_id,
        )
    })?;
    Ok((store, lock, store_id))
}

/// Makes a store from an export. The rest is as for `create`.
pub fn import(
    env: u64,
    shared: &Shared,
    from: &Path,
    root: Root,
    path: &Path,
    log: LogRange,
    options: LocalOptions,
) -> Result<(u64, RawFd, u64), Error> {
    let (from, path) = (path_bytes(from)?, path_bytes(path)?);
    let (mut store, mut lock, mut store_id) = (0, -1, 0);
    // SAFETY: the pointers cover live slices, and `shared` outlives the call as `context` must.
    call(shared, || unsafe {
        xf_import(
            env,
            from.as_ptr(),
            from.len(),
            root.lsn,
            root.id.as_ptr(),
            root.id.len(),
            path.as_ptr(),
            path.len(),
            log.trimmed,
            log.highest,
            options.snapshot_disk_bytes_max,
            options.snapshot_memory_bytes_max,
            options.cache_bytes_max,
            options.open_files_max,
            context_of(shared),
            &mut store,
            &mut lock,
            &mut store_id,
        )
    })?;
    Ok((store, lock, store_id))
}

/// Begins an export of the published root.
pub fn export(shared: &Shared, store: u64) -> Result<u64, Error> {
    let mut raw = 0;
    // SAFETY: the pointer goes to `raw`.
    call(shared, || unsafe { xf_export(store, &mut raw) })?;
    Ok(raw)
}

pub fn export_root(shared: &Shared, export: u64) -> Result<Root, Error> {
    let (mut lsn, mut id) = (0, [0; 32]);
    // SAFETY: the pointers go to separate variables.
    call(shared, || unsafe {
        xf_export_root(export, &mut lsn, id.as_mut_ptr(), id.len())
    })?;
    Ok(Root { lsn, id })
}

pub fn export_copy_to(shared: &Shared, export: u64, to: &Path) -> Result<ExportCount, Error> {
    let to = path_bytes(to)?;
    let mut count = [0; 4];
    // SAFETY: the pointers cover `to` and `count`.
    call(shared, || unsafe {
        let (at, len) = (count.as_mut_ptr(), count.len());
        xf_export_copy_to(export, to.as_ptr(), to.len(), at, len)
    })?;
    let [tables_copied, bytes_copied, tables_kept, bytes_kept] = count;
    Ok(ExportCount {
        tables_copied,
        bytes_copied,
        tables_kept,
        bytes_kept,
    })
}

pub fn export_release(shared: &Shared, export: u64) {
    // SAFETY: takes no pointers.
    let _ = call(shared, || unsafe { xf_export_release(export) });
}

/// Belongs to no store, so a trap stops nothing. It is only told.
pub fn exports_in(path: &Path) -> Result<Vec<Root>, Error> {
    const ROOT_BYTES: usize = 40;
    let path = path_bytes(path)?;
    let mut out = vec![0; 16 * ROOT_BYTES];
    loop {
        let mut len = 0;
        // SAFETY: the pointers cover `path`, `out` and `len`.
        let status = unsafe {
            let (at, room) = (out.as_mut_ptr(), out.len());
            xf_exports_in(path.as_ptr(), path.len(), at, room, &mut len)
        };
        let len = usize::try_from(len).expect("64 bits");
        match status {
            OK => out.truncate(len),
            // Another process may add exports in between, so this can happen more than once.
            TOO_SMALL => {
                out.resize(len, 0);
                continue;
            }
            TRAPPED => return Err(Error::Stopped(Stop::Trapped(trap_message()))),
            status => return Err(error_of(status)),
        }
        let (roots, rest) = out.as_chunks::<ROOT_BYTES>();
        assert!(rest.is_empty(), "store.blood wrote whole roots");
        return Ok(roots.iter().map(root_of).collect());
    }
}

/// Reads a root as `xf_exports_in` writes it.
fn root_of(bytes: &[u8; 40]) -> Root {
    let (lsn, id) = bytes.split_first_chunk().expect("it has 40 bytes");
    Root {
        lsn: u64::from_le_bytes(*lsn),
        id: id.try_into().expect("32 of the 40 bytes are left"),
    }
}

/// Returns whether the store was closed. One that has stopped for good is not, because a lock in it
/// may be lost. The same goes for those below, except readers: their memory stays taken.
pub fn close(shared: &Shared, store: u64) -> bool {
    let mut is_closed = false;
    // The result does not tell: another thread can stop the store after this has closed it.
    let _ = call(shared, || {
        // SAFETY: takes no pointers.
        let status = unsafe { xf_close(store) };
        is_closed = status == OK;
        status
    });
    is_closed
}

pub fn snapshot_release(shared: &Shared, snapshot: u64) {
    // SAFETY: takes no pointers.
    let _ = call(shared, || unsafe { xf_snapshot_release(snapshot) });
}

/// Gives a reader back, also one of a store that has stopped. That takes no lock, which a call that
/// trapped could still have: it only counts down who shares the state of the store. The stopped
/// store is never closed, so it keeps its own share, and this one is not the last. A reader whose
/// call trapped is busy for good. Blood refuses to release it, and it stays.
pub fn reader_release(shared: &Shared, reader: u64) {
    // SAFETY: takes no pointers.
    let status = unsafe { xf_reader_release(reader) };
    if status == TRAPPED {
        let _ = failure(shared, status);
    }
}

pub fn scan_expect(shared: &Shared, scan: u64) -> Result<(), Error> {
    // SAFETY: takes no pointers.
    call(shared, || unsafe { xf_scan_expect(scan) }).map(drop)
}

pub fn scan_close(shared: &Shared, scan: u64) {
    // SAFETY: takes no pointers.
    let _ = call(shared, || unsafe { xf_scan_close(scan) });
}

/// How `apply` takes a record: what `embed/store.blood` exports for `xf_apply`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum Mode {
    Record = APPLY_RECORD,
    /// Defines the record's root before it returns.
    Checkpoint = APPLY_CHECKPOINT,
    /// The same record, but a loan makes the tables of its root.
    Seal = APPLY_SEAL,
    /// Fails as `is_waiting` says, instead of doing any work or needing a loan back.
    Try = APPLY_TRY,
    /// The record of `Seal`, on the terms of `Try`.
    TrySeal = APPLY_TRY_SEAL,
}

impl Mode {
    pub fn of(is_checkpoint: bool) -> Mode {
        if is_checkpoint {
            Mode::Checkpoint
        } else {
            Mode::Record
        }
    }
}

/// Applies `writes`, a run of what `encode` makes.
pub fn apply(
    shared: &Shared,
    store: u64,
    lsn: u64,
    writes: &[u8],
    mode: Mode,
) -> Result<(), Error> {
    // SAFETY: as in `create`.
    work(shared, || unsafe {
        let context = context_of(shared);
        xf_apply(
            store,
            context,
            lsn,
            writes.as_ptr(),
            writes.len(),
            mode as i32,
        )
    })
    .map_err(|e| explained(shared, store, e))?;
    Ok(())
}

/// The kind, key and body of a write.
fn parts<'a>(write: &Write<'a>) -> (u8, &'a [u8], &'a [u8]) {
    match *write {
        Write::Put { key, value } => (0, key, value),
        Write::Delete { key } => (1, key, &[]),
        Write::Merge { key, operand } => (2, key, operand),
    }
}

/// What `encode` adds for `write`, which is also what `Config::record_bytes_max` counts.
pub fn encoded_len(write: &Write) -> u64 {
    let (_, key, body) = parts(write);
    WRITE_HEADER_BYTES as u64 + key.len() as u64 + body.len() as u64
}

/// Adds one write: its kind, the lengths of its key and body as little-endian `u32`, then both.
/// Returns the two lengths. The caller has checked `encoded_len`.
pub fn encode(write: &Write, out: &mut Vec<u8>) -> [u32; 2] {
    const { assert!(WRITE_HEADER_BYTES as usize == size_of::<u8>() + 2 * size_of::<u32>()) };
    let (kind, key, body) = parts(write);
    out.push(kind);
    let lengths =
        [key, body].map(|part| u32::try_from(part.len()).expect("a record is far below 4 GiB"));
    for len in lengths {
        out.extend_from_slice(&len.to_le_bytes());
    }
    out.extend_from_slice(key);
    out.extend_from_slice(body);
    lengths
}

pub fn publish(shared: &Shared, store: u64) -> Result<(), Error> {
    // SAFETY: takes no pointers.
    work(shared, || unsafe { xf_publish(store) }).map_err(|e| explained(shared, store, e))?;
    Ok(())
}

/// Whether `error` says that a record needs work that is lent out, or for the modes that try, any
/// work.
pub fn is_waiting(error: &Error) -> bool {
    *error == Error::Unexpected(WAITING)
}

/// What a store has lent. All its loans have one `slot`, and `serial` tells them apart.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct LoanId {
    pub slot: u64,
    pub serial: u64,
}

/// Lends out the store's next work, if there is any and none is lent already.
pub fn lend(shared: &Shared, store: u64) -> Result<Option<LoanId>, Error> {
    let mut loan = LoanId::default();
    // SAFETY: the pointers go to separate fields of `loan`.
    let status = work(shared, || unsafe {
        xf_lend(store, &mut loan.slot, &mut loan.serial)
    })?;
    Ok((status == OK).then_some(loan))
}

/// Does about `bytes` of the work. Returns whether some is left.
pub fn loan_advance(shared: &Shared, loan: LoanId, bytes: u64) -> Result<bool, Error> {
    // SAFETY: takes no pointers, except `context`, whose `shared` outlives the call.
    let status = work(shared, || unsafe {
        xf_loan_advance(loan.slot, loan.serial, context_of(shared), bytes)
    })?;
    Ok(status == OK)
}

/// Gives a loan back. Without `is_over`, the store can only be closed after this. With it, but
/// before `loan_advance` has said so, this fails and changes nothing.
pub fn take_back(shared: &Shared, store: u64, loan: LoanId, is_over: bool) -> Result<(), Error> {
    // SAFETY: takes no pointers.
    work(shared, || unsafe {
        xf_take_back(store, loan.slot, loan.serial, is_over.into())
    })
    .map_err(|e| explained(shared, store, e))?;
    Ok(())
}

/// Finds out why the store takes no more records, if that is what `error` says.
fn explained(shared: &Shared, store: u64, error: Error) -> Error {
    if error != Error::Unexpected(STOPPED) {
        return error;
    }
    match stop_cause(shared, store) {
        Ok(Some(stop)) => Error::Stopped(stop),
        Ok(None) => error,
        Err(other) => other,
    }
}

/// What stopped the store, or `None` while it takes records. Fails if a call trapped.
pub fn stop_cause(shared: &Shared, store: u64) -> Result<Option<Stop>, Error> {
    let mut kind = 0;
    let mut text = [0u8; 512];
    let mut len = 0;
    // SAFETY: the pointers cover `kind`, `text`, and `len`.
    let status = call(shared, || unsafe {
        let (at, room) = (text.as_mut_ptr(), text.len());
        xf_stop_cause(store, &mut kind, at, room, &mut len)
    })?;
    let text = match status {
        OK => {
            let len = usize::try_from(len).expect("64 bits");
            String::from_utf8_lossy(&text[..len]).into_owned()
        }
        TOO_SMALL => "(message too long)".to_string(),
        _ => return Ok(None),
    };
    Ok(Some(match kind {
        STOP_DISK_FULL => Stop::DiskFull,
        STOP_FAILED => Stop::DiskFailed(text),
        STOP_DAMAGED => Stop::Damaged(text),
        _ => unreachable!("store.blood has no other kinds"),
    }))
}

pub fn store_config(shared: &Shared, store: u64) -> Result<Config, Error> {
    let mut fields = [0u64; 9];
    // SAFETY: the pointer covers `fields`.
    call(shared, || unsafe {
        xf_store_config(store, fields.as_mut_ptr(), fields.len())
    })?;
    Ok(config_of(fields))
}

/// Reads the verified manifest configuration at `path` without opening or locking the store.
pub fn read_config(path: &Path) -> Result<Config, Error> {
    let path = path_bytes(path)?;
    let mut fields = [0u64; 9];
    // SAFETY: the pointers cover `path` and `fields`.
    let status =
        unsafe { xf_read_config(path.as_ptr(), path.len(), fields.as_mut_ptr(), fields.len()) };
    status_result(status)?;
    Ok(config_of(fields))
}

pub fn store_memtable_bytes(shared: &Shared, store: u64) -> Result<u64, Error> {
    let mut bytes = 0;
    // SAFETY: the pointer goes to `bytes`.
    call(shared, || unsafe {
        xf_store_memtable_bytes(store, &mut bytes)
    })?;
    Ok(bytes)
}

pub fn store_trim_free_slabs(shared: &Shared, store: u64) -> Result<(), Error> {
    // SAFETY: takes no pointers.
    call(shared, || unsafe { xf_store_trim_free_slabs(store) })?;
    Ok(())
}

pub fn progress(shared: &Shared, store: u64) -> Result<Progress, Error> {
    let mut p = Progress {
        applied: 0,
        durable: 0,
        root_lsn: 0,
        root: [0; 32],
    };
    // SAFETY: the pointers go to separate fields of `p`.
    call(shared, || unsafe {
        let root = p.root.as_mut_ptr();
        xf_progress(
            store,
            &mut p.applied,
            &mut p.durable,
            &mut p.root_lsn,
            root,
            32,
        )
    })?;
    Ok(p)
}

pub fn snapshot(shared: &Shared, store: u64) -> Result<(u64, u64), Error> {
    let (mut raw, mut lsn) = (0, 0);
    // SAFETY: the pointers go to separate variables.
    call(shared, || unsafe { xf_snapshot(store, &mut raw, &mut lsn) })?;
    Ok((raw, lsn))
}

pub fn snapshot_share(shared: &Shared, snapshot: u64) -> Result<u64, Error> {
    let mut raw = 0;
    // SAFETY: the pointer goes to `raw`.
    call(shared, || unsafe { xf_snapshot_share(snapshot, &mut raw) })?;
    Ok(raw)
}

pub fn reader(shared: &Shared, store: u64) -> Result<u64, Error> {
    let mut raw = 0;
    // SAFETY: the pointer goes to `raw`.
    call(shared, || unsafe { xf_reader(store, &mut raw) })?;
    Ok(raw)
}

/// Makes another reader of the same store. Like the two calls below, it needs `reader` to itself.
pub fn reader_share(shared: &Shared, reader: u64) -> Result<u64, Error> {
    let mut raw = 0;
    // SAFETY: the pointer goes to `raw`.
    if let Err(error) = call(shared, || unsafe { xf_reader_share(reader, &mut raw) }) {
        if raw != 0 {
            reader_release(shared, raw);
        }
        return Err(error);
    }
    Ok(raw)
}

pub fn reader_snapshot(shared: &Shared, reader: u64) -> Result<(u64, u64), Error> {
    let (mut raw, mut lsn) = (0, 0);
    // SAFETY: the pointers go to separate variables.
    call(shared, || unsafe {
        xf_reader_snapshot(reader, &mut raw, &mut lsn)
    })?;
    Ok((raw, lsn))
}

/// The value of `key` now, which Blood lends until the next call on this reader.
pub fn reader_get(
    shared: &Shared,
    reader: u64,
    key: &[u8],
    wait: Wait,
) -> Result<Option<Lent>, Error> {
    let (context, in_memory) = (context_of(shared), wait.in_memory());
    let mut lent = Lent::EMPTY;
    // SAFETY: the pointer covers `key`, and `lent` lives until the call returns.
    let status = call(shared, || unsafe {
        let (at, len) = (key.as_ptr(), key.len());
        xf_reader_get(reader, context, at, len, in_memory, lent.address())
    })?;
    Ok((status != NONE).then_some(lent))
}

/// The value of `key`, which Blood lends until the next call on this snapshot.
pub fn snapshot_get(
    shared: &Shared,
    snapshot: u64,
    key: &[u8],
    wait: Wait,
) -> Result<Option<Lent>, Error> {
    let (context, in_memory) = (context_of(shared), wait.in_memory());
    let mut lent = Lent::EMPTY;
    // SAFETY: the pointer covers `key`, and `lent` lives until the call returns.
    let status = call(shared, || unsafe {
        let (at, len) = (key.as_ptr(), key.len());
        xf_snapshot_get(snapshot, context, at, len, in_memory, lent.address())
    })?;
    Ok((status != NONE).then_some(lent))
}

pub fn scan(
    shared: &Shared,
    snapshot: u64,
    from: &[u8],
    to: &[u8],
    is_backward: bool,
) -> Result<u64, Error> {
    let mut raw = 0;
    // SAFETY: the pointers cover live slices.
    call(shared, || unsafe {
        xf_scan(
            snapshot,
            from.as_ptr(),
            from.len(),
            to.as_ptr(),
            to.len(),
            is_backward.into(),
            &mut raw,
        )
    })?;
    Ok(raw)
}

/// The next pairs as `push_pair` in `read.blood` writes them, or nothing at the end. Blood lends
/// them until the next call on this scan.
pub fn scan_next(shared: &Shared, scan: u64, bytes_max: u64, wait: Wait) -> Result<Lent, Error> {
    let (context, in_memory) = (context_of(shared), wait.in_memory());
    let mut lent = Lent::EMPTY;
    // SAFETY: `lent` lives until the call returns.
    call(shared, || unsafe {
        xf_scan_next(scan, context, bytes_max, in_memory, lent.address())
    })?;
    Ok(lent)
}

/// Runs an operator. A panic must not unwind into Blood, so it stops the store here, and the
/// failure that is returned makes Blood trap and give up the call.
///
/// # Safety
///
/// `context` came from `context_of`, for a call that has not returned.
unsafe fn operate<R>(context: u64, failed: R, f: impl FnOnce(&Shared) -> R) -> R {
    // SAFETY: the caller of `call` holds the `Shared` until that returns.
    let shared = unsafe { &*(context as *const Shared) };
    shared.catch(|| f(shared)).unwrap_or(failed)
}

/// # Safety
///
/// `at` is readable for `len` bytes, or `len` is zero.
#[inline]
unsafe fn bytes<'a>(at: *const u8, len: usize) -> &'a [u8] {
    if len == 0 {
        &[]
    } else {
        // SAFETY: `at` is readable. An empty slice may come with any pointer, so not then.
        unsafe { slice::from_raw_parts(at, len) }
    }
}

/// Runs an operator that writes its result to `out`. Reports the whole length also if that did not
/// fit, so that Blood refuses it.
///
/// # Safety
///
/// As for `operate`. `out` is writable for `room` bytes, or `room` is zero, and `len` is writable.
/// Nothing else refers to them.
unsafe fn write_result(
    context: u64,
    (out, room): (*mut u8, usize),
    len: *mut u64,
    f: impl FnOnce(&Shared, &mut Output<'_>),
) -> i32 {
    let room = if room == 0 {
        &mut []
    } else {
        // SAFETY: the caller's promise. Blood has filled it with zeros.
        unsafe { slice::from_raw_parts_mut(out, room) }
    };
    // SAFETY: the caller's promise.
    unsafe {
        operate(context, HOST_FAILED, |shared| {
            let mut out = Output::new(room);
            f(shared, &mut out);
            *len = out.len() as u64;
            HOST_OK
        })
    }
}

/// Takes note of bytes that Blood lends.
///
/// # Safety
///
/// `lent` came from `Lent::address`, for a call that has not returned.
#[unsafe(no_mangle)]
unsafe extern "C" fn xf_host_lend(lent: u64, at: *const u8, len: usize) {
    // SAFETY: the caller of `Lent::address` holds it until its call returns.
    unsafe { *(lent as *mut Lent) = Lent { at, len } }
}

/// # Safety
///
/// `context` came from `context_of`, for a call that has not returned.
#[unsafe(no_mangle)]
unsafe extern "C" fn xf_host_id(context: u64) -> u64 {
    // SAFETY: Blood passes the context on as it got it; `call` keeps `Shared` alive until it
    // returns, and `id` does not change after `Shared::new`.
    unsafe { (*(context as *const Shared)).id }
}

#[unsafe(no_mangle)]
#[allow(clippy::too_many_arguments)]
unsafe extern "C" fn xf_host_apply(
    context: u64,
    key: *const u8,
    key_len: usize,
    has_value: u32,
    value: *const u8,
    value_len: usize,
    operand: *const u8,
    operand_len: usize,
    out: *mut u8,
    out_len: usize,
    len: *mut u64,
) -> i32 {
    // SAFETY: Blood passes live slices, and `out` and `len` that nothing else refers to.
    unsafe {
        write_result(context, (out, out_len), len, |s, out| {
            let value = (has_value != 0).then(|| bytes(value, value_len));
            let key = bytes(key, key_len);
            s.operators
                .apply(key, value, bytes(operand, operand_len), out);
        })
    }
}

#[unsafe(no_mangle)]
#[allow(clippy::too_many_arguments)]
unsafe extern "C" fn xf_host_combine(
    context: u64,
    key: *const u8,
    key_len: usize,
    older: *const u8,
    older_len: usize,
    newer: *const u8,
    newer_len: usize,
    out: *mut u8,
    out_len: usize,
    len: *mut u64,
) -> i32 {
    // SAFETY: as in `xf_host_apply`.
    unsafe {
        write_result(context, (out, out_len), len, |s, out| {
            let (older, newer) = (bytes(older, older_len), bytes(newer, newer_len));
            s.operators.combine(bytes(key, key_len), older, newer, out);
        })
    }
}

#[unsafe(no_mangle)]
unsafe extern "C" fn xf_host_keep(
    context: u64,
    key: *const u8,
    key_len: usize,
    value: *const u8,
    value_len: usize,
) -> i32 {
    // SAFETY: as in `xf_host_apply`.
    unsafe {
        operate(context, HOST_FAILED, |s| {
            s.operators
                .keep(bytes(key, key_len), bytes(value, value_len))
                .into()
        })
    }
}
