//! Reads on any thread while another one writes: see [`Reader`].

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
/// If the store stops for good, the reader still gives its handles back. Only a call that trapped,
/// as one does when an operator panics in it, loses the one handle that it used.
#[derive(Clone)]
pub struct Reader(Arc<HostReader>);

struct HostReader {
    /// What the pooled handles are made from, what `snapshot` uses, and what a `get` uses if it can
    /// have none of them. Locked during a call, since only one thread at a time may use a handle.
    base: Mutex<u64>,
    pool: Mutex<Pool>,
    shared: Arc<Shared>,
}

#[derive(Default)]
struct Pool {
    /// Those that no call is using.
    idle: Vec<u64>,
    /// How many there are, with those in use.
    made: usize,
}

/// A handle that one call has to itself. Gives it back in the end, also if the thread panics.
struct Lease<'a> {
    host: &'a HostReader,
    handle: Handle<'a>,
}

enum Handle<'a> {
    Pooled(u64),
    Base(MutexGuard<'a, u64>),
}

impl Reader {
    pub(crate) fn new(raw: u64, shared: Arc<Shared>) -> Reader {
        Reader(Arc::new(HostReader {
            base: Mutex::new(raw),
            pool: Mutex::default(),
            shared,
        }))
    }

    /// The state after the last applied record. That may be a newer one by the time this returns.
    pub fn snapshot(&self) -> Result<Snapshot, Error> {
        // A pooled handle could be the last one that the process has, which the snapshot needs.
        let base = self.0.base();
        let taken = ffi::reader_snapshot(&self.0.shared, *base)?;
        Ok(Snapshot::new(taken, &self.0.shared))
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
        let lease = self.0.lease()?;
        let Some(lent) = ffi::reader_get(&self.0.shared, lease.raw(), key, wait)? else {
            return Ok(None);
        };
        // SAFETY: only the next call on this handle takes the bytes back, and `lease` has it.
        let value = unsafe { lent.bytes() }.to_vec();
        if value.len() > BUFFER_KEPT_BYTES {
            lease.discard();
        }
        Ok(Some(value))
    }
}

impl HostReader {
    /// A pooled handle, or a new one for the pool, or else the first one once nobody uses it.
    fn lease(&self) -> Result<Lease<'_>, Error> {
        let may_make = {
            let mut pool = self.pool();
            if let Some(raw) = pool.idle.pop() {
                return Ok(self.pooled(raw));
            }
            let may_make = pool.made < POOLED_MAX;
            pool.made += usize::from(may_make);
            may_make
        };
        let base = self.base();
        if may_make {
            match ffi::reader_share(&self.shared, *base) {
                Ok(raw) => return Ok(self.pooled(raw)),
                Err(error) => {
                    self.pool().made -= 1;
                    // Without room for another handle, this one still works.
                    if error != Error::TooMany {
                        return Err(error);
                    }
                }
            }
        }
        Ok(Lease {
            host: self,
            handle: Handle::Base(base),
        })
    }

    fn pooled(&self, raw: u64) -> Lease<'_> {
        Lease {
            host: self,
            handle: Handle::Pooled(raw),
        }
    }

    fn base(&self) -> MutexGuard<'_, u64> {
        self.base.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn pool(&self) -> MutexGuard<'_, Pool> {
        self.pool.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

impl Lease<'_> {
    fn raw(&self) -> u64 {
        match &self.handle {
            Handle::Pooled(raw) => *raw,
            Handle::Base(base) => **base,
        }
    }

    /// Releases the handle, which would keep the memory of the last value that it read. A new one
    /// takes the place of the first. If there is none to be had, the first one stays, and keeps
    /// that memory until it reads another value or the reader is dropped.
    fn discard(mut self) {
        let host = self.host;
        match &mut self.handle {
            Handle::Pooled(raw) => {
                ffi::reader_release(&host.shared, *raw);
                host.pool().made -= 1;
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
        let Handle::Pooled(raw) = self.handle else {
            return;
        };
        let mut pool = self.host.pool();
        pool.idle.push(raw);
        if self.host.shared.stop.get().is_some() {
            // No call needs one now. If this one trapped, its handle is busy for good, and stays.
            pool.made -= pool.idle.len();
            for raw in pool.idle.drain(..) {
                ffi::reader_release(&self.host.shared, raw);
            }
        }
    }
}

impl Drop for HostReader {
    fn drop(&mut self) {
        let pool = self.pool.get_mut().unwrap_or_else(PoisonError::into_inner);
        for raw in pool.idle.drain(..) {
            ffi::reader_release(&self.shared, raw);
        }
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
        let pool = reader.0.pool();
        (pool.idle.len(), pool.made)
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
        let mut leases: Vec<_> = (0..POOLED_MAX).map(|_| reader.0.lease().unwrap()).collect();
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
    fn a_thread_that_panics_gives_its_handle_back() {
        let (dir, mut store) = store("unwind");
        let reader = store.reader().unwrap();
        let other = reader.clone();
        let panicked = std::thread::spawn(move || {
            let _lease = other.0.lease().unwrap();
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
        let leases: Vec<_> = (0..POOLED_MAX).map(|_| reader.0.lease().unwrap()).collect();
        let first = *reader.0.base();
        assert_eq!(reader.get(b"small").unwrap(), Some(b"1".to_vec()));
        assert_eq!(*reader.0.base(), first);
        let value = reader.get(b"large").unwrap().unwrap();
        assert_eq!(value, vec![7; BUFFER_KEPT_BYTES + 1]);
        assert_ne!(*reader.0.base(), first);
        assert!(ffi::reader_share(&reader.0.shared, first).is_err());
        assert_eq!(reader.get(b"small").unwrap(), Some(b"1".to_vec()));
        drop(leases);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_handle_whose_call_trapped_does_not_go_back() {
        let (dir, mut store) = store("trap");
        let reader = store.reader().unwrap();
        let idle = reader.0.lease().unwrap();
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
