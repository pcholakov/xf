//! Runs what a Restate partition does against `xf` or against RocksDB, and prints what it took.
//!
//! First it fills the store until as many finished requests are retained as asked for. Then it
//! measures a number of records in that steady state, where each finished request removes an old
//! one. Both engines get the same stream, and the last lines tell whether they read the same.

mod engine;
mod gauge;
mod group;
mod reads;
mod report;
mod rocks;
mod script;
mod steps;
#[cfg(test)]
mod tests;
mod workload;
mod xf;

use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Barrier};
use std::time::{Duration, Instant};
use std::{env, fs, process, thread};

use engine::{Digest, Engine, Failure};
use report::{Times, Usage, files, memory_max};
use script::Kind;
use workload::{Record, Shape, Workload};

const USAGE: &str = "\
usage: xf-compare xf|group|rocksdb|steps|reads DIR [NAME=VALUE]...

`group` is `xf` with a store for each tenant. With `steps`, DIR gets a file of records for each
partition, which trial/ can apply. `reads` repeats the reads that end a request's retention, for
`records` requests, on what a run of `xf` with the same settings and records=`filled` left in DIR.

Otherwise DIR must not exist, and belongs on the disk to measure.

  records=1000000      records to measure, in each partition
  batch=2              records in a transaction, at most
  rate=0               records that arrive in a second, in each partition; 0 is as fast as it goes
  partitions=1         each has a thread of its own
  stagger=0            records over which partitions spread the end of their filling, so that
                       they do not all flush, or end their cycles, at once
  retained=20000       finished requests to keep, in each partition; each takes about 10 KiB
  active=64            requests in progress at once
  objects=100000       virtual objects, with 1 KiB of state each
  random=50            percentage of each value that is random, and so does not compress
  tenants=1            stores to spread objects over, and one more for the partition's rows (group)
  skew=0               percentage of objects that the first tenant has; 0 is an even share (group)
  burst=0              percentage of requests that are for the first tenant once the store is full;
                       its store's limits do not know (needs an even share)
  table_kib=256        smallest target for a table in a store with a small share (group)
  scaled=1             0 gives each store all limits of the preset, not a share of them (group)
  indexes=1            0 leaves out secondary indexes, and with them all merges
  compression=1        0 turns it off (rocksdb)
  split=0              1 gives each partition a database of its own, not a column family; 2 also
                       starts only as many background threads as Restate then does (rocksdb)
  files=64             the files that each store keeps open between reads (xf)
  helper=0             1 gives each store a thread that writes its tables (xf)
  stagger_cycles=0     1 creates partition i with Config::staggered(i, partitions) so cycles do
                       not flush in lockstep (xf)
  shared=0             1 lets stores share memory for memtables instead of reserving it (xf, group)
  checkpoint=0         records from one that asks for a checkpoint to the next; 0 asks for none (xf)
  memory=0             MiB for memtables and cache together; 0 is the default of each engine
  timeline=            a file for what happened in each second
  statistics=          a file for what RocksDB counted (rocksdb)
  together=0           1 starts all scans of a record before it reads anything (reads)
  filled=0             records that the run measured which made the store (reads)
  summary=             a file for the figures of the steady phase that ledger.sh keeps
  perf=                the named pipe of `perf stat --control`, to count in the steady phase only";

struct Options {
    engine: String,
    dir: PathBuf,
    records: u64,
    batch: usize,
    rate: u64,
    partitions: usize,
    stagger: u64,
    shape: Shape,
    skew: u64,
    is_scaled: bool,
    table_kib: u64,
    has_indexes: bool,
    is_compressed: bool,
    layout: rocks::Layout,
    open_files_max: u64,
    has_helper: bool,
    stagger_cycles: bool,
    is_shared: bool,
    checkpoint: u64,
    filled: u64,
    is_together: bool,
    memory_mib: usize,
    timeline: Option<PathBuf>,
    statistics: Option<PathBuf>,
    summary: Option<PathBuf>,
    perf: Option<PathBuf>,
}

fn options(args: &[String]) -> Option<Options> {
    let [engine, dir, settings @ ..] = args else {
        return None;
    };
    let mut o = Options {
        engine: engine.clone(),
        dir: dir.into(),
        records: 1_000_000,
        batch: 2,
        rate: 0,
        partitions: 1,
        stagger: 0,
        shape: Shape {
            active: 64,
            retained: 20_000,
            objects: 100_000,
            random: 50,
            tenants: 1,
            burst: 0,
        },
        skew: 0,
        is_scaled: true,
        table_kib: 256,
        has_indexes: true,
        is_compressed: true,
        layout: rocks::Layout::Shared,
        open_files_max: 64,
        has_helper: false,
        stagger_cycles: false,
        is_shared: false,
        checkpoint: 0,
        filled: 0,
        is_together: false,
        memory_mib: 0,
        timeline: None,
        statistics: None,
        summary: None,
        perf: None,
    };
    for setting in settings {
        let (name, value) = setting.split_once('=')?;
        let number = || value.parse::<u64>().ok();
        match name {
            "records" => o.records = number()?,
            "batch" => o.batch = number().filter(|n| *n > 0)? as usize,
            "rate" => o.rate = number()?,
            "partitions" => o.partitions = number().filter(|n| *n > 0)? as usize,
            "stagger" => o.stagger = number()?,
            "retained" => o.shape.retained = number()? as usize,
            "active" => o.shape.active = number().filter(|n| *n > 0)? as usize,
            "objects" => o.shape.objects = number()?,
            "tenants" => o.shape.tenants = number().filter(|n| *n > 0)?,
            "skew" => o.skew = number().filter(|n| *n < 100)?,
            "random" => o.shape.random = number().filter(|n| *n <= 100)? as usize,
            "burst" => o.shape.burst = number().filter(|n| *n <= 100)?,
            "table_kib" => o.table_kib = number().filter(|n| *n > 0 && *n <= 8192)?,
            "scaled" => o.is_scaled = number()? != 0,
            "indexes" => o.has_indexes = number()? != 0,
            "compression" => o.is_compressed = number()? != 0,
            "split" => {
                o.layout = match number()? {
                    0 => rocks::Layout::Shared,
                    1 => rocks::Layout::Split,
                    2 => rocks::Layout::SplitWithFewThreads,
                    _ => return None,
                }
            }
            "files" => o.open_files_max = number()?,
            "helper" => o.has_helper = number()? != 0,
            "stagger_cycles" => o.stagger_cycles = number()? != 0,
            "shared" => o.is_shared = number()? != 0,
            "checkpoint" => o.checkpoint = number()?,
            "together" => o.is_together = number()? != 0,
            "filled" => o.filled = number()?,
            "memory" => o.memory_mib = number()? as usize,
            "timeline" => o.timeline = Some(value.into()),
            "statistics" => o.statistics = Some(value.into()),
            "summary" => o.summary = Some(value.into()),
            "perf" => o.perf = Some(value.into()),
            _ => return None,
        }
    }
    matches!(
        engine.as_str(),
        "xf" | "group" | "rocksdb" | "steps" | "reads"
    )
    .then_some(o)
}

/// Records in a transaction while a store is filled.
const FILL_BATCH: usize = 128;

/// What the timeline needs to know while partitions run.
#[derive(Default)]
struct Live {
    is_measuring: AtomicBool,
    is_done: AtomicBool,
    records: AtomicU64,
    received: AtomicU64,
    /// The longest transaction since the timeline last looked, in nanoseconds.
    worst: AtomicU64,
}

/// What a partition saw in one phase.
#[derive(Default)]
struct Tally {
    transactions: Times,
    begins: Times,
    found: Times,
    missing: Times,
    scans: Times,
    /// Putting the writes of a record into the buffer.
    writes: Times,
    commits: Times,
    /// From when a record arrived until it was committed. Only with a rate.
    waits: Times,
    in_engine: Vec<(&'static str, Times)>,
    /// When the slowest transactions ended, and how long they took.
    slowest: Vec<(Duration, Duration)>,
    received: u64,
    read: Digest,
}

const SLOWEST: usize = 10;

impl Tally {
    fn rows(&self) -> Vec<(&'static str, &Times)> {
        let mut rows = vec![
            ("transaction", &self.transactions),
            ("begin", &self.begins),
            ("`get` that finds a value", &self.found),
            ("`get` that finds none", &self.missing),
            ("scan of a prefix", &self.scans),
            ("buffer the writes of a record", &self.writes),
            ("commit", &self.commits),
        ];
        rows.extend(self.in_engine.iter().map(|(name, times)| (*name, times)));
        rows.push(("record, from arrival to commit", &self.waits));
        rows.retain(|(_, times)| times.count > 0);
        rows
    }

    fn join(&mut self, other: Tally) {
        self.transactions.join(&other.transactions);
        self.begins.join(&other.begins);
        self.found.join(&other.found);
        self.missing.join(&other.missing);
        self.scans.join(&other.scans);
        self.writes.join(&other.writes);
        self.commits.join(&other.commits);
        self.waits.join(&other.waits);
        for (name, times) in other.in_engine {
            match self.in_engine.iter_mut().find(|(known, _)| *known == name) {
                Some((_, known)) => known.join(&times),
                None => self.in_engine.push((name, times)),
            }
        }
        self.slowest.extend(other.slowest);
        self.slowest.sort_by_key(|slow| std::cmp::Reverse(slow.1));
        self.slowest.truncate(SLOWEST);
        self.received += other.received;
        // Partitions are joined in order.
        self.read.hash = self.read.hash.rotate_left(1) ^ other.read.hash;
        self.read.found += other.read.found;
        self.read.missing += other.read.missing;
    }
}

struct Partition<E> {
    engine: E,
    workload: Workload,
    records: Vec<Record>,
    /// How many it runs once the store is full and has settled.
    head_start: u64,
    live: Arc<Live>,
}

impl<E: Engine> Partition<E> {
    /// Runs one transaction over the next `count` records. `started` is when the phase did.
    fn transaction(
        &mut self,
        count: usize,
        started: Instant,
        tally: &mut Tally,
    ) -> Result<(), Failure> {
        self.records
            .resize_with(count.max(self.records.len()), Record::default);
        let records = &mut self.records[..count];
        records
            .iter_mut()
            .for_each(|record| self.workload.next(record));

        let beginning = Instant::now();
        self.engine.begin()?;
        let mut last = Instant::now();
        tally.begins.add(last - beginning);
        let mut lap = |times: &mut Times| {
            let now = Instant::now();
            times.add(now - last);
            last = now;
        };
        for record in &*records {
            for action in &record.actions {
                let key = record.key(action);
                let object = action.is_of_object.then_some(record.object);
                self.engine.turn_to(object);
                match action.kind {
                    Kind::Get => {
                        let missing = tally.read.missing;
                        self.engine.get(key, &mut tally.read)?;
                        let is_found = tally.read.missing == missing;
                        lap(if is_found {
                            &mut tally.found
                        } else {
                            &mut tally.missing
                        });
                    }
                    Kind::Scan => {
                        self.engine.scan(key, &mut tally.read)?;
                        lap(&mut tally.scans);
                    }
                    // The script has the reads of a record before its writes.
                    kind => self.engine.write(kind, key, record.value(action)),
                }
            }
            self.engine.end_record();
            lap(&mut tally.writes);
        }
        self.engine.commit()?;
        lap(&mut tally.commits);
        let took = last - beginning;

        tally.transactions.add(took);
        if tally.slowest.len() < SLOWEST || tally.slowest.iter().any(|slow| slow.1 < took) {
            tally.slowest.push((last - started, took));
            tally.slowest.sort_by_key(|slow| std::cmp::Reverse(slow.1));
            tally.slowest.truncate(SLOWEST);
        }
        let received: u64 = records.iter().map(Record::written).sum();
        tally.received += received;
        self.live.received.fetch_add(received, Ordering::Relaxed);
        self.live.records.fetch_add(count as u64, Ordering::Relaxed);
        self.live
            .worst
            .fetch_max(took.as_nanos() as u64, Ordering::Relaxed);
        Ok(())
    }

    fn fill(&mut self) -> Result<Tally, Failure> {
        let mut tally = Tally::default();
        let started = Instant::now();
        while !self.workload.is_full() {
            self.transaction(FILL_BATCH, started, &mut tally)?;
        }
        self.engine.settle()?;
        for _ in 0..self.head_start / FILL_BATCH as u64 {
            self.transaction(FILL_BATCH, started, &mut tally)?;
        }
        tally.in_engine = self.engine.take_times();
        Ok(tally)
    }

    fn measure(&mut self, records: u64, batch: usize, rate: u64) -> Result<Tally, Failure> {
        let mut tally = Tally::default();
        let started = Instant::now();
        let mut done = 0;
        while done < records {
            let most = (records - done).min(batch as u64);
            let count = if rate == 0 {
                most
            } else {
                arrived(started, done, rate).min(most)
            };
            self.transaction(count as usize, started, &mut tally)?;
            if rate > 0 {
                let now = started.elapsed();
                for record in done..done + count {
                    tally.waits.add(now.saturating_sub(arrival(record, rate)));
                }
            }
            done += count;
        }
        tally.in_engine = self.engine.take_times();
        Ok(tally)
    }

    /// Reads everything that is in the store.
    fn contents(&mut self) -> Result<Digest, Failure> {
        let mut contents = Digest::default();
        self.engine.begin()?;
        self.engine.scan(&[], &mut contents)?;
        Ok(contents)
    }
}

/// When a record arrives, after the start.
fn arrival(record: u64, rate: u64) -> Duration {
    Duration::from_nanos((u128::from(record) * 1_000_000_000 / u128::from(rate)) as u64)
}

/// How many records after the first `done` have arrived. Waits until there is one.
fn arrived(started: Instant, done: u64, rate: u64) -> u64 {
    let due = arrival(done, rate);
    if let Some(early) = due.checked_sub(started.elapsed()) {
        thread::sleep(early);
    }
    let so_far = started.elapsed().as_nanos() * u128::from(rate) / 1_000_000_000;
    (so_far as u64 + 1).saturating_sub(done).max(1)
}

/// What all partitions saw in one phase, and what the process used meanwhile.
struct Phase {
    took: Duration,
    usage: Usage,
    tally: Tally,
}

struct Outcome {
    fill: Phase,
    steady: Phase,
    /// From the last commit until the engine had nothing left to do.
    settling: Duration,
    settled: Usage,
    contents: Digest,
}

fn mib(bytes: u64) -> String {
    format!("{:.0} MiB", bytes as f64 / f64::from(1 << 20))
}

/// Runs every partition through all phases, side by side.
fn run<E: Engine + Send>(
    o: &Options,
    engines: Vec<E>,
    live: &Arc<Live>,
) -> Result<Outcome, Failure> {
    let partitions = engines
        .into_iter()
        .enumerate()
        .map(|(i, engine)| Partition {
            engine,
            workload: Workload::new(script::session(o.has_indexes), o.shape, i as u64),
            records: Vec::new(),
            head_start: o.stagger * i as u64 / o.partitions as u64,
            live: live.clone(),
        });
    let mut partitions: Vec<_> = partitions.collect();

    let fill = phase(&mut partitions, Partition::fill)?;
    // For a script that limits the memory only from here on.
    eprintln!("filled");
    live.is_measuring.store(true, Ordering::Relaxed);
    for partition in &mut partitions {
        partition.workload.burst();
    }
    tell_perf(o, "enable")?;
    let steady = phase(&mut partitions, |p| p.measure(o.records, o.batch, o.rate))?;
    tell_perf(o, "disable")?;
    live.is_done.store(true, Ordering::Relaxed);

    let (settling, before) = (Instant::now(), Usage::now()?);
    for partition in &mut partitions {
        partition.engine.settle()?;
    }
    let (settling, settled) = (settling.elapsed(), Usage::now()?.since(&before));
    let mut contents = Digest::default();
    for partition in &mut partitions {
        let own = partition.contents()?;
        contents.hash = contents.hash.rotate_left(1) ^ own.hash;
        contents.found += own.found;
    }
    Ok(Outcome {
        fill,
        steady,
        settling,
        settled,
        contents,
    })
}

/// Starts or stops the counters of `perf stat`, if it runs this program.
fn tell_perf(o: &Options, command: &str) -> Result<(), Failure> {
    if let Some(path) = &o.perf {
        fs::write(path, format!("{command}\n"))?;
        // It answers on another pipe, but that would need a second setting. It looks at this one
        // many times a second.
        thread::sleep(Duration::from_millis(100));
    }
    Ok(())
}

fn phase<E: Engine + Send>(
    partitions: &mut [Partition<E>],
    work: impl Fn(&mut Partition<E>) -> Result<Tally, Failure> + Sync,
) -> Result<Phase, Failure> {
    let start = Barrier::new(partitions.len());
    let (before, started) = (Usage::now()?, Instant::now());
    let run = |partition: &mut Partition<E>| {
        start.wait();
        work(partition)
    };
    let run = &run;
    let tallies: Vec<Result<Tally, Failure>> = thread::scope(|scope| {
        let threads: Vec<_> = partitions
            .iter_mut()
            .map(|p| scope.spawn(move || run(p)))
            .collect();
        threads
            .into_iter()
            .map(|t| t.join().expect("no panic in a partition"))
            .collect()
    });
    let took = started.elapsed();
    let mut tally = Tally::default();
    for partition in tallies {
        tally.join(partition?);
    }
    Ok(Phase {
        took,
        usage: Usage::now()?.since(&before),
        tally,
    })
}

/// Writes a line of comma-separated values every second, until `live` is done. A second that is not
/// wholly in one phase is `mixed`.
fn timeline(path: &Path, dir: &Path, live: &Live) -> Result<(), Failure> {
    let mut text =
        "second,phase,records,received,worst_us,asked,written,read,cpu_ms,files\n".to_owned();
    let started = Instant::now();
    let (mut last, mut records, mut received) = (Usage::now()?, 0, 0);
    let mut was_measuring = false;
    for second in 1.. {
        let next = Duration::from_secs(second);
        thread::sleep(next.saturating_sub(started.elapsed()));
        let is_done = live.is_done.load(Ordering::Relaxed);
        let is_measuring = live.is_measuring.load(Ordering::Relaxed);
        let phase = match (was_measuring, is_measuring, is_done) {
            (false, false, false) => "fill",
            (true, true, false) => "steady",
            _ => "mixed",
        };
        was_measuring = is_measuring;
        let now = Usage::now()?;
        let used = now.since(&last);
        let (all, bytes) = (&live.records, &live.received);
        let (all, bytes) = (all.load(Ordering::Relaxed), bytes.load(Ordering::Relaxed));
        let worst = live.worst.swap(0, Ordering::Relaxed) / 1000;
        writeln!(
            text,
            "{second},{phase},{},{},{worst},{},{},{},{},{}",
            all - records,
            bytes - received,
            used.asked,
            used.written,
            used.read,
            used.cpu.as_millis(),
            files(dir)?.1
        )?;
        (last, records, received) = (now, all, bytes);
        if is_done {
            break;
        }
    }
    Ok(fs::write(path, text)?)
}

fn print(o: &Options, outcome: &Outcome) -> Result<(), Failure> {
    let Outcome {
        fill,
        steady,
        settling,
        settled,
        contents,
    } = outcome;
    println!("{}\n", env::args().skip(1).collect::<Vec<_>>().join(" "));
    println!("{}", Times::HEADER);
    for (name, times) in steady.tally.rows() {
        println!("{}", times.row(name));
    }
    let filling = &fill.tally.transactions;
    println!("{}", filling.row("transaction of 128, while filling"));

    let slowest: Vec<String> = steady
        .tally
        .slowest
        .iter()
        .take(SLOWEST)
        .map(|(at, took)| {
            format!(
                "{:.1} at {:.1}",
                took.as_secs_f64() * 1000.0,
                at.as_secs_f64()
            )
        })
        .collect();
    println!(
        "\nSlowest transactions, in milliseconds, and the second they ended at: {}.",
        slowest.join(", ")
    );

    let records = o.records * o.partitions as u64;
    let busy = steady.tally.transactions.total.as_secs_f64() / o.partitions as f64;
    let share = |used: u64| used as f64 / steady.tally.received as f64;
    println!("\n| | fill | steady |\n|---|---|---|");
    let row = |name: &str, of: &dyn Fn(&Phase) -> String| {
        println!("| {name} | {} | {} |", of(fill), of(steady));
    };
    row("seconds", &|p| format!("{:.1}", p.took.as_secs_f64()));
    row("received, keys and values", &|p| mib(p.tally.received));
    row("written, as the program asked", &|p| mib(p.usage.asked));
    row("written, as Linux sent to the disk", &|p| {
        mib(p.usage.written)
    });
    row("read from the disk", &|p| mib(p.usage.read));
    row("CPU seconds, all threads", &|p| {
        format!("{:.1}", p.usage.cpu.as_secs_f64())
    });
    row("slowest transaction, milliseconds", &|p| {
        format!("{:.1}", p.tally.transactions.worst.as_secs_f64() * 1000.0)
    });

    println!("\n| steady | |\n|---|---|");
    println!(
        "| records a second, elapsed | {:.0} |",
        records as f64 / steady.took.as_secs_f64()
    );
    println!(
        "| records a second, in the engine | {:.0} |",
        records as f64 / busy
    );
    println!(
        "| bytes in a record | {} |",
        steady.tally.received / records
    );
    println!(
        "| seconds to settle afterwards | {:.1} |",
        settling.as_secs_f64()
    );
    let written = steady.usage.written + settled.written;
    println!(
        "| CPU seconds to settle | {:.1} |",
        settled.cpu.as_secs_f64()
    );
    println!(
        "| written for each byte received, settled | {:.2} |",
        share(written)
    );
    let (count, bytes) = files(&o.dir)?;
    println!("| files at the end | {count}, {} |", mib(bytes));
    println!("| memory at most | {} |", mib(memory_max()?));
    println!(
        "| calls of merge operators | {} |",
        gauge::CALLS.load(Ordering::Relaxed)
    );
    let read = steady.tally.read;
    println!(
        "| read | {} found, {} missing, digest {:016x} |",
        read.found, read.missing, read.hash
    );
    println!(
        "| contents | {} pairs, digest {:016x} |",
        contents.found, contents.hash
    );
    Ok(())
}

/// Writes what `ledger.sh` keeps of a run, one figure on each line.
fn summarize(o: &Options, outcome: &Outcome, path: &Path) -> Result<(), Failure> {
    let steady = &outcome.steady;
    let ms = |part| steady.tally.transactions.within(part).as_secs_f64() * 1000.0;
    let mut text = String::new();
    writeln!(text, "records {}", o.records * o.partitions as u64)?;
    writeln!(text, "read_bytes {}", steady.usage.read)?;
    writeln!(text, "written_bytes {}", steady.usage.written)?;
    writeln!(text, "p99_ms {:.3}", ms(9900))?;
    writeln!(text, "p999_ms {:.3}", ms(9990))?;
    writeln!(text, "memory_bytes {}", memory_max()?)?;
    writeln!(text, "file_bytes {}", files(&o.dir)?.1)?;
    writeln!(text, "contents {:016x}", outcome.contents.hash)?;
    Ok(fs::write(path, text)?)
}

fn reads(o: &Options) -> Result<(), Failure> {
    let mut workload = Workload::new(script::session(o.has_indexes), o.shape, 0);
    let mut record = Record::default();
    // As `Partition::fill` does it.
    while !workload.is_full() {
        (0..FILL_BATCH).for_each(|_| workload.next(&mut record));
    }
    (0..o.filled).for_each(|_| workload.next(&mut record));
    let options = ::xf::LocalOptions {
        snapshot_disk_bytes_max: 32 << 30,
        snapshot_memory_bytes_max: 256 << 20,
        cache_bytes_max: (if o.memory_mib == 0 {
            64
        } else {
            o.memory_mib as u64
        }) << 20,
        open_files_max: o.open_files_max,
    };
    reads::run(
        &o.dir.join("0"),
        options,
        &workload,
        o.records,
        o.is_together,
    )
}

fn compare(o: &Options) -> Result<(), Failure> {
    const MIB: usize = 1 << 20;
    if o.engine == "reads" {
        return reads(o);
    }
    let live = Arc::new(Live::default());
    if fs::exists(&o.dir)? {
        return Err(format!("{} exists", o.dir.display()).into());
    }
    fs::create_dir(&o.dir)?;
    let watching = o.timeline.clone().map(|path| {
        let (live, dir) = (live.clone(), o.dir.clone());
        thread::spawn(move || timeline(&path, &dir, &live))
    });
    let outcome = if o.engine == "xf" {
        // The memtable's limit is in the preset, and there can be two of them.
        let cache = if o.memory_mib == 0 {
            64
        } else {
            o.memory_mib.saturating_sub(64).max(1)
        };
        let options = xf::options(o.open_files_max);
        let configs: Vec<xf::Config> = (0..o.partitions)
            .map(|i| {
                if o.stagger_cycles {
                    xf::CONFIG
                        .staggered(i as u64, o.partitions as u64)
                        .map_err(xf::failure)
                } else {
                    Ok(xf::CONFIG)
                }
            })
            .collect::<Result<_, _>>()?;
        let env = xf::env_for(
            configs.iter().copied().map(|config| (config, options)),
            (cache * MIB * o.partitions) as u64,
            o.is_shared,
        )?;
        let store = |(i, config)| {
            let dir = o.dir.join(format!("{i}"));
            xf::Xf::create(&env, &dir, config, options, o.has_helper, o.checkpoint)
        };
        let engines: Result<Vec<_>, _> = configs.into_iter().enumerate().map(store).collect();
        run(o, engines?, &live)?
    } else if o.engine == "group" {
        let settings = group::Settings {
            tenants: o.shape.tenants,
            skew: o.skew,
            is_scaled: o.is_scaled,
            table_bytes_min: o.table_kib << 10,
        };
        let options = xf::options(group::OPEN_FILES_MAX);
        let env = xf::env_for(
            (0..o.partitions)
                .flat_map(|_| settings.configs())
                .map(|config| (config, options)),
            (64 * MIB * o.partitions) as u64,
            o.is_shared,
        )?;
        let group = |i| group::Group::create(&env, &o.dir.join(format!("{i}")), settings);
        let engines: Result<Vec<_>, _> = (0..o.partitions).map(group).collect();
        run(o, engines?, &live)?
    } else if o.engine == "steps" {
        let steps = |i| steps::Steps::create(&o.dir.join(format!("{i}.steps")));
        let engines: Result<Vec<_>, _> = (0..o.partitions).map(steps).collect();
        run(o, engines?, &live)?
    } else {
        // By default, the share that these partitions have of a node's 2 GiB for 24 partitions.
        let default = 2048 * MIB / 24 * o.partitions;
        let memory_bytes = if o.memory_mib == 0 {
            default
        } else {
            o.memory_mib * MIB
        };
        let settings = rocks::Settings {
            partitions: o.partitions,
            memory_bytes,
            memtable_bytes: (memory_bytes as f64 * 0.85 * 0.49) as usize,
            is_compressed: o.is_compressed,
            layout: o.layout,
        };
        let shared = rocks::Shared::create(&o.dir.join("db"), &settings)?;
        let engines = (0..o.partitions)
            .map(|i| rocks::Rocks::new(shared.clone(), i))
            .collect();
        let outcome = run(o, engines, &live)?;
        eprintln!("RocksDB, all phases: {:?}", shared.counters());
        if let Some(path) = &o.statistics {
            fs::write(path, shared.statistics(o.partitions))?;
        }
        outcome
    };
    if let Some(watching) = watching {
        watching.join().expect("no panic in the timeline")?;
    }
    if let Some(path) = &o.summary {
        summarize(o, &outcome, path)?;
    }
    print(o, &outcome)
}

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    let Some(options) = options(&args) else {
        eprintln!("{USAGE}");
        process::exit(2);
    };
    if let Err(error) = compare(&options) {
        eprintln!("{error}");
        process::exit(1);
    }
}
