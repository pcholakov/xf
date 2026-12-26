//! Starts lives, ends them, and compares the roots of both replicas.

use crate::Args;
use crate::limits;
use crate::model::{SCALE, hash, is_checkpoint, records_to_fill};
use crate::state::{append, now, read};
use std::collections::HashMap;
use std::io::{BufRead, BufReader, ErrorKind, Write as _};
use std::path::PathBuf;
use std::process::{Child, Command, Stdio, exit};
use std::sync::{Arc, Mutex};
use std::thread::{JoinHandle, sleep, spawn};
use std::time::{Duration, Instant};

/// What both replicas have to agree on.
#[derive(Default)]
struct Roots {
    ids: HashMap<u64, (String, String)>,
    /// How many were defined by both.
    both: u64,
    /// The last complete export: its LSN and ID.
    exported: Option<(u64, String)>,
}

struct Soak {
    state: PathBuf,
    roots: Arc<Mutex<Roots>>,
}

/// How a life ends.
#[derive(Clone, Copy, Debug, PartialEq)]
enum End {
    Asked,
    Killed,
    /// Loses everything that the file system has not written yet.
    PowerCut,
}

struct Replica {
    name: &'static str,
    dir: String,
    life: Option<Life>,
    lives: u64,
    import: Option<(u64, String)>,
}

struct Life {
    child: Child,
    output: JoinHandle<()>,
    ends: Instant,
    end: End,
}

pub fn run(args: &Args) {
    let state = PathBuf::from(args.need("state"));
    std::fs::create_dir_all(&state).expect("the state directory");
    if state.join("FAILED").exists() || state.join("PASSED").exists() {
        eprintln!("it is over: see {}", state.display());
        exit(1);
    }
    let soak = Soak {
        roots: Arc::default(),
        state,
    };
    // Goes on where it was if the machine was started again.
    for name in ["a", "b"] {
        let file = soak.state.join(format!("roots-{name}"));
        for line in std::fs::read_to_string(file).unwrap_or_default().lines() {
            let (lsn, id) = line.split_once(' ').expect("an LSN and an ID");
            soak.compare(name, lsn.parse().expect("an LSN"), id);
        }
    }
    let started_file = soak.state.join("started");
    let started = read(&started_file).unwrap_or_else(now);
    std::fs::write(&started_file, started.to_string()).expect("the state");
    let ends = started + args.number("minutes", 60) * 60;
    let mut a = Replica::new("a", args.need("a"), &soak);
    let mut b = Replica::new("b", args.need("b"), &soak);
    let exports = args.text("export").map(PathBuf::from);
    let export_every = Duration::from_secs(args.number("export_minutes", 240) * 60);
    let mut exported = Instant::now();
    // The life that was asked for one.
    let mut exporting = None;

    let is_judged = args.number("judge", 0) == 1;
    if is_judged && SCALE != 64 {
        eprintln!("only a small soak has limits: build with --features small");
        exit(2);
    }
    let applied_file = soak.state.join("applied-a");
    // Then `a` runs without a break, so that whatever its process collects can be seen.
    let mut is_a_old = is_judged;
    while now() < ends {
        if is_judged {
            let applied = read(&applied_file).unwrap_or(0);
            if applied >= limits::RECORDS {
                break;
            }
            if is_a_old && applied >= limits::LIFE_ENDS {
                is_a_old = false;
                a.end_life(&soak, args, End::Asked);
            }
        }
        a.tend(&soak, args);
        b.tend(&soak, args);
        if let Some(to) = &exports {
            let from = if is_judged { &mut b } else { &mut a };
            if let Some(root) = soak.roots.lock().expect("no panics").exported.take() {
                exporting = None;
                exported = Instant::now();
                b.import = Some(root);
            } else if exporting.is_some_and(|life| life != from.lives) {
                // Its end came first. Another one tries again.
                exporting = None;
            } else if exporting.is_none() && exported.elapsed() >= export_every {
                let is_asked = from.ask(&format!("export {}", to.display()));
                exporting = is_asked.then_some(from.lives);
            }
        }
        sleep(Duration::from_millis(200));
    }
    a.end_life(&soak, args, End::Asked);
    b.end_life(&soak, args, End::Killed);
    finish(&soak, args, &mut [a, b]);
}

/// Brings both replicas to the same record, and compares all of their data with the model.
fn finish(soak: &Soak, args: &Args, replicas: &mut [Replica; 2]) {
    let reached = |name: &str| read(&soak.state.join(format!("reserved-{name}"))).unwrap_or(0);
    let last = (reached("a").max(reached("b"))..)
        .find(|lsn| is_checkpoint(*lsn))
        .expect("one");
    soak.log(&format!("both go on to {last}"));
    for replica in &mut *replicas {
        replica.start(soak, args, &[format!("until={last}")]);
    }
    for replica in &mut *replicas {
        replica.wait(soak);
        // Once more, from the disk alone.
        replica.start(soak, args, &[format!("until={last}"), "verify=1".into()]);
    }
    for replica in &mut *replicas {
        replica.wait(soak);
    }
    let roots = soak.roots.lock().expect("no panics");
    if roots.ids.get(&last).is_none_or(|(by, _)| by != "ab") {
        soak.fail("a replica has no root at the last record");
    }
    if args.number("judge", 0) == 1 {
        let verdict = limits::judge(&soak.state);
        for line in &verdict.seen {
            soak.log(line);
            println!("{line}");
        }
        if !verdict.wrong.is_empty() {
            soak.fail(&verdict.wrong.join("; "));
        }
    }
    let (all, both) = (roots.ids.len(), roots.both);
    let result = format!("{last} records, {all} roots, {both} of them equal in both replicas");
    soak.log(&result);
    std::fs::write(soak.state.join("PASSED"), result).expect("the state");
}

impl Soak {
    fn log(&self, line: &str) {
        append(&self.state.join("log"), &format!("{} {line}", now()));
    }

    /// Leaves everything as it is, for a look at it.
    fn fail(&self, what: &str) -> ! {
        append(
            &self.state.join("FAILED"),
            &format!("{} supervisor: {what}", now()),
        );
        self.log(&format!("FAILED: {what}"));
        exit(1);
    }
}

impl Replica {
    fn new(name: &'static str, dir: &str, soak: &Soak) -> Replica {
        let lives = read(&soak.state.join(format!("lives-{name}"))).unwrap_or(0);
        Replica {
            name,
            dir: dir.into(),
            life: None,
            lives,
            import: None,
        }
    }

    /// The export that its store is to be made from, if there is one. `life` deletes it.
    fn import_file(&self, soak: &Soak) -> PathBuf {
        soak.state.join(format!("import-{}", self.name))
    }

    /// Ends the life if it is time, and starts the next one.
    fn tend(&mut self, soak: &Soak, args: &Args) {
        if let Some(life) = &mut self.life {
            if let Some(status) = life.child.try_wait().expect("a child") {
                soak.fail(&format!("{} ended by itself: {status}", self.name));
            }
            if Instant::now() < life.ends {
                return;
            }
            let end = life.end;
            self.end_life(soak, args, end);
        }
        if let Some((lsn, id)) = self.import.take() {
            soak.log(&format!(
                "{} is made again from the export of {lsn}",
                self.name
            ));
            if let Err(error) = std::fs::remove_dir_all(&self.dir) {
                // An import that was cut short may have made nothing yet.
                assert_eq!(error.kind(), ErrorKind::NotFound, "its files go");
            }
            // The export can be older than what it had, or newer than all that its log has held.
            let path = |what: &str| soak.state.join(format!("{what}-{}", self.name));
            let highest = lsn.max(read(&path("reserved")).unwrap_or(0));
            for (what, value) in [("durable", lsn), ("reserved", highest)] {
                std::fs::write(path(what), format!("{value:020}\n")).expect("the state");
            }
            // Until a life has opened the copy. The next one may be too short for that.
            std::fs::write(self.import_file(soak), format!("{lsn},{id}")).expect("the state");
        }
        self.start(soak, args, &[]);
    }

    fn start(&mut self, soak: &Soak, args: &Args, more: &[String]) {
        self.lives += 1;
        let state = soak.state.display();
        std::fs::write(
            soak.state.join(format!("lives-{}", self.name)),
            self.lives.to_string(),
        )
        .expect("the state");
        let seed = hash(
            args.number("seed", 1),
            self.lives,
            u64::from(self.name.as_bytes()[0]),
        );
        let is_a = self.name == "a";
        let mut words = vec![
            format!("name={}", self.name),
            format!("dir={}", self.dir),
            format!("state={state}"),
            format!("seed={seed}"),
            format!("rate={}", args.number("rate", 5000)),
            format!("fill={}", args.number("fill", records_to_fill())),
        ];
        if is_a {
            words.push("cache_mib=1024".into());
            if args.number("judge", 0) == 1 && self.lives == 1 {
                words.push("audit=1".into());
            }
        } else {
            words.push(format!("follow={state}/applied-a"));
            words.push(format!("helper={}", u64::from(!seed.is_multiple_of(4))));
            words.push(format!("transactions={}", seed >> 4 & 1));
            words.push(format!(
                "cache_mib={}",
                [0, 16, 256][usize::try_from(seed >> 8 & 0xff).expect("few") % 3]
            ));
            words.push("snapshot_mib=2048".into());
        }
        if let Some(lsn) = args
            .text("drop")
            .filter(|_| !is_a || args.number("drop_both", 0) == 1)
        {
            words.push(format!("drop={lsn}"));
        }
        if let Ok(root) = std::fs::read_to_string(self.import_file(soak)) {
            words.push(format!("import={},{root}", args.need("export")));
        }
        words.extend_from_slice(more);

        let (length, end) = if is_a {
            plan_long(seed, args)
        } else {
            plan_short(seed, args)
        };
        soak.log(&format!(
            "{} life {} for {length:?}, then {end:?}: {}",
            self.name,
            self.lives,
            words[3..].join(" ")
        ));
        let mut command = Command::new(std::env::current_exe().expect("this program"));
        let mut child = command
            .arg("life")
            .args(words)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .expect("a process");
        let lines = BufReader::new(child.stdout.take().expect("a pipe"));
        let (name, roots, state) = (self.name, soak.roots.clone(), soak.state.clone());
        let output = spawn(move || {
            let soak = Soak { state, roots };
            for line in lines.lines() {
                soak.take_line(name, &line.expect("text"));
            }
        });
        self.life = Some(Life {
            child,
            output,
            ends: Instant::now() + length,
            end,
        });
    }

    fn ask(&mut self, what: &str) -> bool {
        let Some(input) = self.life.as_mut().and_then(|l| l.child.stdin.as_mut()) else {
            return false;
        };
        writeln!(input, "{what}").is_ok()
    }

    /// Waits for a life that ends by itself.
    fn wait(&mut self, soak: &Soak) {
        let mut life = self.life.take().expect("it lives");
        // Not `wait`, which would close the input and so ask for an end.
        let status = loop {
            if let Some(status) = life.child.try_wait().expect("a child") {
                break status;
            }
            sleep(Duration::from_millis(100));
        };
        life.output.join().expect("no panics");
        if !status.success() {
            soak.fail(&format!("{} ended with {status}", self.name));
        }
    }

    fn end_life(&mut self, soak: &Soak, args: &Args, end: End) {
        let Some(mut life) = self.life.take() else {
            return;
        };
        if end == End::PowerCut {
            // It must not see its disk fail.
            signal(&life.child, "-STOP");
            cut(soak, args, "cut");
        }
        if end == End::Asked {
            drop(life.child.stdin.take());
            let began = Instant::now();
            while life.child.try_wait().expect("a child").is_none() {
                // An export may still be under way.
                if began.elapsed() > Duration::from_secs(1800) {
                    soak.fail(&format!("{} does not end", self.name));
                }
                sleep(Duration::from_millis(20));
            }
        } else {
            life.child.kill().expect("a child");
        }
        let status = life.child.wait().expect("a child");
        life.output.join().expect("no panics");
        // It may have failed just before.
        if (end == End::Asked && !status.success()) || status.code().is_some_and(|c| c != 0) {
            soak.fail(&format!("{} ended with {status}", self.name));
        }
        if end == End::PowerCut {
            cut(soak, args, "back");
        }
        soak.log(&format!("{} life {} is over", self.name, self.lives));
    }
}

fn signal(child: &Child, which: &str) {
    let sent = Command::new("kill")
        .args([which, &child.id().to_string()])
        .status();
    assert!(sent.is_ok_and(|s| s.success()), "a signal");
}

fn cut(soak: &Soak, args: &Args, step: &str) {
    let done = Command::new(args.need("cut")).arg(step).status();
    if !done.is_ok_and(|s| s.success()) {
        soak.fail(&format!("the power cut failed at: {step}"));
    }
}

/// Long enough to see whether anything grows.
fn plan_long(seed: u64, args: &Args) -> (Duration, End) {
    let minutes = args.number("long_minutes", 480);
    let length = Duration::from_secs(minutes * 30 + (seed >> 16) % (minutes * 30));
    (
        length,
        // `judge` compares a life that ended in order.
        if seed >> 40 & 1 == 0 || args.number("judge", 0) == 1 {
            End::Asked
        } else {
            End::Killed
        },
    )
}

fn plan_short(seed: u64, args: &Args) -> (Duration, End) {
    let dice = seed >> 16 & 0xffff;
    let millis = match seed % 10 {
        0..3 => 100 + dice % 15_000,
        3..9 => 30_000 + dice * 1000 % 600_000,
        _ => 600_000 + dice * 1000 % 1_800_000,
    };
    let end = match seed >> 40 & 7 {
        0 | 1 => End::Asked,
        2..5 if args.text("cut").is_some() => End::PowerCut,
        _ => End::Killed,
    };
    (Duration::from_millis(millis / args.number("hurry", 1)), end)
}

impl Soak {
    fn take_line(&self, name: &str, line: &str) {
        let words: Vec<&str> = line.split(' ').collect();
        match words[..] {
            ["root", lsn, id] => self.take_root(name, lsn.parse().expect("an LSN"), id),
            ["exported", lsn, id] => {
                let lsn = lsn.parse().expect("an LSN");
                self.take_root(name, lsn, id);
                self.log(line);
                self.roots.lock().expect("no panics").exported = Some((lsn, id.into()));
            }
            _ => self.log(&format!("{name}: {line}")),
        }
    }

    fn compare(&self, name: &str, lsn: u64, id: &str) {
        let mut roots = self.roots.lock().expect("no panics");
        let (by, known) = roots
            .ids
            .entry(lsn)
            .or_insert_with(|| (name.into(), id.into()));
        if known != id {
            let what = format!("the root at {lsn} is {id} in {name}, but {known} in {by}");
            self.fail(&what);
        }
        if !by.contains(name) {
            // "ab", whoever came first.
            *by = "ab".into();
            roots.both += 1;
        }
    }

    fn take_root(&self, name: &str, lsn: u64, id: &str) {
        self.compare(name, lsn, id);
        append(
            &self.state.join(format!("roots-{name}")),
            &format!("{lsn} {id}"),
        );
    }
}
