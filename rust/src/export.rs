//! Copies of a store for other processes and machines.

use std::path::Path;
use std::sync::Arc;

use crate::{Error, Shared, ffi};

/// A root's name, and the last record it covers. Equal on every replica at the same LSN.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Root {
    /// The last record that it covers.
    pub lsn: u64,
    /// The hash that names it.
    pub id: [u8; 32],
}

/// What an export wrote, and what was there already.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ExportCount {
    /// Tables that were written.
    pub tables_copied: u64,
    /// Their size.
    pub bytes_copied: u64,
    /// Tables that an earlier export had left.
    pub tables_kept: u64,
    /// Their size.
    pub bytes_kept: u64,
}

/// The published root of a store, on its way to another directory: see
/// [`Store::export`](crate::Store::export).
///
/// Its tables stay on the store's disk until this is dropped or the store is closed, even if the
/// store has long replaced them. So drop it soon.
///
/// If the store stops with [`Stop::OperatorPanicked`](crate::Stop) or
/// [`Stop::Trapped`](crate::Stop), so does this. A copy that is under way on another thread goes on
/// for a while, even if the directory is opened again meanwhile and tables that it needs are
/// deleted. Then it fails with [`Error::Stopped`] in any case. What it leaves in its target is
/// either a whole export or none, because it checks every byte and writes the root last.
pub struct Export {
    raw: u64,
    root: Root,
    shared: Arc<Shared>,
}

impl Export {
    pub(crate) fn new(raw: u64, shared: &Arc<Shared>) -> Result<Export, Error> {
        let none = Root {
            lsn: 0,
            id: [0; 32],
        };
        let mut export = Export {
            raw,
            root: none,
            shared: shared.clone(),
        };
        export.root = ffi::export_root(shared, raw)?;
        Ok(export)
    }

    /// The root that is exported. Whoever imports it has to name it.
    pub fn root(&self) -> Root {
        self.root
    }

    /// Copies the root to the directory `to`, and returns once it is durable there. The directory
    /// above must exist and be durable, and `to` must hold exports or not exist.
    ///
    /// It may run on another thread than the store, which goes on. It copies only tables that the
    /// newest export in `to` does not have. After a failure it may be called again.
    pub fn copy_to(&mut self, to: &Path) -> Result<ExportCount, Error> {
        ffi::export_copy_to(&self.shared, self.raw, to)
    }
}

impl Drop for Export {
    fn drop(&mut self) {
        ffi::export_release(&self.shared, self.raw);
    }
}

/// The exports in a directory, oldest first. Reads names only, so one may turn out to be damaged.
///
/// One that no [`Export::copy_to`] has reported can be here too, and may be gone after a crash. So
/// trim a log by what `copy_to` reported, never by this.
pub fn exports_in(path: &Path) -> Result<Vec<Root>, Error> {
    ffi::exports_in(path)
}
