//! Counts what a store allocates and keeps, for each cycle and for each byte that it writes.
//!
//! One store takes the same records each time, with a helper but without readers or a cache. So the
//! counts repeat almost exactly, and a leak of a few hundred bytes for each cycle shows within a
//! minute. Blood's runtime does the counting: see `blood profile`.

use crate::Args;
use crate::files;
use crate::life::text_of;
use crate::limits::most;
use crate::model::{SCALE, is_checkpoint};
use std::collections::{BTreeMap, HashSet};
use std::fs::{File, read_to_string};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio, exit};

/// About where it ends: at the first checkpoint from here on.
const RECORDS: u64 = 47_000;

pub fn run(args: &Args) {
    if SCALE != 64 {
        eprintln!("only a small soak has limits: build with --features small");
        exit(2);
    }
    let dir = PathBuf::from(args.need("dir"));
    std::fs::create_dir(&dir).expect("a new directory");
    let until = (RECORDS..).find(|lsn| is_checkpoint(*lsn)).expect("one");

    // Closing a store counts what its helper did, but leaves nothing live. So it takes two.
    let closed = Run::start(&dir, "closed", "closed", until, true);
    let mut old = Run::start(&dir, "left", "old", until, false);
    old.wait();
    let mut new = Run::start(&dir, "left", "new", until, false);
    new.wait();
    let mut closed = closed;
    closed.wait();

    let written = read_to_string(dir.join("closed.state/written")).expect("it was written");
    let written: u64 = written.trim().parse().expect("a number");
    let (old, new, closed) = (old.report(), new.report(), closed.report());
    let rests = read_to_string(dir.join("left.state/rests")).expect("checkpoints");
    let limits = [
        (
            "bytes allocated in Blood for each 1000 written",
            closed.allocated * 1000 / written,
            most("allocated"),
        ),
        (
            "bytes kept in Rust for each cycle",
            kept_for_each_cycle(&rests),
            most("rust_kept"),
        ),
        (
            // Memtables and other buffers, and whatever each of the cycles left behind.
            "bytes live in Blood beyond those of a new process",
            old.live.saturating_sub(new.live),
            most("blood_kept"),
        ),
    ];
    let mut wrong = Vec::new();
    for (what, value, limit) in limits {
        let line = format!("{what}: {value}, at most {limit}");
        println!("{line}");
        if value > limit {
            wrong.push(line);
        }
    }
    if wrong.is_empty() {
        return;
    }
    std::fs::write(dir.join("FAILED"), wrong.join("\n") + "\n").expect("the directory");
    println!("what the old process has beyond the new one, by the place that allocated it:");
    for (place, more) in old.beyond(&new).into_iter().take(12) {
        println!("  {more:+} bytes: {place}");
    }
    exit(1);
}

/// Prints what a store did with the records of `profile`: a name and a number on each line. Leaves
/// its roots in `roots-0`, and those with a helper in `roots-1`. `compare.sh` does this for two
/// commits.
pub fn measure(args: &Args) {
    let dir = PathBuf::from(args.need("dir"));
    std::fs::create_dir(&dir).expect("a new directory");
    let until = (args.number("records", RECORDS)..)
        .find(|lsn| is_checkpoint(*lsn))
        .expect("one");
    for (helper, name) in [(0, "alone"), (1, "with a helper")] {
        let store = format!("store-{helper}");
        let mut run = Run::start_with(&dir, &store, &store, until, true, helper);
        run.wait();
        let report = run.report();
        let written = read_to_string(dir.join(format!("{store}.state/written")));
        let (tables, bytes) = tables_of_root(&dir.join(&store));
        let output = read_to_string(dir.join(format!("{store}.output"))).expect("its output");
        let roots: Vec<&str> = output.lines().filter(|l| l.starts_with("root ")).collect();
        std::fs::write(dir.join(format!("roots-{helper}")), roots.join("\n") + "\n")
            .expect("the directory");
        for (what, number) in [
            (
                "bytes written",
                written.expect("it was written").trim().to_string(),
            ),
            ("bytes allocated in Blood", report.allocated.to_string()),
            ("allocations in Blood", report.allocations.to_string()),
            ("tables of the last root", tables.to_string()),
            ("their bytes", bytes.to_string()),
        ] {
            println!("{what}, {name}\t{number}");
        }
    }
}

/// The tables that the last root needs, and their size. Others still wait to be deleted.
fn tables_of_root(store: &Path) -> (usize, u64) {
    let extra: HashSet<String> = files::not_needed(store)
        .iter()
        .map(|id| format!("{}.table", text_of(id)))
        .collect();
    let sizes: Vec<u64> = std::fs::read_dir(store)
        .expect("the store")
        .map(|entry| entry.expect("an entry"))
        .filter(|entry| {
            let name = entry.file_name().into_string().expect("our names");
            name.ends_with(".table") && !extra.contains(&name)
        })
        .map(|entry| entry.metadata().expect("a file").len())
        .collect();
    (sizes.len(), sizes.iter().sum())
}

/// From the middle of the run to its end. By the middle, the buffers have grown.
fn kept_for_each_cycle(rests: &str) -> u64 {
    let rows: Vec<Vec<u64>> = rests
        .lines()
        .map(|line| {
            line.split(',')
                .map(|n| n.parse().expect("a number"))
                .collect()
        })
        .collect();
    // The new process adds one row, with the last LSN again.
    let last = rows
        .iter()
        .position(|row| row[0] == rows[rows.len() - 1][0])
        .expect("itself");
    let (middle, last) = (&rows[last / 2], &rows[last]);
    assert!(last[1] > middle[1], "too few checkpoints");
    last[2].saturating_sub(middle[2]) / (last[1] - middle[1])
}

struct Run {
    child: std::process::Child,
    report: PathBuf,
}

impl Run {
    fn start(dir: &Path, store: &str, name: &str, until: u64, closes: bool) -> Run {
        Run::start_with(dir, store, name, until, closes, 1)
    }

    fn start_with(
        dir: &Path,
        store: &str,
        name: &str,
        until: u64,
        closes: bool,
        helper: u64,
    ) -> Run {
        let state = dir.join(format!("{store}.state"));
        std::fs::create_dir_all(&state).expect("the directory");
        let report = dir.join(format!("{name}.report"));
        // Blood writes its report to a file that is open already, but not to the standard three.
        let child = Command::new("sh")
            .args(["-c", "exec \"$@\" 3>\"$REPORT\"", "sh"])
            .arg(std::env::current_exe().expect("this program"))
            .args(["life", "name=a", "profile=1", "cache_mib=0", "seed=1"])
            .arg(format!("dir={}", dir.join(store).display()))
            .arg(format!("state={}", state.display()))
            .arg(format!("until={until}"))
            .arg(format!("close={}", u64::from(closes)))
            .arg(format!("helper={helper}"))
            .env("REPORT", &report)
            .env("BLOOD_PROFILE_STATS_FD", "3")
            .env("BLOOD_PROFILE_STATS_PPID", std::process::id().to_string())
            .env("BLOOD_PROFILE_HEAP_LIVE", "1")
            .stdin(Stdio::piped())
            .stdout(File::create(dir.join(format!("{name}.output"))).expect("a file"))
            .spawn()
            .expect("a process");
        Run { child, report }
    }

    fn wait(&mut self) {
        // Not before it is over: the end of its input would ask for an end.
        let input = self.child.stdin.take();
        let status = self.child.wait().expect("a child");
        drop(input);
        assert!(status.success(), "{status}: see {}", self.report.display());
    }

    fn report(&self) -> Report {
        Report::parse(&read_to_string(&self.report).expect("a report"))
    }
}

/// What Blood says about a process at its end.
#[derive(Debug, Default, PartialEq)]
struct Report {
    allocations: u64,
    allocated: u64,
    live: u64,
    /// The live bytes by the place that allocated them.
    places: BTreeMap<String, i64>,
}

impl Report {
    fn parse(text: &str) -> Report {
        let mut report = Report::default();
        let mut has_live = false;
        for line in text.lines() {
            let number = |word: &str| word.parse().expect("a number");
            match line.split('\t').collect::<Vec<_>>()[..] {
                ["blood.profile.stats.v1", count, bytes, ..] => {
                    (report.allocations, report.allocated) = (number(count), number(bytes));
                }
                ["live_total", _, bytes, ..] => {
                    has_live = true;
                    report.live = number(bytes);
                }
                ["live", _, bytes, _, function, place] => {
                    // A generic function has a hash after its name.
                    let function = function.split('#').next().expect("one part");
                    let place = format!("{function} at {place}");
                    let bytes = i64::try_from(number(bytes)).expect("not that many");
                    *report.places.entry(place).or_default() += bytes;
                }
                _ => {}
            }
        }
        let is_whole = report.allocated > 0 && has_live;
        assert!(
            is_whole,
            "no report: does this Blood still write one? {text:.300}"
        );
        report
    }

    /// Where this one has more live than `other`, the most first.
    fn beyond(&self, other: &Report) -> Vec<(&str, i64)> {
        let mut more: Vec<(&str, i64)> = self
            .places
            .iter()
            .map(|(place, bytes)| (&**place, bytes - other.places.get(place).unwrap_or(&0)))
            .filter(|(_, more)| *more > 0)
            .collect();
        more.sort_by_key(|(_, more)| -more);
        more
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_report_is_read_and_compared() {
        let old = "blood.profile.stats.v1\t7\t900\t3\nlive_total\t3\t60\t80\t0\nbase\t1\n\
            live\t1\t10\t1\tstd.f#ab\ta.blood:1\nlive\t1\t20\t1\tstd.f#cd\ta.blood:1\n\
            live\t1\t30\t1\tg\tb.blood:2\n";
        let new = "blood.profile.stats.v1\t7\t500\t3\nlive_total\t1\t35\t80\t0\n\
            live\t1\t35\t1\tg\tb.blood:2\n";
        let (old, new) = (Report::parse(old), Report::parse(new));
        assert_eq!((old.allocated, old.live, new.live), (900, 60, 35));
        assert_eq!(old.beyond(&new), [("std.f at a.blood:1", 30)]);
    }

    #[test]
    fn what_each_cycle_keeps_is_counted_from_the_middle() {
        // The first cycles fill buffers. The last row is from the new process.
        let rests = "10,1,5000\n20,2,9000\n30,3,9100\n40,5,9400\n40,0,70\n";
        assert_eq!(kept_for_each_cycle(rests), (9400 - 9000) / 3);
    }
}
