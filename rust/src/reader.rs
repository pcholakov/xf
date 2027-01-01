//! Reads on any thread while another one writes: see [`Reader`].

use std::sync::atomic::{AtomicU8, AtomicU64, AtomicUsize, Ordering, fence};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use crate::ffi::{self, Wait};
use crate::{BUFFER_KEPT_BYTES, Error, Shared, Snapshot};

/// The most handles that one reader and its clones keep besides the first.
const POOLED_MAX: usize = 64;

/// Reads a store from any thread, while another one applies records. It can outlive the store, but
/// only to find that it is closed.
///
/// Clones are cheap, and `get` and `get_in_memory` run at the same time on one reader and its
/// clones: up to 64 of them, and as many as the process has handles for. Any more take turns. So do
/// calls of `snapshot`, which take a handle for the snapshot alone.
///
/// Give each thread a clone of its own. It remembers which handle it used last, so threads soon
/// stay out of each other's way. Threads that share one clone also read at the same time, but
/// slow each other down.
///
/// If the store stops for good, the reader still gives its handles back. Only a call that trapped,
/// as one does when an operator panics in it, loses the one handle that it used.
pub struct Reader {
    host: Arc<HostReader>,
    /// The place in the pool of the handle that the last call used. The next call tries it first.
    last: AtomicUsize,
}

struct HostReader {
    /// What the pooled handles are made from, what `snapshot` uses, and what a `get` uses if it can
    /// have none of them. Locked during a call, since only one thread at a time may use a handle.
    base: Mutex<u64>,
    pool: [Slot; POOLED_MAX],
    shared: Arc<Shared>,
}

/// A place for one handle, in a cache line that no other has. A handle never changes its place.
#[derive(Default)]
#[repr(align(64))]
struct Slot {
    /// `FREE`, `IDLE` or `IN_USE`. Whoever makes it `IN_USE` has the slot to itself.
    state: AtomicU8,
    /// The handle, unless the slot is `FREE`.
    raw: AtomicU64,
}

/// It has no handle.
const FREE: u8 = 0;
/// It has one that no call is using.
const IDLE: u8 = 1;
/// A call has its handle, or is making one for it.
const IN_USE: u8 = 2;

/// A handle that one call has to itself. Gives it back in the end, also if the thread panics.
struct Lease<'a> {
    host: &'a HostReader,
    handle: Handle<'a>,
}

enum Handle<'a> {
    Pooled(&'a Slot),
    Base(MutexGuard<'a, u64>),
}

impl Clone for Reader {
    fn clone(&self) -> Reader {
        // Starts where this one is. If both read at once, one of them moves on.
        Reader {
            host: self.host.clone(),
            last: AtomicUsize::new(self.last.load(Ordering::Relaxed)),
        }
    }
}

impl Reader {
    pub(crate) fn new(raw: u64, shared: Arc<Shared>) -> Reader {
        Reader {
            host: Arc::new(HostReader {
                base: Mutex::new(raw),
                pool: std::array::from_fn(|_| Slot::default()),
                shared,
            }),
            last: AtomicUsize::new(0),
        }
    }

    /// The state after the last applied record. That may be a newer one by the time this returns.
    pub fn snapshot(&self) -> Result<Snapshot, Error> {
        // A pooled handle could be the last one that the process has, which the snapshot needs.
        let base = self.host.base();
        let taken = ffi::reader_snapshot(&self.host.shared, *base)?;
        Ok(Snapshot::new(taken, &self.host.shared))
    }

    /// The value of `key` after the last applied record, if there is one. It may read files.
    ///
    /// For one key this costs less than a [`Snapshot`], but two calls may see different states. If
    /// the answer is in memory, it usually takes none of the [`EnvConfig::snapshots_max`] slots.
    ///
    /// It holds a slot until it returns if it has to read a file. It also does if a memtable holds
    /// more than one slice of complete entry versions for the key (more than 4,096 versions or
    /// more than 256 KiB across multiple versions, counting the base value together with operands;
    /// a single larger version still fits in one slice), even if all of that is in memory. Then it
    /// can fail with [`Error::TooBusy`] if no slot is free, and with [`Error::SnapshotTooOld`] if
    /// the store needs the room before the call is done. Either time, call again.
    ///
    /// [`EnvConfig::snapshots_max`]: crate::EnvConfig::snapshots_max
    pub fn get(&self, key: &[u8]) -> Result<Option<Vec<u8>>, Error> {
        self.get_with(key, Wait::ForDisk)
    }

    /// The same as `get`, but fails with [`Error::WouldBlock`] instead of reading a file. So it
    /// takes a snapshot slot, and can fail as `get` does then, only when the key's in-memory
    /// versions exceed one slice.
    pub fn get_in_memory(&self, key: &[u8]) -> Result<Option<Vec<u8>>, Error> {
        self.get_with(key, Wait::Never)
    }

    fn get_with(&self, key: &[u8], wait: Wait) -> Result<Option<Vec<u8>>, Error> {
        let lease = self.lease()?;
        let Some(lent) = ffi::reader_get(&self.host.shared, lease.raw(), key, wait)? else {
            return Ok(None);
        };
        // SAFETY: only the next call on this handle takes the bytes back, and `lease` has it.
        let value = unsafe { lent.bytes() }.to_vec();
        if value.len() > BUFFER_KEPT_BYTES {
            lease.discard();
        }
        Ok(Some(value))
    }

    /// The pooled handle of the last call, or another that is idle, or a new one for the pool, or
    /// else the first one once nobody uses it.
    fn lease(&self) -> Result<Lease<'_>, Error> {
        let pool = &self.host.pool;
        let last = self.last.load(Ordering::Relaxed);
        if pool[last].take(IDLE) {
            return Ok(self.host.pooled(&pool[last]));
        }
        if let Some(at) = pool.iter().position(|slot| slot.take(IDLE)) {
            self.last.store(at, Ordering::Relaxed);
            return Ok(self.host.pooled(&pool[at]));
        }
        let base = self.host.base();
        if let Some(at) = pool.iter().position(|slot| slot.take(FREE)) {
            match ffi::reader_share(&self.host.shared, *base) {
                Ok(raw) => {
                    pool[at].raw.store(raw, Ordering::Relaxed);
                    self.last.store(at, Ordering::Relaxed);
                    return Ok(self.host.pooled(&pool[at]));
                }
                Err(error) => {
                    pool[at].give(FREE);
                    // Without room for another handle, this one still works.
                    if error != Error::TooMany {
                        return Err(error);
                    }
                }
            }
        }
        Ok(Lease {
            host: &self.host,
            handle: Handle::Base(base),
        })
    }
}

impl Slot {
    /// Makes it `IN_USE` if it is in `state`.
    fn take(&self, state: u8) -> bool {
        // Looks first, since a failed exchange would take the cache line from whoever uses it.
        self.state.load(Ordering::Relaxed) == state
            && self
                .state
                .compare_exchange(state, IN_USE, Ordering::Acquire, Ordering::Relaxed)
                .is_ok()
    }

    /// Ends what `take` began.
    fn give(&self, state: u8) {
        self.state.store(state, Ordering::Release);
    }

    fn raw(&self) -> u64 {
        self.raw.load(Ordering::Relaxed)
    }
}

impl HostReader {
    /// For a slot that the caller took.
    fn pooled<'a>(&'a self, slot: &'a Slot) -> Lease<'a> {
        Lease {
            host: self,
            handle: Handle::Pooled(slot),
        }
    }

    fn base(&self) -> MutexGuard<'_, u64> {
        self.base.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Releases every handle in the pool that no call is using.
    fn release_idle(&self) {
        for slot in self.pool.iter().filter(|slot| slot.take(IDLE)) {
            ffi::reader_release(&self.shared, slot.raw());
            slot.give(FREE);
        }
    }
}

impl Lease<'_> {
    fn raw(&self) -> u64 {
        match &self.handle {
            Handle::Pooled(slot) => slot.raw(),
            Handle::Base(base) => **base,
        }
    }

    /// Releases the handle, which would keep the memory of the last value that it read. A new one
    /// takes the place of the first. If there is none to be had, the first one stays, and keeps
    /// that memory until it reads another value or the reader is dropped.
    fn discard(mut self) {
        let host = self.host;
        match &mut self.handle {
            Handle::Pooled(slot) => {
                ffi::reader_release(&host.shared, slot.raw());
                slot.give(FREE);
                std::mem::forget(self);
            }
            Handle::Base(base) => {
                if let Ok(new) = ffi::reader_share(&host.shared, **base) {
                    let old = std::mem::replace(&mut **base, new);
                    ffi::reader_release(&host.shared, old);
                }
            }
        }
    }
}

impl Drop for Lease<'_> {
    fn drop(&mut self) {
        let Handle::Pooled(slot) = self.handle else {
            return;
        };
        slot.give(IDLE);
        // Of two calls that end as the store stops, one sees what the other gave back.
        fence(Ordering::SeqCst);
        if self.host.shared.stop.get().is_some() {
            // No call needs one now. If this one trapped, its handle is busy for good, and stays.
            self.host.release_idle();
        }
    }
}

impl Drop for HostReader {
    fn drop(&mut self) {
        self.release_idle();
        let base = *self.base.get_mut().unwrap_or_else(PoisonError::into_inner);
        ffi::reader_release(&self.shared, base);
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, reason = "a test fails by panicking")]
mod tests {
    use super::*;
    use crate::{Config, LocalOptions, LogRange, Operators, Output, Stop, Store, Write};
    use std::path::PathBuf;

    /// Panics once somebody needs the value of a key that has an operand.
    struct Panics;

    impl Operators for Panics {
        fn id(&self) -> u64 {
            1
        }
        fn apply(&self, _: &[u8], _: Option<&[u8]>, _: &[u8], _: &mut Output<'_>) {
            panic!("as the test wants");
        }
        fn combine(&self, _: &[u8], _: &[u8], _: &[u8], _: &mut Output<'_>) {
            panic!("as the test wants");
        }
        fn keep(&self, _: &[u8], _: &[u8]) -> bool {
            true
        }
    }

    /// A store with a small value, a large one, and an operand that nobody can merge.
    fn store(name: &str) -> (PathBuf, Store) {
        let dir = std::env::temp_dir().join(format!("xf-reader-{}-{name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let (log, config, options) = (
            LogRange::default(),
            Config::default(),
            LocalOptions::default(),
        );
        let mut store = Store::create(&dir.join("s"), log, config, options, Panics).unwrap();
        let large = vec![7; BUFFER_KEPT_BYTES + 1];
        let (small, large) = ((b"small", b"1"), (b"large", &large));
        let writes = [
            Write::Put {
                key: small.0,
                value: small.1,
            },
            Write::Put {
                key: large.0,
                value: large.1,
            },
            Write::Merge {
                key: b"merged",
                operand: b"1",
            },
        ];
        store.apply(1, &writes, false).unwrap();
        (dir, store)
    }

    /// How many handles are in the pool, and how many there are.
    fn pooled(reader: &Reader) -> (usize, usize) {
        let count = |state| {
            let has = |slot: &&Slot| slot.state.load(Ordering::SeqCst) == state;
            reader.host.pool.iter().filter(has).count()
        };
        (count(IDLE), count(IDLE) + count(IN_USE))
    }

    #[test]
    fn calls_in_turn_use_one_handle_and_calls_at_once_have_their_own() {
        let (dir, mut store) = store("pool");
        let reader = store.reader().unwrap();
        for _ in 0..3 {
            assert_eq!(reader.get(b"small").unwrap(), Some(b"1".to_vec()));
            assert_eq!(reader.clone().get_in_memory(b"none").unwrap(), None);
            drop(reader.snapshot().unwrap());
            assert_eq!(pooled(&reader), (1, 1));
        }
        let mut leases: Vec<_> = (0..POOLED_MAX).map(|_| reader.lease().unwrap()).collect();
        assert_eq!(pooled(&reader), (0, POOLED_MAX));
        // The first handle serves whoever comes next.
        assert_eq!(reader.get(b"small").unwrap(), Some(b"1".to_vec()));
        assert_eq!(pooled(&reader), (0, POOLED_MAX));
        let mut numbers: Vec<_> = leases.iter().map(Lease::raw).collect();
        numbers.sort_unstable();
        numbers.dedup();
        assert_eq!(numbers.len(), POOLED_MAX);
        leases.clear();
        assert_eq!(pooled(&reader), (POOLED_MAX, POOLED_MAX));
        drop(store);
        assert_eq!(reader.get(b"small"), Err(Error::StoreClosed));
        assert_eq!(pooled(&reader), (POOLED_MAX, POOLED_MAX));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn clones_that_read_at_once_keep_to_handles_of_their_own() {
        let (dir, mut store) = store("apart");
        let first = store.reader().unwrap();
        let clones: Vec<_> = (0..8).map(|_| first.clone()).collect();
        let leases: Vec<_> = clones.iter().map(|r| r.lease().unwrap()).collect();
        let own: Vec<_> = leases.iter().map(Lease::raw).collect();
        drop(leases);
        // Each gets the same one again, whoever else is done with theirs by then.
        for turn in 0..clones.len() {
            let at = (turn * 3 + 1) % clones.len();
            assert_eq!(clones[at].lease().unwrap().raw(), own[at]);
        }
        // One that finds its handle in use takes an idle one, and does not make another.
        let busy = clones[0].lease().unwrap();
        assert_ne!(first.lease().unwrap().raw(), busy.raw());
        assert_eq!(pooled(&first), (7, 8));
        drop(busy);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_thread_that_panics_gives_its_handle_back() {
        let (dir, mut store) = store("unwind");
        let reader = store.reader().unwrap();
        let other = reader.clone();
        let panicked = std::thread::spawn(move || {
            let _lease = other.lease().unwrap();
            panic!("as the test wants");
        });
        assert!(panicked.join().is_err());
        assert_eq!(pooled(&reader), (1, 1));
        assert_eq!(reader.get(b"small").unwrap(), Some(b"1".to_vec()));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_handle_that_read_a_large_value_is_not_kept() {
        let (dir, mut store) = store("large");
        let reader = store.reader().unwrap();
        let value = reader.get(b"large").unwrap().unwrap();
        assert_eq!(value, vec![7; BUFFER_KEPT_BYTES + 1]);
        assert_eq!(pooled(&reader), (0, 0));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn the_first_handle_makes_way_for_a_new_one_after_a_large_value() {
        let (dir, mut store) = store("large-first");
        let reader = store.reader().unwrap();
        let leases: Vec<_> = (0..POOLED_MAX).map(|_| reader.lease().unwrap()).collect();
        let first = *reader.host.base();
        assert_eq!(reader.get(b"small").unwrap(), Some(b"1".to_vec()));
        assert_eq!(*reader.host.base(), first);
        let value = reader.get(b"large").unwrap().unwrap();
        assert_eq!(value, vec![7; BUFFER_KEPT_BYTES + 1]);
        assert_ne!(*reader.host.base(), first);
        assert!(ffi::reader_share(&reader.host.shared, first).is_err());
        assert_eq!(reader.get(b"small").unwrap(), Some(b"1".to_vec()));
        drop(leases);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_handle_whose_call_trapped_does_not_go_back() {
        let (dir, mut store) = store("trap");
        let reader = store.reader().unwrap();
        let idle = reader.lease().unwrap();
        let stopped = reader.get(b"merged").unwrap_err();
        assert!(matches!(stopped, Error::Stopped(Stop::OperatorPanicked(_))));
        assert_eq!(pooled(&reader), (0, 1));
        // Nor does one that another call has. No later call can use it, so it is released.
        drop(idle);
        assert_eq!(pooled(&reader), (0, 0));
        assert_eq!(reader.get(b"small"), Err(stopped.clone()));
        assert_eq!(reader.get_in_memory(b"small"), Err(stopped.clone()));
        assert_eq!(reader.snapshot().err(), Some(stopped));
        assert_eq!(pooled(&reader), (0, 0));
        let _ = std::fs::remove_dir_all(&dir);
    }
}
