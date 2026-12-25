//! Only the reads of requests whose retention ends, on a store that an earlier run left behind. So
//! two builds can be compared on the same files, in minutes.

use std::collections::VecDeque;
use std::path::Path;
use std::time::{Duration, Instant};

use xf::{LocalOptions, LogRange, Store};

use crate::engine::{Digest, Failure};
use crate::report::{Times, Usage};
use crate::script::Kind;
use crate::workload::{Action, Random, Record, Workload};
use crate::xf::{Gauges, after, failure};

/// Reads for `requests` of the retained ones, at random. `workload` must be where that of the run
/// was that filled the store. With `is_together`, all scans of a record start before its first
/// read.
pub fn run(
    dir: &Path,
    options: LocalOptions,
    workload: &Workload,
    requests: u64,
    is_together: bool,
) -> Result<(), Failure> {
    let log = LogRange {
        trimmed: 0,
        highest: u64::MAX,
    };
    let mut store = Store::open(dir, log, options, Gauges).map_err(failure)?;
    let mut snapshot = store.snapshot().map_err(failure)?;
    let mut random = Random::new(7);
    // The newest ones may not be in the root.
    let choices = workload.retained() * 9 / 10;
    let (mut gets, mut seen) = (Times::default(), Digest::default());
    let (mut scans, mut empties) = (Times::default(), Times::default());
    let mut record = Record::default();
    let (before, started) = (Usage::now()?, Instant::now());
    for _ in 0..requests {
        let request = random.below(choices as u64) as usize;
        for part in 0..workload.ending_records() {
            workload.ending(request, part, &mut record);
            let is = |kind: Kind| move |action: &&Action| action.kind == kind;
            // All at once, before anything is read.
            let mut ahead = VecDeque::new();
            if is_together {
                for action in record.actions.iter().filter(is(Kind::Scan)) {
                    let begun = Instant::now();
                    let key = record.key(action);
                    let mut scan = snapshot.scan(key, &after(key)).map_err(failure)?;
                    scan.expect().map_err(failure)?;
                    ahead.push_back((scan, begun.elapsed()));
                }
            }
            for action in record.actions.iter().filter(is(Kind::Get)) {
                let begun = Instant::now();
                match snapshot.get(record.key(action)).map_err(failure)? {
                    Some(value) => seen.value(value),
                    None => seen.nothing(),
                }
                gets.add(begun.elapsed());
            }
            for action in record.actions.iter().filter(is(Kind::Scan)) {
                let begun = Instant::now();
                let found = seen.found;
                let key = record.key(action);
                let (mut scan, spent) = match ahead.pop_front() {
                    Some(started) => started,
                    None => (
                        snapshot.scan(key, &after(key)).map_err(failure)?,
                        Duration::ZERO,
                    ),
                };
                while let Some((key, value)) = scan.next().map_err(failure)? {
                    seen.pair(key, value);
                }
                drop(scan);
                let times = if seen.found == found {
                    &mut empties
                } else {
                    &mut scans
                };
                times.add(begun.elapsed() + spent);
            }
        }
    }
    let took = started.elapsed();
    let used = Usage::now()?.since(&before);
    println!("{}", Times::HEADER);
    println!("{}", gets.row("get"));
    println!("{}", scans.row("scan"));
    println!("{}", empties.row("scan that finds nothing"));
    let each = |n: f64| n / requests as f64;
    println!("\n| for each request | |\n|---|---|");
    println!("| microseconds | {:.1} |", each(took.as_secs_f64() * 1e6));
    println!(
        "| CPU microseconds | {:.1} |",
        each(used.cpu.as_secs_f64() * 1e6)
    );
    println!(
        "| KiB from the disk | {:.1} |",
        each(used.read as f64) / 1024.0
    );
    println!("| found, missing | {}, {} |", seen.found, seen.missing);
    println!("| digest | {:016x} |", seen.hash);
    Ok(())
}
