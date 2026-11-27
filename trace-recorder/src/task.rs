//! Tasks, shown in Tracealyzer as their own contexts.

use core::num::NonZeroUsize;
use core::ptr;

use crate::{Recorder, sys};

impl<S> Recorder<S> {
    /// Registers a task with its name and priority, as shown in Tracealyzer.
    ///
    /// `id` identifies the task in the trace; use an address the task owns,
    /// such as its control block. Each task uses one slot of the recorder's
    /// entry table. The name ends at its first NUL byte, if any, and long
    /// names are truncated.
    ///
    /// Does nothing if the recorder is disabled.
    ///
    /// # Errors
    ///
    /// - [`TaskError::IdUnavailable`] if a registered task or object already
    ///   uses `id`.
    /// - [`TaskError::EntryTableFull`] if the entry table is full.
    pub fn register_task(
        &self,
        id: NonZeroUsize,
        name: &str,
        priority: u32,
    ) -> Result<Task, TaskError> {
        let mut handle = ptr::null_mut();
        // SAFETY: The recorder is initialized, `name` is valid for reads of
        // `name.len()` bytes, and `handle` is valid for writes. The recorder
        // never dereferences `id`.
        let result = unsafe {
            sys::trc_rs_task_register(
                ptr::without_provenance_mut(id.get()),
                name.as_ptr().cast(),
                name.len(),
                priority,
                &raw mut handle,
            )
        };
        if result == sys::traceResult::from(sys::TRC_RS_ID_UNAVAILABLE) {
            Err(TaskError::IdUnavailable)
        } else if crate::recorder::succeeded(result) {
            Ok(Task(handle))
        } else {
            Err(TaskError::EntryTableFull)
        }
    }
}

/// A failed [`Recorder::register_task`] call.
#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
#[non_exhaustive]
pub enum TaskError {
    /// The ID is reserved or a registered task or object already uses it.
    #[error("the task ID is unavailable")]
    IdUnavailable,
    /// The recorder's entry table has no free slot.
    #[error("the recorder's entry table is full")]
    EntryTableFull,
}

/// A task, returned by [`Recorder::register_task`].
///
/// ```ignore
/// let worker = recorder.register_task(id, "worker", 3)?;
///
/// worker.ready();
/// worker.switch_in();
/// ```
#[derive(Debug)]
pub struct Task(pub(crate) sys::TraceTaskHandle_t);

// SAFETY: The handle is null or points into the recorder's entry table, which
// lives for the whole program. It is only passed to the shim's task functions,
// which run inside the recorder's critical section.
unsafe impl Send for Task {}
// SAFETY: See `Send`.
unsafe impl Sync for Task {}

impl Task {
    /// Records that the task became ready to run.
    ///
    /// Can be called from interrupt handlers. The event is dropped if tracing
    /// isn't running or there's no room for it.
    pub fn ready(&self) {
        // SAFETY: The handle comes from `Recorder::register_task`.
        unsafe { sys::trc_rs_task_ready(self.0) }
    }

    /// Records that the task starts running.
    ///
    /// Can be called from interrupt handlers. The task becomes the current one
    /// even while tracing isn't running; the event is dropped then, or if
    /// there's no room for it.
    pub fn switch_in(&self) {
        // SAFETY: The handle comes from `Recorder::register_task`.
        unsafe { sys::trc_rs_task_switch(self.0) }
    }

    /// Records that the task finished one instance of its work, such as
    /// handling one request, so that Tracealyzer shows the next instance
    /// separately, even without a task switch in between.
    ///
    /// Call it from the task itself: it does nothing unless the task is the
    /// current one and no ISR recorded with
    /// [`Isr::enter`](crate::isr::Isr::enter) is running. The event is dropped
    /// if tracing isn't running or there's no room for it.
    pub fn finish_instance(&self) {
        // SAFETY: The handle comes from `Recorder::register_task`.
        unsafe { sys::trc_rs_task_instance_finished(self.0) }
    }

    /// Renames the task. The name ends at its first NUL byte, if any, and long
    /// names are truncated.
    pub fn set_name(&self, name: &str) {
        // SAFETY: The handle comes from `Recorder::register_task`, and `name`
        // is valid for reads of `name.len()` bytes.
        unsafe { sys::trc_rs_task_set_name(self.0, name.as_ptr().cast(), name.len()) }
    }

    /// Changes the task's priority. Later switches record the new priority.
    pub fn set_priority(&self, priority: u32) {
        // SAFETY: The handle comes from `Recorder::register_task`.
        unsafe { sys::trc_rs_task_set_priority(self.0, priority) }
    }

    /// Unregisters the task and frees its slot, so that its ID can be used
    /// again. If it is the current task, no task is current afterwards.
    pub fn unregister(self) {
        // SAFETY: The handle comes from `Recorder::register_task` and is
        // consumed here.
        unsafe { sys::trc_rs_task_unregister(self.0) }
    }
}
