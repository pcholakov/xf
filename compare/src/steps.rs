//! No engine: keeps the records as a file of steps, which `trial/` reads. See
//! `trial/workload.blood` for the format. Reads find nothing, and are left out.

use std::fs::File;
use std::io::{self, BufWriter, Write};
use std::path::Path;

use crate::engine::{Digest, Engine, Failure};
use crate::script::Kind;

const RECORD: u8 = 1;

pub struct Steps {
    file: BufWriter<File>,
    /// The step of the record that is being written.
    step: Vec<u8>,
    /// The first error in writing the file. The writer would lose what it could not write, and a
    /// later flush could still succeed.
    error: Option<io::Error>,
}

impl Steps {
    pub fn create(path: &Path) -> Result<Self, Failure> {
        let file = BufWriter::new(File::create_new(path)?);
        Ok(Steps {
            file,
            step: vec![RECORD, 0],
            error: None,
        })
    }
}

impl Engine for Steps {
    fn begin(&mut self) -> Result<(), Failure> {
        Ok(())
    }

    fn get(&mut self, _key: &[u8], _seen: &mut Digest) -> Result<(), Failure> {
        Ok(())
    }

    fn scan(&mut self, _prefix: &[u8], _seen: &mut Digest) -> Result<(), Failure> {
        Ok(())
    }

    fn write(&mut self, kind: Kind, key: &[u8], value: &[u8]) {
        self.step.push(match kind {
            Kind::Put => 1,
            Kind::Delete | Kind::SingleDelete => 2,
            Kind::Merge => 3,
            Kind::Get | Kind::Scan => unreachable!("not a write"),
        });
        for part in [key, value] {
            let length = u32::try_from(part.len()).expect("a key or value is far below 4 GiB");
            self.step.extend_from_slice(&length.to_le_bytes());
            self.step.extend_from_slice(part);
        }
    }

    fn end_record(&mut self) {
        let length = u32::try_from(self.step.len()).expect("a record is far below 4 GiB");
        if self.error.is_none() {
            let written = self.file.write_all(&length.to_le_bytes());
            self.error = written.and_then(|()| self.file.write_all(&self.step)).err();
        }
        self.step.truncate(2);
    }

    fn commit(&mut self) -> Result<(), Failure> {
        Ok(())
    }

    fn settle(&mut self) -> Result<(), Failure> {
        match self.error.take() {
            Some(error) => Err(error.into()),
            None => Ok(self.file.flush()?),
        }
    }
}
