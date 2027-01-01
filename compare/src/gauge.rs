//! Restate's statistics: how many entries of a queue are in each stage and status.
//!
//! A value and an operand look alike: sorted buckets of two bytes, each with a signed count of
//! eight bytes. A count of zero is left out, and a value without buckets reads as absent.

use std::sync::atomic::{AtomicU64, Ordering};

const BUCKET: usize = 2;
const ENTRY: usize = BUCKET + 8;

/// Calls of the operators, by any engine.
pub static CALLS: AtomicU64 = AtomicU64::new(0);

fn count(entry: &[u8; ENTRY]) -> i64 {
    i64::from_be_bytes(entry[BUCKET..].try_into().expect("eight bytes"))
}

/// Adds the counts of `b` to those of `a`.
pub fn sum(a: &[u8], b: &[u8]) -> Vec<u8> {
    CALLS.fetch_add(1, Ordering::Relaxed);
    let mut out = Vec::with_capacity(a.len() + b.len());
    let (mut a, mut b) = (
        a.as_chunks::<ENTRY>().0.iter().peekable(),
        b.as_chunks::<ENTRY>().0.iter().peekable(),
    );
    loop {
        let (bucket, count) = match (a.peek(), b.peek()) {
            (None, None) => return out,
            (Some(x), Some(y)) if x[..BUCKET] == y[..BUCKET] => {
                let entry = (&x[..BUCKET], count(x).wrapping_add(count(y)));
                a.next();
                b.next();
                entry
            }
            (Some(x), y) if y.is_none_or(|y| x[..BUCKET] < y[..BUCKET]) => {
                let entry = (&x[..BUCKET], count(x));
                a.next();
                entry
            }
            (_, Some(y)) => {
                let entry = (&y[..BUCKET], count(y));
                b.next();
                entry
            }
            (Some(_), None) => unreachable!("taken by the arm above"),
        };
        if count != 0 {
            out.extend_from_slice(bucket);
            out.extend_from_slice(&count.to_be_bytes());
        }
    }
}

/// Puts an operand into the form that `sum` returns. Recorded operands are not sorted.
pub fn sorted(operand: &[u8]) -> Vec<u8> {
    operand
        .as_chunks::<ENTRY>()
        .0
        .iter()
        .fold(Vec::new(), |all, entry| sum(&all, entry))
}

/// Whether a value of any key counts.
pub fn keep(key: &[u8], value: &[u8]) -> bool {
    !(key.starts_with(b"zR") && value.is_empty())
}
