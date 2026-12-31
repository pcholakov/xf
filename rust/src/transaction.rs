//! Transactions that read their own writes.
//!
//! A transaction spans one or more records of the caller's log. Its writes stay here, over a
//! snapshot, until it commits. The store then gets them one record at a time, because replicas may
//! put different records into one transaction and must still define the same roots.

use std::borrow::Cow;
use std::cmp::Ordering;
use std::collections::BTreeMap;
use std::collections::btree_map;
use std::iter::Peekable;
use std::ops::Bound;
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};
use std::sync::{Arc, Mutex, PoisonError};

use crate::ffi::Mode;
use crate::operators::Output;
use crate::{BUFFER_KEPT_BYTES, Error, PairRef, Scan, Shared, Snapshot, Store, Write, ffi};

/// The `id` of the next transaction, of any store.
static NEXT_ID: AtomicU64 = AtomicU64::new(0);

/// Writes that are not in the store yet, over the state of the store when the transaction began.
///
/// Writes belong to the record that the next [`Transaction::end_record`] ends. Reads see all of
/// them, whichever record they belong to. Dropping the transaction gives them up.
pub struct Transaction {
    /// Tells it from every other transaction of the process.
    id: u64,
    /// Reads of the snapshot take turns.
    snapshot: Mutex<Snapshot>,
    shared: Arc<Shared>,
    record_bytes_max: u64,
    buffer: Buffer,
    /// What `get_ref` returned last, if it had to be made.
    merged: Vec<u8>,
}

/// A place in the writes of one record: see [`Transaction::roll_back_to`].
#[derive(Clone, Copy, Debug)]
pub struct SavePoint {
    /// The `id` of its transaction.
    transaction: u64,
    /// How many records had ended.
    records: usize,
    writes: usize,
    /// The `serial` of the write before it.
    serial: u64,
}

/// The pairs of a range in key order, with the transaction's writes among them.
pub struct TransactionScan<'a> {
    transaction: &'a Transaction,
    stored: Scan,
    written: Peekable<btree_map::Range<'a, Box<[u8]>, u32>>,
    current: Current<'a>,
}

/// Where the pair is that a `TransactionScan` returned last.
enum Current<'a> {
    None,
    /// In `stored`, at this place.
    Stored(usize),
    Written(&'a [u8], Cow<'a, [u8]>),
}

/// What a key's writes start from: the newest that is not a merge, or what the snapshot has.
enum Base<'a> {
    Value(&'a [u8]),
    Nothing,
    Stored,
}

/// The writes of a transaction. A [`Store`] keeps an empty one, for the memory.
#[derive(Default)]
pub(crate) struct Buffer {
    /// All writes in order, in the form that `ffi::apply` takes.
    encoded: Vec<u8>,
    writes: Vec<Written>,
    /// The position in `writes` of the newest write to each key.
    newest: BTreeMap<Box<[u8]>, u32>,
    ended: Vec<Record>,
    /// How many writes there ever were, with those that were given up.
    pushed: u64,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind {
    Put,
    Delete,
    Merge,
}

/// One write. Its key and then its body end at `end` in `Buffer.encoded`.
///
/// Once a record is too large, its writes are only counted: `end` is then where they would end,
/// which is beyond `encoded`, and `newest` does not have them.
struct Written {
    kind: Kind,
    key_len: u32,
    body_len: u32,
    /// The write to the same key before this one.
    previous: Option<u32>,
    end: usize,
    /// Tells it from another write that was at the same position before: no two are the same.
    serial: u64,
}

struct Record {
    lsn: u64,
    is_checkpoint: bool,
    /// Where the record ends in `Buffer.writes`.
    writes_end: usize,
}

impl Transaction {
    pub(crate) fn new(snapshot: Snapshot, record_bytes_max: u64, buffer: Buffer) -> Transaction {
        assert!(buffer.is_empty());
        Transaction {
            id: NEXT_ID.fetch_add(1, Relaxed),
            shared: snapshot.shared.clone(),
            snapshot: Mutex::new(snapshot),
            record_bytes_max,
            buffer,
            merged: Vec::new(),
        }
    }

    /// Sets the value of `key`.
    ///
    /// This, `delete` and `merge` never fail. A write with which the record would exceed
    /// `Config::record_bytes_max` is not copied, only counted. Until the record is ended or that
    /// write is given up, all reads fail with [`Error::RecordTooLarge`].
    pub fn put(&mut self, key: &[u8], value: &[u8]) {
        self.push(Write::Put { key, value });
    }

    /// Removes `key`, if it is there.
    pub fn delete(&mut self, key: &[u8]) {
        self.push(Write::Delete { key });
    }

    /// Calls no operator. A read does, once for each operand that it finds.
    pub fn merge(&mut self, key: &[u8], operand: &[u8]) {
        self.push(Write::Merge { key, operand });
    }

    fn push(&mut self, write: Write) {
        self.buffer.push(write, self.record_bytes_max);
    }

    /// Fails if some writes were only counted, since a read would miss them.
    fn check_readable(&self) -> Result<(), Error> {
        if self.buffer.is_over() {
            return Err(Error::RecordTooLarge);
        }
        Ok(())
    }

    /// Ends the record at `lsn`. The writes since the last call are its writes. It may have none,
    /// but each record of the log must be ended, since the store counts them.
    ///
    /// - [`Error::RecordTooLarge`]: the record writes more than `Config::record_bytes_max`. Its
    ///   writes are gone, and it is not ended. Every replica refuses it, so end it again without
    ///   writes.
    /// - [`Error::OutOfOrder`]: `lsn` is not above that of the last record. Nothing has changed.
    pub fn end_record(&mut self, lsn: u64, is_checkpoint: bool) -> Result<(), Error> {
        if lsn <= self.lsn() {
            return Err(Error::OutOfOrder);
        }
        if self.buffer.is_over() {
            let (_, writes_start) = self.buffer.record_start();
            self.buffer.truncate(writes_start);
            return Err(Error::RecordTooLarge);
        }
        self.buffer.ended.push(Record {
            lsn,
            is_checkpoint,
            writes_end: self.buffer.writes.len(),
        });
        Ok(())
    }

    /// The last record that was ended, or the one that the transaction began after.
    pub fn lsn(&self) -> u64 {
        let begun = || self.snapshot().lsn;
        self.buffer.ended.last().map_or_else(begun, |r| r.lsn)
    }

    /// Bytes of all writes so far, as `Config.record_bytes_max` counts them.
    pub fn bytes_len(&self) -> usize {
        self.buffer.encoded_end(self.buffer.writes.len())
    }

    /// Whether there are no writes. There may be records.
    pub fn is_empty(&self) -> bool {
        self.buffer.writes.is_empty()
    }

    /// Marks this place, to give up only the writes that follow.
    pub fn save_point(&self) -> SavePoint {
        let writes = self.buffer.writes.len();
        SavePoint {
            transaction: self.id,
            records: self.buffer.ended.len(),
            writes,
            serial: self.buffer.serial_before(writes),
        }
    }

    /// Gives up the writes since `point`. It may be used again.
    ///
    /// Panics if `point` is another transaction's, if the record that it was taken in has ended, or
    /// if an earlier place was rolled back to since.
    pub fn roll_back_to(&mut self, point: SavePoint) {
        assert_eq!(point.transaction, self.id, "another transaction's");
        let buffer = &mut self.buffer;
        assert_eq!(point.records, buffer.ended.len(), "the record has ended");
        // Other writes may have come to the same place.
        let is_there = point.writes <= buffer.writes.len()
            && point.serial == buffer.serial_before(point.writes);
        assert!(is_there, "it was given up");
        buffer.truncate(point.writes);
    }

    /// The value of `key` with the writes of this transaction. Copies a value that is not in these
    /// writes, because other threads may read at the same time. [`Transaction::get_ref`] does not.
    pub fn get(&self, key: &[u8]) -> Result<Option<Cow<'_, [u8]>>, Error> {
        self.check_readable()?;
        let Some(newest) = self.buffer.newest.get(key) else {
            return Ok(self.snapshot().get(key)?.map(|v| Cow::Owned(v.to_vec())));
        };
        match self.buffer.history(*newest) {
            (Base::Stored, operands) => {
                let mut snapshot = self.snapshot();
                let merged = self.shared.merge(key, snapshot.get(key)?, &operands)?;
                Ok(merged.map(Cow::Owned))
            }
            (base, operands) => self.shared.resolve(key, &base, &operands),
        }
    }

    /// The same as `get`, but lends the value until the next call instead of copying it.
    pub fn get_ref(&mut self, key: &[u8]) -> Result<Option<&[u8]>, Error> {
        self.check_readable()?;
        let snapshot = self.snapshot.get_mut();
        let snapshot = snapshot.unwrap_or_else(PoisonError::into_inner);
        let Some(newest) = self.buffer.newest.get(key) else {
            return snapshot.get(key);
        };
        let merged = match self.buffer.history(*newest) {
            (Base::Stored, operands) => self.shared.merge(key, snapshot.get(key)?, &operands)?,
            (base, operands) => match self.shared.resolve(key, &base, &operands)? {
                Some(Cow::Borrowed(value)) => return Ok(Some(value)),
                other => other.map(Cow::into_owned),
            },
        };
        Ok(merged.map(|value| {
            self.merged = value;
            &self.merged[..]
        }))
    }

    /// The keys in `from..to`, starting before the first pair.
    pub fn scan(&self, from: &[u8], to: &[u8]) -> Result<TransactionScan<'_>, Error> {
        self.check_readable()?;
        let to = to.max(from); // `BTreeMap::range` panics on a range that ends before it starts.
        let range = (Bound::Included(from), Bound::Excluded(to));
        Ok(TransactionScan {
            transaction: self,
            stored: self.snapshot().scan(from, to)?,
            written: self.buffer.newest.range::<[u8], _>(range).peekable(),
            current: Current::None,
        })
    }

    /// Applies the records to the store that the transaction came from, one at a time.
    ///
    /// `Error::Outdated` means that the store has applied other records since the transaction
    /// began. Nothing was applied then, and the caller has to begin again. After any other
    /// error the store may have applied some of the records. After `Error::MemoryFull` it goes on:
    /// `Store::progress` says how far it got, and the caller has to apply the other records from
    /// its log once there is room. After the others it takes no more.
    ///
    /// Panics if there are writes after the last record.
    pub fn commit(self, store: &mut Store) -> Result<(), Error> {
        self.commit_with(store, |_| Ok(()))
    }

    /// Like `commit`, but calls `applied` after each record, for example to publish a root as soon
    /// as there is one. An error from it ends the commit where it is.
    pub fn commit_with(
        self,
        store: &mut Store,
        mut applied: impl FnMut(&mut Store) -> Result<(), Error>,
    ) -> Result<(), Error> {
        assert!(Arc::ptr_eq(&self.shared, &store.shared), "another store's");
        let mut buffer = self.buffer;
        let (encoded_start, writes_start) = buffer.record_start();
        assert_eq!(writes_start, buffer.writes.len(), "a record has not ended");
        assert_eq!(encoded_start, buffer.encoded.len());

        let begun = self.snapshot.into_inner();
        let begun = begun.unwrap_or_else(PoisonError::into_inner).lsn;
        if store.progress()?.applied != begun {
            return Err(Error::Outdated);
        }
        let mut start = 0;
        for record in &buffer.ended {
            let end = buffer.encoded_end(record.writes_end);
            let writes = &buffer.encoded[start..end];
            store.apply_encoded(record.lsn, writes, Mode::of(record.is_checkpoint))?;
            applied(store)?;
            start = end;
        }
        if buffer.encoded.capacity() <= BUFFER_KEPT_BYTES {
            buffer.clear();
            store.spare = buffer;
        }
        Ok(())
    }

    fn snapshot(&self) -> std::sync::MutexGuard<'_, Snapshot> {
        // A panic cannot leave a snapshot half changed: the store has the state.
        self.snapshot.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

impl Shared {
    /// What `key` reads as after `operands`, the newest first, on top of what the snapshot has.
    fn merge(
        &self,
        key: &[u8],
        stored: Option<&[u8]>,
        operands: &[&[u8]],
    ) -> Result<Option<Vec<u8>>, Error> {
        assert!(!operands.is_empty(), "there is nothing to merge");
        self.operate(|operators| {
            let mut value: Option<Vec<u8>> = None;
            for operand in operands.iter().rev() {
                let older = value.as_deref().or(stored);
                let mut result = vec![0; older.map_or(0, <[u8]>::len) + operand.len()];
                let mut out = Output::new(&mut result);
                operators.apply(key, older, operand, &mut out);
                let len = out.len();
                assert!(len <= result.len(), "a result outgrew its inputs");
                result.truncate(len);
                value = Some(result);
            }
            value.filter(|value| operators.keep(key, value))
        })
    }

    /// The same for writes that do not go back to the snapshot.
    fn resolve<'a>(
        &self,
        key: &[u8],
        base: &Base<'a>,
        operands: &[&[u8]],
    ) -> Result<Option<Cow<'a, [u8]>>, Error> {
        let value = match *base {
            Base::Value(value) => Some(value),
            Base::Nothing => None,
            Base::Stored => unreachable!("the caller has looked in the snapshot"),
        };
        if !operands.is_empty() {
            return Ok(self.merge(key, value, operands)?.map(Cow::Owned));
        }
        // Also asked for a delete, because it fails if the store has stopped.
        self.operate(|operators| value.filter(|v| operators.keep(key, v)).map(Cow::Borrowed))
    }
}

impl TransactionScan<'_> {
    /// Moves to the next pair and returns it, or `None` at the end. After an error, call it again:
    /// nothing was skipped.
    #[allow(clippy::should_implement_trait)] // An iterator could not lend what it returns.
    pub fn next(&mut self) -> Result<Option<PairRef<'_>>, Error> {
        // The place of the last pair means nothing once `fill` has run, even if this fails later.
        self.current = Current::None;
        loop {
            let stored = if self.stored.fill()? {
                Some(self.stored.peek())
            } else {
                None
            };
            let order = match (stored, self.written.peek()) {
                (None, None) => return Ok(None),
                (Some(_), None) => Ordering::Less,
                (None, Some(_)) => Ordering::Greater,
                (Some((stored, _)), Some((written, _))) => stored.cmp(written),
            };
            if order.is_lt() {
                self.current = Current::Stored(self.stored.advance());
                return Ok(self.current());
            }
            let (key, newest) = self.written.next().expect("it was there above");
            let stored = order.is_eq().then(|| self.stored.advance());
            // It can only fail for good, so it does not matter that the pair is gone.
            let shared = &self.transaction.shared;
            let value = match self.transaction.buffer.history(*newest) {
                (Base::Stored, operands) => {
                    let stored = stored.map(|at| self.stored.pair_at(at).1);
                    shared.merge(key, stored, &operands)?.map(Cow::Owned)
                }
                (base, operands) => shared.resolve(key, &base, &operands)?,
            };
            if let Some(value) = value {
                self.current = Current::Written(key, value);
                return Ok(self.current());
            }
        }
    }

    /// The pair that `next` returned last. `None` if it failed.
    pub fn current(&self) -> Option<PairRef<'_>> {
        match &self.current {
            Current::None => None,
            Current::Stored(at) => Some(self.stored.pair_at(*at)),
            Current::Written(key, value) => Some((key, value)),
        }
    }
}

impl Buffer {
    fn is_empty(&self) -> bool {
        self.writes.is_empty() && self.ended.is_empty()
    }

    fn clear(&mut self) {
        self.encoded.clear();
        self.writes.clear();
        self.newest.clear();
        self.ended.clear();
    }

    /// Whether the last writes are only counted.
    fn is_over(&self) -> bool {
        self.encoded_end(self.writes.len()) > self.encoded.len()
    }

    /// The `serial` of the last of the first `writes` writes, or 0 if there is none.
    fn serial_before(&self, writes: usize) -> u64 {
        writes.checked_sub(1).map_or(0, |at| self.writes[at].serial)
    }

    /// Where a record ending at `writes_end` ends in `encoded`.
    fn encoded_end(&self, writes_end: usize) -> usize {
        if writes_end == 0 {
            0
        } else {
            self.writes[writes_end - 1].end
        }
    }

    /// Where the record that has not ended starts in `encoded`, and in `writes`.
    fn record_start(&self) -> (usize, usize) {
        let writes_end = self.ended.last().map_or(0, |r| r.writes_end);
        (self.encoded_end(writes_end), writes_end)
    }

    /// Adds a write to the record that has not ended, which may have `record_bytes_max` bytes.
    fn push(&mut self, write: Write, record_bytes_max: u64) {
        self.pushed += 1;
        let serial = self.pushed;
        let (kind, key) = match write {
            Write::Put { key, .. } => (Kind::Put, key),
            Write::Delete { key } => (Kind::Delete, key),
            Write::Merge { key, .. } => (Kind::Merge, key),
        };
        let position = u32::try_from(self.writes.len()).expect("fewer than 2^32 writes");
        let start = self.encoded_end(self.writes.len());
        let len = usize::try_from(ffi::encoded_len(&write)).expect("64 bits");
        let end = start.saturating_add(len);
        let (record_start, _) = self.record_start();
        if (end - record_start) as u64 > record_bytes_max {
            self.writes.push(Written {
                kind,
                key_len: 0,
                body_len: 0,
                previous: None,
                end,
                serial,
            });
            return;
        }
        let [key_len, body_len] = ffi::encode(&write, &mut self.encoded);
        let previous = match self.newest.get_mut(key) {
            Some(newest) => Some(std::mem::replace(newest, position)),
            None => {
                self.newest.insert(key.into(), position);
                None
            }
        };
        self.writes.push(Written {
            kind,
            key_len,
            body_len,
            previous,
            end,
            serial,
        });
    }

    /// The writes to a key that decide what it reads as, given its newest one: the operands, newest
    /// first, and what they apply to.
    fn history(&self, newest: u32) -> (Base<'_>, Vec<&[u8]>) {
        let mut operands = Vec::new();
        let mut next = Some(newest);
        while let Some(position) = next {
            let write = &self.writes[position as usize];
            let body = self.body(write);
            match write.kind {
                Kind::Put => return (Base::Value(body), operands),
                Kind::Delete => return (Base::Nothing, operands),
                Kind::Merge => operands.push(body),
            }
            next = write.previous;
        }
        (Base::Stored, operands)
    }

    fn body(&self, write: &Written) -> &[u8] {
        &self.encoded[write.end - write.body_len as usize..write.end]
    }

    /// Takes back the newest writes until `len` are left.
    fn truncate(&mut self, len: usize) {
        while self.writes.len() > len {
            let write = self.writes.pop().expect("there are more than `len`");
            if write.end > self.encoded.len() {
                continue; // It was only counted.
            }
            let key_end = write.end - write.body_len as usize;
            let key = &self.encoded[key_end - write.key_len as usize..key_end];
            match write.previous {
                Some(previous) => {
                    *self.newest.get_mut(key).expect("it has a newest write") = previous;
                }
                None => drop(self.newest.remove(key)),
            }
        }
        self.encoded.truncate(self.encoded_end(len));
    }
}
