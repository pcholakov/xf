//! The thread that a store lends its work to.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{Receiver, Sender, TryRecvError, channel};
use std::thread::JoinHandle;

use crate::{Error, Shared, ffi};

/// How much the thread does before it looks whether the store is being closed.
const SLICE_BYTES: u64 = 4 << 20;

/// Does a store's compaction, and makes its tables, on a thread of its own.
pub(crate) struct Helper {
    lent: Sender<u64>,
    /// Each loan comes back, with whether it is over.
    back: Receiver<(u64, bool)>,
    is_out: bool,
    is_closing: Arc<AtomicBool>,
    thread: JoinHandle<()>,
}

impl Helper {
    pub fn start(shared: &Arc<Shared>) -> std::io::Result<Helper> {
        let (lent, to_do) = channel();
        let (done, back) = channel();
        let is_closing = Arc::new(AtomicBool::new(false));
        let (shared, closing) = (shared.clone(), is_closing.clone());
        let thread = std::thread::Builder::new()
            .name("xf-helper".into())
            .spawn(move || {
                for loan in to_do {
                    // After a trap or a panic, `take_back` says why.
                    let is_over = loop {
                        match ffi::loan_advance(&shared, loan, SLICE_BYTES) {
                            Ok(true) if closing.load(Ordering::Relaxed) => break false,
                            Ok(true) => {}
                            Ok(false) | Err(_) => break true,
                        }
                    };
                    if done.send((loan, is_over)).is_err() {
                        return;
                    }
                }
            })?;
        Ok(Helper {
            lent,
            back,
            is_out: false,
            is_closing,
            thread,
        })
    }

    /// Takes finished work back, and lends out what comes next. If `must_wait`, waits for the work
    /// that is out.
    pub fn turn(&mut self, shared: &Shared, store: u64, must_wait: bool) -> Result<(), Error> {
        if self.is_out {
            let back = match self.back.try_recv() {
                Err(TryRecvError::Empty) if must_wait => self.back.recv().ok(),
                Err(TryRecvError::Empty) => return Ok(()),
                other => other.ok(),
            };
            let (loan, is_over) = back.expect("the thread returns every loan");
            self.is_out = false;
            ffi::take_back(shared, store, loan, is_over)?;
        }
        if let Some(loan) = ffi::lend(shared, store)? {
            self.lent.send(loan).expect("the thread waits for loans");
            self.is_out = true;
        }
        Ok(())
    }

    /// Ends the thread. The store can only be closed after this.
    pub fn stop(self, shared: &Shared, store: u64) {
        self.is_closing.store(true, Ordering::Relaxed);
        if self.is_out
            && let Ok((loan, _)) = self.back.recv()
        {
            // Fails only if the store has stopped, and then nothing of it is given back.
            let _ = ffi::take_back(shared, store, loan, false);
        }
        drop(self.lent);
        self.thread
            .join()
            .expect("the thread catches every failure");
    }
}
