//! What a partition needs from its storage: transactions that read their own writes.

use crate::report::Times;
use crate::script::Kind;

pub type Failure = Box<dyn std::error::Error + Send + Sync>;

/// One partition's storage. A transaction runs from `begin` to `commit` and spans one or more
/// records of the log. Its reads see the writes that it made before.
pub trait Engine {
    fn begin(&mut self) -> Result<(), Failure>;
    /// Says whose rows the next calls read and write: those of a virtual object, or, without one,
    /// those of the partition itself.
    fn turn_to(&mut self, _object: Option<u64>) {}
    fn get(&mut self, key: &[u8], seen: &mut Digest) -> Result<(), Failure>;
    /// Reads every pair whose key starts with `prefix`.
    fn scan(&mut self, prefix: &[u8], seen: &mut Digest) -> Result<(), Failure>;
    fn write(&mut self, kind: Kind, key: &[u8], value: &[u8]);
    /// Ends the writes of one record.
    fn end_record(&mut self);
    fn commit(&mut self) -> Result<(), Failure>;
    /// Finishes whatever the engine has put off, so that runs end in comparable states.
    fn settle(&mut self) -> Result<(), Failure>;
    /// Takes the times that only this engine knows, by name.
    fn take_times(&mut self) -> Vec<(&'static str, Times)> {
        Vec::new()
    }
}

/// Everything that was read, in order. Equal for engines that read the same.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Digest {
    pub hash: u64,
    pub found: u64,
    pub missing: u64,
}

impl Digest {
    pub fn value(&mut self, value: &[u8]) {
        self.found += 1;
        self.add(value);
    }

    pub fn pair(&mut self, key: &[u8], value: &[u8]) {
        self.add(key);
        self.value(value);
    }

    pub fn nothing(&mut self) {
        self.missing += 1;
        self.add(b"nothing");
    }

    fn add(&mut self, bytes: &[u8]) {
        let mut mix = |word: u64| {
            self.hash = (self.hash.rotate_left(5) ^ word).wrapping_mul(0x9e37_79b9_7f4a_7c15);
        };
        mix(bytes.len() as u64);
        let mut words = bytes.chunks_exact(8);
        for word in &mut words {
            mix(u64::from_le_bytes(word.try_into().expect("eight bytes")));
        }
        words
            .remainder()
            .iter()
            .for_each(|byte| mix(u64::from(*byte)));
    }
}
