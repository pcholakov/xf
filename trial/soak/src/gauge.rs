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
const SLAB_BYTES: usize = 16 << 10;

/// Reads the headers of the slabs, whose layout is that of `std.rt` in Blood 0.0.23. There is no
/// call for this. `limits` fails if it finds nothing, as it would after a change of the layout.
pub fn slabs() -> Slabs {
    let memory = File::open("/proc/self/mem").expect("Linux");
    let maps = read_to_string("/proc/self/maps").expect("Linux");
    let (mut held, mut live) = (0, 0);
    for chunks in maps.lines().filter_map(chunks_of) {
        // The first slab of a chunk is its header.
        for at in chunks
            .step_by(SLAB_BYTES)
            .filter(|at| at % CHUNK_BYTES != 0)
        {
            let mut header = [0; 72];
            // Another thread may have given it back.
            if memory.read_exact_at(&mut header, at).is_err() {
                continue;
            }
            let word = |i: usize| {
                i64::from_le_bytes(header[8 * i..8 * i + 8].try_into().expect("eight bytes"))
            };
            let (owner, taken, class, freed_by_others) = (word(0), word(1), word(7), word(8));
            let block_bytes = match class {
                1 => 32,
                2 => 64,
                3 => 16,
                _ => continue,
            };
            let taken = if owner == 0 { 0 } else { taken };
            // Its owner may be changing it right now.
            let used = taken
                .wrapping_sub(freed_by_others)
                .wrapping_mul(block_bytes);
            live += usize::try_from(used).map_or(0, |used| used.min(SLAB_BYTES));
            held += SLAB_BYTES;
        }
    }
    Slabs {
        held: held as u64 >> 10,
        live: live as u64 >> 10,
    }
}

/// The addresses in a line of `maps`, if they may be chunks of slabs.
fn chunks_of(line: &str) -> Option<std::ops::Range<u64>> {
    let words: Vec<&str> = line.split_whitespace().collect();
    let &[range, "rw-p", _, _, "0"] = &words[..] else {
        return None;
    };
    let (start, end) = range.split_once('-')?;
    let start = u64::from_str_radix(start, 16).ok()?;
    let end = u64::from_str_radix(end, 16).ok()?;
    let is_chunks =
        start % CHUNK_BYTES == 0 && end % CHUNK_BYTES == 0 && end - start <= 8 * CHUNK_BYTES;
    is_chunks.then_some(start..end)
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
