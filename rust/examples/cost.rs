//! What single calls cost through this crate: `cost DIR CALL COUNT`. `trial/cost.sh` runs it.
//!
//! `trial/cost.blood` does exactly the same without leaving Blood. Change both together.

use std::alloc::{GlobalAlloc, Layout, System};
use std::hint::black_box;
use std::path::Path;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Instant;

use xf::{
    Config, Error, LocalOptions, LogRange, Operators, Output, Reader, Snapshot, Store, Write,
};

const KEYS: u64 = 20_000;
const OPERANDS: u64 = 64;

/// Counts what Rust allocates. Blood has an allocator of its own.
struct Counting;

static ALLOCATIONS: AtomicU64 = AtomicU64::new(0);

// SAFETY: only counts, and leaves the work to `System`.
unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        ALLOCATIONS.fetch_add(1, Ordering::Relaxed);
        // SAFETY: the caller's promise is passed on.
        unsafe { System.alloc(layout) }
    }
    unsafe fn dealloc(&self, at: *mut u8, layout: Layout) {
        // SAFETY: the caller's promise is passed on.
        unsafe { System.dealloc(at, layout) }
    }
}

#[global_allocator]
static ALLOCATOR: Counting = Counting;

/// Merging replaces the value, so that nearly nothing but the call itself is measured.
struct Replace;

impl Operators for Replace {
    fn id(&self) -> u64 {
        7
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

fn key(i: u64) -> [u8; 16] {
    let mut out = [0; 16];
    out[..8].copy_from_slice(&7u64.to_be_bytes());
    out[8..].copy_from_slice(&i.to_be_bytes());
    out
}

fn value(i: u64) -> [u8; 104] {
    let mut out = [0; 104];
    for part in out.as_chunks_mut::<8>().0 {
        part.copy_from_slice(&i.to_le_bytes());
    }
    out
}

fn put(
    store: &mut Store,
    lsn: &mut u64,
    first: u64,
    count: u64,
    is_checkpoint: bool,
) -> Result<(), Error> {
    let pairs: Vec<_> = (first..first + count).map(|i| (key(i), value(i))).collect();
    let writes: Vec<_> = pairs
        .iter()
        .map(|(key, value)| Write::Put { key, value })
        .collect();
    *lsn += 1;
    store.apply(*lsn, &writes, is_checkpoint)
}

fn fill(store: &mut Store, lsn: &mut u64) -> Result<(), Error> {
    for half in 0..2 {
        for i in 0..KEYS / 100 {
            let is_last = half == 0 && i + 1 == KEYS / 100;
            put(store, lsn, half * KEYS + 100 * i, 100, is_last)?;
        }
    }
    put(store, lsn, 2 * KEYS, 1, false)?;
    for _ in 0..OPERANDS {
        *lsn += 1;
        let (key, operand) = (&key(2 * KEYS), &key(1));
        store.apply(*lsn, &[Write::Merge { key, operand }], false)?;
    }
    Ok(())
}

fn scan(snapshot: &mut Snapshot) -> Result<u64, Error> {
    let mut scan = snapshot.scan(&key(0), &key(KEYS))?;
    let mut sum = 0;
    while let Some((key, value)) = scan.next()? {
        sum += key.len() as u64 + value.len() as u64 + u64::from(value[0]);
    }
    Ok(sum)
}

fn read(reader: &Reader, snapshot: &mut Snapshot, what: &str, count: u64) -> Result<u64, Error> {
    // Every block is in memory after this.
    let mut sum = scan(snapshot)?;
    let (first, keys) = match what {
        "table" | "reader-table" | "fresh-table" => (0, KEYS),
        "memtable" | "reader-memtable" | "fresh-memtable" => (KEYS, KEYS),
        "merge" => (2 * KEYS, 1),
        "scan" => {
            for _ in 0..count {
                sum += scan(snapshot)?;
            }
            return Ok(sum);
        }
        "none" => return Ok(sum),
        _ => panic!("no such call: {what}"),
    };
    for i in 0..count {
        let key = black_box(key(first + i * 7919 % keys));
        let mut add = |value: &[u8]| sum += value.len() as u64 + u64::from(value[0]);
        if what.starts_with("reader-") {
            reader.get(&key)?.as_deref().map(&mut add);
        } else if what.starts_with("fresh-") {
            reader.snapshot()?.get(&key)?.map(&mut add);
        } else {
            snapshot.get(&key)?.map(&mut add);
        }
    }
    Ok(sum)
}

fn main() -> Result<(), Error> {
    let args: Vec<String> = std::env::args().collect();
    let [_, dir, what, count] = &args[..] else {
        panic!("usage: cost DIR CALL COUNT");
    };
    let count = count.parse().expect("COUNT is a number");
    let mut store = Store::create(
        Path::new(dir),
        LogRange::default(),
        Config::default(),
        LocalOptions::default(),
        Replace,
    )?;
    let mut lsn = 0;
    fill(&mut store, &mut lsn)?;
    let mut snapshot = store.snapshot()?;
    let reader = store.reader()?;
    let start = Instant::now();
    let allocations = ALLOCATIONS.load(Ordering::Relaxed);
    let mut sum = 0;
    if what == "apply" {
        for i in 0..count {
            put(&mut store, &mut lsn, KEYS + 4 * i % KEYS, 4, false)?;
        }
    } else {
        sum = read(&reader, &mut snapshot, what, count)?;
    }
    let ns = start.elapsed().as_nanos();
    let allocations = ALLOCATIONS.load(Ordering::Relaxed) - allocations;
    println!("{ns} {allocations} {sum}");
    Ok(())
}
