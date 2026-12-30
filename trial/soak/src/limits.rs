//! Judges a small soak by what replica `a` wrote about itself.
//!
//! These are counts and ratios, never seconds, which differ from one machine to the next. The
//! limits lie between what a good store shows and what the faults in `planted/` do.

use crate::model::is_checkpoint;
use std::path::Path;

/// The record after which the only long life of `a` ends. A new process is then compared with it.
pub const LIFE_ENDS: u64 = 420_000;
/// The soak ends here.
pub const RECORDS: u64 = 432_000;

const LIMITS: &str = include_str!("../limits.tsv");

/// The number that `limits.tsv` has for `name`.
pub fn most(name: &str) -> u64 {
    let mut rows = LIMITS.lines().filter_map(|line| line.split_once('\t'));
    let (_, number) = rows.find(|(n, _)| *n == name).expect("a limit");
    number.parse().expect("a number")
}

/// Records of `a` over which the mean checkpoint is taken.
pub const CHECKPOINTS: std::ops::Range<u64> = 50_000..115_000;
const MEMTABLE_BYTES: u64 = (32 << 20) / 64;

/// When a new process has read as much as an old one, in records after it began. The store has
/// hardly grown by then.
const SETTLED: std::ops::Range<u64> = 1500..8000;

/// The columns of `samples-a.csv` that matter here.
#[derive(Clone, Copy)]
struct Sample {
    process: u64,
    applied: u64,
    files: u64,
    held: u64,
    live: u64,
    heap: u64,
}

impl Sample {
    fn parse(line: &str) -> Sample {
        let row: Vec<u64> = line
            .split(',')
            .map(|n| n.parse().expect("a number"))
            .collect();
        Sample {
            process: row[1],
            applied: row[2],
            files: row[17],
            held: row[19],
            live: row[20],
            heap: row[21],
        }
    }
}

/// Everything that is over its limit, and a line for each number that was compared.
#[derive(Default)]
pub struct Verdict {
    pub wrong: Vec<String>,
    pub seen: Vec<String>,
}

impl Verdict {
    fn at_most(&mut self, what: &str, value: u64, most: u64) {
        let line = format!("{what}: {value}, at most {most}");
        if value > most {
            self.wrong.push(line.clone());
        }
        self.seen.push(line);
    }
}

pub fn judge(state: &Path) -> Verdict {
    let lines = |name: &str| std::fs::read_to_string(state.join(name)).expect("`a` wrote it");
    let samples: Vec<Sample> = lines("samples-a.csv").lines().map(Sample::parse).collect();
    let rows = |name: &str| -> Vec<Vec<u64>> {
        let row = |line: &str| {
            line.split(',')
                .map(|n| n.parse().expect("a number"))
                .collect()
        };
        lines(name).lines().map(row).collect()
    };
    let checkpoints: Vec<(u64, u64)> = rows("checkpoints-a").iter().map(|r| (r[0], r[2])).collect();
    let mut verdict = judge_these(&samples, &checkpoints);
    match &rows("audit-a")[..] {
        [audit] => {
            // Exact, unlike the ratio of files: it names what is lost, however little that is.
            verdict.at_most("tables on disk that no root has", audit[1], most("orphans"));
            verdict.at_most(
                "open tables that are deleted",
                audit[2],
                most("open_deleted"),
            );
            verdict.at_most(
                "open tables when nobody reads",
                audit[3],
                most("open_tables"),
            );
        }
        all => verdict
            .wrong
            .push(format!("{} audits of `a`, not one", all.len())),
    }
    verdict
}

/// What an old process has beside a new one with the same data, in thousandths. Every open deletes
/// the files that nothing needs, so the new one has none.
fn compare(verdict: &mut Verdict, samples: &[Sample]) {
    let mut lives = samples.chunk_by(|x, y| x.process == y.process);
    let (Some(old), Some(new)) = (lives.next(), lives.next()) else {
        verdict.wrong.push("`a` has no two processes".into());
        return;
    };
    // The last ones that show a store at work.
    let last = &old[old.len().saturating_sub(6)..];
    let ended = last.last().expect("chunks have one").applied;
    let began = new.first().expect("chunks have one").applied;
    let settled: Vec<Sample> = new
        .iter()
        .filter(|s| SETTLED.contains(&(s.applied - began)))
        .copied()
        .collect();
    if ended < LIFE_ENDS || settled.is_empty() {
        let what = format!("`a` has no samples before and after record {LIFE_ENDS}");
        verdict.wrong.push(what);
        return;
    }
    let share = |of: fn(&Sample) -> u64| middle(last, of) * 1000 / middle(&settled, of).max(1);
    let name = |what: &str| format!("{what} at record {ended}, thousandths of a new process's");
    verdict.at_most(&name("files"), share(|s| s.files), most("files"));
    verdict.at_most(&name("heap"), share(|s| s.heap), most("heap"));
    // Each thread holds a few slabs, however little is live in them. More than that is there only
    // because small blocks live long, and then it grows for as long as a process lives.
    let (held, live) = (middle(last, |s| s.held), middle(last, |s| s.live));
    if held == 0 {
        let what = "found no slabs: does `gauge` know this Blood?";
        verdict.wrong.push(what.into());
    }
    let what = format!("KiB that slabs hold at record {ended}, with {live} live");
    verdict.at_most(&what, held, most("slabs"));
}

fn judge_these(samples: &[Sample], checkpoints: &[(u64, u64)]) -> Verdict {
    let mut verdict = Verdict::default();
    compare(&mut verdict, samples);
    let expected = CHECKPOINTS.filter(|lsn| is_checkpoint(*lsn)).count();
    let written: Vec<u64> = checkpoints
        .iter()
        .filter(|(lsn, _)| CHECKPOINTS.contains(lsn))
        .map(|(_, bytes)| *bytes)
        .collect();
    if written.len() != expected || expected == 0 {
        let found = written.len();
        verdict
            .wrong
            .push(format!("{found} checkpoints were measured, not {expected}"));
        return verdict;
    }
    let mean = written.iter().sum::<u64>() / expected as u64;
    // It grows if less is done ahead, or if there is more to do.
    let what = "bytes that a checkpoint writes, in thousandths of a memtable";
    verdict.at_most(what, mean * 1000 / MEMTABLE_BYTES, most("checkpoint"));
    verdict
}

/// The median. One sample may fall on a moment when a snapshot holds many files.
fn middle(samples: &[Sample], of: fn(&Sample) -> u64) -> u64 {
    let mut values: Vec<u64> = samples.iter().map(of).collect();
    values.sort_unstable();
    values[values.len() / 2]
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A soak in which all that an old process has over a new one is `extra` thousandths.
    fn soak(extra: u64, held: u64, written: u64) -> Verdict {
        let mut samples = Vec::new();
        for (process, range) in [(1, 0..LIFE_ENDS), (2, LIFE_ENDS..RECORDS)] {
            for applied in (range.start + 500..=range.end).step_by(500) {
                let is_old = applied == range.end || applied + 5000 > range.end;
                let more = if is_old { 1000 + extra } else { 1000 };
                samples.push(Sample {
                    process,
                    applied,
                    files: 10 * more,
                    held,
                    live: 100,
                    heap: 100 * more,
                });
            }
        }
        let checkpoints: Vec<(u64, u64)> = (1..RECORDS)
            .filter(|lsn| is_checkpoint(*lsn))
            .map(|lsn| (lsn, written))
            .collect();
        judge_these(&samples, &checkpoints)
    }

    #[test]
    fn each_limit_holds_and_can_be_broken() {
        let usual = 6 * MEMTABLE_BYTES;
        assert_eq!(soak(10, 700, usual).wrong, Vec::<String>::new());
        assert_eq!(soak(10, 700, usual).seen.len(), 4);
        // Files, and then the heap too.
        assert_eq!(soak(30, 700, usual).wrong.len(), 1);
        assert_eq!(soak(60, 700, usual).wrong.len(), 2);
        assert_eq!(soak(10, most("slabs") + 1, usual).wrong.len(), 1);
        assert_eq!(soak(10, 700, 8 * MEMTABLE_BYTES).wrong.len(), 1);
        // Nothing to judge is no success.
        assert_eq!(judge_these(&[], &[]).wrong.len(), 2);
    }
}
