//! Many stores that end all their cycles at the same record: see `group.blood`. A prototype.

use std::path::Path;
use std::sync::Arc;

use crate::transaction::Buffer;
use crate::{Config, Error, LocalOptions, Operators, Progress, Shared, Snapshot, Transaction, ffi};

/// The stores of a group, in one directory. Dropping it closes them.
pub struct Group {
    raw: u64,
    stores: usize,
    record_bytes_max: u64,
    shared: Arc<Shared>,
}

impl Group {
    /// Makes a group with one store for each size of a cache in `caches`. `options` holds for each.
    pub fn create(
        path: &Path,
        config: Config,
        options: LocalOptions,
        caches: &[u64],
        operators: impl Operators,
    ) -> Result<Group, Error> {
        Group::start(path, config, options, caches, operators, true)
    }

    /// Opens a group at its published root. `config` must be what it was created with.
    pub fn open(
        path: &Path,
        config: Config,
        options: LocalOptions,
        caches: &[u64],
        operators: impl Operators,
    ) -> Result<Group, Error> {
        Group::start(path, config, options, caches, operators, false)
    }

    fn start(
        path: &Path,
        config: Config,
        options: LocalOptions,
        caches: &[u64],
        operators: impl Operators,
        is_new: bool,
    ) -> Result<Group, Error> {
        let shared = Shared::new(operators);
        let raw = ffi::group_start(&shared, path, is_new.then_some(config), options, caches)?;
        Ok(Group {
            raw,
            stores: caches.len(),
            record_bytes_max: config.record_bytes_max,
            shared,
        })
    }

    /// One of the stores, after the last applied record.
    pub fn snapshot(&mut self, store: usize) -> Result<Snapshot, Error> {
        assert!(store < self.stores, "no such store");
        let taken = ffi::group_snapshot(&self.shared, self.raw, store as u64)?;
        Ok(Snapshot::new(taken, &self.shared))
    }

    /// Begins a transaction in one of the stores.
    pub fn begin(&mut self, store: usize) -> Result<Transaction, Error> {
        let snapshot = self.snapshot(store)?;
        Ok(Transaction::new(
            snapshot,
            self.record_bytes_max,
            Buffer::default(),
        ))
    }

    /// Applies one record after another, up to the one at `lsn`, and calls `applied` after each.
    /// A record's writes are those that the transactions ended at its LSN. All began after the last
    /// applied record, each in the store that comes with it.
    pub fn commit_with(
        &mut self,
        transactions: &[(usize, Transaction)],
        lsn: u64,
        mut applied: impl FnMut(&mut Group) -> Result<(), Error>,
    ) -> Result<(), Error> {
        let mut records: Vec<_> = transactions
            .iter()
            .map(|(store, transaction)| (*store, transaction.records().peekable()))
            .collect();
        let mut writes = Vec::new();
        for next in ffi::group_progress(&self.shared, self.raw)?.applied + 1..=lsn {
            writes.clear();
            for (store, records) in &mut records {
                let Some((_, own)) = records.next_if(|(lsn, _)| *lsn == next) else {
                    continue;
                };
                for number in [*store, own.len()] {
                    let number = u32::try_from(number).expect("a record is smaller");
                    writes.extend_from_slice(&number.to_le_bytes());
                }
                writes.extend_from_slice(own);
            }
            ffi::group_apply(&self.shared, self.raw, next, &writes, false)?;
            applied(self)?;
        }
        assert!(
            records.iter_mut().all(|(_, r)| r.peek().is_none()),
            "a record was left"
        );
        Ok(())
    }

    /// Makes the newest defined root durable, if it is not yet.
    pub fn publish(&mut self) -> Result<(), Error> {
        ffi::group_publish(&self.shared, self.raw)
    }

    /// What was applied, and what is durable. The root is that of all stores together.
    pub fn progress(&mut self) -> Result<Progress, Error> {
        ffi::group_progress(&self.shared, self.raw)
    }
}

impl Drop for Group {
    fn drop(&mut self) {
        ffi::group_close(&self.shared, self.raw);
    }
}
