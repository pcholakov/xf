//! What the caller's operators look like, and where they put their results.

/// The merge operators and the compaction filter. The laws are in `entry.blood`:
///
/// - `apply(apply(v, a), b) == apply(v, combine(a, b))`, and `combine` is associative.
/// - If `keep` rejects `v`, then `apply(v, a) == apply(none, a)`.
/// - No result is longer than the value and operand it was made from together.
/// - No key with its result takes more bytes than a record may write:
///   `9 + key.len() + result.len() <= record_bytes_max`. The 9 bytes are what each entry counts for
///   besides its key and value: see [`Config::record_bytes_max`](crate::Config::record_bytes_max).
///   Many small operands can add up to more than one record, so an operator that appends needs a
///   limit of its own. Compaction stops the store at a result that is too large, and every replica
///   does the same.
///
/// Every replica must get the same bytes, so a result may depend on nothing but the arguments. The
/// compiler does not check that.
pub trait Operators: Send + Sync + 'static {
    /// Changes with anything that the other functions return.
    fn id(&self) -> u64;
    /// Writes the value after merging `operand` into `value`, which is `None` for an absent key.
    fn apply(&self, key: &[u8], value: Option<&[u8]>, operand: &[u8], out: &mut Output<'_>);
    /// Writes one operand with the effect of `older` followed by `newer`.
    fn combine(&self, key: &[u8], older: &[u8], newer: &[u8], out: &mut Output<'_>);
    /// Whether the value stays. One that does not reads as absent.
    fn keep(&self, key: &[u8], value: &[u8]) -> bool;
}

/// Default operators for plain key-value stores: overwrite on merge and keep every value.
#[derive(Clone, Copy, Debug, Default)]
pub struct NoOperators;

impl Operators for NoOperators {
    fn id(&self) -> u64 {
        0
    }
    fn apply(&self, _key: &[u8], _value: Option<&[u8]>, operand: &[u8], out: &mut Output<'_>) {
        out.extend_from_slice(operand);
    }
    fn combine(&self, _key: &[u8], _older: &[u8], newer: &[u8], out: &mut Output<'_>) {
        out.extend_from_slice(newer);
    }
    fn keep(&self, _key: &[u8], _value: &[u8]) -> bool {
        true
    }
}

/// Where an operator writes its result. This is the store's own memory, so nothing is copied after.
///
/// It has room for as many bytes as the two inputs have together. The store stops if a result is
/// longer.
pub struct Output<'a> {
    room: &'a mut [u8],
    /// What was written. More than the room if it did not fit.
    len: usize,
}

impl<'a> Output<'a> {
    pub(crate) fn new(room: &'a mut [u8]) -> Output<'a> {
        Output { room, len: 0 }
    }

    /// Adds `bytes` at the end.
    #[inline]
    pub fn extend_from_slice(&mut self, bytes: &[u8]) {
        // What does not fit is only counted, so that the store sees it. If the count wrapped, a
        // result that is too long could pass for a short one.
        let end = self.len.saturating_add(bytes.len());
        if let Some(to) = self.room.get_mut(self.len..end) {
            to.copy_from_slice(bytes);
        }
        self.len = end;
    }

    /// Adds one byte at the end.
    #[inline]
    pub fn push(&mut self, byte: u8) {
        self.extend_from_slice(&[byte]);
    }

    /// The bytes written so far, or as many as there is room for.
    pub fn as_mut_slice(&mut self) -> &mut [u8] {
        let len = self.len.min(self.room.len());
        &mut self.room[..len]
    }

    /// How many bytes were written.
    pub fn len(&self) -> usize {
        self.len
    }

    /// Whether nothing was written.
    pub fn is_empty(&self) -> bool {
        self.len == 0
    }
}

#[cfg(test)]
mod tests {
    use super::{NoOperators, Operators, Output};

    /// It would take an operator 2^64 bytes to get here, so the test begins just before.
    #[test]
    fn a_result_that_is_far_too_long_stays_too_long() {
        let mut room = [0; 4];
        let mut out = Output::new(&mut room);
        out.len = usize::MAX;
        out.extend_from_slice(b"ab");
        out.push(b'c');
        assert_eq!(out.len(), usize::MAX);
        assert_eq!(out.as_mut_slice(), [0; 4]);
    }

    #[test]
    fn no_operators_overwrites_and_keeps() {
        let ops = NoOperators;
        assert_eq!(ops.id(), 0);
        assert!(ops.keep(b"k", b"v"));
        let mut room = [0; 8];
        let mut out = Output::new(&mut room);
        ops.apply(b"k", Some(b"old"), b"new", &mut out);
        assert_eq!(out.as_mut_slice(), b"new");
        let mut out2 = Output::new(&mut room);
        ops.combine(b"k", b"old", b"new", &mut out2);
        assert_eq!(out2.as_mut_slice(), b"new");
    }
}
