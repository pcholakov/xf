//! [`Store::seal`], [`Store::try_apply`] and [`Store::try_seal`] while the helper is slow. None may
//! wait for it.
#![allow(
    clippy::unwrap_used,
    clippy::cast_possible_truncation,
    reason = "a test fails by panicking"
)]

#[allow(dead_code, reason = "the tests use different helpers of the module")]
mod common;

use std::sync::{Arc, Condvar, Mutex};
use std::thread;
use std::time::{Duration, Instant};

use common::{CONFIG, Dir, Tail};
use xf::{
    Config, Env, EnvConfig, Error, LocalOptions, LogRange, Operators, Output, Progress, Stop,
    Store, Write,
};

/// No call here may take longer. One that waited for the helper would take `PATIENCE`.
const QUICK: Duration = Duration::from_millis(5);
/// How long the helper stays in a closed gate at most, so that a call that waits for it ends.
const PATIENCE: Duration = Duration::from_secs(20);

/// Merges of this key hold up the helper while the gate is closed.
const SLOW: &[u8] = b"slow";

/// Stops the helper in the middle of its work.
#[derive(Clone, Default)]
struct Gate(Arc<(Mutex<GateState>, Condvar)>);

#[derive(Default)]
struct GateState {
    is_closed: bool,
    /// Whether the helper stands before it.
    is_held: bool,
    /// Whether the helper gave up waiting.
    has_expired: bool,
}

impl Gate {
    fn close(&self) {
        self.0.0.lock().unwrap().is_closed = true;
    }

    fn open(&self) {
        let mut state = self.0.0.lock().unwrap();
        assert!(!state.has_expired, "something waited for the helper");
        state.is_closed = false;
        self.0.1.notify_all();
    }

    fn is_held(&self) -> bool {
        self.0.0.lock().unwrap().is_held
    }

    fn pass(&self, key: &[u8]) {
        if key != SLOW || thread::current().name() != Some("xf-helper") {
            return;
        }
        let mut state = self.0.0.lock().unwrap();
        state.is_held = state.is_closed;
        let (mut state, waited) = self
            .0
            .1
            .wait_timeout_while(state, PATIENCE, |s| s.is_closed)
            .unwrap();
        state.has_expired |= waited.timed_out();
        state.is_held = false;
    }
}

/// `Tail`, behind a gate.
struct Gated(Gate);

impl Operators for Gated {
    fn id(&self) -> u64 {
        Tail::default().id()
    }
    fn apply(&self, key: &[u8], value: Option<&[u8]>, operand: &[u8], out: &mut Output<'_>) {
        self.0.pass(key);
        Tail::default().apply(key, value, operand, out);
    }
    fn combine(&self, key: &[u8], older: &[u8], newer: &[u8], out: &mut Output<'_>) {
        self.0.pass(key);
        Tail::default().combine(key, older, newer, out);
    }
    fn keep(&self, key: &[u8], value: &[u8]) -> bool {
        Tail::default().keep(key, value)
    }
}

const OPTIONS: LocalOptions = LocalOptions {
    snapshot_disk_bytes_max: u64::MAX,
    snapshot_memory_bytes_max: u64::MAX,
    cache_bytes_max: 65_536,
    open_files_max: 4,
};

/// The records of a full cycle of `LONG`.
const CYCLE: u64 = 1600;

/// Other limits than `CONFIG`, as a store may have that was made long ago. Cycles are long, so that
/// some records can go in before a store needs what its helper is late with.
const LONG: Config = Config {
    memtable_bytes_max: 1 << 20,
    cycle_records_max: CYCLE,
    level_1_bytes_max: 1 << 20,
    ..CONFIG
};

const LOG: LogRange = LogRange {
    trimmed: 0,
    highest: 0,
};

/// Fails unless the quickest of `times` is `QUICK`. A busy machine may stop this thread in any of
/// them, but the gate shows by itself if a call waited.
fn check_quick(what: &str, times: &[Duration]) {
    let least = times.iter().min().unwrap();
    assert!(*least < QUICK, "{what} took {times:?}");
}

fn timed<T>(times: &mut Vec<Duration>, f: impl FnOnce() -> T) -> T {
    let start = Instant::now();
    let result = f();
    times.push(start.elapsed());
    result
}

/// Calls `progress` until `is_reached`, as an owner of a quiet store does from time to time.
fn poll(store: &mut Store, is_reached: impl Fn(&Progress) -> bool) -> Progress {
    let start = Instant::now();
    loop {
        let progress = store.progress().unwrap();
        if is_reached(&progress) {
            return progress;
        }
        assert!(start.elapsed() < PATIENCE, "{progress:?}");
        thread::sleep(Duration::from_millis(1));
    }
}

/// Calls `f` with the writes of a record. Those of the LSNs in `slow` also merge into the slow key.
/// Two in one cycle hold up its flush. One in each of two cycles hold up the later compaction.
fn with_writes<T>(lsn: u64, slow: &[u64], f: impl FnOnce(&[Write]) -> T) -> T {
    let key = format!("key-{:04}", lsn * 7919 % 500);
    let value = lsn.to_le_bytes();
    let put = Write::Put {
        key: key.as_bytes(),
        value: &value,
    };
    let merge = Write::Merge {
        key: SLOW,
        operand: &value,
    };
    f(&[put, merge][..1 + usize::from(slow.contains(&lsn))])
}

/// The progress of a store without a helper that gets the same log up to `last`, with checkpoints
/// at `ends`.
fn wanted(dir: &Dir, config: Config, slow: &[u64], ends: &[u64], last: u64) -> Progress {
    let path = dir.0.join(format!("wanted-{last}"));
    let mut store = Store::create(&path, LOG, config, OPTIONS, Tail::default()).unwrap();
    for lsn in 1..=last {
        with_writes(lsn, slow, |w| store.apply(lsn, w, ends.contains(&lsn))).unwrap();
    }
    store.progress().unwrap()
}

/// How a store came to be.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Origin {
    New,
    Reopened,
    Imported,
}

/// How many records `start` applies.
const START: u64 = 2 * CYCLE;

/// A store with a helper that has applied `1..=START`. Its config is `LONG`, so two cycles are
/// over, and its last root is durable.
fn start(dir: &Dir, env: &Env, origin: Origin, slow: &[u64], gate: &Gate) -> Store {
    let operators = || Gated(gate.clone());
    let path = dir.0.join("store");
    let mut store = Store::create_in(env, &path, LOG, LONG, OPTIONS, operators()).unwrap();
    for lsn in 1..=START {
        with_writes(lsn, slow, |w| store.apply(lsn, w, lsn == START)).unwrap();
    }
    store.publish().unwrap();
    let log = LogRange {
        trimmed: START,
        highest: START,
    };
    let mut store = match origin {
        Origin::New => store,
        Origin::Reopened => {
            drop(store);
            Store::open_in(env, &path, log, OPTIONS, operators()).unwrap()
        }
        Origin::Imported => {
            let exports = dir.0.join("exports");
            std::fs::create_dir_all(&exports).unwrap();
            let mut export = store.export().unwrap();
            let root = export.root();
            export.copy_to(&exports).unwrap();
            drop(export);
            drop(store);
            let to = dir.0.join("imported");
            Store::import_in(env, &exports, root, &to, log, OPTIONS, operators()).unwrap()
        }
    };
    store.start_helper().unwrap();
    store
}

/// An environment whose stores share `slabs` MiB for memtables, or one for a single store.
fn env_with(slabs: Option<u64>) -> Env {
    let one = EnvConfig::for_store(LONG, OPTIONS).unwrap();
    let config = match slabs {
        None => one,
        Some(slabs) => EnvConfig {
            memtable_bytes_max: slabs << 20,
            shared_memtables: true,
            ..one
        },
    };
    Env::new(config).unwrap()
}

/// What the helper is stuck in.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Work {
    Flush,
    Compaction,
}

/// Applies records while the helper is stuck, until the store declines one. Then lets the helper go
/// on, and checks that the store ends up with the root of one that never declined. Returns how many
/// records went in while the helper was stuck.
fn check_declined(slabs: Option<u64>, origin: Origin, work: Work) -> u64 {
    const END: u64 = START + CYCLE;
    const LAST: u64 = START + 4 * CYCLE;
    // Without a checkpoint, the root of a cycle is defined a sixteenth into the next, and only then
    // does its compaction begin.
    let (slow, from, root_lsn): (&[u64], u64, u64) = match work {
        Work::Flush => (&[START + 1, START + 2], END, START),
        Work::Compaction => (&[1, START + 1], END + CYCLE / 16, END),
    };
    let dir = Dir::new(&format!("{work:?}-{origin:?}-{slabs:?}"));
    let (gate, env) = (Gate::default(), env_with(slabs));
    let mut store = start(&dir, &env, origin, slow, &gate);
    gate.close();
    for lsn in START + 1..=from {
        with_writes(lsn, slow, |w| store.apply(lsn, w, false)).unwrap();
    }
    let progress = poll(&mut store, |_| gate.is_held());
    assert_eq!(progress.root_lsn, root_lsn);
    let (mut lsn, mut times) = (from, Vec::new());
    while timed(&mut times, || {
        with_writes(lsn + 1, slow, |w| store.try_apply(lsn + 1, w))
    })
    .unwrap()
    {
        lsn += 1;
        assert!(lsn < END + CYCLE, "a cycle cannot end before that");
    }
    let beside = lsn - from;
    // Declined again and again, always at once, and nothing changes.
    let before = store.progress().unwrap();
    assert_eq!(before.applied, lsn);
    let bytes = store.memtable_bytes().unwrap();
    let mut declined = Vec::new();
    for _ in 0..20 {
        let is_applied = timed(&mut declined, || {
            with_writes(lsn + 1, slow, |w| store.try_apply(lsn + 1, w))
        });
        assert!(!is_applied.unwrap());
        assert_eq!(timed(&mut times, || store.progress()).unwrap(), before);
    }
    assert_eq!(store.memtable_bytes().unwrap(), bytes);
    check_quick("a declined record", &declined);
    check_quick("a call", &times);
    assert!(gate.is_held());
    gate.open();
    // `apply` takes the record that was declined, and waits for what it needs.
    for lsn in lsn + 1..=LAST {
        with_writes(lsn, slow, |w| store.apply(lsn, w, lsn == LAST)).unwrap();
    }
    let root = store.progress().unwrap();
    let wanted = wanted(&dir, LONG, slow, &[START, LAST], LAST);
    assert_eq!((root.root_lsn, root.root), (LAST, wanted.root));
    beside
}

const ORIGINS: [Origin; 3] = [Origin::New, Origin::Reopened, Origin::Imported];

#[test]
fn a_record_is_declined_while_a_flush_is_stuck() {
    for origin in ORIGINS {
        assert!(check_declined(None, origin, Work::Flush) > 0);
        assert!(check_declined(Some(8), origin, Work::Flush) > 0);
    }
}

/// The memory is enough for one memtable, so the first record after the end of a cycle has none.
#[test]
fn a_record_is_declined_while_a_stuck_flush_has_the_memory() {
    for origin in ORIGINS {
        assert_eq!(check_declined(Some(3), origin, Work::Flush), 0);
    }
}

#[test]
fn a_record_is_declined_while_a_compaction_is_stuck() {
    for origin in ORIGINS {
        assert!(check_declined(None, origin, Work::Compaction) > 0);
        assert!(check_declined(Some(8), origin, Work::Compaction) > 0);
    }
}

/// Nothing of the store's own would free memory, so the caller has to hear of it.
#[test]
fn a_record_is_refused_while_other_stores_have_the_memory() {
    let dir = Dir::new("refused");
    let env = env_with(Some(3));
    let mut stores = ["one", "two"].map(|name| {
        let path = dir.0.join(name);
        let store = Store::create_in(&env, &path, LOG, CONFIG, OPTIONS, Tail::default());
        let mut store = store.unwrap();
        store.start_helper().unwrap();
        store
    });
    assert_eq!(with_writes(1, &[], |w| stores[0].try_apply(1, w)), Ok(true));
    for _ in 0..3 {
        let refused = with_writes(1, &[], |w| stores[1].try_apply(1, w));
        assert_eq!(refused, Err(Error::MemoryFull));
        assert_eq!(stores[1].progress().unwrap().applied, 0);
    }
    with_writes(2, &[], |w| stores[0].apply(2, w, true)).unwrap();
    stores[0].trim_free_slabs().unwrap();
    assert_eq!(with_writes(1, &[], |w| stores[1].try_apply(1, w)), Ok(true));
}

/// The flush would give back one slab of five, and another store has two. The record needs more
/// than the three that leaves, so waiting for the helper would be in vain.
#[test]
fn a_record_is_refused_while_a_stuck_flush_has_too_little_memory() {
    const LARGE: Config = Config {
        memtable_bytes_max: 32 << 20,
        cycle_records_max: CYCLE,
        record_bytes_max: 4 << 20,
        level_1_bytes_max: 64 << 20,
        ..CONFIG
    };
    let dir = Dir::new("too-little");
    let (gate, env) = (Gate::default(), env_with(Some(5)));
    let create = |name: &str| {
        let path = dir.0.join(name);
        Store::create_in(&env, &path, LOG, LARGE, OPTIONS, Gated(gate.clone())).unwrap()
    };
    let (mut store, mut other) = (create("store"), create("other"));
    let value = vec![7; 1_040_000];
    let puts = [b"a", b"b", b"c"].map(|key| Write::Put { key, value: &value });
    store.start_helper().unwrap();
    gate.close();
    with_writes(1, &[1, 2], |w| store.apply(1, w, false)).unwrap();
    with_writes(2, &[1, 2], |w| store.seal(2, w)).unwrap();
    while !gate.is_held() {
        thread::yield_now();
    }
    other.apply(1, &puts[..1], false).unwrap();
    assert_eq!(other.memtable_bytes().unwrap(), 2 << 20);
    for _ in 0..3 {
        assert_eq!(store.try_apply(3, &puts), Err(Error::MemoryFull));
        let progress = store.progress().unwrap();
        assert_eq!((progress.applied, progress.durable), (2, 0));
    }
    assert!(gate.is_held());
    drop(other);
    gate.open();
    poll(&mut store, |p| p.durable == 2);
    assert_eq!(store.try_apply(3, &puts), Ok(true));
}

/// A partition that gets no more records after its checkpoint.
#[test]
fn a_seal_returns_at_once_and_polling_makes_it_durable() {
    for slabs in [None, Some(3)] {
        let (mut seals, mut polls) = (Vec::new(), Vec::new());
        // Each time a new store, whose first cycle has no compaction to wait for.
        for round in 0..5 {
            let dir = Dir::new(&format!("quiet-{}-{round}", slabs.is_some()));
            let (gate, env) = (Gate::default(), env_with(slabs));
            let operators = Gated(gate.clone());
            let path = dir.0.join("store");
            let store = Store::create_in(&env, &path, LOG, CONFIG, OPTIONS, operators);
            let mut store = store.unwrap();
            store.start_helper().unwrap();
            gate.close();
            for lsn in 1..30 {
                with_writes(lsn, &[1, 2], |w| store.apply(lsn, w, false)).unwrap();
            }
            timed(&mut seals, || {
                with_writes(30, &[1, 2], |w| store.seal(30, w))
            })
            .unwrap();
            while !gate.is_held() {
                thread::yield_now();
            }
            for _ in 0..20 {
                let progress = timed(&mut polls, || store.progress()).unwrap();
                assert_eq!((progress.applied, progress.durable), (30, 0));
            }
            gate.open();
            let progress = poll(&mut store, |p| p.durable == 30);
            let wanted = wanted(&dir, CONFIG, &[1, 2], &[30], 30);
            assert_eq!((progress.root_lsn, progress.root), (30, wanted.root));
            // It survives without a clean end.
            drop(store);
            let log = LogRange {
                trimmed: 30,
                highest: 30,
            };
            let mut store = Store::open(&path, log, OPTIONS, Tail::default()).unwrap();
            assert_eq!(store.progress().unwrap().root, wanted.root);
        }
        check_quick("a seal", &seals);
        check_quick("a poll", &polls);
    }
}

/// A partition whose records go on. Those after the seal must not end up in its root.
#[test]
fn records_go_on_after_a_seal_and_it_becomes_durable() {
    for slabs in [None, Some(8)] {
        let dir = Dir::new(&format!("busy-{}", slabs.is_some()));
        let (gate, env) = (Gate::default(), env_with(slabs));
        let path = dir.0.join("store");
        let operators = Gated(gate.clone());
        let store = Store::create_in(&env, &path, LOG, LONG, OPTIONS, operators);
        let mut store = store.unwrap();
        store.start_helper().unwrap();
        for lsn in 1..100 {
            with_writes(lsn, &[1, 2], |w| store.apply(lsn, w, false)).unwrap();
        }
        gate.close();
        with_writes(100, &[1, 2], |w| store.seal(100, w)).unwrap();
        while !gate.is_held() {
            thread::yield_now();
        }
        let mut times = Vec::new();
        for lsn in 101..=110 {
            let is_applied = timed(&mut times, || {
                with_writes(lsn, &[1, 2], |w| store.try_apply(lsn, w))
            });
            assert_eq!(is_applied, Ok(true));
        }
        let progress = store.progress().unwrap();
        assert_eq!((progress.applied, progress.durable), (110, 0));
        gate.open();
        check_quick("a record", &times);
        let mut lsn = 110;
        while store.progress().unwrap().durable < 100 {
            lsn += 1;
            with_writes(lsn, &[1, 2], |w| store.apply(lsn, w, false)).unwrap();
            assert!(lsn < CYCLE, "the root is not durable");
        }
        let root = store.progress().unwrap();
        let of_seal = wanted(&dir, LONG, &[1, 2], &[100], 100);
        assert_eq!((root.root_lsn, root.root), (100, of_seal.root));
        let last = lsn + 1;
        with_writes(last, &[1, 2], |w| store.seal(last, w)).unwrap();
        let progress = poll(&mut store, |p| p.durable == last);
        let wanted = wanted(&dir, LONG, &[1, 2], &[100, last], last);
        assert_eq!((progress.root_lsn, progress.root), (last, wanted.root));
    }
}

/// Tries the seal at `lsn` and calls `progress`, until the seal goes in and is durable.
fn seal_by_trying(store: &mut Store, lsn: u64, slow: &[u64]) -> Progress {
    let start = Instant::now();
    while !with_writes(lsn, slow, |w| store.try_seal(lsn, w)).unwrap() {
        assert_eq!(store.progress().unwrap().applied, lsn - 1);
        assert!(start.elapsed() < PATIENCE, "the seal is declined for good");
        thread::yield_now();
    }
    poll(store, |p| p.durable == lsn)
}

/// The cycle before ended because it was full, and the helper is stuck in `work` for it. `seal`
/// would wait, as the gate would show.
fn check_seal_declined(slabs: Option<u64>, work: Work) {
    const END: u64 = START + CYCLE;
    let (slow, from): (&[u64], u64) = match work {
        Work::Flush => (&[START + 1, START + 2], END),
        Work::Compaction => (&[1, START + 1], END + CYCLE / 16),
    };
    let dir = Dir::new(&format!("try-seal-{work:?}-{slabs:?}"));
    let (gate, env) = (Gate::default(), env_with(slabs));
    let mut store = start(&dir, &env, Origin::New, slow, &gate);
    gate.close();
    for lsn in START + 1..=from {
        with_writes(lsn, slow, |w| store.apply(lsn, w, false)).unwrap();
    }
    let before = poll(&mut store, |_| gate.is_held());
    let root_lsn = if work == Work::Flush { START } else { END };
    assert_eq!((before.applied, before.root_lsn), (from, root_lsn));
    let mut times = Vec::new();
    for lsn in from + 1..=from + 10 {
        let durable = store.progress().unwrap().durable;
        let is_applied = timed(&mut times, || {
            with_writes(lsn, slow, |w| store.try_seal(lsn, w))
        });
        assert_eq!(is_applied, Ok(false));
        let after = store.progress().unwrap();
        assert_eq!((after.applied, after.durable), (lsn - 1, durable));
        assert_eq!((after.root_lsn, after.root), (root_lsn, before.root));
        // The cycle goes on, so another record can have its place.
        let is_applied = with_writes(lsn, slow, |w| store.try_apply(lsn, w));
        assert_eq!(is_applied, Ok(true));
    }
    assert!(gate.is_held());
    check_quick("a declined seal", &times);
    gate.open();
    let last = from + 11;
    let root = seal_by_trying(&mut store, last, slow);
    let wanted = wanted(&dir, LONG, slow, &[START, last], last);
    assert_eq!((root.root_lsn, root.root), (last, wanted.root));
}

#[test]
fn a_seal_is_declined_while_a_flush_is_stuck() {
    for slabs in [None, Some(8)] {
        check_seal_declined(slabs, Work::Flush);
    }
}

#[test]
fn a_seal_is_declined_while_a_compaction_is_stuck() {
    for slabs in [None, Some(8)] {
        check_seal_declined(slabs, Work::Compaction);
    }
}

/// Each seal finds all the work of the last one still to do.
#[test]
fn trying_again_is_enough_for_seals_in_quick_succession() {
    let dir = Dir::new("try-seals");
    let path = dir.0.join("store");
    let mut store = Store::create(&path, LOG, CONFIG, OPTIONS, Tail::default()).unwrap();
    // Nobody makes tables yet, so nothing can come of a seal.
    assert_eq!(with_writes(1, &[], |w| store.try_seal(1, w)), Ok(false));
    store.start_helper().unwrap();
    for lsn in 1..=30 {
        let start = Instant::now();
        while !with_writes(lsn, &[], |w| store.try_seal(lsn, w)).unwrap() {
            assert!(
                start.elapsed() < PATIENCE,
                "seal {lsn} is declined for good"
            );
            thread::yield_now();
        }
    }
    let progress = poll(&mut store, |p| p.durable == 30);
    let ends: Vec<u64> = (1..=30).collect();
    let wanted = wanted(&dir, CONFIG, &[], &ends, 30);
    assert_eq!((progress.root_lsn, progress.root), (30, wanted.root));
}

/// Without a helper nobody else makes the tables, so a seal is a checkpoint. Nor does anybody else
/// make its root durable.
#[test]
fn a_seal_without_a_helper_is_a_checkpoint() {
    let dir = Dir::new("alone");
    let path = dir.0.join("store");
    let mut store = Store::create(&path, LOG, CONFIG, OPTIONS, Tail::default()).unwrap();
    with_writes(1, &[1, 2], |w| store.seal(1, w)).unwrap();
    let progress = store.progress().unwrap();
    let wanted = wanted(&dir, CONFIG, &[1, 2], &[1], 1);
    assert_eq!((progress.root_lsn, progress.root), (1, wanted.root));
    assert_eq!(store.progress().unwrap().durable, 0);
    store.publish().unwrap();
    assert_eq!(store.progress().unwrap().durable, 1);
}

/// Applies `records` with nothing but `progress` and `try_apply`, so a record that the store
/// declines for good shows. Then checks the root.
fn check_only_tried(name: &str, env: &Env, config: Config, records: u64) {
    let dir = Dir::new(name);
    let path = dir.0.join("store");
    let mut store = Store::create_in(env, &path, LOG, config, OPTIONS, Tail::default()).unwrap();
    store.start_helper().unwrap();
    for lsn in 1..=records {
        let start = Instant::now();
        while !with_writes(lsn, &[], |w| store.try_apply(lsn, w)).unwrap() {
            assert_eq!(store.progress().unwrap().applied, lsn - 1);
            assert!(
                start.elapsed() < PATIENCE,
                "record {lsn} is declined for good"
            );
            thread::yield_now();
        }
    }
    with_writes(records + 1, &[], |w| store.seal(records + 1, w)).unwrap();
    let progress = poll(&mut store, |p| p.durable == records + 1);
    let wanted = wanted(&dir, config, &[], &[records + 1], records + 1);
    assert_eq!(progress.root, wanted.root);
}

#[test]
fn trying_again_is_enough_when_a_record_crosses_half_a_cycle() {
    for cycle_records_max in 1..=3 {
        let config = Config {
            cycle_records_max,
            ..CONFIG
        };
        check_only_tried(
            &format!("half-{cycle_records_max}"),
            &env_with(None),
            config,
            100,
        );
    }
}

/// The last memtable has two of the slabs, and the next one needs two as well.
#[test]
fn trying_again_is_enough_when_the_last_memtable_has_the_memory() {
    let config = Config {
        cycle_records_max: 128,
        ..LONG
    };
    check_only_tried("slabs", &env_with(Some(3)), config, 1000);
}

#[test]
fn progress_says_the_same_each_time_after_the_helper_met_a_failure() {
    let dir = Dir::new("failed");
    let path = dir.0.join("store");
    let mut store = Store::create(&path, LOG, CONFIG, OPTIONS, Tail::default()).unwrap();
    store.start_helper().unwrap();
    for lsn in 1..30 {
        with_writes(lsn, &[], |w| store.apply(lsn, w, false)).unwrap();
    }
    assert_eq!(store.stop_cause(), None);
    std::fs::remove_dir_all(&path).unwrap();
    with_writes(30, &[], |w| store.seal(30, w)).unwrap();
    // One of these takes the failed work back, and must not fail either.
    let start = Instant::now();
    let mut seen = Vec::new();
    while store.stop_cause().is_none() {
        seen.push(store.progress().unwrap());
        assert!(start.elapsed() < PATIENCE, "the helper met no failure");
        thread::yield_now();
    }
    for _ in 0..3 {
        seen.push(store.progress().unwrap());
    }
    assert!(seen.iter().all(|p| (p.applied, p.durable) == (30, 0)));
    let stop = store.stop_cause().unwrap();
    assert!(matches!(&stop, Stop::DiskFailed(_)), "{stop:?}");
    let stopped = Error::Stopped(stop.clone());
    let tried = with_writes(31, &[], |w| store.try_apply(31, w));
    assert_eq!(tried, Err(stopped.clone()));
    let applied = with_writes(31, &[], |w| store.apply(31, w, false));
    assert_eq!(applied, Err(stopped.clone()));
    let sealed = with_writes(31, &[], |w| store.seal(31, w));
    assert_eq!(sealed, Err(stopped.clone()));
    let sealed = with_writes(31, &[], |w| store.try_seal(31, w));
    assert_eq!(sealed, Err(stopped.clone()));
    assert_eq!(store.publish(), Err(stopped));
    assert_eq!(store.progress().unwrap(), seen[0]);
    assert_eq!(store.stop_cause(), Some(stop));
}
