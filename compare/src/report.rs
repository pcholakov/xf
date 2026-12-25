//! Times, and what Linux counts for this process.

use std::fs;
use std::path::Path;
use std::time::Duration;

use crate::engine::Failure;

/// Durations in buckets that are at most 1/32 wide, so that a long run needs little memory.
#[derive(Clone)]
pub struct Times {
    counts: Vec<u64>,
    pub count: u64,
    pub total: Duration,
    pub worst: Duration,
}

const PER_DOUBLING: u64 = 32;

impl Default for Times {
    fn default() -> Times {
        let counts = vec![0; (64 * PER_DOUBLING) as usize];
        Times {
            counts,
            count: 0,
            total: Duration::ZERO,
            worst: Duration::ZERO,
        }
    }
}

impl Times {
    pub fn add(&mut self, time: Duration) {
        let ns = time.as_nanos() as u64;
        self.counts[bucket(ns)] += 1;
        self.count += 1;
        self.total += time;
        self.worst = self.worst.max(time);
    }

    pub fn join(&mut self, other: &Times) {
        self.counts
            .iter_mut()
            .zip(&other.counts)
            .for_each(|(a, b)| *a += b);
        self.count += other.count;
        self.total += other.total;
        self.worst = self.worst.max(other.worst);
    }

    /// A time that `part` in 10,000 do not exceed.
    pub fn within(&self, part: u64) -> Duration {
        let mut left = (self.count * part).div_ceil(10_000);
        for (bucket, count) in self.counts.iter().enumerate() {
            if left <= *count {
                return Duration::from_nanos(highest(bucket as u64)).min(self.worst);
            }
            left -= count;
        }
        self.worst
    }

    pub const HEADER: &str = "\
| microseconds | count | mean | half within | 90% | 99% | 99.9% | 99.99% | worst |
|---|---|---|---|---|---|---|---|---|";

    pub fn row(&self, name: &str) -> String {
        let us = |time: Duration| format!("{:.1}", time.as_nanos() as f64 / 1000.0);
        let mean = us(self.total.div_f64(self.count.max(1) as f64));
        let within = [5000, 9000, 9900, 9990, 9999].map(|part| us(self.within(part)));
        let (count, worst) = (self.count, us(self.worst));
        format!(
            "| {name} | {count} | {mean} | {} | {worst} |",
            within.join(" | ")
        )
    }
}

fn bucket(ns: u64) -> usize {
    if ns < PER_DOUBLING {
        return ns as usize;
    }
    let shift = ns.ilog2() - PER_DOUBLING.ilog2();
    (u64::from(shift) * PER_DOUBLING + (ns >> shift)) as usize
}

/// The longest time that goes into a bucket, in nanoseconds.
fn highest(bucket: u64) -> u64 {
    if bucket < PER_DOUBLING {
        return bucket;
    }
    let shift = bucket / PER_DOUBLING - 1;
    ((bucket % PER_DOUBLING + PER_DOUBLING + 1) << shift) - 1
}

/// What this process has used since it started.
#[derive(Clone, Copy, Default)]
pub struct Usage {
    /// Bytes that it asked Linux to write.
    pub asked: u64,
    /// Bytes that Linux sent to a disk for it, or will send.
    pub written: u64,
    pub read: u64,
    pub cpu: Duration,
}

impl Usage {
    pub fn now() -> Result<Usage, Failure> {
        let io = fs::read_to_string("/proc/self/io")?;
        let stat = fs::read_to_string("/proc/self/stat")?;
        // The name of the program comes before the last parenthesis, and may have spaces in it.
        let after_name = stat.rsplit(')').next().unwrap_or_default();
        let ticks = after_name.split_whitespace().skip(11).take(2);
        let ticks: u64 = ticks.filter_map(|n| n.parse::<u64>().ok()).sum();
        Ok(Usage {
            asked: field(&io, "wchar:")?,
            written: field(&io, "write_bytes:")?,
            read: field(&io, "read_bytes:")?,
            cpu: Duration::from_millis(ticks * 10),
        })
    }

    pub fn since(&self, start: &Usage) -> Usage {
        Usage {
            asked: self.asked - start.asked,
            written: self.written - start.written,
            read: self.read - start.read,
            cpu: self.cpu.saturating_sub(start.cpu),
        }
    }
}

fn field(text: &str, name: &str) -> Result<u64, Failure> {
    let line = text.lines().find(|line| line.starts_with(name));
    let value = line.and_then(|line| line.split_whitespace().nth(1));
    Ok(value.ok_or("odd /proc file")?.parse()?)
}

pub fn memory_max() -> Result<u64, Failure> {
    Ok(field(&fs::read_to_string("/proc/self/status")?, "VmHWM:")? * 1024)
}

/// Bytes of the files under `dir`.
pub fn files(dir: &Path) -> Result<(u64, u64), Failure> {
    let (mut count, mut bytes) = (0, 0);
    for entry in fs::read_dir(dir)? {
        let path = entry?.path();
        // Either engine may delete a file meanwhile.
        match fs::metadata(&path) {
            Ok(metadata) if metadata.is_dir() => {
                let inside = files(&path)?;
                (count, bytes) = (count + inside.0, bytes + inside.1);
            }
            Ok(metadata) => (count, bytes) = (count + 1, bytes + metadata.len()),
            Err(_) => {}
        }
    }
    Ok((count, bytes))
}
