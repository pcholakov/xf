//! The calls between Rust and Blood. `store.blood` and `operators.blood` are the other side.

use std::ffi::{CStr, c_char};
use std::os::fd::RawFd;
use std::path::Path;
use std::slice;

use crate::{Config, Error, LocalOptions, LogRange, Progress, Shared, Stop, Write};

#[cfg(test)]
#[path = "boundary_tests.rs"]
mod boundary_tests;

const TRAPPED: i32 = 0;
const OK: i32 = 1;
const NONE: i32 = 2;
const TOO_SMALL: i32 = 3;
const STOPPED: i32 = -14;
const WOULD_BLOCK: i32 = -17;
const WAITING: i32 = -19;
const STOP_DISK_FULL: u32 = 0;
const STOP_FAILED: u32 = 1;
const STOP_DAMAGED: u32 = 2;
const HOST_OK: i32 = 0;
const HOST_FAILED: i32 = -1;

unsafe extern "C" {
    fn xf_create(
        path: *const u8,
        path_len: usize,
        trimmed: u64,
        highest: u64,
        config: *const u64,
        config_len: usize,
        snapshot_disk_bytes_max: u64,
        snapshot_memory_bytes_max: u64,
        cache_bytes_max: u64,
        context: u64,
        store: *mut u64,
        lock: *mut i32,
    ) -> i32;
    fn xf_open(
        path: *const u8,
        path_len: usize,
        trimmed: u64,
        highest: u64,
        snapshot_disk_bytes_max: u64,
        snapshot_memory_bytes_max: u64,
        cache_bytes_max: u64,
        context: u64,
        store: *mut u64,
        lock: *mut i32,
    ) -> i32;
    fn xf_close(store: u64) -> i32;
    fn xf_apply(
        store: u64,
        context: u64,
        lsn: u64,
        writes: *const u8,
        writes_len: usize,
        is_checkpoint: u32,
    ) -> i32;
    fn xf_lend(store: u64, loan: *mut u64) -> i32;
    fn xf_loan_advance(loan: u64, context: u64, bytes: u64) -> i32;
    fn xf_take_back(store: u64, loan: u64, is_over: u32) -> i32;
    fn xf_publish(store: u64) -> i32;
    fn xf_stop_cause(
        store: u64,
        kind: *mut u32,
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
    fn xf_record_bytes_max(store: u64, bytes: *mut u64) -> i32;
    fn xf_snapshot(store: u64, snapshot: *mut u64, lsn: *mut u64) -> i32;
    fn xf_reader(store: u64, reader: *mut u64) -> i32;
    fn xf_reader_release(reader: u64) -> i32;
    fn xf_reader_snapshot(reader: u64, snapshot: *mut u64, lsn: *mut u64) -> i32;
    fn xf_snapshot_release(snapshot: u64) -> i32;
    fn xf_snapshot_get(
        snapshot: u64,
        context: u64,
        key: *const u8,
        key_len: usize,
        in_memory: u32,
        out: *mut u8,
        out_len: usize,
        len: *mut u64,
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
    fn xf_scan_next(
        scan: u64,
        context: u64,
        bytes_max: u64,
        in_memory: u32,
        out: *mut u8,
        out_len: usize,
        len: *mut u64,
    ) -> i32;
    fn xf_scan_close(scan: u64) -> i32;
    fn xf_group_create(
        path: *const u8,
        path_len: usize,
        config: *const u64,
        config_len: usize,
        snapshot_disk_bytes_max: u64,
        snapshot_memory_bytes_max: u64,
        cache_bytes_max: *const u64,
        stores: usize,
        context: u64,
        group: *mut u64,
    ) -> i32;
    fn xf_group_open(
        path: *const u8,
        path_len: usize,
        snapshot_disk_bytes_max: u64,
        snapshot_memory_bytes_max: u64,
        cache_bytes_max: *const u64,
        stores: usize,
        context: u64,
        group: *mut u64,
    ) -> i32;
    fn xf_group_close(group: u64) -> i32;
    fn xf_group_apply(
        group: u64,
        context: u64,
        lsn: u64,
        writes: *const u8,
        writes_len: usize,
        is_checkpoint: u32,
    ) -> i32;
    fn xf_group_publish(group: u64) -> i32;
    fn xf_group_progress(
        group: u64,
        applied: *mut u64,
        durable: *mut u64,
        root_lsn: *mut u64,
        root: *mut u8,
        root_len: usize,
    ) -> i32;
    fn xf_group_snapshot(group: u64, store: u64, snapshot: *mut u64, lsn: *mut u64) -> i32;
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

fn context_of(shared: &Shared) -> u64 {
    std::ptr::from_ref(shared) as u64
}

/// Makes one call, unless the store has stopped. Stops it if the call traps.
///
/// Returns the positive statuses. Every other function here goes through this one.
fn call(shared: &Shared, f: impl FnOnce() -> i32) -> Result<i32, Error> {
    if let Some(stop) = shared.stop.get() {
        return Err(Error::Stopped(stop.clone()));
    }
    let status = f();
    if let Some(stop) = shared.stop.get() {
        // An operator panicked, here or on another thread.
        return Err(Error::Stopped(stop.clone()));
    }
    match status {
        TRAPPED => {
            // SAFETY: the message belongs to this thread, and stays until its next call.
            let message = unsafe { CStr::from_ptr(blood_last_trap_msg()) };
            let trap = Stop::Trapped(message.to_string_lossy().into_owned());
            Err(Error::Stopped(shared.stop.get_or_init(|| trap).clone()))
        }
        WOULD_BLOCK => Err(Error::WouldBlock),
        status if status > 0 => Ok(status),
        status => Err(Error::Refused(status)),
    }
}

/// A group of `caches.len()` stores in one directory: a new one if there is a `config`.
pub fn group_start(
    shared: &Shared,
    path: &Path,
    config: Option<Config>,
    options: LocalOptions,
    caches: &[u64],
) -> Result<u64, Error> {
    let path = path.as_os_str().as_encoded_bytes();
    let config = config.map(fields);
    let mut group = 0;
    // SAFETY: as in `create`.
    call(shared, || unsafe {
        match &config {
            Some(config) => xf_group_create(
                path.as_ptr(),
                path.len(),
                config.as_ptr(),
                config.len(),
                options.snapshot_disk_bytes_max,
                options.snapshot_memory_bytes_max,
                caches.as_ptr(),
                caches.len(),
                context_of(shared),
                &mut group,
            ),
            None => xf_group_open(
                path.as_ptr(),
                path.len(),
                options.snapshot_disk_bytes_max,
                options.snapshot_memory_bytes_max,
                caches.as_ptr(),
                caches.len(),
                context_of(shared),
                &mut group,
            ),
        }
    })?;
    Ok(group)
}

pub fn group_close(shared: &Shared, group: u64) {
    // SAFETY: takes no pointers.
    let _ = call(shared, || unsafe { xf_group_close(group) });
}

pub fn group_apply(
    shared: &Shared,
    group: u64,
    lsn: u64,
    writes: &[u8],
    is_checkpoint: bool,
) -> Result<(), Error> {
    // SAFETY: as in `create`.
    call(shared, || unsafe {
        xf_group_apply(
            group,
            context_of(shared),
            lsn,
            writes.as_ptr(),
            writes.len(),
            is_checkpoint.into(),
        )
    })?;
    Ok(())
}

pub fn group_publish(shared: &Shared, group: u64) -> Result<(), Error> {
    // SAFETY: takes no pointers.
    call(shared, || unsafe { xf_group_publish(group) })?;
    Ok(())
}

pub fn group_progress(shared: &Shared, group: u64) -> Result<Progress, Error> {
    let mut p = Progress {
        applied: 0,
        durable: 0,
        root_lsn: 0,
        root: [0; 32],
    };
    // SAFETY: the pointers go to separate fields of `p`.
    call(shared, || unsafe {
        let root = p.root.as_mut_ptr();
        xf_group_progress(
            group,
            &mut p.applied,
            &mut p.durable,
            &mut p.root_lsn,
            root,
            32,
        )
    })?;
    Ok(p)
}

pub fn group_snapshot(shared: &Shared, group: u64, store: u64) -> Result<(u64, u64), Error> {
    let (mut raw, mut lsn) = (0, 0);
    // SAFETY: the pointers go to separate variables.
    call(shared, || unsafe {
        xf_group_snapshot(group, store, &mut raw, &mut lsn)
    })?;
    Ok((raw, lsn))
}

fn fields(c: Config) -> [u64; 8] {
    [
        c.memtable_bytes_max,
        c.cycle_records_max,
        c.record_bytes_max,
        c.table_bytes_target,
        c.block_bytes_target,
        c.level_1_bytes_max,
        c.level_growth,
        c.levels,
    ]
}

pub fn create(
    shared: &Shared,
    path: &Path,
    log: LogRange,
    c: Config,
    options: LocalOptions,
) -> Result<(u64, RawFd), Error> {
    let path = path.as_os_str().as_encoded_bytes();
    let config = fields(c);
    let (mut store, mut lock) = (0, -1);
    // SAFETY: the pointers cover live slices. `shared` outlives the call, as `context` must.
    call(shared, || unsafe {
        xf_create(
            path.as_ptr(),
            path.len(),
            log.trimmed,
            log.highest,
            config.as_ptr(),
            config.len(),
            options.snapshot_disk_bytes_max,
            options.snapshot_memory_bytes_max,
            options.cache_bytes_max,
            context_of(shared),
            &mut store,
            &mut lock,
        )
    })?;
    Ok((store, lock))
}

pub fn open(
    shared: &Shared,
    path: &Path,
    log: LogRange,
    options: LocalOptions,
) -> Result<(u64, RawFd), Error> {
    let path = path.as_os_str().as_encoded_bytes();
    let (mut store, mut lock) = (0, -1);
    // SAFETY: as in `create`.
    call(shared, || unsafe {
        xf_open(
            path.as_ptr(),
            path.len(),
            log.trimmed,
            log.highest,
            options.snapshot_disk_bytes_max,
            options.snapshot_memory_bytes_max,
            options.cache_bytes_max,
            context_of(shared),
            &mut store,
            &mut lock,
        )
    })?;
    Ok((store, lock))
}

/// Returns whether the store was closed. One that has stopped for good is not, because a lock in it
/// may be lost. The same goes for those below: their memory stays taken.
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

pub fn reader_release(shared: &Shared, reader: u64) {
    // SAFETY: takes no pointers.
    let _ = call(shared, || unsafe { xf_reader_release(reader) });
}

pub fn scan_close(shared: &Shared, scan: u64) {
    // SAFETY: takes no pointers.
    let _ = call(shared, || unsafe { xf_scan_close(scan) });
}

/// Applies `writes`, a run of what `encode` makes.
pub fn apply(
    shared: &Shared,
    store: u64,
    lsn: u64,
    writes: &[u8],
    is_checkpoint: bool,
) -> Result<(), Error> {
    // SAFETY: as in `create`.
    call(shared, || unsafe {
        let context = context_of(shared);
        xf_apply(
            store,
            context,
            lsn,
            writes.as_ptr(),
            writes.len(),
            is_checkpoint.into(),
        )
    })
    .map_err(|e| explained(shared, store, e))?;
    Ok(())
}

/// Adds one write: its kind, the lengths of its key and body as little-endian `u32`, then both.
/// Returns the two lengths.
pub fn encode(write: &Write, out: &mut Vec<u8>) -> [u32; 2] {
    let (kind, key, body): (u8, &[u8], &[u8]) = match *write {
        Write::Put { key, value } => (0, key, value),
        Write::Delete { key } => (1, key, &[]),
        Write::Merge { key, operand } => (2, key, operand),
    };
    out.push(kind);
    let lengths =
        [key, body].map(|part| u32::try_from(part.len()).expect("keys and values are below 4 GiB"));
    for len in lengths {
        out.extend_from_slice(&len.to_le_bytes());
    }
    out.extend_from_slice(key);
    out.extend_from_slice(body);
    lengths
}

pub fn publish(shared: &Shared, store: u64) -> Result<(), Error> {
    // SAFETY: takes no pointers.
    call(shared, || unsafe { xf_publish(store) }).map_err(|e| explained(shared, store, e))?;
    Ok(())
}

/// Whether `error` says that a record needs work that is lent out.
pub fn is_waiting(error: &Error) -> bool {
    *error == Error::Refused(WAITING)
}

/// Lends out the store's next work, if there is any and none is lent already.
pub fn lend(shared: &Shared, store: u64) -> Result<Option<u64>, Error> {
    let mut loan = 0;
    // SAFETY: the pointer goes to `loan`.
    let status = call(shared, || unsafe { xf_lend(store, &mut loan) })?;
    Ok((status == OK).then_some(loan))
}

/// Does about `bytes` of the work. Returns whether some is left.
pub fn loan_advance(shared: &Shared, loan: u64, bytes: u64) -> Result<bool, Error> {
    // SAFETY: takes no pointers, except `context`, whose `shared` outlives the call.
    let status = call(shared, || unsafe {
        xf_loan_advance(loan, context_of(shared), bytes)
    })?;
    Ok(status == OK)
}

/// Gives a loan back. If it is not over, the store can only be closed after this.
pub fn take_back(shared: &Shared, store: u64, loan: u64, is_over: bool) -> Result<(), Error> {
    // SAFETY: takes no pointers.
    call(shared, || unsafe {
        xf_take_back(store, loan, is_over.into())
    })
    .map_err(|e| explained(shared, store, e))?;
    Ok(())
}

/// Finds out why the store takes no more records, if that is what `error` says.
fn explained(shared: &Shared, store: u64, error: Error) -> Error {
    if error != Error::Refused(STOPPED) {
        return error;
    }
    let mut kind = 0;
    let mut text = vec![0; 4096];
    // SAFETY: as in `snapshot_get`, and `kind` is separate.
    let asked = fill(shared, &mut text, |out, len| unsafe {
        let (at, room) = (out.as_mut_ptr(), out.len());
        xf_stop_cause(store, &mut kind, at, room, len)
    });
    if let Err(other) = asked {
        return other;
    }
    let text = String::from_utf8_lossy(&text).into_owned();
    Error::Stopped(match kind {
        STOP_DISK_FULL => Stop::DiskFull,
        STOP_FAILED => Stop::DiskFailed(text),
        STOP_DAMAGED => Stop::Damaged(text),
        _ => unreachable!("store.blood has no other kinds"),
    })
}

pub fn record_bytes_max(shared: &Shared, store: u64) -> Result<u64, Error> {
    let mut bytes = 0;
    // SAFETY: the pointer goes to `bytes`.
    call(shared, || unsafe { xf_record_bytes_max(store, &mut bytes) })?;
    Ok(bytes)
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

pub fn reader(shared: &Shared, store: u64) -> Result<u64, Error> {
    let mut raw = 0;
    // SAFETY: the pointer goes to `raw`.
    call(shared, || unsafe { xf_reader(store, &mut raw) })?;
    Ok(raw)
}

/// Only one thread at a time may use the reader.
pub fn reader_snapshot(shared: &Shared, reader: u64) -> Result<(u64, u64), Error> {
    let (mut raw, mut lsn) = (0, 0);
    // SAFETY: the pointers go to separate variables.
    call(shared, || unsafe {
        xf_reader_snapshot(reader, &mut raw, &mut lsn)
    })?;
    Ok((raw, lsn))
}

pub fn snapshot_get(
    shared: &Shared,
    snapshot: u64,
    key: &[u8],
    wait: Wait,
    buffer: &mut Vec<u8>,
) -> Result<Option<Vec<u8>>, Error> {
    buffer.resize(buffer.capacity().max(4096), 0);
    // SAFETY: `out` is writable for the length passed, and nothing else refers to it.
    let status = fill(shared, buffer, |out, len| unsafe {
        let (at, room) = (out.as_mut_ptr(), out.len());
        xf_snapshot_get(
            snapshot,
            context_of(shared),
            key.as_ptr(),
            key.len(),
            wait.in_memory(),
            at,
            room,
            len,
        )
    })?;
    Ok((status != NONE).then(|| buffer.clone()))
}

/// Makes a call that writes to a buffer, a second time if the buffer was too small. The engine
/// keeps the answer in between, so the second call only copies it.
fn fill(
    shared: &Shared,
    out: &mut Vec<u8>,
    mut f: impl FnMut(&mut [u8], &mut u64) -> i32,
) -> Result<i32, Error> {
    let mut len = 0;
    let mut status = call(shared, || f(out, &mut len))?;
    if status == TOO_SMALL {
        out.resize(usize::try_from(len).expect("64 bits"), 0);
        status = call(shared, || f(out, &mut len))?;
        assert!(
            status != TOO_SMALL,
            "a second call needs no more room than the first"
        );
    }
    if status == OK {
        out.truncate(usize::try_from(len).expect("64 bits"));
    }
    Ok(status)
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

pub fn scan_next(
    shared: &Shared,
    scan: u64,
    bytes_max: u64,
    wait: Wait,
    buffer: &mut Vec<u8>,
) -> Result<Vec<crate::Pair>, Error> {
    buffer.resize(buffer.capacity().max(4096), 0);
    // SAFETY: as in `snapshot_get`.
    let status = fill(shared, buffer, |out, len| unsafe {
        let (at, room) = (out.as_mut_ptr(), out.len());
        let context = context_of(shared);
        xf_scan_next(scan, context, bytes_max, wait.in_memory(), at, room, len)
    })?;
    if status == NONE {
        return Ok(Vec::new());
    }
    let mut pairs = Vec::new();
    let mut rest = buffer.as_slice();
    while !rest.is_empty() {
        let key_len = take_len(&mut rest);
        let value_len = take_len(&mut rest);
        let (key, after) = rest.split_at(key_len);
        let (value, after) = after.split_at(value_len);
        pairs.push((key.to_vec(), value.to_vec()));
        rest = after;
    }
    Ok(pairs)
}

fn take_len(rest: &mut &[u8]) -> usize {
    let (len, after) = rest
        .split_first_chunk::<4>()
        .expect("store.blood wrote whole pairs");
    *rest = after;
    u32::from_le_bytes(*len) as usize // Fits: `usize` has 64 bits here.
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
unsafe fn bytes<'a>(at: *const u8, len: usize) -> &'a [u8] {
    if len == 0 {
        &[]
    } else {
        // SAFETY: `at` is readable. An empty slice may come with any pointer, so not then.
        unsafe { slice::from_raw_parts(at, len) }
    }
}

/// Copies what fits, but reports the whole length, so that Blood refuses a result that is too long.
///
/// # Safety
///
/// `out` is writable for `room` bytes, or `room` is zero, and `len` is writable.
unsafe fn give(result: &[u8], out: *mut u8, room: usize, len: *mut u64) -> i32 {
    // SAFETY: the count is within both. `result` is Rust's own, so the two do not overlap.
    unsafe {
        if room > 0 {
            std::ptr::copy_nonoverlapping(result.as_ptr(), out, result.len().min(room));
        }
        *len = result.len() as u64;
    }
    HOST_OK
}

#[unsafe(no_mangle)]
unsafe extern "C" fn xf_host_id(context: u64) -> u64 {
    // SAFETY: Blood passes the context on as it got it.
    unsafe { operate(context, 0, |s| s.id) }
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
        operate(context, HOST_FAILED, |s| {
            let value = (has_value != 0).then(|| bytes(value, value_len));
            let key = bytes(key, key_len);
            let result = s.operators.apply(key, value, bytes(operand, operand_len));
            give(&result, out, out_len, len)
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
        operate(context, HOST_FAILED, |s| {
            let (older, newer) = (bytes(older, older_len), bytes(newer, newer_len));
            let result = s.operators.combine(bytes(key, key_len), older, newer);
            give(&result, out, out_len, len)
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
