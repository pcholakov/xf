//! What this process holds and has written, as Linux and the allocators count it.

use std::alloc::{GlobalAlloc, Layout, System};
use std::fs::{File, read_to_string};
use std::os::unix::fs::FileExt;
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};

/// What Blood's allocator for small blocks has, in KiB.
#[derive(Default)]
pub struct Slabs {
    pub held: u64,
    /// The part that is in use.
    pub live: u64,
}

const CHUNK_BYTES: u64 = 1 << 20;
const SLAB_BYTES: i64 = 16 << 10;
/// A chunk's first slab is its header: it counts the other slabs that are still out.
const CHUNK_SLABS: i64 = CHUNK_BYTES as i64 / SLAB_BYTES - 1;
/// What each other slab has before its blocks.
const SLAB_HEADER_BYTES: i64 = 384;

/// The words that a slab or a chunk begins with.
type Words = [i64; 9];

/// Reads the headers of the slabs, whose layout is that of `std.rt` in Blood 0.0.30. There is no
/// call for this. `limits` fails if it finds nothing, as it would after a change of the layout.
pub fn slabs() -> Slabs {
    slabs_in(&read_to_string("/proc/self/maps").expect("Linux"))
}

/// The slabs in these lines of `maps`.
fn slabs_in(maps: &str) -> Slabs {
    let memory = File::open("/proc/self/mem").expect("Linux");
    let words_at = |at: u64| -> Option<Words> {
        let mut header = [0; 72];
        // Another thread may have given it back.
        memory.read_exact_at(&mut header, at).ok()?;
        let word = |i: usize| header[8 * i..8 * i + 8].try_into().expect("eight bytes");
        Some(std::array::from_fn(|i| i64::from_le_bytes(word(i))))
    };
    let (mut held, mut live) = (0, 0);
    for chunk in maps.lines().flat_map(chunks_of) {
        let Some(words) = words_at(chunk).filter(is_chunk) else {
            continue;
        };
        let used: Vec<u64> = (chunk..chunk + CHUNK_BYTES)
            .step_by(SLAB_BYTES as usize)
            .skip(1)
            .filter_map(|at| bytes_used(&words_at(at)?, at))
            .collect();
        // The count drops only after a slab has lost its class, so no chunk ever has more.
        if used.len() as i64 <= words[0] {
            held += used.len() as u64 * SLAB_BYTES as u64;
            live += used.iter().sum::<u64>();
        }
    }
    Slabs {
        held: held >> 10,
        live: live >> 10,
    }
}

/// Whether these words begin a chunk of slabs. All after the count are zero, unlike in a chunk of
/// anything else, such as a memtable.
fn is_chunk(words: &Words) -> bool {
    (1..=CHUNK_SLABS).contains(&words[0]) && words[1..].iter().all(|word| *word == 0)
}

/// The bytes of the blocks in use in the slab at `at`, or `None` if these words begin no slab.
///
/// They must fit together as `std.rt` keeps them. Its owner may be changing them right now, and
/// then this can miss a slab for one sample.
fn bytes_used(words: &Words, at: u64) -> Option<u64> {
    let &[owner, taken, free, bump, before, after, list, class, freed] = words;
    let block_bytes = match class {
        1 => 32,
        2 => 64,
        3 => 16,
        _ => return None,
    };
    // Blocks lie side by side after the header, and none from `bump` on was ever handed out.
    let is_edge = |offset: i64| {
        (SLAB_HEADER_BYTES..=SLAB_BYTES).contains(&offset)
            && (offset - SLAB_HEADER_BYTES) % block_bytes == 0
    };
    let first_free = free.wrapping_sub(at as i64);
    let is_slab = is_edge(bump)
        && (0..=(bump - SLAB_HEADER_BYTES) / block_bytes).contains(&taken)
        && (free == 0 || is_edge(first_free) && first_free < bump)
        // The current one of its owner, one with free blocks, or a full one.
        && (0..=2).contains(&list)
        && [before, after].iter().all(|slab| *slab >= 0 && slab % SLAB_BYTES == 0)
        && owner >= 0
        && owner % 8 == 0;
    // `freed` counts what other threads gave back. Once the owner is gone, it starts at minus the
    // blocks still out, and the slab goes back when it gets to 0.
    let used = if owner == 0 {
        freed.checked_neg().filter(|used| *used > 0)?
    } else {
        taken.checked_sub(freed)?
    };
    (is_slab && (0..=taken).contains(&used)).then(|| (used * block_bytes) as u64)
}

/// Where chunks may be in a line of `maps`: at every multiple of their size. Linux shows mappings
/// that touch as one, so chunks can lie anywhere in a larger one.
fn chunks_of(line: &str) -> impl Iterator<Item = u64> + use<> {
    let words: Vec<&str> = line.split_whitespace().collect();
    let range = match words[..] {
        [range, "rw-p", _, _, "0"] => range.split_once('-'),
        _ => None,
    };
    let number = |text| u64::from_str_radix(text, 16).expect("an address");
    let (start, end) = range.map_or((0, 0), |(start, end)| (number(start), number(end)));
    (start.div_ceil(CHUNK_BYTES)..end / CHUNK_BYTES).map(|chunk| chunk * CHUNK_BYTES)
}

#[repr(C)]
struct Mallinfo2 {
    arena: usize,
    ordblks: usize,
    smblks: usize,
    hblks: usize,
    hblkhd: usize,
    usmblks: usize,
    fsmblks: usize,
    uordblks: usize,
    fordblks: usize,
    keepcost: usize,
}

unsafe extern "C" {
    fn mallinfo2() -> Mallinfo2;
}

/// The KiB that the program has from glibc and has not given back. Slabs do not count.
pub fn heap_used() -> u64 {
    // SAFETY: it takes nothing, and returns the plain numbers that malloc.h declares.
    let info = unsafe { mallinfo2() };
    (info.uordblks + info.hblkhd) as u64 >> 10
}

/// The bytes that this process has written to files so far.
pub fn written() -> u64 {
    let io = read_to_string("/proc/self/io").expect("Linux");
    let count = io.lines().find_map(|line| line.strip_prefix("wchar: "));
    count.expect("the field").parse().expect("a number")
}

/// The bytes that Rust code has allocated and not freed: the binding, and the soak itself.
pub fn rust_live() -> u64 {
    LIVE.load(Relaxed)
}

static LIVE: AtomicU64 = AtomicU64::new(0);

struct Counting;

#[global_allocator]
static HEAP: Counting = Counting;

// SAFETY: it only counts, and leaves the rest to `System`.
unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        LIVE.fetch_add(layout.size() as u64, Relaxed);
        // SAFETY: the caller keeps the same promises.
        unsafe { System.alloc(layout) }
    }

    unsafe fn dealloc(&self, at: *mut u8, layout: Layout) {
        LIVE.fetch_sub(layout.size() as u64, Relaxed);
        // SAFETY: as above.
        unsafe { System.dealloc(at, layout) }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chunks_are_found_in_mappings_that_linux_merged() {
        let all = |line: &str| chunks_of(line).collect::<Vec<_>>();
        assert_eq!(all("700000-800000 rw-p 00000000 00:00 0"), [0x70_0000]);
        // Something else touches the chunk, or it is among more than eight others.
        assert_eq!(
            all("7ff000-a00000 rw-p 00000000 00:00 0"),
            [0x80_0000, 0x90_0000]
        );
        assert_eq!(all("1000000-2000000 rw-p 00000000 00:00 0").len(), 16);
        assert!(all("700000-800000 r--p 00000000 00:00 0").is_empty());
        assert!(all("700000-800000 rw-p 00000000 00:00 0 [heap]").is_empty());
        assert!(all("780000-7f0000 rw-p 00000000 00:00 0").is_empty());
        assert!(is_chunk(&[63, 0, 0, 0, 0, 0, 0, 0, 0]));
        assert!(!is_chunk(&[63, 0, 5, 0, 0, 0, 0, 0, 0]));
        assert!(!is_chunk(&[0; 9]));
    }

    /// A slab of 32-byte blocks at `at`: 10 were handed out, one of them is free again, and
    /// another thread gave two back.
    fn slab(at: u64) -> Words {
        let free = at as i64 + SLAB_HEADER_BYTES + 32;
        [4096, 9, free, SLAB_HEADER_BYTES + 320, 0, 0, 0, 1, 2]
    }

    #[test]
    fn a_slab_counts_only_if_its_header_fits_together() {
        let at = 0x70_4000;
        assert_eq!(bytes_used(&slab(at), at), Some(7 * 32));
        let with = |changes: &[(usize, i64)]| {
            let mut words = slab(at);
            for (i, word) in changes {
                words[*i] = *word;
            }
            bytes_used(&words, at)
        };
        // Its owner is gone, and three blocks are still out.
        assert_eq!(with(&[(0, 0), (8, -3)]), Some(3 * 32));
        // All blocks were handed out, or none.
        assert_eq!(
            with(&[(1, 500), (2, 0), (3, SLAB_BYTES), (8, 0)]),
            Some(16_000)
        );
        assert_eq!(with(&[(1, 0), (2, 0), (3, 384), (8, 0)]), Some(0));
        for (what, changes) in [
            ("no class", &[(7, 0)][..]),
            ("an unknown class", &[(7, 4)]),
            ("blocks in the header", &[(3, 0)]),
            ("blocks beyond the slab", &[(3, SLAB_BYTES + 32)]),
            ("part of a block", &[(3, SLAB_HEADER_BYTES + 321)]),
            ("more blocks than were handed out", &[(1, 11)]),
            ("fewer than none", &[(1, -1)]),
            ("a free block of another slab", &[(2, at as i64 - 32)]),
            ("a free block between two", &[(2, at as i64 + 400)]),
            (
                "a free block never handed out",
                &[(2, at as i64 + 384 + 320)],
            ),
            ("an unknown list", &[(6, 3)]),
            ("a neighbour that is no slab", &[(4, 4096)]),
            ("an owner that is no table", &[(0, 4097)]),
            ("more freed than taken", &[(8, 10)]),
            ("freed below none, with an owner", &[(8, -1)]),
            ("no owner, and nothing out", &[(0, 0), (8, 0)]),
            ("no owner, and too much out", &[(0, 0), (8, -10)]),
            ("the least number", &[(0, 0), (8, i64::MIN)]),
        ] {
            assert_eq!(with(changes), None, "{what}");
        }
    }

    /// Memory of our own with room for two chunks, and the line of `maps` that has just those.
    struct Fixture {
        words: Vec<i64>,
        /// Where the first chunk starts in `words`.
        first: usize,
    }

    const CHUNK_WORDS: usize = CHUNK_BYTES as usize / 8;
    const SLAB_WORDS: usize = SLAB_BYTES as usize / 8;

    impl Fixture {
        fn new() -> Fixture {
            let words = vec![0; 3 * CHUNK_WORDS];
            let start = words.as_ptr() as u64;
            let first = (start.next_multiple_of(CHUNK_BYTES) - start) as usize / 8;
            Fixture { words, first }
        }

        fn chunk_at(&self, chunk: usize) -> u64 {
            self.words.as_ptr() as u64 + 8 * (self.first + chunk * CHUNK_WORDS) as u64
        }

        fn put(&mut self, chunk: usize, slab: usize, words: &[i64]) {
            let at = self.first + chunk * CHUNK_WORDS + slab * SLAB_WORDS;
            self.words[at..at + words.len()].copy_from_slice(words);
        }

        fn found(&self) -> (u64, u64) {
            let (start, end) = (self.chunk_at(0), self.chunk_at(2));
            let slabs = slabs_in(&format!("{start:x}-{end:x} rw-p 00000000 00:00 0"));
            (slabs.held, slabs.live)
        }
    }

    #[test]
    fn sparse_memory_that_looks_like_slabs_has_none() {
        let mut memory = Fixture::new();
        assert_eq!(memory.found(), (0, 0));
        // Two chunks full of slabs, as far as the count and the classes say: 2016 KiB.
        for chunk in 0..2 {
            memory.put(chunk, 0, &[CHUNK_SLABS]);
            for slab in 1..=CHUNK_SLABS as usize {
                memory.put(chunk, slab, &[0, 0, 0, 0, 0, 0, 0, 1 + slab as i64 % 3, 0]);
            }
        }
        assert_eq!(memory.found(), (0, 0));
        // The same, with owners, and with taken = i64::MAX (must not overflow).
        for chunk in 0..2 {
            for slab in 1..=CHUNK_SLABS as usize {
                memory.put(chunk, slab, &[4096, i64::MAX]);
            }
        }
        assert_eq!(memory.found(), (0, 0));
    }

    #[test]
    fn slabs_are_found_in_a_chunk_that_counts_them() {
        let mut memory = Fixture::new();
        for number in 1..=10 {
            let at = memory.chunk_at(1) + number * SLAB_BYTES as u64;
            memory.put(1, number as usize, &slab(at));
        }
        assert_eq!(memory.found(), (0, 0));
        memory.put(1, 0, &[10]);
        assert_eq!(memory.found(), (160, (10 * 7 * 32) >> 10));
        memory.put(1, 0, &[9]);
        assert_eq!(memory.found(), (0, 0));
    }
}
