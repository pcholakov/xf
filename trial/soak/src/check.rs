//! Compares what a snapshot reads with the model.

use crate::model::{Area, HEADER_BYTES, key_bound, key_bytes};
use std::ops::Range;
use xf::{Error, Scan, Snapshot};

/// What went wrong, for the person who looks into it.
pub enum Problem {
    Wrong(String),
    Failed(Error),
}

impl From<Error> for Problem {
    fn from(error: Error) -> Problem {
        Problem::Failed(error)
    }
}

/// How many bytes were compared.
type Checked = Result<u64, Problem>;

fn describe(value: Option<&[u8]>) -> String {
    value.map_or("nothing".into(), |v| {
        let head: String = v
            .iter()
            .take(HEADER_BYTES + 8)
            .map(|b| format!("{b:02x}"))
            .collect();
        format!("{} bytes {head}...", v.len())
    })
}

fn wrong(how: &str, area: Area, index: u64, lsn: u64, expected: &str, found: &str) -> Problem {
    let place = format!("{}/{index}", char::from(area.tag()));
    Problem::Wrong(format!(
        "{how} of {place} at LSN {lsn}: expected {expected}, found {found}"
    ))
}

pub fn get(snapshot: &mut Snapshot, area: Area, index: u64) -> Checked {
    let lsn = snapshot.lsn();
    let expected = area.value_after(index, lsn);
    let found = snapshot.get(&key_bytes(area.tag(), index))?;
    if found != expected.as_deref() {
        let (expected, found) = (describe(expected.as_deref()), describe(found));
        return Err(wrong("get", area, index, lsn, &expected, &found));
    }
    Ok(expected.map_or(0, |v| v.len() as u64))
}

/// A key that no record ever writes, right after one that may be there.
pub fn get_absent(snapshot: &mut Snapshot, area: Area, index: u64) -> Checked {
    let lsn = snapshot.lsn();
    let mut key = key_bytes(area.tag(), index);
    key.push(0);
    match snapshot.get(&key)? {
        None => Ok(0),
        found => Err(wrong(
            "get after",
            area,
            index,
            lsn,
            "nothing",
            &describe(found),
        )),
    }
}

/// Every key in the range must be there, and no other.
pub fn scan(snapshot: &mut Snapshot, area: Area, range: Range<u64>, is_backward: bool) -> Checked {
    let lsn = snapshot.lsn();
    let (from, to) = (
        key_bound(area.tag(), range.start),
        key_bound(area.tag(), range.end),
    );
    if is_backward {
        let mut scan = snapshot.scan_back(&from, &to)?;
        let bytes = follow(&mut scan, area, range.rev(), lsn)?;
        ended(&mut scan, lsn).map(|()| bytes)
    } else {
        let mut scan = snapshot.scan(&from, &to)?;
        let bytes = follow(&mut scan, area, range, lsn)?;
        ended(&mut scan, lsn).map(|()| bytes)
    }
}

fn follow(scan: &mut Scan, area: Area, indexes: impl Iterator<Item = u64>, lsn: u64) -> Checked {
    let mut bytes = 0;
    for index in indexes {
        let Some(expected) = area.value_after(index, lsn) else {
            continue;
        };
        let found = scan.next()?;
        if found != Some((&key_bytes(area.tag(), index), &expected)) {
            let found = found.map_or("the end".into(), |(key, value)| {
                format!("the key {key:02x?} with {}", describe(Some(value)))
            });
            return Err(wrong(
                "scan",
                area,
                index,
                lsn,
                &describe(Some(&expected)),
                &found,
            ));
        }
        bytes += expected.len() as u64;
    }
    Ok(bytes)
}

fn ended(scan: &mut Scan, lsn: u64) -> Result<(), Problem> {
    match scan.next()? {
        None => Ok(()),
        Some((key, value)) => {
            let found = describe(Some(value));
            Err(Problem::Wrong(format!(
                "scan at LSN {lsn}: extra key {key:02x?} with {found}"
            )))
        }
    }
}

/// One scan over the whole store.
pub fn everything(snapshot: &mut Snapshot) -> Checked {
    let lsn = snapshot.lsn();
    let mut scan = snapshot.scan(&[], &[0xff; 32])?;
    let mut bytes = 0;
    for area in (0..Area::COUNT).map(Area::new) {
        bytes += follow(&mut scan, area, area.range(lsn), lsn)?;
    }
    ended(&mut scan, lsn).map(|()| bytes)
}
