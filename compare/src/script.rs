//! Reads `session.txt`, which says what it holds.

use crate::gauge;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Get,
    Scan,
    Put,
    Delete,
    /// A delete of a key that was put once since it was last deleted. RocksDB can drop both sooner.
    SingleDelete,
    Merge,
}

/// A part of a key that differs between requests. The position in the list is its slot.
pub const FIELDS: [&str; 23] = [
    "S.partition_key",
    "S.id",
    "S.queue",
    "S.number",
    "S.began",
    "S.ended",
    "S.created",
    "S.changed1",
    "S.changed2",
    "S.message",
    "T.partition_key",
    "T.id",
    "T.queue",
    "T.number",
    "T.began",
    "T.ended",
    "T.created",
    "T.changed1",
    "T.changed2",
    "T.message",
    "object",
    "object_head",
    "object_tail",
];

#[derive(Debug)]
pub enum Part {
    Bytes(Vec<u8>),
    Field(usize),
}

#[derive(Debug)]
pub enum Body {
    /// The length of a value to make up.
    Length(usize),
    Operand(Vec<u8>),
}

#[derive(Debug)]
pub struct Step {
    pub kind: Kind,
    /// Whether the key has the partition key of an object, or of what an object calls.
    pub is_of_object: bool,
    pub key: Vec<Part>,
    pub body: Body,
}

/// The steps for one record of the log.
pub type Record = Vec<Step>;

pub struct Script {
    pub live: Vec<Record>,
    pub retained: Vec<Record>,
}

/// Panics if `session.txt` is malformed, because it is part of this program.
pub fn session(has_indexes: bool) -> Script {
    let (mut live, mut retained) = (Vec::new(), Vec::new());
    let mut records = &mut live;
    for line in include_str!("../session.txt").lines() {
        let words: Vec<&str> = line.split_whitespace().collect();
        match words[..] {
            [] | ["#", ..] => {}
            ["record"] => records.push(Record::new()),
            ["retained"] => records = &mut retained,
            // The secondary indexes and their statistics.
            [_, "xI" | "zR", ..] if !has_indexes => {}
            [verb, table, key, ref rest @ ..] => {
                let step = step(verb, table, key, rest);
                records.last_mut().expect("a record comes first").push(step);
            }
            _ => panic!("odd line: {line}"),
        }
    }
    Script { live, retained }
}

fn step(verb: &str, table: &str, key: &str, rest: &[&str]) -> Step {
    let (kind, body) = match (verb, rest) {
        ("get", []) => (Kind::Get, Body::Length(0)),
        ("scan", []) => (Kind::Scan, Body::Length(0)),
        ("put", [length]) => (Kind::Put, Body::Length(length.parse().expect("a length"))),
        ("delete", []) => (Kind::Delete, Body::Length(0)),
        ("single_delete", []) => (Kind::SingleDelete, Body::Length(0)),
        ("merge", [operand]) => (Kind::Merge, Body::Operand(gauge::sorted(&hex(operand)))),
        _ => panic!("odd step: {verb} {rest:?}"),
    };
    let mut parts = vec![Part::Bytes(table.as_bytes().to_vec())];
    for (i, piece) in key.split(['{', '}']).enumerate() {
        if i % 2 == 1 {
            let slot = FIELDS.iter().position(|name| *name == piece);
            parts.push(Part::Field(slot.expect("a known field")));
        } else if !piece.is_empty() {
            parts.push(Part::Bytes(hex(piece)));
        }
    }
    Step {
        kind,
        is_of_object: key.contains(".partition_key}"),
        key: parts,
        body,
    }
}

fn hex(text: &str) -> Vec<u8> {
    assert!(text.len().is_multiple_of(2), "odd hex: {text}");
    let byte = |i| u8::from_str_radix(&text[i..i + 2], 16).expect("hex");
    (0..text.len()).step_by(2).map(byte).collect()
}
