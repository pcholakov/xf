//! Memory shared by several stores in one process.

use std::sync::{Arc, Mutex, MutexGuard, PoisonError, Weak};

use crate::{Config, Error, LocalOptions, ffi};

/// The budgets and limits of an [`Env`]. Sizes are in bytes; `scans_max` and
/// `snapshots_max` are numbers.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EnvConfig {
    /// The most that all stores together may reserve for their own memtables. With
    /// [`EnvConfig::shared_memtables`], the most that these memtables may take.
    pub memtable_bytes_max: u64,
    /// The most that memtables needed only by snapshots may take. An idle store that holds a
    /// pinned snapshot cannot let go of its memtables, so the total can exceed this budget until
    /// the store applies a record or is closed.
    pub snapshot_slab_bytes_max: u64,
    /// The block cache budget. A store in a shared environment uses this budget instead of
    /// [`LocalOptions::cache_bytes_max`].
    pub cache_bytes_max: u64,
    /// The most reader scans that may run at once across all stores. Each store also reserves one
    /// scan slot for its writer, which this does not count. Zero refuses every reader scan.
    pub scans_max: u64,
    /// The most snapshots that readers may hold at once across all stores. Each store also reserves
    /// one snapshot for its writer, which this does not count. Zero refuses every snapshot of a
    /// reader. A snapshot that is too old counts until it is dropped.
    pub snapshots_max: u64,
    /// The memory for flushes and compactions to work with blocks and entries of more than 1 MiB,
    /// for all stores together. Those that find too little left wait for each other in turn, and a
    /// step that needs more than all of it runs alone. At least 1 MiB.
    pub oversize_bytes_max: u64,
    /// The most that the indexes and filters of all open stores' tables may take, before the block
    /// cache gives way. They grow with the data on disk: by some 20 MiB for each GiB of entries of
    /// 130 bytes, and more for smaller ones.
    ///
    /// When the cache has nothing left to give, each store expires its own oldest snapshots that
    /// keep old tables, and then [`Store::apply`](crate::Store::apply) fails with
    /// [`Error::MemoryFull`] until there is room. That is once the store that has the tables lets
    /// go of them, or once [`Env::resize_metadata`] or [`Env::resize_cache`] raises a budget far
    /// enough. Dropping a [`Snapshot`](crate::Snapshot) frees no table before its store cleans up,
    /// closes or is reclaimed. A store must fit without the cache to be let in. At least 1.
    pub metadata_bytes_max: u64,
    /// Whether to take all slabs from the system at once.
    pub prefault: bool,
    /// Whether stores share `memtable_bytes_max` as they need it, instead of each reserving the
    /// most that its memtables can ever take. Then many more stores fit.
    ///
    /// But [`Store::apply`](crate::Store::apply) can then fail with [`Error::MemoryFull`], because
    /// memtables never take more than that together. The refused record has changed no LSN and no
    /// root, and snapshots have expired only if tables took too much as well. Apply it again once
    /// other stores have given memory back. That is when one closes, writes the memtable of a cycle
    /// that has ended, for example at a checkpoint, or calls
    /// [`Store::trim_free_slabs`](crate::Store::trim_free_slabs).
    /// [`Store::memtable_bytes`](crate::Store::memtable_bytes) says which stores have most.
    ///
    /// Each store that has records needs 2 MiB at least. Let `memtable_bytes_max` be no less than
    /// one store alone can need: a memtable just below its limit, and its largest record.
    pub shared_memtables: bool,
}

impl EnvConfig {
    /// The smallest environment that fits one store with `config` and `options`.
    ///
    /// Only `metadata_bytes_max` is as large as it can be, because the settings do not say how much
    /// data the store will hold. Set it yourself to limit that memory.
    pub fn for_store(config: Config, options: LocalOptions) -> Result<EnvConfig, Error> {
        ffi::env_for_store(config, options)
    }

    /// The same budgets, with this value for the field [`EnvConfig::shared_memtables`].
    #[must_use]
    pub const fn shared_memtables(self, shared_memtables: bool) -> EnvConfig {
        EnvConfig {
            shared_memtables,
            ..self
        }
    }
}

/// What an [`Env`] has given out.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EnvStats {
    /// How many stores are open in the environment, or still read their tables to open.
    pub stores_open: u64,
    /// The memtable memory that open stores have reserved. 0 with
    /// [`EnvConfig::shared_memtables`], where they reserve none.
    pub reserved_memtable_bytes: u64,
    /// Memtable memory in use now: the sum of
    /// [`Store::memtable_bytes`](crate::Store::memtable_bytes) over all stores.
    pub active_memtable_bytes: u64,
    /// The part of [`EnvStats::active_memtable_bytes`] held by quiet stores. Calling
    /// [`Env::stats`] resets the observation window: a store counts as quiet on the next call if
    /// it has applied no record since this one.
    pub quiet_memtable_bytes: u64,
    /// Memtable memory needed only by snapshots. This can exceed the snapshot budget for a while
    /// while idle stores hold pinned snapshots.
    pub snapshot_slab_bytes: u64,
    /// Block cache memory in use now.
    pub cache_bytes: u64,
    /// The block cache budget now: [`EnvConfig::cache_bytes_max`], or what [`Env::resize_cache`]
    /// made it, less what the indexes and filters of tables take beyond their own budget.
    pub cache_bytes_max: u64,
    /// The shared reader scan slots in use now. Reserved writer scan slots are not counted.
    pub scans_open: u64,
    /// The shared snapshot slots in use now. Reserved writer snapshot slots are not counted.
    pub snapshots_open: u64,
    /// The part of [`EnvConfig::oversize_bytes_max`] in use now.
    pub oversize_bytes_in_use: u64,
    /// What the indexes and filters of tables take now, for all tables that a store or one of its
    /// snapshots needs. A store that still reads its tables counts too, with the least that they
    /// will take. From four fifths of `metadata_bytes_max` on, no other store is let in.
    pub metadata_bytes: u64,
    /// The budget for them: [`EnvConfig::metadata_bytes_max`], or what [`Env::resize_metadata`]
    /// made it.
    pub metadata_bytes_max: u64,
}

/// Memory shared by several stores. Cloning a handle keeps the same memory alive.
///
/// Every store in the environment uses its cache budget instead of
/// [`LocalOptions::cache_bytes_max`].
///
/// Stores that share a disk should take turns to write: see
/// [`Config::staggered`](crate::Config::staggered).
#[derive(Clone)]
pub struct Env(Arc<HostEnv>);

/// Two calls may not use one handle at the same moment. So each of these has a lock, and no call
/// takes more than one of them.
struct HostEnv {
    /// For all calls but the next two: see [`Env::call`].
    raw: Mutex<Handle>,
    /// Only for [`Env::reclaim`], which can wait for a cache resize.
    for_reclaim: Mutex<Handle>,
    /// Only for [`Env::release_oversize`]. Other stores wait for that one, so nothing slow may have
    /// this lock.
    for_oversize: Mutex<Handle>,
}

/// A C handle on an environment. It counts as one of those that a process can have.
struct Handle(u64);

impl Handle {
    /// Another handle on the same environment. Nobody else may be using this one.
    fn share(&self) -> Result<Handle, Error> {
        ffi::env_share(self.0).map(Handle)
    }
}

impl Drop for Handle {
    fn drop(&mut self) {
        ffi::env_release(self.0);
    }
}

fn lock(handle: &Mutex<Handle>) -> MutexGuard<'_, Handle> {
    handle.lock().unwrap_or_else(PoisonError::into_inner)
}

impl From<&Env> for Env {
    fn from(env: &Env) -> Env {
        env.clone()
    }
}

/// A store's place in an environment.
pub(crate) struct Tenancy {
    env: Weak<HostEnv>,
    store_id: u64,
}

impl Tenancy {
    pub(crate) fn release_oversize(&self) {
        // The store has a handle of its own. Without one, it is closed and has no turn.
        if let Some(env) = self.env.upgrade() {
            // It fails only if the handle is no environment, and then nobody waits.
            let _ = Env(env).release_oversize(self.store_id);
        }
    }
}

impl Env {
    /// Makes an environment with these budgets.
    pub fn new(config: EnvConfig) -> Result<Env, Error> {
        let raw = Handle(ffi::env_new(config)?);
        // Made now, because there may be no room for another when they are needed.
        let (for_reclaim, for_oversize) = (raw.share()?, raw.share()?);
        Ok(Env(Arc::new(HostEnv {
            raw: Mutex::new(raw),
            for_reclaim: Mutex::new(for_reclaim),
            for_oversize: Mutex::new(for_oversize),
        })))
    }

    /// Runs `f` with a C handle that nobody else uses, so no call fails because of another one.
    /// The lock is held only to make that handle, so `f` can take as long as it likes.
    fn call<R>(&self, f: impl FnOnce(u64) -> R) -> R {
        let raw = lock(&self.0.raw);
        match raw.share() {
            Ok(own) => {
                drop(raw);
                f(own.0)
            }
            // The process can have no more handles. Then calls take turns.
            Err(_) => f(raw.0),
        }
    }

    /// The same as `call`, for an `f` that makes a store and then a handle for it.
    ///
    /// Acquires `raw`'s lock before probing room, so a concurrent `start` waits if another call
    /// holds `raw` in the one-slot fallback. Without room for the store's handle, this fails
    /// before `f` has made anything on disk. If there is room for just one, that is left for the
    /// store, and `f` has the lock. Handles that other threads make meanwhile can still take the
    /// room; then `f` fails with [`Error::TooMany`], and what it made on disk stays.
    pub(crate) fn start<R>(&self, f: impl FnOnce(u64) -> Result<R, Error>) -> Result<R, Error> {
        let raw = lock(&self.0.raw);
        let own = raw.share()?;
        if raw.share().is_ok() {
            drop(raw);
            return f(own.0);
        }
        drop(own);
        f(raw.0)
    }

    /// Changes the block cache budget. A smaller budget is met before this returns. Blocks get less
    /// than this while the indexes and filters of tables need some of it.
    pub fn resize_cache(&self, bytes_max: u64) -> Result<(), Error> {
        self.call(|env| ffi::env_resize_cache(env, bytes_max))
    }

    /// Changes [`EnvConfig::metadata_bytes_max`]. Zero counts as 1. If a store refused a
    /// record with [`Error::MemoryFull`] because the indexes and filters of tables took too much,
    /// a large enough budget lets it take the same one. That does not help if the record lacked
    /// memory for its memtable: see [`EnvConfig::shared_memtables`].
    pub fn resize_metadata(&self, bytes_max: u64) -> Result<(), Error> {
        self.call(|env| ffi::env_resize_metadata(env, bytes_max))
    }

    /// What the environment has given out now.
    ///
    /// Calling this resets the observation window for [`EnvStats::quiet_memtable_bytes`]: a store
    /// counts as quiet on the next call if it has applied no record since this one.
    pub fn stats(&self) -> Result<EnvStats, Error> {
        self.call(ffi::env_stats)
    }

    /// What a store needs for [`Env::release_oversize`]. It does not keep the environment alive.
    pub(crate) fn tenancy(&self, store_id: u64) -> Tenancy {
        Tenancy {
            env: Arc::downgrade(&self.0),
            store_id,
        }
    }

    /// Ends the large step in which a store trapped. It keeps all else until `reclaim`.
    ///
    /// Other stores may wait for this. It waits for no other call, and needs no new handle.
    fn release_oversize(&self, store_id: u64) -> Result<(), Error> {
        ffi::env_release_oversize(lock(&self.0.for_oversize).0, store_id)
    }

    /// Gives back what a stopped store reserved. No thread may be in a call on the store.
    ///
    /// It needs no new handle either, so it never takes the last one from a store that starts.
    pub(crate) fn reclaim(&self, store_id: u64) -> Result<(), Error> {
        ffi::env_reclaim(lock(&self.0.for_reclaim).0, store_id)
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Barrier;
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::thread;

    use super::Env;
    use crate::{Config, EnvConfig, LocalOptions};

    fn env() -> Env {
        let one = EnvConfig::for_store(Config::default(), LocalOptions::default()).unwrap();
        Env::new(one).unwrap()
    }

    #[test]
    fn no_env_call_fails_because_of_another() {
        const WORKERS: usize = 4;
        let env = env();
        let stop = AtomicBool::new(false);
        let start = Barrier::new(WORKERS + 1);
        thread::scope(|scope| {
            let workers: Vec<_> = (0..WORKERS)
                .map(|worker| {
                    let (env, stop, start) = (&env, &stop, &start);
                    scope.spawn(move || {
                        start.wait();
                        let mut round = 0u64;
                        loop {
                            let budget = (round % 2) << 20;
                            let done = match worker {
                                0 => env.resize_cache(budget),
                                1 => env.resize_metadata(budget),
                                _ => env.stats().map(drop),
                            };
                            // Not a panic, which would leave the other threads running.
                            if done.is_err() || stop.load(Ordering::Relaxed) {
                                return (round, done);
                            }
                            round += 1;
                        }
                    })
                })
                .collect();
            start.wait();
            let mut cleaned = Ok(());
            for round in 0..2000u64 {
                let store_id = round % 3;
                cleaned = env
                    .release_oversize(store_id)
                    .and_then(|()| env.reclaim(store_id));
                if cleaned.is_err() {
                    break;
                }
            }
            stop.store(true, Ordering::Relaxed);
            for worker in workers {
                let (rounds, done) = worker.join().unwrap();
                assert_eq!(done, Ok(()), "after {rounds} rounds");
            }
            assert_eq!(cleaned, Ok(()));
        });
        assert_eq!(env.stats().unwrap().stores_open, 0);
    }

    #[test]
    fn a_long_call_holds_up_no_other() {
        let env = env();
        // If the outer call kept the lock or the shared handle, these would hang or fail.
        env.call(|own| {
            assert_ne!(own, env.0.raw.try_lock().expect("nobody has the lock").0);
            assert_eq!(env.release_oversize(1), Ok(()));
            assert_eq!(env.reclaim(1), Ok(()));
            assert_eq!(env.resize_cache(0), Ok(()));
            assert!(env.stats().is_ok());
        });
    }

    #[test]
    fn a_large_step_ends_whatever_other_calls_hold() {
        let env = env();
        // As when the process has no handle left, and a call and a reclaim take long.
        let _call = super::lock(&env.0.raw);
        assert_eq!(env.reclaim(1), Ok(()));
        let _reclaim = super::lock(&env.0.for_reclaim);
        assert_eq!(env.release_oversize(1), Ok(()));
    }
}
