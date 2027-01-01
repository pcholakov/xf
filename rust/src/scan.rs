//! Goes through ranges of keys, in memory that the store lends.

use std::sync::Arc;

use crate::ffi::{self, Lent, Wait};
use crate::{Error, Shared};

/// A key and its value, for as long as the scan that they come from stays where it is.
pub type PairRef<'a> = (&'a [u8], &'a [u8]);

/// Goes through a range of keys. It holds its own share of the snapshot.
///
/// The store hands over many pairs in one call, and they are read where it put them. So going from
/// one pair to the next is seldom a call at all.
pub struct Scan {
    raw: u64,
    shared: Arc<Shared>,
    /// The pairs that the store lent last. Valid until the next call for this scan.
    lent: Lent,
    /// Where the next pair starts in `lent`.
    next: usize,
    /// How much `next` asks for when it runs out.
    bytes_max: u64,
    is_over: bool,
}

/// Pairs that were read together. Iterate over it, as often as needed.
#[derive(Clone, Copy)]
pub struct Batch<'a> {
    rest: &'a [u8],
}

/// Many scans stop at their first pair, so the first batch is small, and each one is twice as large
/// as the one before.
const BATCH_BYTES_FIRST: u64 = 4 << 10;
const BATCH_BYTES_MAX: u64 = 64 << 10;

impl Scan {
    pub(crate) fn new(raw: u64, shared: Arc<Shared>) -> Scan {
        Scan {
            raw,
            shared,
            lent: Lent::EMPTY,
            next: 0,
            bytes_max: BATCH_BYTES_FIRST,
            is_over: false,
        }
    }

    /// Asks the disk for the first blocks of the scan, and returns without waiting for them. For a
    /// caller that has something else to do before it calls `next`, such as starting another scan.
    pub fn expect(&mut self) -> Result<(), Error> {
        ffi::scan_expect(&self.shared, self.raw)
    }

    /// Returns the next pair without moving past it, or `None` at the end. Calling `peek` again,
    /// or calling [`Scan::next`] or [`Scan::next_batch`], returns the same pair. After an error,
    /// call it again: nothing was skipped.
    #[inline]
    pub fn peek(&mut self) -> Result<Option<PairRef<'_>>, Error> {
        if !self.fill()? {
            return Ok(None);
        }
        Ok(Some(self.pair_at(self.next)))
    }

    /// Moves to the next pair and returns it, or `None` at the end. After an error, call it again:
    /// nothing was skipped.
    ///
    /// It reads ahead, more each time. If you know about how many bytes you need, `next_batch`
    /// reads roughly that much (at least one pair, and at most one pair over), so a short scan
    /// takes less time.
    #[allow(clippy::should_implement_trait)] // An iterator could not lend what it returns.
    #[inline]
    pub fn next(&mut self) -> Result<Option<PairRef<'_>>, Error> {
        if !self.fill()? {
            return Ok(None);
        }
        let at = self.advance();
        Ok(Some(self.pair_at(at)))
    }

    /// The next pairs, approximately `bytes_max` bytes of them, or none at the end. Always returns
    /// at least one pair when not at the end, and may exceed the target by the size of the final
    /// pair. If [`Scan::next`] has some left, it returns those first.
    pub fn next_batch(&mut self, bytes_max: u64) -> Result<Batch<'_>, Error> {
        self.batch(bytes_max, Wait::ForDisk)
    }

    /// The same as `next_batch`, but fails with [`Error::WouldBlock`] instead of reading a file.
    /// The scan then stays where it was, so `next_batch` goes on from there.
    pub fn next_batch_in_memory(&mut self, bytes_max: u64) -> Result<Batch<'_>, Error> {
        self.batch(bytes_max, Wait::Never)
    }

    fn batch(&mut self, bytes_max: u64, wait: Wait) -> Result<Batch<'_>, Error> {
        if self.next == self.lent.len() && !self.is_over {
            self.refill(bytes_max, wait)?;
        }
        let start = std::mem::replace(&mut self.next, self.lent.len());
        Ok(Batch {
            rest: &self.pairs()[start..],
        })
    }

    /// Reads more if there is no next pair in memory. Returns whether there is one now.
    #[inline]
    fn fill(&mut self) -> Result<bool, Error> {
        if self.next == self.lent.len() && !self.is_over {
            self.refill(self.bytes_max, Wait::ForDisk)?;
            self.bytes_max = (self.bytes_max * 2).min(BATCH_BYTES_MAX);
        }
        Ok(self.next < self.lent.len())
    }

    fn refill(&mut self, bytes_max: u64, wait: Wait) -> Result<(), Error> {
        // The call takes back what was lent, also if it fails.
        self.lent = Lent::EMPTY;
        self.next = 0;
        self.lent = ffi::scan_next(&self.shared, self.raw, bytes_max, wait)?;
        self.is_over = self.lent.len() == 0;
        Ok(())
    }

    /// Passes over the next pair, which `peek` must have found. Returns its place for `pair_at`,
    /// which is good until the next `fill`.
    #[inline]
    pub(crate) fn advance(&mut self) -> usize {
        let at = self.next;
        let (key, value) = self.pair_at(at);
        self.next = at + PAIR_HEADER_BYTES + key.len() + value.len();
        at
    }

    #[inline]
    pub(crate) fn pair_at(&self, at: usize) -> PairRef<'_> {
        split_pair(&self.pairs()[at..]).0
    }

    #[inline]
    fn pairs(&self) -> &[u8] {
        // SAFETY: only `ffi::scan_next` and `ffi::scan_close` for this scan take the bytes back.
        // Both need `&mut self`, which the result borrows from.
        unsafe { self.lent.bytes() }
    }
}

impl Drop for Scan {
    fn drop(&mut self) {
        ffi::scan_close(&self.shared, self.raw);
    }
}

/// The two lengths before each pair.
const PAIR_HEADER_BYTES: usize = 8;

/// Splits what `push_pair` in `read.blood` wrote into the first pair and the rest.
#[inline]
fn split_pair(bytes: &[u8]) -> (PairRef<'_>, &[u8]) {
    let (lengths, rest) = bytes
        .split_first_chunk::<PAIR_HEADER_BYTES>()
        .expect("the store wrote whole pairs");
    let lengths = u64::from_le_bytes(*lengths);
    let (key, rest) = rest.split_at((lengths & 0xffff_ffff) as usize); // Fits: 32 bits.
    let (value, rest) = rest.split_at((lengths >> 32) as usize); // Fits: 32 bits.
    ((key, value), rest)
}

impl Batch<'_> {
    /// Whether there are no more pairs. If there were none to begin with, the scan is over.
    pub fn is_empty(&self) -> bool {
        self.rest.is_empty()
    }
}

impl<'a> Iterator for Batch<'a> {
    type Item = PairRef<'a>;

    #[inline]
    fn next(&mut self) -> Option<PairRef<'a>> {
        if self.rest.is_empty() {
            return None;
        }
        let (pair, rest) = split_pair(self.rest);
        self.rest = rest;
        Some(pair)
    }
}
