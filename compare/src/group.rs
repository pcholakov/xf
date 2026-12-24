//! One partition spread over many `xf` stores: one for each tenant, and one for the rows that
//! belong to the partition itself.
//!
//! It is what TENANTS.md calls a group, as far as it can be built outside the engine. All cycles
//! end at the same record, and stores that got no writes since the last end do nothing. What is
//! missing is the manifest that names all roots, which would add one small file to each cycle, and
//! one budget for the work of all stores.

use std::cmp::Reverse;
use std::collections::BinaryHeap;
use std::path::Path;
use std::time::{Duration, Instant};

use xf_host::{Config, LocalOptions, LogRange, Store, Transaction};

use crate::engine::{Digest, Engine, Failure};
use crate::report::{Times, Usage};
use crate::script::Kind;
use crate::xf::{CONFIG, Gauges, MIB, after, failure};

/// What the store counts for an entry beyond its key and value.
const ENTRY_HEADER_BYTES: u64 = 9;
/// The part of the bytes that goes to rows of the partition itself.
const PARTITION_SHARE: f64 = 0.15;

pub struct Settings {
    /// 1 keeps everything in one store.
    pub tenants: u64,
    /// The percentage of objects that the first tenant has. The others share the rest. 0 gives all
    /// of them as many.
    pub skew: u64,
    /// Whether each store's limits follow from its share of the data. Otherwise each has the
    /// preset.
    pub is_scaled: bool,
    /// Tables are no smaller than this, or than a memtable, however small the share.
    pub table_bytes_min: u64,
    pub cache_bytes_max: u64,
}

impl Settings {
    /// The part of the partition's data that each store gets.
    pub fn shares(&self) -> Vec<f64> {
        let tenants = self.tenants;
        let count = if tenants == 1 { 1 } else { tenants + 1 };
        let first = self.skew as f64 / 100.0;
        let share = |i| match i {
            _ if tenants == 1 => 1.0,
            _ if i == tenants => PARTITION_SHARE,
            _ if self.skew == 0 => (1.0 - PARTITION_SHARE) / tenants as f64,
            0 => (1.0 - PARTITION_SHARE) * first,
            _ => (1.0 - PARTITION_SHARE) * (1.0 - first) / (tenants - 1) as f64,
        };
        (0..count).map(share).collect()
    }

    /// The store that has the rows of an object, or of the partition itself.
    pub fn store_of(&self, object: Option<u64>) -> usize {
        let Settings { tenants, skew, .. } = *self;
        match object {
            _ if tenants == 1 => 0,
            None => tenants as usize,
            Some(object) => {
                // Objects are numbered from zero, and each is as busy as any other.
                let (hundred, rest) = (object % 100, object / 100);
                if skew == 0 {
                    (object % tenants) as usize
                } else if hundred < skew {
                    0
                } else {
                    (1 + (rest * 100 + hundred) % (tenants - 1)) as usize
                }
            }
        }
    }
}

struct Member {
    store: Store,
    /// Begun by the first read or write of a transaction.
    transaction: Option<Transaction>,
    /// Whether the record that is being put together writes to it.
    is_in_record: bool,
    /// Whether it has writes since the last end of a cycle, and how many bytes.
    is_changed: bool,
    cycle_bytes: u64,
    memtable_bytes_max: u64,
    root_lsn: u64,
}

pub struct Group {
    settings: Settings,
    members: Vec<Member>,
    /// Where the next read or write goes.
    turn: usize,
    lsn: u64,
    cycle_bytes: u64,
    cycle_records: u64,
    /// `apply`, for each record in each store, unless it ends a cycle.
    applies: Times,
    /// For each end of a cycle, what `apply` took in all stores together, and then `publish`.
    endings: Times,
    publishes: Times,
    cycles: u64,
    /// Bytes that the memtables had when their cycles ended, and that were written in the `apply`
    /// which ended them. What is more than the first is mostly compaction that was left.
    ending_received: u64,
    ending_written: u64,
    is_ending: bool,
    ended_stores: u64,
}

/// The limits for a store that gets this share of the partition's data.
fn config(share: f64, table_bytes_min: u64) -> Config {
    let part = |of: u64| (of as f64 * share) as u64;
    // A memtable has room for four times its share, so that a burst seldom ends the cycle for all.
    let memtable_bytes_max = part(4 * CONFIG.memtable_bytes_max).clamp(MIB, 32 * MIB);
    Config {
        memtable_bytes_max,
        record_bytes_max: memtable_bytes_max.min(CONFIG.record_bytes_max),
        level_1_bytes_max: part(CONFIG.level_1_bytes_max).max(memtable_bytes_max),
        table_bytes_target: part(CONFIG.table_bytes_target)
            .max(table_bytes_min)
            .min(memtable_bytes_max.min(CONFIG.table_bytes_target)),
        ..CONFIG
    }
}

impl Group {
    pub fn create(dir: &Path, settings: Settings) -> Result<Group, Failure> {
        std::fs::create_dir(dir)?;
        let mut members = Vec::new();
        for (i, share) in settings.shares().into_iter().enumerate() {
            let config = if settings.is_scaled {
                config(share, settings.table_bytes_min)
            } else {
                CONFIG
            };
            let options = LocalOptions {
                snapshot_disk_bytes_max: 32 << 30,
                snapshot_memory_bytes_max: 256 << 20,
                cache_bytes_max: (settings.cache_bytes_max as f64 * share) as u64,
            };
            let path = dir.join(format!("{i}"));
            let store = Store::create(&path, LogRange::default(), config, options, Gauges);
            members.push(Member {
                store: store.map_err(failure)?,
                transaction: None,
                is_in_record: false,
                is_changed: false,
                cycle_bytes: 0,
                memtable_bytes_max: config.memtable_bytes_max,
                root_lsn: 0,
            });
        }
        Ok(Group {
            settings,
            members,
            turn: 0,
            lsn: 0,
            cycle_bytes: 0,
            cycle_records: 0,
            applies: Times::default(),
            endings: Times::default(),
            publishes: Times::default(),
            cycles: 0,
            ending_received: 0,
            ending_written: 0,
            is_ending: false,
            ended_stores: 0,
        })
    }

    fn transaction(&mut self) -> Result<&mut Transaction, Failure> {
        self.members[self.turn].transaction()
    }
}

impl Member {
    fn transaction(&mut self) -> Result<&mut Transaction, Failure> {
        if self.transaction.is_none() {
            self.transaction = Some(self.store.begin().map_err(failure)?);
        }
        Ok(self.transaction.as_mut().expect("it has just begun"))
    }
}

impl Engine for Group {
    fn begin(&mut self) -> Result<(), Failure> {
        for member in &mut self.members {
            member.transaction = None;
        }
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
        let mut scans = Vec::new();
        let mut heads = BinaryHeap::new();
        for (i, member) in self.members.iter_mut().enumerate() {
            let mut scan = member.transaction()?.scan(prefix, &end).map_err(failure)?;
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
        let bytes = (key.len() + value.len()) as u64 + ENTRY_HEADER_BYTES;
        self.cycle_bytes += bytes;
        let member = &mut self.members[self.turn];
        member.cycle_bytes += bytes;
        (member.is_in_record, member.is_changed) = (true, true);
    }

    fn end_record(&mut self) {
        self.lsn += 1;
        self.cycle_records += 1;
        let is_full = |member: &Member| member.cycle_bytes >= member.memtable_bytes_max;
        let is_ending = self.cycle_bytes >= CONFIG.memtable_bytes_max
            || self.cycle_records >= CONFIG.cycle_records_max
            || self.members.iter().any(is_full);
        for member in &mut self.members {
            if member.is_in_record || (is_ending && member.is_changed) {
                member
                    .transaction()
                    .expect("a snapshot can be taken")
                    .end_record(self.lsn, is_ending)
                    .expect("records are small and in order");
                member.is_in_record = false;
            }
            if is_ending {
                (member.is_changed, member.cycle_bytes) = (false, 0);
            }
        }
        if is_ending {
            self.is_ending = true;
            self.ending_received += self.cycle_bytes;
            (self.cycle_bytes, self.cycle_records) = (0, 0);
        }
    }

    fn commit(&mut self) -> Result<(), Failure> {
        // Batches are much smaller than a cycle, so at most one ends in a transaction.
        let (mut ending, mut publishing) = (Duration::ZERO, Duration::ZERO);
        let mut ended = 0;
        let is_ending = std::mem::take(&mut self.is_ending);
        for member in &mut self.members {
            let Some(transaction) = member.transaction.take() else {
                continue;
            };
            let before = is_ending.then(Usage::now).transpose()?;
            let mut written = 0;
            let mut applying = Instant::now();
            let committed = transaction.commit_with(&mut member.store, |store| {
                let took = applying.elapsed();
                let root_lsn = store.progress()?.root_lsn;
                if root_lsn == member.root_lsn {
                    self.applies.add(took);
                } else {
                    member.root_lsn = root_lsn;
                    ending += took;
                    if let Some(before) = &before {
                        written = Usage::now()
                            .expect("it could be read before")
                            .since(before)
                            .asked;
                    }
                    let start = Instant::now();
                    store.publish()?;
                    publishing += start.elapsed();
                    ended += 1;
                }
                applying = Instant::now();
                Ok(())
            });
            committed.map_err(failure)?;
            self.ending_written += written;
        }
        if ended > 0 {
            self.endings.add(ending);
            self.publishes.add(publishing);
            self.cycles += 1;
            self.ended_stores += ended;
        }
        Ok(())
    }

    fn settle(&mut self) -> Result<(), Failure> {
        for member in &mut self.members {
            member.store.publish().map_err(failure)?;
        }
        eprintln!(
            "{} cycles; {} stores, of which {:.1} had writes in each; the `apply` that ends one \
             wrote {:.1} MiB for {:.1} MiB received in the cycle",
            self.cycles,
            self.members.len(),
            self.ended_stores as f64 / self.cycles.max(1) as f64,
            self.ending_written as f64 / (self.cycles.max(1) * MIB) as f64,
            self.ending_received as f64 / (self.cycles.max(1) * MIB) as f64,
        );
        (self.cycles, self.ended_stores) = (0, 0);
        (self.ending_written, self.ending_received) = (0, 0);
        Ok(())
    }

    fn take_times(&mut self) -> Vec<(&'static str, Times)> {
        let take = std::mem::take;
        vec![
            ("in it, `apply` in one store", take(&mut self.applies)),
            (
                "in it, `apply` that ends a cycle, all stores",
                take(&mut self.endings),
            ),
            ("in it, `publish`, all stores", take(&mut self.publishes)),
        ]
    }
}
