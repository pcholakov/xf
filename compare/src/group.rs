//! One partition spread over many `xf` stores: one for each tenant, and one for the rows that
//! belong to the partition itself.
//!
//! All cycles end at the same record, and stores that got no writes since the last end do nothing.
//! We no longer plan to build this: TENANTS.md says why. It still shows what many stores in one
//! process cost.

use std::cmp::Reverse;
use std::collections::BinaryHeap;
use std::path::Path;
use std::time::{Duration, Instant};

use xf::{Config, Env, LogRange, Store, Transaction};

use crate::engine::{Digest, Engine, Failure};
use crate::report::{Times, Usage};
use crate::script::Kind;
use crate::xf::{CONFIG, Gauges, MIB, after, failure, options};

/// What the store counts for an entry beyond its key and value.
const ENTRY_HEADER_BYTES: u64 = 9;
/// What it counts for each write towards the end of a cycle.
const CYCLE_ENTRY_BYTES: u64 = 26;
/// The part of the bytes that goes to rows of the partition itself.
const PARTITION_SHARE: f64 = 0.15;

#[derive(Clone, Copy)]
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
}

/// The files that each store keeps open between reads.
pub const OPEN_FILES_MAX: u64 = 64;

impl Settings {
    /// The limits of each store of a group, in order. That of the partition's own rows is last.
    pub fn configs(&self) -> Vec<Config> {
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
        let config = |i| {
            if self.is_scaled {
                config(share(i), self.table_bytes_min)
            } else {
                CONFIG
            }
        };
        (0..count).map(config).collect()
    }
}

struct Member {
    store: Store,
    /// Begun by the first read or write of a transaction.
    transaction: Option<Transaction>,
    /// Whether the record that is being put together writes to it.
    is_in_record: bool,
    /// Whether it has writes since the last end of a cycle, and what they count towards the next.
    is_changed: bool,
    cycle_cost: u64,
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
    /// What those bytes count towards the end of the cycle.
    cycle_cost: u64,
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
    /// Makes the stores in `env`, which has room for all of `settings.configs()`.
    pub fn create(env: &Env, dir: &Path, settings: Settings) -> Result<Group, Failure> {
        std::fs::create_dir(dir)?;
        let options = options(OPEN_FILES_MAX);
        let mut members = Vec::new();
        for (i, config) in settings.configs().into_iter().enumerate() {
            let path = dir.join(format!("{i}"));
            let store = Store::create_in(env, &path, LogRange::default(), config, options, Gauges);
            members.push(Member {
                store: store.map_err(failure)?,
                transaction: None,
                is_in_record: false,
                is_changed: false,
                cycle_cost: 0,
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
            cycle_cost: 0,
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
        let Settings { tenants, skew, .. } = self.settings;
        self.turn = match object {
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
        };
    }

    fn get(&mut self, key: &[u8], seen: &mut Digest) -> Result<(), Failure> {
        match self.transaction()?.get_ref(key).map_err(failure)? {
            Some(value) => seen.value(value),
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
        let cost = bytes + CYCLE_ENTRY_BYTES - ENTRY_HEADER_BYTES;
        self.cycle_bytes += bytes;
        self.cycle_cost += cost;
        let member = &mut self.members[self.turn];
        member.cycle_cost += cost;
        (member.is_in_record, member.is_changed) = (true, true);
    }

    fn end_record(&mut self) {
        self.lsn += 1;
        self.cycle_records += 1;
        let is_full = |member: &Member| member.cycle_cost >= member.memtable_bytes_max;
        let is_ending = self.cycle_cost >= CONFIG.memtable_bytes_max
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
                (member.is_changed, member.cycle_cost) = (false, 0);
            }
        }
        if is_ending {
            self.is_ending = true;
            self.ending_received += self.cycle_bytes;
            (self.cycle_bytes, self.cycle_cost, self.cycle_records) = (0, 0, 0);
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
