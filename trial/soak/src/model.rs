//! What each record writes, and what every key holds after any record.
//!
//! Nothing here is kept: both follow from the LSN alone. So the record of what should be there
//! takes no memory, survives every crash, answers for any snapshot, and cannot be wrong in the same
//! way as the store.
//!
//! A [`Space`] of keys is written in passes. Each pass writes every key once, in an order of its
//! own. That order can be computed both ways, so the last write to a key before some LSN can be
//! found by going back over the passes.
//!
//! The items of a queue are the exception: one is added and, a fixed number of records later,
//! removed again.

/// A key and what happens to it.
pub enum Change {
    Put(Vec<u8>),
    Merge([u8; OPERAND_BYTES]),
    Delete,
}

/// How many times smaller than at full size the store, its settings and the number of keys are.
/// Most values keep their size. A store ages by its cycles, so a small one ages faster.
pub const SCALE: u64 = if cfg!(feature = "small") {
    64
} else if cfg!(feature = "medium") {
    16
} else {
    1
};
/// Half of the bits of `SCALE`.
const H: u32 = SCALE.trailing_zeros() / 2;

pub const OPERAND_BYTES: usize = 16;
/// Every value starts with a number that merges change.
const NUMBER_BYTES: usize = 8;
/// Then comes the LSN of the put, as far as there is room.
pub const HEADER_BYTES: usize = 16;

pub struct Space {
    /// The first byte of every key.
    tag: u8,
    /// There are two to the power of `2 * half_bits` keys.
    half_bits: u32,
    /// Only every so many records write to it.
    every: u64,
    /// How many keys one of those writes. A power of two, so that passes end with a record.
    count: u64,
    /// Values have at least this many bytes.
    size_least: u64,
    /// And fewer than this many more.
    size_more: u64,
}

pub const SPACES: [Space; 5] = [
    // Written again within seconds.
    Space {
        tag: b'a',
        half_bits: 7 - H,
        every: 1,
        count: 4,
        size_more: 1 << 8,
        size_least: 32,
    },
    Space {
        tag: b'b',
        half_bits: 10 - H,
        every: 1,
        count: 2,
        size_more: 1 << 10,
        size_least: 48,
    },
    // Nearly all of the data.
    Space {
        tag: b'c',
        half_bits: 13 - H,
        every: 1,
        count: 8,
        size_more: 1 << 12,
        size_least: 116,
    },
    // Values of up to about 2 MiB.
    Space {
        tag: b'd',
        half_bits: 5 - H / 2,
        every: 500,
        count: 1,
        size_more: (2 << 20) / SCALE,
        size_least: 100_000 / SCALE + 16,
    },
    // Values of 8 to 32 bytes, so that even the smallest blocks hold many entries.
    Space {
        tag: b'e',
        half_bits: 12 - H,
        every: 1,
        count: 16,
        size_more: 25,
        size_least: 8,
    },
];

const _: () = {
    let mut i = 0;
    while i < SPACES.len() {
        assert!(SPACES[i].count.is_power_of_two());
        i += 1;
    }
};

/// How many items each record adds to the queue.
const ITEMS: u64 = 2;
/// How many records later an item goes. One in 64 stays longer.
const STAY: u64 = 50_000 / SCALE;
const STAY_LONG: u64 = 3_000_000 / SCALE;
const QUEUE: u8 = b'q';

/// How many records it takes to write every key at least once.
pub fn records_to_fill() -> u64 {
    SPACES.iter().map(Space::pass).max().unwrap_or(0)
}

/// Spreads bits: the finalizer of SplitMix64.
fn mix(mut x: u64) -> u64 {
    x = (x ^ (x >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    x = (x ^ (x >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    x ^ (x >> 31)
}

pub fn hash(a: u64, b: u64, c: u64) -> u64 {
    mix(mix(mix(a.wrapping_add(0x9e37_79b9_7f4a_7c15)) ^ b).wrapping_add(c))
}

impl Space {
    pub fn keys(&self) -> u64 {
        1 << (2 * self.half_bits)
    }

    /// How many records a pass takes.
    fn pass(&self) -> u64 {
        self.keys() / self.count * self.every
    }

    /// The key that is written `rank`th in `pass`.
    fn key_at(&self, pass: u64, rank: u64) -> u64 {
        let mask = (1 << self.half_bits) - 1;
        let (mut left, mut right) = (rank >> self.half_bits, rank & mask);
        for round in 0..4 {
            let next = left ^ (hash(pass, right, self.round(round)) & mask);
            (left, right) = (right, next);
        }
        left << self.half_bits | right
    }

    /// Undoes `key_at`.
    fn rank_of(&self, pass: u64, key: u64) -> u64 {
        let mask = (1 << self.half_bits) - 1;
        let (mut left, mut right) = (key >> self.half_bits, key & mask);
        for round in (0..4).rev() {
            let before = right ^ (hash(pass, left, self.round(round)) & mask);
            (left, right) = (before, left);
        }
        left << self.half_bits | right
    }

    fn round(&self, round: u64) -> u64 {
        u64::from(self.tag) << 8 | round
    }

    /// The record that writes `key` in `pass`.
    fn lsn_of(&self, pass: u64, key: u64) -> u64 {
        pass * self.pass() + (self.rank_of(pass, key) / self.count + 1) * self.every
    }

    fn change(&self, key: u64, lsn: u64) -> Change {
        let dice = hash(u64::from(self.tag), key, lsn);
        match dice % 100 {
            0..60 => Change::Put(self.value(key, lsn)),
            60..90 => {
                let mut operand = [0; OPERAND_BYTES];
                // Odd, so that no merge forgets the number before it.
                operand[..8].copy_from_slice(&(hash(dice, 1, 0) | 1).to_le_bytes());
                operand[8..].copy_from_slice(&hash(dice, 2, 0).to_le_bytes());
                Change::Merge(operand)
            }
            90..96 => Change::Delete,
            // The filter drops it.
            _ => Change::Put(vec![0xdd]),
        }
    }

    fn value(&self, key: u64, lsn: u64) -> Vec<u8> {
        let dice = hash(key, lsn, 3);
        // Half of the values are below the most, half of the rest below half of that, and so on.
        let below = (self.size_more >> dice.trailing_zeros().min(5)).max(1);
        value_of(dice, lsn, self.size_least + (dice >> 20) % below)
    }

    /// What `key` holds after the record `lsn`.
    fn value_after(&self, key: u64, lsn: u64) -> Option<Vec<u8>> {
        let mut operands = Vec::new();
        let mut pass = lsn / self.pass() + 1;
        let mut base = None;
        while pass > 0 {
            pass -= 1;
            let written = self.lsn_of(pass, key);
            if written > lsn {
                continue;
            }
            match self.change(key, written) {
                Change::Merge(operand) => operands.push(operand),
                Change::Delete => break,
                Change::Put(value) => {
                    base = is_kept(&value).then_some(value);
                    break;
                }
            }
        }
        for operand in operands.iter().rev() {
            base = Some(merged(base.as_deref(), operand));
        }
        base
    }
}

fn value_of(seed: u64, lsn: u64, len: u64) -> Vec<u8> {
    let len = usize::try_from(len).expect("64 bits");
    let mut value = Vec::with_capacity(HEADER_BYTES + len);
    value.extend_from_slice(&seed.to_le_bytes());
    value.extend_from_slice(&lsn.to_le_bytes());
    let mut state = seed;
    while value.len() < len {
        state = state
            .wrapping_mul(0x5851_f42d_4c95_7f2d)
            .wrapping_add(lsn | 1);
        let bytes = (state ^ state >> 29).to_le_bytes();
        value.extend_from_slice(&bytes);
        // Compresses to about half.
        value.extend_from_slice(&bytes);
    }
    value.truncate(len);
    value
}

/// Whether the filter leaves `value`.
pub fn is_kept(value: &[u8]) -> bool {
    value.len() >= NUMBER_BYTES
}

fn number(bytes: &[u8]) -> u64 {
    u64::from_le_bytes(bytes[..8].try_into().expect("eight bytes"))
}

/// The number after `operand`, which multiplies and then adds. Their order matters.
pub fn merged_number(before: u64, operand: &[u8]) -> u64 {
    before
        .wrapping_mul(number(operand))
        .wrapping_add(number(&operand[8..]))
}

/// Written apart from the operators that the store gets.
pub fn merged(value: Option<&[u8]>, operand: &[u8]) -> Vec<u8> {
    let mut out = value.map_or(vec![0; HEADER_BYTES], <[u8]>::to_vec);
    let after = merged_number(number(&out), operand);
    out[..8].copy_from_slice(&after.to_le_bytes());
    out
}

/// What every key with an index from `index` on is not below.
pub fn key_bound(tag: u8, index: u64) -> Vec<u8> {
    let mut key = vec![tag];
    key.extend_from_slice(&index.to_be_bytes());
    key
}

/// The bytes of a key. Their order is that of `index`, and their lengths differ.
pub fn key_bytes(tag: u8, index: u64) -> Vec<u8> {
    let mut key = key_bound(tag, index);
    let more = hash(u64::from(tag), index, 4).to_be_bytes();
    key.extend_from_slice(&more[..usize::try_from(index % 9).expect("below 9")]);
    key.extend_from_slice(&more);
    key
}

fn stay(item: u64) -> u64 {
    if item.is_multiple_of(64) {
        STAY_LONG
    } else {
        STAY
    }
}

fn item_value(item: u64) -> Vec<u8> {
    let dice = hash(u64::from(QUEUE), item, 5);
    value_of(dice, item, 76 + dice % 400)
}

/// The writes of the record `lsn`.
pub fn record(lsn: u64) -> Vec<(Vec<u8>, Change)> {
    let mut out = Vec::new();
    for space in &SPACES {
        if !lsn.is_multiple_of(space.every) {
            continue;
        }
        let at = lsn / space.every - 1;
        let (pass, first) = (
            at / (space.keys() / space.count),
            at * space.count % space.keys(),
        );
        for rank in first..first + space.count {
            let key = space.key_at(pass, rank);
            out.push((key_bytes(space.tag, key), space.change(key, lsn)));
        }
    }
    for item in lsn * ITEMS..(lsn + 1) * ITEMS {
        out.push((key_bytes(QUEUE, item), Change::Put(item_value(item))));
    }
    for (added, is_long) in [
        (lsn.checked_sub(STAY), false),
        (lsn.checked_sub(STAY_LONG), true),
    ] {
        for item in added.map_or(0..0, |a| a * ITEMS..(a + 1) * ITEMS) {
            if item >= ITEMS && (stay(item) == STAY_LONG) == is_long {
                out.push((key_bytes(QUEUE, item), Change::Delete));
            }
        }
    }
    out
}

/// Whether the record asks for a root of its own.
pub fn is_checkpoint(lsn: u64) -> bool {
    hash(lsn, 6, 0).is_multiple_of(30_000 / SCALE)
}

/// A place where keys can be, for reads: one of `SPACES`, or the queue.
#[derive(Clone, Copy)]
pub struct Area(usize);

impl Area {
    pub const COUNT: usize = SPACES.len() + 1;

    pub fn new(number: usize) -> Area {
        Area(number % Area::COUNT)
    }

    /// Where a key of the model is, and its index there.
    pub fn of(key: &[u8]) -> (Area, u64) {
        let number = SPACES
            .iter()
            .position(|s| s.tag == key[0])
            .unwrap_or(SPACES.len());
        (
            Area(number),
            u64::from_be_bytes(key[1..9].try_into().expect("eight bytes")),
        )
    }

    pub fn tag(self) -> u8 {
        SPACES.get(self.0).map_or(QUEUE, |s| s.tag)
    }

    /// The keys that may be there after `lsn`, and a few that are not any more or not yet.
    pub fn range(self, lsn: u64) -> std::ops::Range<u64> {
        match SPACES.get(self.0) {
            Some(space) => 0..space.keys() + 2,
            None => (lsn.saturating_sub(STAY_LONG + 1000)) * ITEMS..(lsn + 1000) * ITEMS,
        }
    }

    /// What key `index` holds after the record `lsn`.
    pub fn value_after(self, index: u64, lsn: u64) -> Option<Vec<u8>> {
        match SPACES.get(self.0) {
            Some(space) if index >= space.keys() => None,
            Some(space) => space.value_after(index, lsn),
            None => {
                let added = index / ITEMS;
                let is_there = added >= 1 && added <= lsn && lsn < added + stay(index);
                is_there.then(|| item_value(index))
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeMap;

    #[test]
    fn a_map_that_gets_the_records_holds_what_the_model_says() {
        // Reaches the second pass of the first space, and its order.
        let mut map: BTreeMap<Vec<u8>, Vec<u8>> = BTreeMap::new();
        for lsn in 1..=60_000 {
            for (key, change) in record(lsn) {
                match change {
                    Change::Put(value) if is_kept(&value) => drop(map.insert(key, value)),
                    Change::Put(_) | Change::Delete => drop(map.remove(&key)),
                    Change::Merge(operand) => {
                        let value = merged(map.get(&key).map(Vec::as_slice), &operand);
                        map.insert(key, value);
                    }
                }
            }
            if lsn % 20_000 == 0 {
                compare(&map, lsn);
            }
        }
        assert!(map.len() > 300_000);
    }

    fn compare(map: &BTreeMap<Vec<u8>, Vec<u8>>, lsn: u64) {
        let mut found = 0;
        for area in (0..Area::COUNT).map(Area::new) {
            for index in area.range(lsn) {
                let expected = area.value_after(index, lsn);
                assert_eq!(map.get(&key_bytes(area.tag(), index)), expected.as_ref());
                found += usize::from(expected.is_some());
            }
        }
        assert_eq!(found, map.len());
    }

    #[test]
    fn a_pass_writes_every_key_once() {
        for space in &SPACES[..2] {
            for pass in [0, 7] {
                let mut seen = vec![false; usize::try_from(space.keys()).expect("small")];
                for rank in 0..space.keys() {
                    let key = space.key_at(pass, rank);
                    assert_eq!(space.rank_of(pass, key), rank);
                    let at = usize::try_from(key).expect("small");
                    assert!(!std::mem::replace(&mut seen[at], true));
                }
            }
        }
    }
}
