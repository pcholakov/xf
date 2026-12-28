//! Memory shared by several stores in one process.

use std::sync::{Arc, Mutex, PoisonError, Weak};

use crate::{Config, Error, LocalOptions, ffi};

/// The budgets and limits of an [`Env`]. Sizes are in bytes; `scans_max` and
/// `snapshots_max` are numbers.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EnvConfig {
    /// The most that all stores together may reserve for their own memtables.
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
    /// [`Error::MemoryFull`] until there is room. A store must fit without the cache to be let in.
    /// At least 1.
    pub metadata_bytes_max: u64,
    /// Whether to take all slabs from the system at once.
    pub prefault: bool,
}

impl EnvConfig {
    /// The smallest environment that fits one store with `config` and `options`.
    ///
    /// Only `metadata_bytes_max` is as large as it can be, because the settings do not say how much
    /// data the store will hold. Set it yourself to limit that memory.
    pub fn for_store(config: Config, options: LocalOptions) -> Result<EnvConfig, Error> {
        ffi::env_for_store(config, options)
    }
}

/// What an [`Env`] has given out.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EnvStats {
    /// How many stores are open in the environment, or still read their tables to open.
    pub stores_open: u64,
    /// The most memtable memory that open stores may reserve.
    pub reserved_memtable_bytes: u64,
    /// Memtable memory in use now.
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
#[derive(Clone)]
pub struct Env(Arc<HostEnv>);

struct HostEnv {
    raw: u64,
    /// A second counted handle, used only by `reclaim` and `release_oversize` so they never
    /// contend with ordinary calls on `raw` and never see `BUSY`.
    cleanup: Mutex<u64>,
}

impl Drop for HostEnv {
    fn drop(&mut self) {
        let cleanup = *self
            .cleanup
            .get_mut()
            .unwrap_or_else(PoisonError::into_inner);
        ffi::env_release(cleanup);
        ffi::env_release(self.raw);
    }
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
            Env(env).release_oversize(self.store_id);
        }
    }
}

impl Env {
    /// Makes an environment with these budgets.
    pub fn new(config: EnvConfig) -> Result<Env, Error> {
        let raw = ffi::env_new(config)?;
        let cleanup = match ffi::env_share(raw) {
            Ok(cleanup) => cleanup,
            Err(error) => {
                ffi::env_release(raw);
                return Err(error);
            }
        };
        Ok(Env(Arc::new(HostEnv {
            raw,
            cleanup: Mutex::new(cleanup),
        })))
    }

    /// The C handle of the shared environment.
    pub(crate) fn raw(&self) -> u64 {
        self.0.raw
    }

    /// Changes the block cache budget. A smaller budget is met before this returns. Blocks get less
    /// than this while the indexes and filters of tables need some of it.
    pub fn resize_cache(&self, bytes_max: u64) -> Result<(), Error> {
        ffi::env_resize_cache(self.0.raw, bytes_max)
    }

    /// Changes [`EnvConfig::metadata_bytes_max`]. Zero counts as 1. After a store has refused a
    /// record with [`Error::MemoryFull`], a larger budget lets it take the same one.
    pub fn resize_metadata(&self, bytes_max: u64) -> Result<(), Error> {
        ffi::env_resize_metadata(self.0.raw, bytes_max)
    }

    /// What the environment has given out now.
    ///
    /// Calling this resets the observation window for [`EnvStats::quiet_memtable_bytes`]: a store
    /// counts as quiet on the next call if it has applied no record since this one.
    pub fn stats(&self) -> Result<EnvStats, Error> {
        ffi::env_stats(self.0.raw)
    }

    /// What a store needs for [`Env::release_oversize`]. It does not keep the environment alive.
    pub(crate) fn tenancy(&self, store_id: u64) -> Tenancy {
        Tenancy {
            env: Arc::downgrade(&self.0),
            store_id,
        }
    }

    /// Ends the large step in which a store trapped. It keeps all else until `reclaim`.
    fn release_oversize(&self, store_id: u64) {
        // It fails only if the handle is no environment, and then there is nothing to free.
        let _ = self.cleanup_release_oversize(store_id);
    }

    fn cleanup_release_oversize(&self, store_id: u64) -> Result<(), Error> {
        let cleanup = self
            .0
            .cleanup
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        ffi::env_release_oversize(*cleanup, store_id)
    }

    /// Gives back what a stopped store reserved. No thread may be in a call on the store.
    pub(crate) fn reclaim(&self, store_id: u64) {
        // During drop or unwind, a failed FFI call must never abort the process.
        let _ = self.cleanup_reclaim(store_id);
    }

    fn cleanup_reclaim(&self, store_id: u64) -> Result<(), Error> {
        let cleanup = self
            .0
            .cleanup
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        ffi::env_reclaim(*cleanup, store_id)
    }
}

#[cfg(test)]
mod tests {
    use std::sync::PoisonError;
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::thread;

    use super::Env;
    use crate::{Config, EnvConfig, LocalOptions};

    #[test]
    fn cleanup_never_contends_with_ordinary_env_calls() {
        let options = LocalOptions::default();
        let one = EnvConfig::for_store(Config::default(), options).unwrap();
        let env = Env::new(one).unwrap();
        let cleanup = *env.0.cleanup.lock().unwrap_or_else(PoisonError::into_inner);
        assert_ne!(cleanup, env.0.raw);
        let stop = AtomicBool::new(false);
        thread::scope(|scope| {
            for worker in 0..4u32 {
                let env = &env;
                let stop = &stop;
                scope.spawn(move || {
                    let mut round = 0u64;
                    while !stop.load(Ordering::Relaxed) {
                        if worker.is_multiple_of(2) {
                            let budget = if round.is_multiple_of(2) { 0 } else { 1 << 20 };
                            let _ = env.resize_cache(budget);
                        } else {
                            let _ = env.stats();
                        }
                        round += 1;
                    }
                });
            }
            let mut failed = None;
            for round in 0..2000u64 {
                let store_id = round % 3;
                env.release_oversize(store_id);
                env.reclaim(store_id);
                if let Err(err) = env.cleanup_release_oversize(store_id) {
                    failed = Some(err);
                    break;
                }
                if let Err(err) = env.cleanup_reclaim(store_id) {
                    failed = Some(err);
                    break;
                }
            }
            stop.store(true, Ordering::Relaxed);
            assert_eq!(failed, None);
        });
        assert_eq!(env.stats().unwrap().stores_open, 0);
    }
}
