//! Many requests in flight at once, each going through the script, as one stream of log records.
//!
//! The stream depends on nothing but `Shape` and the seed, so every engine gets the same one.

use std::collections::{HashSet, VecDeque};
use std::ops::Range;

use crate::script::{Body, FIELDS, Kind, Part, Script, Step};

#[derive(Clone, Copy, Debug)]
pub struct Shape {
    /// Requests in progress at once. Records of different requests alternate at random.
    pub active: usize,
    /// Finished requests that are kept. The oldest goes when another one finishes.
    pub retained: usize,
    /// Virtual objects that the requests are spread over. Each keeps 1 KiB of state for good.
    pub objects: u64,
    /// The percentage of each value that is random, and so does not compress.
    pub random: usize,
    /// Those whose number is a multiple of this belong to the first tenant.
    pub tenants: u64,
    /// The percentage of requests that are for the first tenant once it is busy. 0 changes nothing.
    pub burst: u64,
}

pub struct Action {
    pub kind: Kind,
    /// Whether the row belongs to the request's object, and not to the partition as a whole.
    pub is_of_object: bool,
    key: Range<usize>,
    value: Range<usize>,
}

/// What applying one record of the log reads and writes.
#[derive(Default)]
pub struct Record {
    pub actions: Vec<Action>,
    /// The virtual object that the request is for.
    pub object: u64,
    bytes: Vec<u8>,
}

impl Record {
    pub fn key(&self, action: &Action) -> &[u8] {
        &self.bytes[action.key.clone()]
    }

    pub fn value(&self, action: &Action) -> &[u8] {
        &self.bytes[action.value.clone()]
    }

    /// Bytes of keys and values that it writes.
    pub fn written(&self) -> u64 {
        let writes = self
            .actions
            .iter()
            .filter(|a| !matches!(a.kind, Kind::Get | Kind::Scan));
        writes.map(|a| (a.key.len() + a.value.len()) as u64).sum()
    }
}

/// Splitmix64.
pub struct Random(u64);

impl Random {
    pub fn new(seed: u64) -> Random {
        Random(seed)
    }

    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        mix(self.0)
    }

    pub fn below(&mut self, n: u64) -> u64 {
        ((self.next() as u128 * n as u128) >> 64) as u64
    }
}

fn mix(mut z: u64) -> u64 {
    z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    z ^ (z >> 31)
}

/// Enough to make every key of a request again when its retention ends.
#[derive(Clone, Copy)]
struct Request {
    number: u64,
    object: u64,
    /// The record that it began at, which also serves as the time in milliseconds.
    began: u64,
}

const FIELD_BYTES_MAX: usize = 17;
type Fields = [([u8; FIELD_BYTES_MAX], usize); FIELDS.len()];

struct Active {
    request: Request,
    fields: Box<Fields>,
    next: usize,
    /// Whether it is going through the end of its retention.
    is_ending: bool,
}

pub struct Workload {
    script: Script,
    shape: Shape,
    seed: u64,
    random: Random,
    active: Vec<Active>,
    busy: HashSet<u64>,
    /// Whether the first tenant has become busy.
    is_bursting: bool,
    finished: VecDeque<Request>,
    started: u64,
    records: u64,
}

impl Workload {
    pub fn new(script: Script, shape: Shape, seed: u64) -> Workload {
        // Six digits, as in the recording. A free object is found soon only if most are free.
        assert!(shape.objects <= 1_000_000 && shape.objects >= 2 * shape.active as u64);
        let mut workload = Workload {
            script,
            shape,
            seed: mix(seed + 1),
            random: Random(mix(seed + 2)),
            active: Vec::new(),
            busy: HashSet::new(),
            is_bursting: false,
            finished: VecDeque::new(),
            started: 0,
            records: 0,
        };
        for _ in 0..shape.active {
            let request = workload.request();
            let active = workload.start(request, false);
            workload.active.push(active);
        }
        workload
    }

    /// Whether as many requests are retained as there will ever be.
    pub fn is_full(&self) -> bool {
        self.finished.len() >= self.shape.retained
    }

    /// How many finished requests are kept now.
    pub fn retained(&self) -> usize {
        self.finished.len()
    }

    /// How many records it takes to end the retention of a request.
    pub fn ending_records(&self) -> usize {
        self.script.retained.len()
    }

    /// Replaces `record` with one that ends the retention of a request, counted from the oldest.
    /// Changes nothing here.
    pub fn ending(&self, request: usize, part: usize, record: &mut Record) {
        let active = self.start(self.finished[request], true);
        record.actions.clear();
        record.bytes.clear();
        record.object = active.request.object;
        for step in &self.script.retained[part] {
            add(record, step, &active.fields, 0, &mut Random(0));
        }
    }

    /// From now on, the first tenant gets its larger part of the new requests.
    pub fn burst(&mut self) {
        self.is_bursting = self.shape.burst > 0;
    }

    /// Replaces `record` with the next one.
    pub fn next(&mut self, record: &mut Record) {
        self.records += 1;
        let slot = self.random.below(self.active.len() as u64) as usize;
        let active = &mut self.active[slot];
        let part = if active.is_ending {
            &self.script.retained
        } else {
            &self.script.live
        };
        let steps = &part[active.next];
        record.actions.clear();
        record.bytes.clear();
        record.object = active.request.object;
        let mut filler = Random(mix(self.seed ^ self.records));
        for step in steps {
            add(record, step, &active.fields, self.shape.random, &mut filler);
        }
        active.next += 1;
        if active.next == part.len() {
            self.follow(slot);
        }
    }

    /// Puts something else in the slot of a request that went through its part of the script.
    fn follow(&mut self, slot: usize) {
        if !self.active[slot].is_ending {
            let request = self.active[slot].request;
            self.busy.remove(&request.object);
            self.finished.push_back(request);
            if self.finished.len() > self.shape.retained {
                let oldest = self.finished.pop_front().expect("one was just added");
                self.active[slot] = self.start(oldest, true);
                return;
            }
        }
        let request = self.request();
        self.active[slot] = self.start(request, false);
    }

    /// A new request, for an object that has none in progress.
    fn request(&mut self) -> Request {
        let Shape {
            objects,
            tenants,
            burst,
            ..
        } = self.shape;
        let is_first = self.is_bursting && self.random.below(100) < burst;
        let object = loop {
            let object = if is_first {
                self.random.below(objects / tenants) * tenants
            } else {
                self.random.below(objects)
            };
            if self.busy.insert(object) {
                break object;
            }
        };
        self.started += 1;
        Request {
            number: self.started,
            object,
            began: self.records,
        }
    }

    fn start(&self, request: Request, is_ending: bool) -> Active {
        let fields = Box::new(fields(self.seed, request));
        Active {
            request,
            fields,
            next: 0,
            is_ending,
        }
    }
}

/// Fields of the widths and orders that the recording has: identifiers of calls and of messages
/// grow with time, and those of objects and partition keys are scattered.
fn fields(seed: u64, request: Request) -> Fields {
    let mut fields = [([0; FIELD_BYTES_MAX], 0); FIELDS.len()];
    let mut set = |name: &str, bytes: &[u8]| {
        let slot = FIELDS
            .iter()
            .position(|field| *field == name)
            .expect("a known field");
        fields[slot].0[..bytes.len()].copy_from_slice(bytes);
        fields[slot].1 = bytes.len();
    };
    let mut own = Random(mix(seed ^ request.number));
    let mut of_object = Random(mix(!seed ^ request.object));
    let scattered = |random: &mut Random| {
        (((random.next() as u128) << 64) | random.next() as u128).to_be_bytes()
    };
    let queue = |id: [u8; 16]| {
        let mut queue = [0x10; 17];
        queue[1..].copy_from_slice(&id);
        queue
    };

    const EPOCH_MS: u64 = 0x01a2_a457_0000;
    let began = EPOCH_MS + request.began;
    let object = format!("user-{:06}", request.object);
    set("object", object.as_bytes());
    set("object_head", &object.as_bytes()[..8]);
    set("object_tail", &object.as_bytes()[8..]);
    set("S.partition_key", &of_object.next().to_be_bytes());
    set("S.queue", &queue(scattered(&mut of_object)));
    set("S.id", &scattered(&mut own));
    set("T.partition_key", &own.next().to_be_bytes());
    set("T.queue", &queue(scattered(&mut own)));
    let mut id = scattered(&mut own);
    id[..6].copy_from_slice(&began.to_be_bytes()[2..]);
    set("T.id", &id);
    for (side, message, began) in [("S", 0, began), ("T", 1, began + 500)] {
        let mut set = |name: &str, n: u64| set(&format!("{side}.{name}"), &n.to_be_bytes());
        // Newest first, with room for a counter within the millisecond.
        let descending = |ms: u64| !(ms << 22);
        set("number", request.number * 2 + message);
        set("message", request.number * 2 + message);
        set("began", began);
        set("ended", began + 1000);
        set("created", descending(began));
        set("changed1", descending(began + 10));
        set("changed2", descending(began + 1000));
    }
    fields
}

fn add(record: &mut Record, step: &Step, fields: &Fields, random: usize, filler: &mut Random) {
    let start = record.bytes.len();
    for part in &step.key {
        match part {
            Part::Bytes(bytes) => record.bytes.extend_from_slice(bytes),
            Part::Field(slot) => {
                let (bytes, length) = &fields[*slot];
                record.bytes.extend_from_slice(&bytes[..*length]);
            }
        }
    }
    let middle = record.bytes.len();
    match &step.body {
        Body::Operand(operand) => record.bytes.extend_from_slice(operand),
        Body::Length(length) => fill(&mut record.bytes, *length, random, filler),
    }
    let end = record.bytes.len();
    record.actions.push(Action {
        kind: step.kind,
        is_of_object: step.is_of_object,
        key: start..middle,
        value: middle..end,
    });
}

/// The first `random` percent are random, and the rest is always the same. Zlib at its fastest
/// halves the values in the recording, as if this were 50, but their payloads were made up as well.
fn fill(bytes: &mut Vec<u8>, length: usize, random: usize, filler: &mut Random) {
    const TEXT: &[u8] = &[b'x'; 2048];
    let random = if length <= 16 {
        length
    } else {
        length * random / 100
    };
    let end = bytes.len() + random;
    while bytes.len() < end {
        bytes.extend_from_slice(&filler.next().to_le_bytes());
    }
    bytes.truncate(end);
    bytes.extend_from_slice(&TEXT[..length - random]);
}
