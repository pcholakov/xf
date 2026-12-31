//! The thread that a store lends its work to.

use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::{Arc, Condvar, Mutex, MutexGuard, PoisonError};
use std::thread::JoinHandle;

use crate::ffi::{self, LoanId};
use crate::{Error, Shared, Stop, message_of};

/// How much the thread does before it says so, and looks whether the store is being closed.
const SLICE_BYTES: u64 = 256 << 10;

/// Does a store's compaction, and makes its tables, on a thread of its own.
pub(crate) struct Helper {
    desk: Arc<Desk>,
    /// The `slices` that the store knows of.
    slices_seen: u64,
    thread: JoinHandle<()>,
}

/// Where the store and the thread hand a loan to each other. There is one at most, so nothing here
/// grows or allocates.
///
/// They never wait for each other at once: the thread only waits while it has no loan, and the
/// store only while the thread has one.
#[derive(Default)]
struct Desk {
    state: Mutex<State>,
    changed: Condvar,
}

#[derive(Default)]
struct State {
    loan: Loan,
    /// How many slices the thread has done, of all loans.
    slices: u64,
    is_closing: bool,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Loan {
    #[default]
    None,
    /// The thread has it.
    Out(LoanId),
    /// The thread is done with it.
    Back(LoanId),
}

impl Desk {
    fn lock(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn wait<'a>(&self, state: MutexGuard<'a, State>) -> MutexGuard<'a, State> {
        let state = self.changed.wait(state);
        state.unwrap_or_else(PoisonError::into_inner)
    }

    /// For the store. Gives the thread its next loan.
    fn lend(&self, loan: LoanId) {
        let mut state = self.lock();
        assert_eq!(state.loan, Loan::None, "one loan at a time");
        state.loan = Loan::Out(loan);
        self.changed.notify_one();
    }

    /// For the store. Where the loan is, which this takes if it is back. If `must_wait`, waits
    /// until the thread has done more than the `seen` slices, or has no loan.
    fn take(&self, seen: &mut u64, must_wait: bool) -> Loan {
        let mut state = self.lock();
        while must_wait && matches!(state.loan, Loan::Out(_)) && state.slices == *seen {
            state = self.wait(state);
        }
        *seen = state.slices;
        let loan = state.loan;
        if let Loan::Back(_) = loan {
            state.loan = Loan::None;
        }
        loan
    }

    /// For the store. The thread gives its loan back after this slice, and ends.
    fn close(&self) {
        self.lock().is_closing = true;
        self.changed.notify_one();
    }

    /// For the thread. Works on every loan until the desk closes. `advance` does a slice, and
    /// returns whether some is left.
    fn serve(&self, mut advance: impl FnMut(LoanId) -> bool) {
        let mut state = self.lock();
        loop {
            match state.loan {
                Loan::Out(loan) if state.is_closing => state.loan = Loan::Back(loan),
                Loan::Out(loan) => {
                    drop(state);
                    let is_over = !advance(loan);
                    state = self.lock();
                    state.slices += 1;
                    if is_over {
                        state.loan = Loan::Back(loan);
                    }
                    self.changed.notify_one();
                }
                Loan::None | Loan::Back(_) if state.is_closing => return,
                Loan::None | Loan::Back(_) => state = self.wait(state),
            }
        }
    }

    /// For the thread. The same as `serve`, but if that panics, the store stops and gets its loan
    /// back, instead of waiting for it for ever.
    fn serve_or_stop(&self, shared: &Shared, advance: impl FnMut(LoanId) -> bool) {
        let served = catch_unwind(AssertUnwindSafe(|| self.serve(advance)));
        if let Err(payload) = served {
            // Before the loan is back, so that the store cannot go on with it.
            let message = format!("the helper thread panicked: {}", message_of(&*payload));
            // A payload whose `Drop` panics must not escape before stopping the store.
            std::mem::forget(payload);
            let _ = shared.stop.set(Stop::Trapped(message));
            let mut state = self.lock();
            if let Loan::Out(loan) = state.loan {
                state.loan = Loan::Back(loan);
            }
            self.changed.notify_one();
        }
    }
}

impl Helper {
    pub fn start(shared: &Arc<Shared>) -> std::io::Result<Helper> {
        let desk = Arc::new(Desk::default());
        let (shared, theirs) = (shared.clone(), desk.clone());
        let thread = std::thread::Builder::new()
            .name("xf-helper".into())
            .spawn(move || {
                theirs.serve_or_stop(&shared, |loan| {
                    // After a trap or a panic of an operator, `take_back` says why.
                    ffi::loan_advance(&shared, loan, SLICE_BYTES) == Ok(true)
                });
            })?;
        Ok(Helper {
            desk,
            slices_seen: 0,
            thread,
        })
    }

    /// Takes finished work back, and lends out what comes next. If `must_wait`, waits until the
    /// thread has done something since the last call. Only the first call can fail with
    /// [`Error::TooMany`], since the store keeps the slot of its loans.
    pub fn turn(&mut self, shared: &Shared, store: u64, must_wait: bool) -> Result<(), Error> {
        match self.desk.take(&mut self.slices_seen, must_wait) {
            Loan::Out(_) => return Ok(()),
            Loan::Back(loan) => ffi::take_back(shared, store, loan, true)?,
            Loan::None => {}
        }
        if let Some(loan) = ffi::lend(shared, store)? {
            self.desk.lend(loan);
        }
        Ok(())
    }

    /// Ends the thread. The store can only be closed after this.
    pub fn stop(mut self, shared: &Shared, store: u64) {
        self.desk.close();
        self.thread
            .join()
            .expect("the thread catches every failure");
        if let Loan::Back(loan) = self.desk.take(&mut self.slices_seen, false) {
            // Fails only if the store has stopped, and then nothing of it is given back.
            let _ = ffi::take_back(shared, store, loan, false);
        }
    }
}

#[cfg(test)]
mod tests {
    use std::sync::atomic::{AtomicU64, Ordering};
    use std::sync::mpsc;
    use std::thread;
    use std::time::Duration;

    use super::*;
    use crate::{Operators, Output};

    const fn loan(serial: u64) -> LoanId {
        LoanId { slot: 7, serial }
    }

    /// Fails the test, instead of hanging it, if `f` waits forever.
    fn in_time(f: impl FnOnce() + Send + 'static) {
        let (sender, receiver) = mpsc::channel();
        let thread = thread::spawn(move || {
            f();
            let _ = sender.send(());
        });
        let ended = receiver.recv_timeout(Duration::from_secs(60));
        assert_ne!(ended, Err(mpsc::RecvTimeoutError::Timeout), "it hangs");
        thread.join().unwrap();
    }

    /// Loans of zero to four slices, while the store waits, looks or lets time pass. Every loan
    /// comes back once, and a wait never misses what was done before it.
    #[test]
    fn every_loan_comes_back_and_no_wait_lasts_forever() {
        in_time(|| {
            let (desk, done) = (Desk::default(), AtomicU64::new(0));
            thread::scope(|scope| {
                scope.spawn(|| {
                    let mut left = None;
                    desk.serve(|loan| {
                        let slices = left.unwrap_or(loan.serial % 5);
                        done.fetch_add(1, Ordering::Relaxed);
                        left = (slices > 0).then(|| slices - 1);
                        left.is_some()
                    });
                });
                let mut seen = 0;
                for serial in 0..50_000 {
                    desk.lend(loan(serial));
                    let mut turn = serial;
                    let back = loop {
                        // Sometimes long enough that the thread is done before the wait.
                        (0..turn * 7919 % 301).for_each(|_| std::hint::spin_loop());
                        turn += 1;
                        match desk.take(&mut seen, turn % 3 > 0) {
                            Loan::Out(_) => {}
                            other => break other,
                        }
                    };
                    assert_eq!(back, Loan::Back(loan(serial)));
                    assert_eq!(desk.take(&mut seen, true), Loan::None);
                }
                assert_eq!(seen, done.load(Ordering::Relaxed));
                desk.close();
            });
        });
    }

    /// What the thread did before the store waits counts. It does no more until the wait is over.
    #[test]
    fn a_wait_ends_at_once_if_a_slice_was_done_before_it() {
        in_time(|| {
            let desk = Desk::default();
            let (go_on, wait_is_over) = mpsc::channel();
            thread::scope(|scope| {
                let mut slices = 0;
                let desk = &desk;
                scope.spawn(move || {
                    desk.serve(|_| {
                        slices += 1;
                        slices == 1 || wait_is_over.recv().is_err()
                    });
                });
                desk.lend(loan(1));
                while desk.lock().slices == 0 {
                    thread::yield_now();
                }
                let mut seen = 0;
                assert_eq!(desk.take(&mut seen, true), Loan::Out(loan(1)));
                go_on.send(()).unwrap();
                assert_eq!(desk.take(&mut seen, true), Loan::Back(loan(1)));
                desk.close();
            });
        });
    }

    /// The desk closes before the thread sees the loan, or in the middle of a slice.
    #[test]
    fn a_loan_that_is_out_comes_back_when_the_desk_closes() {
        in_time(|| {
            let desk = Desk::default();
            desk.lend(loan(1));
            desk.close();
            desk.serve(|_| panic!("no more work after the desk closes"));
            assert_eq!(desk.take(&mut 0, true), Loan::Back(loan(1)));

            let desk = Desk::default();
            desk.lend(loan(2));
            desk.serve(|_| {
                desk.close();
                true
            });
            assert_eq!(desk.take(&mut 0, true), Loan::Back(loan(2)));
        });
    }

    struct Nothing;

    impl Operators for Nothing {
        fn id(&self) -> u64 {
            0
        }
        fn apply(&self, _: &[u8], _: Option<&[u8]>, _: &[u8], _: &mut Output<'_>) {}
        fn combine(&self, _: &[u8], _: &[u8], _: &[u8], _: &mut Output<'_>) {}
        fn keep(&self, _: &[u8], _: &[u8]) -> bool {
            true
        }
    }

    #[test]
    fn a_thread_that_panics_stops_the_store_and_returns_its_loan() {
        in_time(|| {
            let (desk, shared) = (Desk::default(), Shared::new(Nothing));
            thread::scope(|scope| {
                scope.spawn(|| desk.serve_or_stop(&shared, |_| panic!("by surprise")));
                desk.lend(loan(1));
                assert_eq!(desk.take(&mut 0, true), Loan::Back(loan(1)));
            });
            let message = "the helper thread panicked: by surprise".to_string();
            assert_eq!(shared.stop.get(), Some(&Stop::Trapped(message)));
        });
    }
}
