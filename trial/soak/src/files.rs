//! Which tables a store has on disk, and which of them its manifest names.

use std::collections::HashSet;
use std::path::Path;

pub type TableId = [u8; 32];

/// The tables on disk that the newest durable root does not have. Every table that it has must be
/// there.
pub fn not_needed(store: &Path) -> HashSet<TableId> {
    let file = std::fs::read(store.join("manifest")).expect("a store has a manifest");
    let needed = tables_of(&file);
    let there: HashSet<TableId> = std::fs::read_dir(store)
        .expect("the store")
        .filter_map(|entry| table_named(entry.expect("an entry").file_name().to_str()?))
        .collect();
    let missing = needed.difference(&there).count();
    assert_eq!(missing, 0, "tables of the last root are missing");
    there.difference(&needed).copied().collect()
}

fn table_named(name: &str) -> Option<TableId> {
    let digits = name.strip_suffix(".table")?;
    let mut id = TableId::default();
    for (at, byte) in id.iter_mut().enumerate() {
        *byte = u8::from_str_radix(digits.get(2 * at..2 * at + 2)?, 16).ok()?;
    }
    Some(id)
}

/// The names in a manifest, in the format of `Manifest.encode`. It panics if that has changed.
fn tables_of(file: &[u8]) -> HashSet<TableId> {
    // The hash of the rest comes first.
    let mut rest = Bytes(&file[32..]);
    assert_eq!(rest.take(4), b"XFM8", "the format that this can read");
    // Seven numbers of the configuration.
    rest.take(7 * 8);
    let levels = rest.take(1)[0];
    // Where the first cycle starts, in two bytes, then the operators, the LSN and the cycle.
    rest.take(2 + 3 * 8);
    let mut tables = HashSet::new();
    // The flush is one more run.
    for _ in 0..=levels {
        for _ in 0..rest.number() {
            tables.insert(rest.take(32).try_into().expect("32 bytes"));
            // Its counts and sizes, then its first and last key.
            rest.take(6 * 8);
            for _ in 0..2 {
                let len = rest.number();
                rest.take(len);
            }
        }
    }
    assert!(rest.0.is_empty(), "a manifest ends after its last run");
    tables
}

struct Bytes<'a>(&'a [u8]);

impl<'a> Bytes<'a> {
    fn take(&mut self, count: usize) -> &'a [u8] {
        let (taken, rest) = self.0.split_at(count);
        self.0 = rest;
        taken
    }

    fn number(&mut self) -> usize {
        let bytes = self.take(8).try_into().expect("eight bytes");
        usize::try_from(u64::from_le_bytes(bytes)).expect("64 bits")
    }
}

/// The tables that this process has open.
pub struct Open {
    pub all: u64,
    /// Those of them that are deleted, and still take up space.
    pub deleted: u64,
}

pub fn open_tables() -> Open {
    let mut open = Open { all: 0, deleted: 0 };
    for entry in std::fs::read_dir("/proc/self/fd").expect("Linux").flatten() {
        // It may be closed by now.
        let Ok(path) = std::fs::read_link(entry.path()) else {
            continue;
        };
        let path = path.to_string_lossy();
        let is_deleted = path.ends_with(".table (deleted)");
        open.all += u64::from(is_deleted || path.ends_with(".table"));
        open.deleted += u64::from(is_deleted);
    }
    open
}
