//! `xf`, with a `Transaction` over it.

use std::mem::take;
use std::path::Path;
use std::time::Instant;

use xf::{Config, Error, LocalOptions, LogRange, Operators, Output, Store, Transaction};

use crate::engine::{Digest, Engine, Failure};
use crate::gauge;
use crate::report::Times;
use crate::script::Kind;

pub const MIB: u64 = 1 << 20;

/// `Config.small_partition()`.
pub const CONFIG: Config = Config {
    memtable_bytes_max: 32 * MIB,
    cycle_records_max: 65_536,
    record_bytes_max: 4 * MIB,
    table_bytes_target: 8 * MIB,
    block_bytes_target: 16_384,
    level_1_bytes_max: 128 * MIB,
    level_growth: 8,
    levels: 5,
};

pub struct Gauges;

impl Operators for Gauges {
    fn id(&self) -> u64 {
        1
    }
    fn apply(&self, _key: &[u8], value: Option<&[u8]>, operand: &[u8], out: &mut Output<'_>) {
        out.extend_from_slice(&gauge::sum(value.unwrap_or_default(), operand));
    }
    fn combine(&self, _key: &[u8], older: &[u8], newer: &[u8], out: &mut Output<'_>) {
        out.extend_from_slice(&gauge::sum(older, newer));
    }
    fn keep(&self, key: &[u8], value: &[u8]) -> bool {
        gauge::keep(key, value)
    }
}

pub struct Xf {
    store: Store,
    /// Whether another thread makes its tables and publishes its roots.
    has_helper: bool,
    /// Records from one that asks for a checkpoint to the next, or 0.
    checkpoint: u64,
    transaction: Option<Transaction>,
    lsn: u64,
    root_lsn: u64,
    /// `apply`, for each record that did not end a cycle.
    applies: Times,
    /// `apply`, for each record that did, and so made a root.
    endings: Times,
    /// `publish`, once for each root.
    publishes: Times,
}

pub fn failure(error: Error) -> Failure {
    format!("xf: {error:?}").into()
}

impl Xf {
    pub fn create(
        dir: &Path,
        cache_bytes_max: u64,
        open_files_max: u64,
        has_helper: bool,
        checkpoint: u64,
    ) -> Result<Xf, Failure> {
        let options = LocalOptions {
            snapshot_disk_bytes_max: 32 << 30,
            snapshot_memory_bytes_max: 256 << 20,
            cache_bytes_max,
            open_files_max,
        };
        let store = Store::create(dir, LogRange::default(), CONFIG, options, Gauges);
        let mut store = store.map_err(failure)?;
        if has_helper {
            store.start_helper()?;
        }
        Ok(Xf {
            store,
            has_helper,
            checkpoint,
            transaction: None,
            lsn: 0,
            root_lsn: 0,
            applies: Times::default(),
            endings: Times::default(),
            publishes: Times::default(),
        })
    }

    fn transaction(&mut self) -> &mut Transaction {
        self.transaction.as_mut().expect("a transaction has begun")
    }
}

/// The first key after all those that start with `prefix`.
pub fn after(prefix: &[u8]) -> Vec<u8> {
    let mut end = prefix.to_vec();
    while let Some(last) = end.pop() {
        if last < u8::MAX {
            end.push(last + 1);
            return end;
        }
    }
    // No table has a name that starts with this byte.
    vec![u8::MAX]
}

impl Engine for Xf {
    fn begin(&mut self) -> Result<(), Failure> {
        self.transaction = None;
        self.transaction = Some(self.store.begin().map_err(failure)?);
        Ok(())
    }

    fn get(&mut self, key: &[u8], seen: &mut Digest) -> Result<(), Failure> {
        match self.transaction().get_ref(key).map_err(failure)? {
            Some(value) => seen.value(value),
            None => seen.nothing(),
        }
        Ok(())
    }

    fn scan(&mut self, prefix: &[u8], seen: &mut Digest) -> Result<(), Failure> {
        let mut scan = self
            .transaction()
            .scan(prefix, &after(prefix))
            .map_err(failure)?;
        while let Some((key, value)) = scan.next().map_err(failure)? {
            seen.pair(key, value);
        }
        Ok(())
    }

    fn write(&mut self, kind: Kind, key: &[u8], value: &[u8]) {
        let transaction = self.transaction();
        match kind {
            Kind::Put => transaction.put(key, value),
            Kind::Merge => transaction.merge(key, value),
            Kind::Delete | Kind::SingleDelete => transaction.delete(key),
            Kind::Get | Kind::Scan => unreachable!("not a write"),
        }
    }

    fn end_record(&mut self) {
        self.lsn += 1;
        let lsn = self.lsn;
        let is_checkpoint = self.checkpoint > 0 && lsn.is_multiple_of(self.checkpoint);
        self.transaction()
            .end_record(lsn, is_checkpoint)
            .expect("records are small and in order");
    }

    fn commit(&mut self) -> Result<(), Failure> {
        let transaction = self.transaction.take().expect("a transaction has begun");
        let mut applying = Instant::now();
        let committed = transaction.commit_with(&mut self.store, |store| {
            let took = applying.elapsed();
            let root_lsn = store.progress()?.root_lsn;
            if root_lsn == self.root_lsn {
                self.applies.add(took);
            } else {
                self.root_lsn = root_lsn;
                self.endings.add(took);
                if !self.has_helper {
                    let publishing = Instant::now();
                    store.publish()?;
                    self.publishes.add(publishing.elapsed());
                }
            }
            applying = Instant::now();
            Ok(())
        });
        committed.map_err(failure)
    }

    /// `xf` puts nothing off: what is due is done while records are applied.
    fn settle(&mut self) -> Result<(), Failure> {
        self.store.publish().map_err(failure)
    }

    fn take_times(&mut self) -> Vec<(&'static str, Times)> {
        vec![
            ("in it, `apply` of a record", take(&mut self.applies)),
            ("in it, `apply` that ends a cycle", take(&mut self.endings)),
            ("in it, `publish`", take(&mut self.publishes)),
        ]
    }
}
