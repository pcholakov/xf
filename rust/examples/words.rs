#![doc = "Counts words, and moves the counts to another store."]

use std::path::Path;

use xf::{Config, Error, LocalOptions, LogRange, Operators, Output, Store};

/// Every value and operand is a count of eight bytes.
struct Add;

fn count(bytes: &[u8]) -> u64 {
    u64::from_le_bytes(bytes.try_into().expect("a count has eight bytes"))
}

impl Operators for Add {
    fn id(&self) -> u64 {
        1
    }
    fn apply(&self, _key: &[u8], value: Option<&[u8]>, operand: &[u8], out: &mut Output<'_>) {
        let sum = value.map_or(0, count).wrapping_add(count(operand));
        out.extend_from_slice(&sum.to_le_bytes());
    }
    fn combine(&self, key: &[u8], older: &[u8], newer: &[u8], out: &mut Output<'_>) {
        self.apply(key, Some(older), newer, out);
    }
    fn keep(&self, _key: &[u8], value: &[u8]) -> bool {
        count(value) != 0
    }
}

fn run(dir: &Path) -> Result<(), Error> {
    let options = LocalOptions::small_partition();
    let config = Config::small_partition();
    // The log is empty.
    let log = LogRange::default();
    let mut store = Store::create(&dir.join("one"), log, config, options, Add)?;

    // A transaction reads its own writes. Each line is a record of the log.
    let mut transaction = store.begin()?;
    for (lsn, line) in (1..).zip(["to be or", "not to be"]) {
        for word in line.split(' ') {
            transaction.merge(word.as_bytes(), &1u64.to_le_bytes());
        }
        // The last one is a checkpoint, so that the store's root covers all of them.
        transaction.end_record(lsn, lsn == 2)?;
    }
    assert_eq!(transaction.get_ref(b"be")?.map(count), Some(2));
    transaction.commit(&mut store)?;

    // The snapshot stays as it is, whatever is applied later, and may move to another thread.
    let mut snapshot = store.snapshot()?;
    let mut scan = snapshot.scan(b"a", b"z")?;
    while let Some((word, value)) = scan.next()? {
        println!("{} {}", String::from_utf8_lossy(word), count(value));
    }

    // Another process could import this, too. It would need the root from a source it trusts.
    store.apply(3, &[], false)?;
    store.publish()?;
    let mut export = store.export()?;
    export.copy_to(&dir.join("exports"))?;
    let (from, root, path) = (dir.join("exports"), export.root(), dir.join("other"));
    let log = LogRange {
        trimmed: 0,
        highest: 3,
    };
    let mut other = Store::import(&from, root, &path, log, options, Add)?;
    // Its caller replays the log from here on.
    assert_eq!(other.progress()?.durable, 2);
    assert_eq!(other.snapshot()?.get(b"to")?.map(count), Some(2));
    Ok(())
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let dir = std::env::temp_dir().join(format!("xf-words-{}", std::process::id()));
    std::fs::create_dir_all(&dir)?;
    let result = run(&dir);
    std::fs::remove_dir_all(&dir)?;
    Ok(result?)
}
