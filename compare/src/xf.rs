//! `xf` with the write buffer that a caller needs for transactions.
//!
//! `xf` takes a record of the log at a time, whatever the transaction spans, so that every replica
//! builds the same tables. The buffer therefore keeps the writes apart by record, next to an index
//! of what they add up to, which reads look into before they go to a snapshot.

use std::collections::BTreeMap;
use std::mem::take;
use std::ops::Range;
use std::path::Path;
use std::time::Instant;

use xf_host::{Config, Error, LocalOptions, LogRange, Operators, Pair, Snapshot, Store, Write};

use crate::engine::{Digest, Engine, Failure};
use crate::gauge;
use crate::report::Times;
use crate::script::Kind;

const MIB: u64 = 1 << 20;

/// `Config.small_partition()`.
const CONFIG: Config = Config {
    memtable_bytes_max: 32 * MIB,
    cycle_records_max: 65_536,
    record_bytes_max: 4 * MIB,
    table_bytes_target: 8 * MIB,
    block_bytes_target: 16_384,
    level_1_bytes_max: 128 * MIB,
    level_growth: 8,
    levels: 5,
};

struct Gauges;

impl Operators for Gauges {
    fn id(&self) -> u64 {
        1
    }
    fn apply(&self, _key: &[u8], value: Option<&[u8]>, operand: &[u8]) -> Vec<u8> {
        gauge::sum(value.unwrap_or_default(), operand)
    }
    fn combine(&self, _key: &[u8], older: &[u8], newer: &[u8]) -> Vec<u8> {
        gauge::sum(older, newer)
    }
    fn keep(&self, key: &[u8], value: &[u8]) -> bool {
        gauge::keep(key, value)
    }
}

/// What the writes of the transaction add up to for a key.
enum Pending {
    Value(Vec<u8>),
    Delete,
    /// Waits for the value in the snapshot.
    Operand(Vec<u8>),
}

struct Buffered {
    kind: Kind,
    key: Range<usize>,
    value: Range<usize>,
}

#[derive(Default)]
struct Buffer {
    index: BTreeMap<Vec<u8>, Pending>,
    writes: Vec<Buffered>,
    /// Where each finished record ends in `writes`.
    ends: Vec<usize>,
    bytes: Vec<u8>,
}

impl Buffer {
    fn clear(&mut self) {
        self.index.clear();
        self.writes.clear();
        self.ends.clear();
        self.bytes.clear();
    }

    fn add(&mut self, kind: Kind, key: &[u8], value: &[u8]) {
        let start = self.bytes.len();
        self.bytes.extend_from_slice(key);
        self.bytes.extend_from_slice(value);
        let middle = start + key.len();
        let end = self.bytes.len();
        self.writes.push(Buffered {
            kind,
            key: start..middle,
            value: middle..end,
        });

        let older = self.index.get_mut(key);
        let pending = match (kind, &older) {
            (Kind::Put, _) => Pending::Value(value.to_vec()),
            (Kind::Merge, None) => Pending::Operand(value.to_vec()),
            (Kind::Merge, Some(Pending::Value(older))) => Pending::Value(gauge::sum(older, value)),
            (Kind::Merge, Some(Pending::Delete)) => Pending::Value(gauge::sum(&[], value)),
            (Kind::Merge, Some(Pending::Operand(older))) => {
                Pending::Operand(gauge::sum(older, value))
            }
            (Kind::Delete | Kind::SingleDelete, _) => Pending::Delete,
            (Kind::Get | Kind::Scan, _) => unreachable!("not a write"),
        };
        match older {
            Some(older) => *older = pending,
            None => drop(self.index.insert(key.to_vec(), pending)),
        }
    }
}

impl Pending {
    /// What the key reads as, if it reads as anything.
    fn over(&self, key: &[u8], stored: Option<Vec<u8>>) -> Option<Vec<u8>> {
        let value = match self {
            Pending::Value(value) => value.clone(),
            Pending::Delete => return None,
            Pending::Operand(operand) => gauge::sum(&stored.unwrap_or_default(), operand),
        };
        gauge::keep(key, &value).then_some(value)
    }
}

pub struct Xf {
    store: Store,
    snapshot: Option<Snapshot>,
    buffer: Buffer,
    lsn: u64,
    root_lsn: u64,
    /// `apply`, for each record that did not end a cycle.
    applies: Times,
    /// `apply`, for each record that did, and so made a root.
    endings: Times,
    /// `publish`, once for each root.
    publishes: Times,
}

fn failure(error: Error) -> Failure {
    format!("xf: {error:?}").into()
}

impl Xf {
    pub fn create(dir: &Path, cache_bytes_max: u64) -> Result<Xf, Failure> {
        let options = LocalOptions {
            snapshot_cycles_max: 64,
            cache_bytes_max,
        };
        let store = Store::create(dir, LogRange::default(), CONFIG, options, Gauges);
        Ok(Xf {
            store: store.map_err(failure)?,
            snapshot: None,
            buffer: Buffer::default(),
            lsn: 0,
            root_lsn: 0,
            applies: Times::default(),
            endings: Times::default(),
            publishes: Times::default(),
        })
    }

    fn snapshot(&mut self) -> &mut Snapshot {
        self.snapshot.as_mut().expect("a transaction has begun")
    }
}

/// The first key after all those that start with `prefix`.
fn after(prefix: &[u8]) -> Vec<u8> {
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
        self.buffer.clear();
        self.snapshot = Some(self.store.snapshot().map_err(failure)?);
        Ok(())
    }

    fn get(&mut self, key: &[u8], seen: &mut Digest) -> Result<(), Failure> {
        let value = match self.buffer.index.get(key) {
            None => self.snapshot().get(key).map_err(failure)?,
            Some(Pending::Value(value)) if gauge::keep(key, value) => {
                seen.value(value);
                return Ok(());
            }
            Some(Pending::Value(_) | Pending::Delete) => None,
            Some(Pending::Operand(_)) => {
                let stored = self.snapshot().get(key).map_err(failure)?;
                self.buffer.index[key].over(key, stored)
            }
        };
        match value {
            Some(value) => seen.value(&value),
            None => seen.nothing(),
        }
        Ok(())
    }

    fn scan(&mut self, prefix: &[u8], seen: &mut Digest) -> Result<(), Failure> {
        const BATCH_BYTES: u64 = 64 << 10;
        let end = after(prefix);
        let mut scan = self.snapshot().scan(prefix, &end).map_err(failure)?;
        let mut stored: std::vec::IntoIter<Pair> = Vec::new().into_iter();
        let mut is_done = false;
        let mut pending = self.buffer.index.range(prefix.to_vec()..end).peekable();
        loop {
            if stored.len() == 0 && !is_done {
                stored = scan.next_batch(BATCH_BYTES).map_err(failure)?.into_iter();
                is_done = stored.len() == 0;
            }
            let next = stored.as_slice().first();
            match (next, pending.peek()) {
                (None, None) => return Ok(()),
                (Some((key, value)), over) if over.is_none_or(|(k, _)| key < *k) => {
                    seen.pair(key, value);
                    stored.next();
                }
                (next, Some((key, over))) => {
                    let is_stored = next.is_some_and(|(k, _)| k == *key);
                    let value = if is_stored {
                        stored.next().map(|pair| pair.1)
                    } else {
                        None
                    };
                    if let Some(value) = over.over(key, value) {
                        seen.pair(key, &value);
                    }
                    pending.next();
                }
                (Some(_), None) => unreachable!("taken by the arm above"),
            }
        }
    }

    fn write(&mut self, kind: Kind, key: &[u8], value: &[u8]) {
        self.buffer.add(kind, key, value);
    }

    fn end_record(&mut self) {
        self.buffer.ends.push(self.buffer.writes.len());
    }

    fn commit(&mut self) -> Result<(), Failure> {
        self.snapshot = None;
        let mut start = 0;
        let mut writes = Vec::new();
        for end in &self.buffer.ends {
            writes.clear();
            writes.extend(self.buffer.writes[start..*end].iter().map(|write| {
                let key = &self.buffer.bytes[write.key.clone()];
                let value = &self.buffer.bytes[write.value.clone()];
                match write.kind {
                    Kind::Put => Write::Put { key, value },
                    Kind::Merge => Write::Merge {
                        key,
                        operand: value,
                    },
                    _ => Write::Delete { key },
                }
            }));
            start = *end;
            self.lsn += 1;
            let applying = Instant::now();
            self.store
                .apply(self.lsn, &writes, false)
                .map_err(failure)?;
            let applying = applying.elapsed();
            let root_lsn = self.store.progress().map_err(failure)?.root_lsn;
            let has_ended = root_lsn != self.root_lsn;
            if has_ended {
                &mut self.endings
            } else {
                &mut self.applies
            }
            .add(applying);
            if has_ended {
                self.root_lsn = root_lsn;
                let publishing = Instant::now();
                self.store.publish().map_err(failure)?;
                self.publishes.add(publishing.elapsed());
            }
        }
        Ok(())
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
