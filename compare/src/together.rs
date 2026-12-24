//! The same stores as in `group`, with one cycle and one queue of work: the prototype of TENANTS.md
//! "Ending a cycle together".

use std::cmp::Reverse;
use std::collections::BinaryHeap;
use std::mem::take;
use std::path::Path;
use std::time::Instant;

use xf_host::{Config, LocalOptions, Transaction};

use crate::engine::{Digest, Engine, Failure};
use crate::group::Settings;
use crate::report::Times;
use crate::script::Kind;
use crate::xf::{CONFIG, Gauges, after, failure};

pub struct Together {
    settings: Settings,
    group: xf_host::Group,
    /// Begun by the first read or write of a transaction, by store.
    transactions: Vec<Option<Transaction>>,
    /// Whether the record that is being put together writes to the store.
    is_in_record: Vec<bool>,
    /// Where the next read or write goes.
    turn: usize,
    lsn: u64,
    root_lsn: u64,
    /// `apply`, for each record that made no root, and for each that did.
    applies: Times,
    endings: Times,
    publishes: Times,
}

impl Together {
    pub fn create(dir: &Path, settings: Settings) -> Result<Together, Failure> {
        let config = Config {
            table_bytes_target: settings.table_bytes_min,
            ..CONFIG
        };
        let options = LocalOptions {
            snapshot_disk_bytes_max: 32 << 30,
            snapshot_memory_bytes_max: 256 << 20,
            cache_bytes_max: 0, // Each store has its own, below.
        };
        let cache = |share| (settings.cache_bytes_max as f64 * share) as u64;
        let caches: Vec<_> = settings.shares().into_iter().map(cache).collect();
        let group = xf_host::Group::create(dir, config, options, &caches, Gauges);
        Ok(Together {
            settings,
            group: group.map_err(failure)?,
            transactions: caches.iter().map(|_| None).collect(),
            is_in_record: vec![false; caches.len()],
            turn: 0,
            lsn: 0,
            root_lsn: 0,
            applies: Times::default(),
            endings: Times::default(),
            publishes: Times::default(),
        })
    }

    fn transaction(&mut self) -> Result<&mut Transaction, Failure> {
        let transaction = &mut self.transactions[self.turn];
        if transaction.is_none() {
            *transaction = Some(self.group.begin(self.turn).map_err(failure)?);
        }
        Ok(transaction.as_mut().expect("it has just begun"))
    }
}

impl Engine for Together {
    fn begin(&mut self) -> Result<(), Failure> {
        self.transactions.fill_with(|| None);
        Ok(())
    }

    fn turn_to(&mut self, object: Option<u64>) {
        self.turn = self.settings.store_of(object);
    }

    fn get(&mut self, key: &[u8], seen: &mut Digest) -> Result<(), Failure> {
        match self.transaction()?.get(key).map_err(failure)? {
            Some(value) => seen.value(&value),
            None => seen.nothing(),
        }
        Ok(())
    }

    /// With no prefix, reads all stores, in the order of the keys.
    fn scan(&mut self, prefix: &[u8], seen: &mut Digest) -> Result<(), Failure> {
        let end = after(prefix);
        if !prefix.is_empty() {
            let mut scan = self.transaction()?.scan(prefix, &end).map_err(failure)?;
            while let Some((key, value)) = scan.next().map_err(failure)? {
                seen.pair(key, value);
            }
            return Ok(());
        }
        for i in 0..self.transactions.len() {
            self.turn = i;
            self.transaction()?;
        }
        let mut scans = Vec::new();
        let mut heads = BinaryHeap::new();
        for (i, transaction) in self.transactions.iter().flatten().enumerate() {
            let mut scan = transaction.scan(prefix, &end).map_err(failure)?;
            if let Some((key, value)) = scan.next().map_err(failure)? {
                heads.push(Reverse((key.to_vec(), value.to_vec(), i)));
            }
            scans.push(scan);
        }
        while let Some(Reverse((key, value, i))) = heads.pop() {
            seen.pair(&key, &value);
            if let Some((key, value)) = scans[i].next().map_err(failure)? {
                heads.push(Reverse((key.to_vec(), value.to_vec(), i)));
            }
        }
        Ok(())
    }

    fn write(&mut self, kind: Kind, key: &[u8], value: &[u8]) {
        let transaction = self.transaction().expect("a snapshot can be taken");
        match kind {
            Kind::Put => transaction.put(key, value),
            Kind::Merge => transaction.merge(key, value),
            Kind::Delete | Kind::SingleDelete => transaction.delete(key),
            Kind::Get | Kind::Scan => unreachable!("not a write"),
        }
        self.is_in_record[self.turn] = true;
    }

    fn end_record(&mut self) {
        self.lsn += 1;
        for (is_in_record, transaction) in self.is_in_record.iter_mut().zip(&mut self.transactions)
        {
            if take(is_in_record) {
                let transaction = transaction.as_mut().expect("it has writes");
                transaction
                    .end_record(self.lsn, false)
                    .expect("records are small and in order");
            }
        }
    }

    fn commit(&mut self) -> Result<(), Failure> {
        let mut transactions = Vec::new();
        for (i, transaction) in self.transactions.iter_mut().enumerate() {
            transactions.extend(transaction.take().map(|own| (i, own)));
        }
        let mut applying = Instant::now();
        let committed = self.group.commit_with(&transactions, self.lsn, |group| {
            let took = applying.elapsed();
            let root_lsn = group.progress()?.root_lsn;
            if root_lsn == self.root_lsn {
                self.applies.add(took);
            } else {
                self.root_lsn = root_lsn;
                self.endings.add(took);
                let publishing = Instant::now();
                group.publish()?;
                self.publishes.add(publishing.elapsed());
            }
            applying = Instant::now();
            Ok(())
        });
        committed.map_err(failure)
    }

    fn settle(&mut self) -> Result<(), Failure> {
        self.group.publish().map_err(failure)
    }

    fn take_times(&mut self) -> Vec<(&'static str, Times)> {
        vec![
            ("in it, `apply` of a record", take(&mut self.applies)),
            (
                "in it, `apply` that defines a root",
                take(&mut self.endings),
            ),
            ("in it, `publish`", take(&mut self.publishes)),
        ]
    }
}
