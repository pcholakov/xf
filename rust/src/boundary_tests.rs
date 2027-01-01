//! Threads that call the store with anything: numbers of every kind, closed ones and made-up ones,
//! writes that a fuzzer has harmed, buffers of any size, and operators that fail in the middle.
//!
//! `cargo test` runs a few seeds. `XF_BOUNDARY_SEEDS=START:COUNT` runs others, and
//! `trial/boundary.sh` runs them for hours with the address sanitizer. A seed repeats what each
//! thread does, but not how the threads take turns.

#![allow(
    clippy::cast_possible_truncation,
    clippy::unwrap_used,
    reason = "a test may fail this way, and its numbers are small or random"
)]

use std::collections::BTreeSet;
use std::os::fd::FromRawFd;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Barrier, Mutex, mpsc};
use std::thread;
use std::time::Duration;

use super::*;
use crate::{Operators, Output};

#[test]
fn too_busy_status_maps_to_its_error() {
    assert_eq!(error_of(TOO_BUSY), Error::TooBusy);
    assert_eq!(status_result(TOO_BUSY), Err(Error::TooBusy));
}

#[test]
fn snapshot_share_refuses_null_output_and_invalid_handles() {
    let dir = std::env::temp_dir().join(format!("xf-boundary-share-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let shared = Shared::new(Fickle {
        calls: AtomicU64::new(0),
        fails_every: 0,
    });
    let (store, _lock, _) = create(
        0,
        &shared,
        &dir.join("s"),
        LogRange::default(),
        Config::default(),
        LocalOptions::default(),
    )
    .unwrap();
    let (snap, _lsn) = snapshot(&shared, store).unwrap();
    let mut out = 777u64;
    // A null output is refused even for a live snapshot, and writes nothing.
    // SAFETY: the null output needs no writable memory.
    let result = call(&shared, || unsafe {
        xf_snapshot_share(snap, std::ptr::null_mut())
    });
    assert_eq!(result, Err(Error::Unexpected(INVALID)));
    assert_eq!(out, 777);
    // An unknown handle is refused too, and leaves its output alone.
    // SAFETY: the pointer goes to `out`, which nothing else refers to.
    let result = call(&shared, || unsafe { xf_snapshot_share(u64::MAX, &mut out) });
    assert_eq!(result, Err(Error::Unexpected(INVALID)));
    assert_eq!(out, 777);
    // The refused calls left the snapshot usable.
    // SAFETY: the pointer goes to `out`, which nothing else refers to.
    let result = call(&shared, || unsafe { xf_snapshot_share(snap, &mut out) });
    assert_eq!(result, Ok(OK));
    assert_ne!(out, 0);
    snapshot_release(&shared, snap);
    snapshot_release(&shared, out);
    assert!(close(&shared, store));
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn reader_share_refuses_null_output_and_invalid_handles() {
    let dir = std::env::temp_dir().join(format!("xf-boundary-reader-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let shared = Shared::new(Fickle {
        calls: AtomicU64::new(0),
        fails_every: 0,
    });
    let (log, config, options) = (
        LogRange::default(),
        Config::default(),
        LocalOptions::default(),
    );
    let (store, _lock, _) = create(0, &shared, &dir.join("s"), log, config, options).unwrap();
    let first = reader(&shared, store).unwrap();
    let mut out = 777u64;
    // SAFETY: the null output needs no writable memory.
    let result = call(&shared, || unsafe {
        xf_reader_share(first, std::ptr::null_mut())
    });
    assert_eq!(result, Err(Error::Unexpected(INVALID)));
    for number in [u64::MAX, store] {
        // SAFETY: the pointer goes to `out`, which nothing else refers to.
        let result = call(&shared, || unsafe { xf_reader_share(number, &mut out) });
        assert_eq!(result, Err(Error::Unexpected(INVALID)));
        assert_eq!(out, 777);
    }
    // The refused calls left the reader usable, and its share outlives it.
    let second = reader_share(&shared, first).unwrap();
    assert_ne!(second, first);
    reader_release(&shared, first);
    assert!(matches!(
        reader_get(&shared, first, b"key", Wait::ForDisk),
        Err(Error::Unexpected(INVALID))
    ));
    assert!(matches!(
        reader_get(&shared, second, b"key", Wait::ForDisk),
        Ok(None)
    ));
    assert!(close(&shared, store));
    assert!(matches!(
        reader_get(&shared, second, b"key", Wait::Never),
        Err(Error::StoreClosed)
    ));
    reader_release(&shared, second);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn apply_refuses_modes_that_mean_nothing() {
    let dir = std::env::temp_dir().join(format!("xf-boundary-mode-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let shared = Shared::new(Fickle {
        calls: AtomicU64::new(0),
        fails_every: 0,
    });
    let (log, config, options) = (
        LogRange::default(),
        Config::default(),
        LocalOptions::default(),
    );
    let (store, _lock, _) = create(0, &shared, &dir.join("s"), log, config, options).unwrap();
    let apply_as = |mode| {
        let (context, none) = (context_of(&shared), [0u8; 0]);
        // SAFETY: the pointer covers no bytes, and `context` belongs to `shared`.
        call(&shared, || unsafe {
            xf_apply(store, context, 1, none.as_ptr(), 0, mode)
        })
    };
    for mode in [-1, 5, i32::MIN, i32::MAX] {
        assert_eq!(apply_as(mode), Err(Error::Unexpected(INVALID)));
        assert_eq!(progress(&shared, store).unwrap().applied, 0);
    }
    // The last mode that means something. A new store has work to lend before it takes a seal.
    assert_eq!(APPLY_TRY_SEAL, 4);
    assert_eq!(apply_as(APPLY_TRY_SEAL), Err(Error::Unexpected(WAITING)));
    assert_eq!(apply_as(APPLY_CHECKPOINT), Ok(OK));
    assert_eq!(progress(&shared, store).unwrap().applied, 1);
    assert!(close(&shared, store));
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn store_config_refuses_bad_lengths_and_invalid_handles() {
    let dir = std::env::temp_dir().join(format!("xf-boundary-config-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let shared = Shared::new(Fickle {
        calls: AtomicU64::new(0),
        fails_every: 0,
    });
    let config = Config::default().staggered(3, 12).unwrap();
    let (store, _lock, _) = create(
        0,
        &shared,
        &dir.join("s"),
        LogRange::default(),
        config,
        LocalOptions::default(),
    )
    .unwrap();
    let mut fields = [77u64; 10];
    for bad_len in [0usize, 8, 10] {
        // SAFETY: `fields` has 10 elements, covering `bad_len`.
        let res = call(&shared, || unsafe {
            xf_store_config(store, fields.as_mut_ptr(), bad_len)
        });
        assert_eq!(res, Err(Error::Unexpected(INVALID)));
        assert_eq!(fields, [77u64; 10]);
    }
    // SAFETY: `fields` covers 9 elements.
    let res = call(&shared, || unsafe {
        xf_store_config(u64::MAX, fields.as_mut_ptr(), 9)
    });
    assert_eq!(res, Err(Error::Unexpected(INVALID)));
    assert_eq!(fields, [77u64; 10]);
    assert_eq!(store_config(&shared, store).unwrap(), config);
    assert!(close(&shared, store));
    assert_eq!(
        store_config(&shared, store),
        Err(Error::Unexpected(INVALID))
    );
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn read_config_refuses_bad_lengths_and_bad_utf8() {
    let dir = std::env::temp_dir().join(format!("xf-boundary-readcfg-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let store_dir = dir.join("s");
    let shared = Shared::new(Fickle {
        calls: AtomicU64::new(0),
        fails_every: 0,
    });
    let config = Config::default().staggered(5, 24).unwrap();
    let (store, _lock, _) = create(
        0,
        &shared,
        &store_dir,
        LogRange::default(),
        config,
        LocalOptions::default(),
    )
    .unwrap();
    let path_str = store_dir.to_str().unwrap().as_bytes();
    let mut fields = [55u64; 10];
    for bad_len in [0usize, 8, 10] {
        // SAFETY: `path_str` and `fields[..bad_len]` are valid.
        let status = unsafe {
            xf_read_config(
                path_str.as_ptr(),
                path_str.len(),
                fields.as_mut_ptr(),
                bad_len,
            )
        };
        assert_eq!(status, INVALID);
        assert_eq!(fields, [55u64; 10]);
    }
    let bad_utf8 = [0xffu8, 0xfe];
    // SAFETY: `bad_utf8` and `fields[..9]` are valid.
    let status =
        unsafe { xf_read_config(bad_utf8.as_ptr(), bad_utf8.len(), fields.as_mut_ptr(), 9) };
    assert_eq!(status, INVALID);
    assert_eq!(fields, [55u64; 10]);
    // Succeeds even while the store is still open and locked.
    assert_eq!(read_config(&store_dir).unwrap(), config);
    assert!(close(&shared, store));
    assert_eq!(read_config(&store_dir).unwrap(), config);
    let _ = std::fs::remove_dir_all(&dir);
}

/// Another store's loan would put that one's tables in the place of the writes here.
#[test]
fn a_store_does_not_take_the_loan_of_another() {
    let dir = std::env::temp_dir().join(format!("xf-boundary-loan-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let shared = Shared::new(Fickle {
        calls: AtomicU64::new(0),
        fails_every: 0,
    });
    let finish = |loan| while loan_advance(&shared, loan, u64::MAX).unwrap() {};
    let log = LogRange {
        trimmed: 0,
        highest: 1,
    };
    let (config, options) = (Config::default(), LocalOptions::default());
    let stores = ["a", "b"].map(|name| {
        let (store, _lock, _) = create(0, &shared, &dir.join(name), log, config, options).unwrap();
        // A new store has nothing to do, but goes on so far that it can take a seal.
        assert_eq!(lend(&shared, store), Ok(None));
        let mut writes = Vec::new();
        let (key, value) = (name.as_bytes(), name.as_bytes());
        encode(&Write::Put { key, value }, &mut writes);
        apply(&shared, store, 1, &writes, Mode::Seal).unwrap();
        let loan = lend(&shared, store).unwrap().unwrap();
        finish(loan);
        (store, loan)
    });
    let [(a, loan_a), (b, loan_b)] = stores;
    let (own, none) = (LoanId { slot: a, ..loan_a }, LoanId { slot: 0, ..loan_a });
    for (store, loan) in [(a, loan_b), (b, loan_a), (a, own), (a, none)] {
        for is_over in [true, false] {
            let refused = take_back(&shared, store, loan, is_over);
            assert_eq!(refused, Err(Error::Unexpected(INVALID)));
        }
    }
    for (name, store, loan) in [("a", a, loan_a), ("b", b, loan_b)] {
        take_back(&shared, store, loan, true).unwrap();
        // The next loan publishes the root of the seal.
        let loan = lend(&shared, store).unwrap().unwrap();
        finish(loan);
        take_back(&shared, store, loan, true).unwrap();
        assert!(close(&shared, store));
        let (store, _lock, _) = open(0, &shared, &dir.join(name), log, options).unwrap();
        let (snapshot, lsn) = snapshot(&shared, store).unwrap();
        assert_eq!(lsn, 1);
        let value = snapshot_get(&shared, snapshot, name.as_bytes(), Wait::ForDisk);
        // SAFETY: Blood lends the value until the next call on `snapshot`.
        let value = unsafe { value.unwrap().unwrap().bytes() };
        assert_eq!(value, name.as_bytes());
        snapshot_release(&shared, snapshot);
        assert!(close(&shared, store));
    }
    let _ = std::fs::remove_dir_all(&dir);
}

/// A new store in a directory of its own, which has a table to make.
fn sealed_store(name: &str) -> (PathBuf, Arc<Shared>, u64) {
    let dir = std::env::temp_dir().join(format!("xf-boundary-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let shared = Shared::new(Fickle {
        calls: AtomicU64::new(0),
        fails_every: 0,
    });
    let (log, config, options) = (
        LogRange::default(),
        Config::default(),
        LocalOptions::default(),
    );
    let (store, _lock, _) = create(0, &shared, &dir.join("s"), log, config, options).unwrap();
    assert_eq!(lend(&shared, store), Ok(None));
    let mut writes = Vec::new();
    let (key, value) = (b"key", b"value");
    encode(&Write::Put { key, value }, &mut writes);
    apply(&shared, store, 1, &writes, Mode::Seal).unwrap();
    (dir, shared, store)
}

/// A host that repeats a call, or gives a loan back too early, harms neither the store nor the loan
/// that is out.
#[test]
fn only_a_loan_that_is_out_and_over_can_be_taken_back() {
    let (dir, shared, store) = sealed_store("late-loan");
    let refused = Err(Error::Unexpected(INVALID));
    let refuses = |loan: LoanId| {
        for is_over in [true, false] {
            assert_eq!(take_back(&shared, store, loan, is_over), refused);
        }
        assert_eq!(
            loan_advance(&shared, loan, 1),
            Err(Error::Unexpected(INVALID))
        );
    };
    let finish = |loan| while loan_advance(&shared, loan, u64::MAX).unwrap() {};

    // The first makes the table, and the second publishes the root.
    let first = lend(&shared, store).unwrap().unwrap();
    assert_eq!(take_back(&shared, store, first, true), refused);
    finish(first);
    take_back(&shared, store, first, true).unwrap();
    refuses(first);
    let second = lend(&shared, store).unwrap().unwrap();
    assert_eq!(second.slot, first.slot);
    assert_eq!(second.serial, first.serial + 1);
    refuses(first);
    assert_eq!(take_back(&shared, store, second, true), refused);
    assert_eq!(progress(&shared, store).unwrap().durable, 0);
    finish(second);
    refuses(first);
    refuses(LoanId {
        serial: second.serial + 1,
        ..second
    });
    take_back(&shared, store, second, true).unwrap();
    refuses(second);
    assert_eq!(progress(&shared, store).unwrap().durable, 1);
    apply(&shared, store, 2, &[], Mode::Checkpoint).unwrap();
    assert!(close(&shared, store));
    refuses(second);
    let _ = std::fs::remove_dir_all(&dir);
}

/// Threads ask for work while the store closes. All of it is lent, so none may get any: not even
/// between the moment that `close` drops the loan and the end of the store.
#[test]
fn a_store_that_closes_lends_nothing() {
    for round in 0..CLOSE_ROUNDS {
        let (dir, shared, store) = sealed_store(&format!("close-{round}"));
        let loan = lend(&shared, store).unwrap().unwrap();
        let began = Barrier::new(4);
        let lent = thread::scope(|scope| {
            let ask = || {
                began.wait();
                loop {
                    match lend(&shared, store) {
                        Ok(None) | Err(Error::Unexpected(BUSY)) => {}
                        Err(Error::Unexpected(INVALID)) => return None, // It is closed.
                        other => return Some(other),
                    }
                }
            };
            let threads = [(); 3].map(|()| scope.spawn(ask));
            began.wait();
            while !close(&shared, store) && shared.stop.get().is_none() {
                std::hint::spin_loop();
            }
            threads.map(|thread| thread.join().unwrap())
        });
        assert_eq!(lent, [None, None, None], "round {round}");
        assert_eq!(shared.stop.get(), None, "round {round}");
        let orphan = loan_advance(&shared, loan, 1);
        assert_eq!(orphan, Err(Error::Unexpected(INVALID)), "round {round}");
        let _ = std::fs::remove_dir_all(&dir);
    }
}

const CLOSE_ROUNDS: u64 = 200;
const THREADS: u64 = 4;
const CALLS: u64 = 300;

/// SplitMix64.
struct Random(u64);

impl Random {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }
    fn below(&mut self, limit: u64) -> u64 {
        self.next() % limit
    }
    fn bytes(&mut self, len: u64) -> Vec<u8> {
        (0..len).map(|_| self.next() as u8).collect()
    }
    /// A key that other calls are likely to use too, or now and then any bytes.
    fn key(&mut self) -> Vec<u8> {
        if self.below(16) == 0 {
            let len = self.below(40);
            return self.bytes(len);
        }
        format!("key-{:03}", self.below(300)).into_bytes()
    }
}

/// Joins operands. One call in `fails_every` panics or breaks the law on lengths, unless it is 0.
struct Fickle {
    calls: AtomicU64,
    fails_every: u64,
}

impl Fickle {
    fn join(&self, older: &[u8], newer: &[u8], out: &mut Output<'_>) {
        let call = self.calls.fetch_add(1, Ordering::Relaxed) + 1;
        if self.fails_every > 0 && call.is_multiple_of(self.fails_every) {
            assert!(call.is_multiple_of(2), "the operator met its fate");
            out.extend_from_slice(&vec![0; older.len() + newer.len() + 1]);
            return;
        }
        let joined = [older, newer].concat();
        out.extend_from_slice(&joined[joined.len().saturating_sub(24)..]);
    }
}

impl Operators for Fickle {
    fn id(&self) -> u64 {
        1
    }
    fn apply(&self, _key: &[u8], value: Option<&[u8]>, operand: &[u8], out: &mut Output<'_>) {
        self.join(value.unwrap_or_default(), operand, out);
    }
    fn combine(&self, _key: &[u8], older: &[u8], newer: &[u8], out: &mut Output<'_>) {
        self.join(older, newer, out);
    }
    fn keep(&self, _key: &[u8], value: &[u8]) -> bool {
        !value.is_empty()
    }
}

/// Whether `bytes` are what `encode` makes of some writes.
fn is_encoded(mut bytes: &[u8]) -> bool {
    while let Some((kind, rest)) = bytes.split_first() {
        let Some((key_len, rest)) = rest.split_first_chunk::<4>() else {
            return false;
        };
        let Some((body_len, rest)) = rest.split_first_chunk::<4>() else {
            return false;
        };
        let key_len = u64::from(u32::from_le_bytes(*key_len));
        let body_len = u64::from(u32::from_le_bytes(*body_len));
        let is_whole = key_len + body_len <= rest.len() as u64;
        if *kind > 2 || !is_whole || (*kind == 1 && body_len > 0) {
            return false;
        }
        bytes = &rest[(key_len + body_len) as usize..];
    }
    true
}

/// What the threads share: every number that a call returned, also after it was closed.
struct World {
    shared: Arc<Shared>,
    numbers: Mutex<Vec<u64>>,
    lsn: AtomicU64,
    /// The `serial` of the newest loan.
    serial: AtomicU64,
    is_closed: AtomicBool,
    /// Where exports go.
    exports: PathBuf,
}

/// The numbers of earlier stores that stopped for good. They stay valid, so made-up numbers must
/// not match them: what is behind them is lost, and their files are gone.
static LOST: Mutex<BTreeSet<u64>> = Mutex::new(BTreeSet::new());

impl World {
    fn number(&self, r: &mut Random) -> u64 {
        let number = self.any_number(r);
        let is_lost = LOST.lock().unwrap().contains(&number);
        if is_lost { 0 } else { number }
    }

    fn any_number(&self, r: &mut Random) -> u64 {
        let numbers = self.numbers.lock().unwrap();
        match r.below(24) {
            0 => r.next(),
            1 => r.below(64),
            // One bit away from a number that was given out.
            2 => numbers[r.below(numbers.len() as u64) as usize] ^ (1 << r.below(64)),
            // Mostly the store, which comes first, or one of the newest.
            3..12 => numbers[0],
            _ => numbers[numbers.len() - 1 - r.below(numbers.len().min(12) as u64) as usize],
        }
    }

    fn add(&self, number: u64) {
        self.numbers.lock().unwrap().push(number);
    }
}

fn drawn_writes(r: &mut Random) -> Vec<u8> {
    let mut out = Vec::new();
    for _ in 0..r.below(8) {
        let key = r.key();
        let len = r.below(200);
        let body = r.bytes(len);
        encode(
            &match r.below(10) {
                0..4 => Write::Put {
                    key: &key,
                    value: &body,
                },
                4 => Write::Delete { key: &key },
                _ => Write::Merge {
                    key: &key,
                    operand: &body,
                },
            },
            &mut out,
        );
    }
    if r.below(4) == 0 && !out.is_empty() {
        for _ in 0..1 + r.below(3) {
            let at = r.below(out.len() as u64) as usize;
            out[at] = r.next() as u8;
        }
        if r.below(2) == 0 {
            out.truncate(r.below(out.len() as u64) as usize);
        }
    }
    out
}

/// Makes a call that writes to a buffer of any size, and checks that it wrote nothing past it.
fn filled(
    shared: &Shared,
    r: &mut Random,
    f: impl FnOnce(&mut [u8], &mut u64) -> i32,
) -> Result<i32, Error> {
    const GUARD: usize = 64;
    let room = match r.below(3) {
        0 => 0,
        1 => r.below(64) as usize,
        _ => 8192,
    };
    let mut out = vec![0xa5; room + GUARD];
    let mut len = 0;
    let status = call(shared, || f(&mut out[..room], &mut len))?;
    assert!(
        out[room..].iter().all(|b| *b == 0xa5),
        "wrote past the buffer"
    );
    assert_eq!(
        status == TOO_SMALL,
        len > room as u64,
        "{status} for {len} bytes in {room}"
    );
    Ok(status)
}

/// One call's answer, and the refusals that it may be.
type Answer = (Result<i32, Error>, &'static [Error]);

/// One call of any kind, on any number.
fn step(w: &World, r: &mut Random) -> Answer {
    let number = w.number(r);
    match r.below(26) {
        0..7 => apply_anything(w, r, number),
        // SAFETY: takes no pointers.
        7 => (call(&w.shared, || unsafe { xf_publish(number) }), &[]),
        8 => progress_anywhere(w, r, number),
        9..13 => take(w, r, number),
        13 | 14 => get_anything(w, r, number),
        15 => scan_anything(w, r, number),
        16 | 17 => next_anywhere(w, r, number),
        18..21 => export_anything(w, r, number),
        21..24 => lend_anything(w, r, number),
        _ => give_back(w, r, number),
    }
}

fn apply_anything(w: &World, r: &mut Random, number: u64) -> Answer {
    let writes = drawn_writes(r);
    let lsn = match r.below(16) {
        0 => r.below(100),
        _ => w.lsn.fetch_add(1, Ordering::Relaxed),
    };
    // Mostly ordinary records. One mode means nothing.
    let mode = match r.below(40) {
        n @ 0..12 => (n % 6) as i32,
        _ => 0,
    };
    let (context, at, len) = (context_of(&w.shared), writes.as_ptr(), writes.len());
    // SAFETY: the pointer covers `writes`, and `context` belongs to `shared`.
    let result = call(&w.shared, || unsafe {
        xf_apply(number, context, lsn, at, len, mode)
    });
    if !is_encoded(&writes) || mode == 5 {
        let is_refused = matches!(result, Err(Error::Unexpected(INVALID) | Error::Stopped(_)));
        assert!(is_refused, "{result:?} for {writes:?}");
    }
    let refusals = &[
        Error::OutOfOrder,
        Error::RecordTooLarge,
        Error::Unexpected(WAITING),
    ];
    (result, refusals)
}

fn progress_anywhere(w: &World, r: &mut Random, number: u64) -> Answer {
    let mut root = [0; 32];
    let len = if r.below(8) == 0 {
        r.below(32) as usize
    } else {
        32
    };
    let (mut applied, mut durable, mut lsn) = (0, 0, 0);
    let at = root.as_mut_ptr();
    // SAFETY: the pointers go to separate variables, and `len` is within `root`.
    let result = call(&w.shared, || unsafe {
        xf_progress(number, &mut applied, &mut durable, &mut lsn, at, len)
    });
    if result.is_ok() {
        assert!(durable <= lsn);
        assert!(lsn <= applied);
    }
    (result, &[])
}

/// Takes a snapshot or a reader.
fn take(w: &World, r: &mut Random, number: u64) -> Answer {
    let (mut made, mut lsn) = (0, 0);
    let kind = r.below(5);
    // SAFETY: the pointers go to separate variables.
    let result = call(&w.shared, || unsafe {
        match kind {
            0 => xf_snapshot(number, &mut made, &mut lsn),
            1 => xf_reader(number, &mut made),
            2 => xf_reader_share(number, &mut made),
            _ => xf_reader_snapshot(number, &mut made, &mut lsn),
        }
    });
    if result.is_ok() {
        w.add(made);
    }
    (result, if kind < 2 { &[] } else { &[Error::StoreClosed] })
}

fn get_anything(w: &World, r: &mut Random, number: u64) -> Answer {
    let (key, in_memory) = (r.key(), (r.below(4) == 0).into());
    let context = context_of(&w.shared);
    let is_reader = r.below(2) == 0;
    // Another thread may use the same handle, so nothing here may read what was lent.
    let mut lent = Lent::EMPTY;
    // SAFETY: the pointer covers `key`, `lent` outlives the call, and `context` belongs to
    // `shared`.
    let result = call(&w.shared, || unsafe {
        let (at, len) = (key.as_ptr(), key.len());
        if is_reader {
            xf_reader_get(number, context, at, len, in_memory, lent.address())
        } else {
            xf_snapshot_get(number, context, at, len, in_memory, lent.address())
        }
    });
    // The operator may have failed on another thread during the call.
    let is_stopped = matches!(result, Err(Error::Stopped(_)));
    assert!(
        result == Ok(OK) || is_stopped || lent.len() == 0,
        "lent without a value"
    );
    if is_reader {
        return (result, &[Error::StoreClosed, Error::SnapshotTooOld]);
    }
    (result, &[Error::SnapshotTooOld])
}

fn scan_anything(w: &World, r: &mut Random, number: u64) -> Answer {
    let (from, to, is_backward) = (r.key(), r.key(), r.below(2) as u32);
    let (from_at, to_at) = (from.as_ptr(), to.as_ptr());
    let mut made = 0;
    // SAFETY: the pointers cover `from`, `to` and `made`.
    let result = call(&w.shared, || unsafe {
        xf_scan(
            number,
            from_at,
            from.len(),
            to_at,
            to.len(),
            is_backward,
            &mut made,
        )
    });
    if result.is_ok() {
        w.add(made);
    }
    (result, &[Error::SnapshotTooOld, Error::TooBusy])
}

fn next_anywhere(w: &World, r: &mut Random, number: u64) -> Answer {
    let bytes_max = if r.below(8) == 0 {
        r.next()
    } else {
        r.below(2000)
    };
    if r.below(5) == 0 {
        // SAFETY: takes no pointers.
        let result = call(&w.shared, || unsafe { xf_scan_expect(number) });
        return (result, &[Error::SnapshotTooOld]);
    }
    let in_memory = (r.below(4) == 0).into();
    let context = context_of(&w.shared);
    let mut lent = Lent::EMPTY;
    // SAFETY: `lent` outlives the call, and `context` belongs to `shared`.
    let result = call(&w.shared, || unsafe {
        xf_scan_next(number, context, bytes_max, in_memory, lent.address())
    });
    // As above, nothing may read them.
    let is_stopped = matches!(result, Err(Error::Stopped(_)));
    assert!(
        is_stopped || (result == Ok(OK)) == (lent.len() > 0),
        "{result:?}"
    );
    (result, &[Error::SnapshotTooOld])
}

/// Begins an export, asks about one, makes one, or lists those that were made.
fn export_anything(w: &World, r: &mut Random, number: u64) -> Answer {
    let to = w.exports.to_str().unwrap().as_bytes();
    match r.below(8) {
        0..3 => {
            let mut made = 0;
            // SAFETY: the pointer goes to `made`.
            let result = call(&w.shared, || unsafe { xf_export(number, &mut made) });
            if result.is_ok() {
                w.add(made);
            }
            (result, &[Error::ExportUnderway])
        }
        3 | 4 => {
            let (mut lsn, mut id) = (0, [0; 32]);
            let len = if r.below(8) == 0 { 31 } else { 32 };
            // SAFETY: the pointers go to separate variables, and `len` is within `id`.
            let result = call(&w.shared, || unsafe {
                xf_export_root(number, &mut lsn, id.as_mut_ptr(), len)
            });
            (result, &[])
        }
        5 | 6 => {
            let mut count = [0; 4];
            // SAFETY: the pointers cover `to` and `count`.
            let result = call(&w.shared, || unsafe {
                xf_export_copy_to(number, to.as_ptr(), to.len(), count.as_mut_ptr(), 4)
            });
            // Another thread may be writing one to the same directory, and close the store.
            (result, &[Error::Locked, Error::StoreClosed])
        }
        _ => {
            // SAFETY: the pointers cover `to`, `out` and `len`.
            let result = filled(&w.shared, r, |out, len| unsafe {
                let (at, room) = (out.as_mut_ptr(), out.len());
                xf_exports_in(to.as_ptr(), to.len(), at, room, len)
            });
            (result, &[Error::Io])
        }
    }
}

/// Lends work, does some of a loan, or gives one back: the newest, one before it, or none at all.
fn lend_anything(w: &World, r: &mut Random, number: u64) -> Answer {
    let serial = w
        .serial
        .load(Ordering::Relaxed)
        .wrapping_sub(r.below(8) / 6);
    let context = context_of(&w.shared);
    let store = w.numbers.lock().unwrap()[0];
    let result = match r.below(4) {
        0 => {
            let mut loan = LoanId::default();
            // SAFETY: the pointers go to separate fields of `loan`.
            let result = call(&w.shared, || unsafe {
                xf_lend(number, &mut loan.slot, &mut loan.serial)
            });
            if result == Ok(OK) {
                w.serial.store(loan.serial, Ordering::Relaxed);
                w.add(loan.slot);
            }
            result
        }
        1 | 2 => {
            let bytes = r.below(20_000);
            // SAFETY: takes no pointers, except `context`, which belongs to `shared`.
            call(&w.shared, || unsafe {
                xf_loan_advance(number, serial, context, bytes)
            })
        }
        // Always as if it were over, since a store that drops work can only be closed.
        // SAFETY: takes no pointers.
        _ => call(&w.shared, || unsafe {
            xf_take_back(store, number, serial, 1)
        }),
    };
    (result, &[])
}

fn give_back(w: &World, r: &mut Random, number: u64) -> Answer {
    let is_store = number == w.numbers.lock().unwrap()[0];
    let kind = r.below(if is_store { 40 } else { 5 });
    // SAFETY: takes no pointers.
    let result = call(&w.shared, || unsafe {
        match kind {
            0 => {
                let status = xf_close(number);
                w.is_closed.fetch_or(status == OK, Ordering::SeqCst);
                status
            }
            1 => xf_reader_release(number),
            2 => xf_scan_close(number),
            3 => xf_export_release(number),
            _ => xf_snapshot_release(number),
        }
    });
    (result, &[])
}

fn work(w: &World, seed: u64, may_stop: bool) {
    let mut r = Random(seed);
    for _ in 0..CALLS {
        let (result, refusals) = step(w, &mut r);
        match result {
            Ok(status) => assert!([OK, NONE, TOO_SMALL].contains(&status), "{status}"),
            Err(Error::WouldBlock) => {}
            Err(Error::Unexpected(BUSY | INVALID)) => {}
            Err(Error::Stopped(stop)) if may_stop => {
                assert!(
                    matches!(stop, Stop::OperatorPanicked(_) | Stop::Trapped(_)),
                    "{stop:?}"
                );
                return;
            }
            Err(error) => assert!(refusals.contains(&error), "{error:?}"),
        }
    }
}

fn run(seed: u64) {
    let mut r = Random(seed);
    let dir = std::env::temp_dir().join(format!("xf-boundary-{}-{seed}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let fails_every = if r.below(3) == 0 {
        1 + r.below(3000)
    } else {
        0
    };
    let shared = Shared::new(Fickle {
        calls: AtomicU64::new(0),
        fails_every,
    });
    let config = Config {
        memtable_bytes_max: 16_384,
        cycle_records_max: 64,
        record_bytes_max: 4096,
        table_bytes_target: 4096,
        block_bytes_target: 512,
        level_1_bytes_max: 32_768,
        level_growth: 4,
        levels: 4,
        first_cycle_from: 0,
    };
    let options = LocalOptions {
        snapshot_disk_bytes_max: r.below(200_000),
        snapshot_memory_bytes_max: r.below(20 << 20),
        cache_bytes_max: r.below(3) * 32_768,
        open_files_max: r.below(3),
    };
    let path = dir.join("store");
    let (store, lock, _) = create(0, &shared, &path, LogRange::default(), config, options).unwrap();
    let world = Arc::new(World {
        shared,
        numbers: Mutex::new(vec![store]),
        lsn: AtomicU64::new(1),
        serial: AtomicU64::new(0),
        is_closed: AtomicBool::new(false),
        exports: dir.join("exports"),
    });
    thread::scope(|s| {
        for thread in 0..THREADS {
            let (w, seed) = (&world, r.next() ^ thread);
            s.spawn(move || work(w, seed, fails_every > 0));
        }
    });
    let numbers = std::mem::take(&mut *world.numbers.lock().unwrap());
    let shared = &world.shared;
    for &number in &numbers {
        // At most one of them holds each number. The others refuse it.
        scan_close(shared, number);
        snapshot_release(shared, number);
        reader_release(shared, number);
        export_release(shared, number);
        close(shared, number);
    }
    if shared.stop.get().is_some() {
        LOST.lock().unwrap().extend(&numbers);
    }
    if shared.stop.get().is_some() && !world.is_closed.load(Ordering::SeqCst) {
        // SAFETY: the store has stopped, so nothing else closes it.
        drop(unsafe { std::os::fd::OwnedFd::from_raw_fd(lock) });
    }
    std::fs::remove_dir_all(&dir).unwrap();
}

/// The first seed and how many.
fn seeds() -> (u64, u64) {
    let Ok(text) = std::env::var("XF_BOUNDARY_SEEDS") else {
        return (0, 40);
    };
    let (start, count) = text.split_once(':').expect("START:COUNT");
    (start.parse().unwrap(), count.parse().unwrap())
}

#[test]
fn no_call_harms_the_process() {
    let (start, count) = seeds();
    for seed in start..start + count {
        let (done, ended) = mpsc::channel();
        let run = thread::spawn(move || {
            run(seed);
            let _ = done.send(());
        });
        let is_late =
            ended.recv_timeout(Duration::from_secs(120)) == Err(mpsc::RecvTimeoutError::Timeout);
        assert!(!is_late, "seed {seed} hangs");
        assert!(run.join().is_ok(), "seed {seed} failed");
    }
}

#[test]
fn a_store_is_only_made_from_a_valid_path_and_config() {
    let mut r = Random(1);
    for _ in 0..2000 {
        let shared = Shared::new(Fickle {
            calls: AtomicU64::new(0),
            fails_every: 0,
        });
        let mut fields = || match r.below(4) {
            0 => r.below(300),
            1 => r.next(),
            2 => u64::MAX - r.below(3),
            _ => 1 << r.below(64),
        };
        let config = Config {
            memtable_bytes_max: fields(),
            cycle_records_max: fields(),
            record_bytes_max: fields(),
            table_bytes_target: fields(),
            block_bytes_target: fields(),
            level_1_bytes_max: fields(),
            level_growth: fields(),
            // A valid one has fewer, so none of these makes a store.
            levels: 100 + fields() / 2,
            first_cycle_from: fields(),
        };
        let path = PathBuf::from("/nowhere/store");
        let options = LocalOptions {
            snapshot_disk_bytes_max: 0,
            snapshot_memory_bytes_max: 0,
            cache_bytes_max: 0,
            open_files_max: 0,
        };
        let refused = create(0, &shared, &path, LogRange::default(), config, options);
        assert_eq!(refused, Err(Error::BadConfig), "{config:?}");
    }
}

#[test]
fn env_numbers_have_the_length_that_the_store_expects() {
    let options = LocalOptions {
        snapshot_disk_bytes_max: 0,
        snapshot_memory_bytes_max: 0,
        cache_bytes_max: 0,
        open_files_max: 0,
    };
    let fits = env_for_store(Config::default(), options).unwrap();
    let env = env_new(fits).unwrap();
    for len in [0, 10, 11, 13] {
        let mut stats = [7u64; 13];
        // SAFETY: the pointer covers `len` numbers.
        let status = unsafe { xf_env_stats(env, stats.as_mut_ptr(), len) };
        assert_eq!((status, stats), (INVALID, [7; 13]));
    }
    assert_eq!(env_stats(env).unwrap().oversize_bytes_in_use, 0);
    // For a store that has no turn, or that nobody knows, this does nothing.
    for store_id in [0, 1, u64::MAX] {
        assert_eq!(env_release_oversize(env, store_id), Ok(()));
    }
    env_release(env);
    assert!(env_release_oversize(env, 1).is_err());
    // The numbers of `Config::default()`, in the order of its fields, are valid.
    let c = Config::default();
    let config = fields_of(c);
    for len in [0, 6, 8] {
        let mut out = [7u64; 9];
        // SAFETY: the pointers cover the numbers that go with them.
        let status =
            unsafe { xf_env_for_store(config.as_ptr(), config.len(), 0, 0, out.as_mut_ptr(), len) };
        assert_eq!((status, out), (INVALID, [7; 9]));
    }
}

#[test]
fn a_config_is_staggered_whole_or_left_alone() {
    let mut fields = fields_of(Config::default());
    for len in [0, 8] {
        // SAFETY: the pointer covers `len` numbers.
        let status = unsafe { xf_config_staggered(fields.as_mut_ptr(), len, 0, 2) };
        assert_eq!(status, INVALID);
    }
    // No such partition, and more levels than fit in the store's own field.
    for (levels, partition) in [(5, 2), (256, 0)] {
        fields[7] = levels;
        let before = fields;
        // SAFETY: the pointer covers the array.
        let status =
            unsafe { xf_config_staggered(fields.as_mut_ptr(), fields.len(), partition, 2) };
        assert_eq!((status, fields), (CONFIG, before));
    }
}

#[test]
fn the_metadata_budget_crosses_the_boundary_in_its_place() {
    let options = LocalOptions {
        snapshot_disk_bytes_max: 0,
        snapshot_memory_bytes_max: 0,
        cache_bytes_max: 5,
        open_files_max: 0,
    };
    let fits = env_for_store(Config::default(), options).unwrap();
    assert!(fits.metadata_bytes_max > 1 << 40);
    for metadata_bytes_max in [0, u64::MAX] {
        let config = EnvConfig {
            metadata_bytes_max,
            ..fits
        };
        assert_eq!(env_new(config), Err(Error::BadConfig));
    }
    let config = EnvConfig {
        metadata_bytes_max: 3,
        ..fits
    };
    let env = env_new(config).unwrap();
    let stats = env_stats(env).unwrap();
    assert_eq!((stats.metadata_bytes, stats.metadata_bytes_max), (0, 3));
    assert_eq!(stats.cache_bytes_max, 5);
    env_resize_metadata(env, 7).unwrap();
    assert_eq!(env_stats(env).unwrap().metadata_bytes_max, 7);
    env_resize_metadata(env, 0).unwrap();
    assert_eq!(env_stats(env).unwrap().metadata_bytes_max, 1);
    env_release(env);
    assert!(env_resize_metadata(env, 7).is_err());
}

#[test]
fn an_env_without_room_for_a_large_step_is_refused() {
    let options = LocalOptions {
        snapshot_disk_bytes_max: 0,
        snapshot_memory_bytes_max: 0,
        cache_bytes_max: 0,
        open_files_max: 0,
    };
    let fits = env_for_store(Config::default(), options).unwrap();
    for oversize_bytes_max in [0, 1, (1 << 20) - 1, u64::MAX] {
        let config = EnvConfig {
            oversize_bytes_max,
            ..fits
        };
        assert_eq!(env_new(config), Err(Error::BadConfig));
    }
    let least = EnvConfig {
        oversize_bytes_max: 1 << 20,
        ..fits
    };
    env_release(env_new(least).unwrap());
}

/// Calls `xf_create` with the test's config and no options, returning status/store/lock.
fn try_create(
    shared: &Shared,
    env: u64,
    path: &[u8],
    config: &[u64],
    out_store_id: *mut u64,
) -> (i32, u64, i32) {
    let (mut store, mut lock) = (0u64, -1i32);
    // SAFETY: the arrays and pointers cover live values, and the context belongs to `shared`.
    let status = unsafe {
        xf_create(
            env,
            path.as_ptr(),
            path.len(),
            0,
            0,
            config.as_ptr(),
            config.len(),
            0,
            0,
            0,
            0,
            context_of(shared),
            &mut store,
            &mut lock,
            out_store_id,
        )
    };
    (status, store, lock)
}

#[test]
fn create_writes_the_store_id_only_for_a_shared_environment() {
    let shared = Shared::new(Fickle {
        calls: AtomicU64::new(0),
        fails_every: 0,
    });
    let c = Config::default();
    let config = fields_of(c);
    let options = LocalOptions {
        snapshot_disk_bytes_max: 0,
        snapshot_memory_bytes_max: 0,
        cache_bytes_max: 0,
        open_files_max: 0,
    };
    let fits = env_for_store(c, options).unwrap();
    let env = env_new(fits).unwrap();
    let path = std::env::temp_dir().join(format!("xf-ffi-create-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&path);
    assert!(!path.exists());
    let path_bytes = path.to_str().unwrap().as_bytes().to_vec();
    // A shared environment needs a place for its store id.
    let (status, store, lock) =
        try_create(&shared, env, &path_bytes, &config, std::ptr::null_mut());
    assert_eq!((status, store, lock), (INVALID, 0, -1));
    assert!(
        !path.exists(),
        "the rejected call left its directory behind"
    );
    // The same call with room for the store id succeeds and writes it.
    let mut store_id = 777u64;
    let (status, store, lock) = try_create(&shared, env, &path_bytes, &config, &mut store_id);
    assert_eq!(status, OK);
    assert_ne!(store_id, 0);
    assert!(store != 0 && lock >= 0);
    assert!(close(&shared, store));
    env_release(env);
    let _ = std::fs::remove_dir_all(&path);
    // A private environment may receive zero in a non-null store id output.
    let mut store_id = 777u64;
    let (status, store, lock) = try_create(&shared, 0, &path_bytes, &config, &mut store_id);
    assert_eq!(status, OK);
    assert_eq!(store_id, 0);
    assert!(store != 0 && lock >= 0);
    assert!(close(&shared, store));
    let _ = std::fs::remove_dir_all(&path);
}
