//! What the soak itself must remember. It stays on another disk than the stores.

use std::fs::{File, OpenOptions};
use std::io::Write as _;
use std::os::unix::fs::FileExt;
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

/// A number that survives crashes, and is never older than the last `set`.
pub struct Kept {
    file: File,
    pub value: u64,
}

impl Kept {
    pub fn open(path: &Path) -> Kept {
        let mut options = OpenOptions::new();
        options.read(true).write(true).create(true).truncate(false);
        let file = options.open(path).expect("the state can be opened");
        Kept {
            value: read(path).unwrap_or(0),
            file,
        }
    }

    pub fn set(&mut self, value: u64) {
        // One write within one sector.
        self.file
            .write_all_at(format!("{value:020}\n").as_bytes(), 0)
            .expect("the state is kept");
        self.file.sync_data().expect("the state is kept");
        self.value = value;
    }
}

pub fn read(path: &Path) -> Option<u64> {
    std::fs::read_to_string(path).ok()?.trim().parse().ok()
}

pub fn append(path: &Path, line: &str) {
    let mut file = OpenOptions::new()
        .append(true)
        .create(true)
        .open(path)
        .expect("a log");
    file.write_all(format!("{line}\n").as_bytes())
        .expect("the log is written");
}

pub fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("after 1970")
        .as_secs()
}
