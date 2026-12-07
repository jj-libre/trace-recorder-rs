//! Initializing and enabling the recorder.

use core::cell::Cell;
use core::ffi::CStr;
use core::marker::PhantomData;

use critical_section::Mutex;

use crate::sys;

const _: () = {
    assert!(
        sys::TRC_CFG_CORE_COUNT == 1,
        "trace-recorder needs TRC_CFG_CORE_COUNT 1"
    );
    if sys::TRC_USE_TRACEALYZER_RECORDER != 0 {
        assert!(
            sys::TRC_CFG_RECORDER_BUFFER_ALLOCATION == sys::TRC_RECORDER_BUFFER_ALLOCATION_STATIC,
            "trace-recorder needs static recorder allocation; place the recorder data with \
             TRC_CFG_RECORDER_DATA_ATTRIBUTE"
        );
        assert!(
            sys::TRC_CFG_RECORDER_DATA_INIT != 0,
            "trace-recorder needs TRC_CFG_RECORDER_DATA_INIT 1"
        );
    }
};

static INITIALIZED: Mutex<Cell<bool>> = Mutex::new(Cell::new(false));

/// Initializes the recorder.
///
/// # Errors
///
/// [`InitError::AlreadyInitialized`] if `init` was already called.
///
/// # Panics
///
/// If upstream fails to initialize, which only an invalid configuration
/// header causes.
pub fn init() -> Result<Recorder<Initialized>, InitError> {
    if critical_section::with(|cs| INITIALIZED.borrow(cs).replace(true)) {
        return Err(InitError::AlreadyInitialized);
    }
    // SAFETY: Called once, before any other recorder function.
    let result = unsafe { sys::trc_rs_initialize() };
    assert!(succeeded(result), "the recorder failed to initialize");
    #[cfg(feature = "trace-rtos-trace")]
    crate::trace::rtos_trace::initialize();
    Ok(Recorder { state: PhantomData })
}

/// The recorder. There is only one, returned by [`init`] and then enabled
/// with [`enable`](Recorder::enable).
///
/// Objects can be created in both states; those created before tracing
/// starts are part of the trace from its beginning.
#[derive(Debug)]
pub struct Recorder<S = Enabled> {
    state: PhantomData<S>,
}

/// The state of a [`Recorder`] that is initialized but not enabled yet.
#[derive(Debug)]
pub struct Initialized;

/// The state of an enabled [`Recorder`].
#[derive(Debug)]
pub struct Enabled;

impl Recorder<Initialized> {
    /// Enables tracing. Afterwards, the host starts and stops tracing through
    /// [`poll`](Recorder::poll).
    ///
    /// Registers the `main` task and makes it the current task, so call it
    /// before switching to other tasks. `main` uses one slot of the entry
    /// table; leave one free until then, otherwise the trace has no `main`
    /// task.
    #[must_use = "the host starts and stops tracing through the enabled recorder"]
    pub fn enable(self, start: Start) -> Recorder<Enabled> {
        let start = match start {
            Start::Now => sys::TRC_START,
            Start::FromHost => sys::TRC_START_FROM_HOST,
            Start::AwaitHost => sys::TRC_START_AWAIT_HOST,
        };
        // SAFETY: The recorder is initialized.
        let result = unsafe { sys::trc_rs_enable(start) };
        // Upstream fails only for an invalid start option or a failed stream
        // port read, and neither can happen here.
        debug_assert!(succeeded(result), "enabling the recorder failed");
        Recorder { state: PhantomData }
    }
}

impl Recorder<Enabled> {
    /// Handles commands from the host, such as starting and stopping tracing.
    /// Call it regularly.
    pub fn poll(&mut self) {
        // SAFETY: The recorder is initialized.
        let result = unsafe { sys::trc_rs_poll() };
        // Upstream fails only for a failed stream port read, which can't happen
        // here.
        debug_assert!(succeeded(result), "polling the recorder failed");
    }

    /// Stops tracing, like the host's stop command. The host can start it
    /// again through [`poll`](Self::poll).
    ///
    /// Does nothing if tracing isn't running.
    pub fn stop(&mut self) {
        // SAFETY: The recorder is initialized.
        unsafe { sys::trc_rs_stop() }
    }
}

impl<S> Recorder<S> {
    /// Returns the error that the recorder reported, if any, and clears it.
    ///
    /// The recorder stops tracing on an error, such as nesting ISRs too
    /// deeply, and keeps the error until it's taken; until then, further
    /// errors are ignored and don't stop tracing. These errors are separate
    /// from the errors that calls return.
    pub fn take_error(&mut self) -> Option<&'static str> {
        // SAFETY: The recorder is initialized.
        let description = unsafe { sys::trc_rs_take_error() };
        if description.is_null() {
            return None;
        }
        // SAFETY: The recorder's error descriptions are static, NUL-terminated
        // string literals.
        let description = unsafe { CStr::from_ptr(description) };
        Some(description.to_str().unwrap_or("Recorder error"))
    }
}

/// When tracing starts after [`Recorder::enable`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Start {
    /// Immediately, without waiting for the host.
    Now,
    /// When the host starts it, which [`Recorder::poll`] handles. Doesn't block.
    FromHost,
    /// Blocks until the host starts it, so that the trace includes everything
    /// from this point on.
    AwaitHost,
}

/// A failed [`init`] call.
#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
#[non_exhaustive]
pub enum InitError {
    /// [`init`] was already called.
    #[error("the recorder is already initialized")]
    AlreadyInitialized,
}

/// A failed call that creates or registers an object of the recorder.
#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
#[non_exhaustive]
pub enum CreateError {
    /// The recorder's entry table has no free slot.
    #[error("the recorder's entry table is full")]
    EntryTableFull,
}

/// Whether `name` reaches Tracealyzer whole as the name of an entry: not
/// empty, without NUL bytes, and not longer than the entry table's names.
pub(crate) fn is_whole_entry_name(name: &str) -> bool {
    !name.is_empty()
        && name.len() <= sys::TRC_CFG_ENTRY_SYMBOL_MAX_LENGTH as usize
        && !name.contains('\0')
}

pub(crate) fn succeeded(result: sys::traceResult) -> bool {
    result == sys::traceResult::from(sys::TRC_SUCCESS)
}

/// Creates a recorder object with `create`, which writes its handle, and
/// returns the handle.
pub(crate) fn create(
    create: impl FnOnce(&mut sys::TraceHandleBaseType_t) -> sys::traceResult,
) -> Result<sys::TraceHandleBaseType_t, CreateError> {
    let mut handle = core::ptr::null_mut();
    // Once the recorder is initialized, creating an object fails only if the
    // entry table is full.
    if succeeded(create(&mut handle)) {
        Ok(handle)
    } else {
        Err(CreateError::EntryTableFull)
    }
}
