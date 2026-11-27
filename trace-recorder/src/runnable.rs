//! Runnables: named pieces of work that a task runs, one at a time.

use core::marker::PhantomData;

use crate::{CreateError, Recorder, sys};

impl<S> Recorder<S> {
    /// Creates a runnable, owned by the current task: `main` once the recorder
    /// is enabled, or the task last switched in with
    /// [`Task::switch_in`](crate::task::Task::switch_in).
    ///
    /// Each runnable uses one slot of the recorder's entry table. The name ends
    /// at its first NUL byte, if any, and long names are truncated.
    ///
    /// Does nothing if the recorder is disabled.
    ///
    /// # Errors
    ///
    /// [`CreateError::EntryTableFull`] if the entry table is full.
    pub fn runnable(&self, name: &str) -> Result<Runnable, CreateError> {
        crate::recorder::create(|handle| {
            // SAFETY: The recorder is initialized, `name` is valid for reads of
            // `name.len()` bytes, and `handle` is valid for writes.
            unsafe { sys::trc_rs_runnable_register(name.as_ptr().cast(), name.len(), handle) }
        })
        .map(Runnable)
    }
}

/// A runnable, returned by [`Recorder::runnable`].
///
/// The recorder doesn't check where a runnable runs. Create it, start it
/// and drop its guard while its owning task is current and no ISR recorded
/// with [`Isr::enter`](crate::isr::Isr::enter) is running. A task runs one
/// runnable at a time; starting another before the guard is dropped records
/// events that Tracealyzer can't match.
///
/// ```ignore
/// let recorder = recorder.enable(Start::Now);
/// let step = recorder.runnable("step")?;
///
/// loop {
///     let _step = step.start();
///     // ...
/// }
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Runnable(sys::TraceRunnableHandle_t);

// SAFETY: The handle is null or points into the recorder's entry table, which
// lives for the whole program. It is only passed to `trc_rs_runnable_start`,
// which runs inside the recorder's critical section.
unsafe impl Send for Runnable {}
// SAFETY: See `Send`.
unsafe impl Sync for Runnable {}

impl Runnable {
    /// Records that the owning task starts running the runnable; it stops when
    /// the returned guard is dropped. A task switch or ISR may happen in
    /// between.
    ///
    /// Nothing is recorded, not even the stop, if tracing isn't running or
    /// there's no room for the start.
    #[must_use = "the runnable stops when the guard is dropped"]
    pub fn start(&self) -> RunnableGuard {
        // SAFETY: The handle comes from `Recorder::runnable`.
        let began = !self.0.is_null()
            && crate::recorder::succeeded(unsafe { sys::trc_rs_runnable_start(self.0) });
        RunnableGuard {
            began,
            _not_send: PhantomData,
        }
    }
}

/// Stops the runnable started by [`Runnable::start`] when dropped.
#[must_use = "the runnable stops when the guard is dropped"]
#[derive(Debug)]
pub struct RunnableGuard {
    began: bool,
    _not_send: PhantomData<*const ()>,
}

impl Drop for RunnableGuard {
    fn drop(&mut self) {
        if self.began {
            // SAFETY: The recorder is initialized, because a runnable began.
            unsafe { sys::trc_rs_runnable_stop() }
        }
    }
}
