//! Initializing and enabling the recorder.

use core::cell::Cell;
use core::ffi::CStr;

use critical_section::Mutex;

use crate::sys;

static INITIALIZED: Mutex<Cell<bool>> = Mutex::new(Cell::new(false));

/// Initializes the recorder.
///
/// Succeeds only once per program; a failed initialization can't be retried,
/// because the recorder may be left partly initialized.
///
/// With `TRC_RECORDER_BUFFER_ALLOCATION_CUSTOM`, call `sys::xTraceSetBuffer`
/// first; otherwise this fails.
pub fn init() -> Result<Recorder, Error> {
    if critical_section::with(|cs| INITIALIZED.borrow(cs).replace(true)) {
        return Err(Error::AlreadyInitialized);
    }
    // SAFETY: Called once, before any other recorder function.
    check(unsafe { sys::trc_rs_initialize() })?;
    #[cfg(feature = "rtos-trace")]
    crate::rtos_trace::initialize()?;
    Ok(Recorder { enabled: false })
}

/// The initialized recorder. There is only one, returned by [`init`].
#[derive(Debug)]
pub struct Recorder {
    enabled: bool,
}

impl Recorder {
    /// Enables tracing.
    ///
    /// Can only be called once, even if it fails. After it succeeds, the host
    /// starts and stops tracing through [`poll`](Self::poll).
    ///
    /// Makes `main` the current task on every core, so call it before
    /// switching to other tasks.
    pub fn enable(&mut self, start: Start) -> Result<(), Error> {
        if self.enabled {
            return Err(Error::AlreadyEnabled);
        }
        self.enabled = true;
        let start = match start {
            Start::Now => sys::TRC_START,
            Start::FromHost => sys::TRC_START_FROM_HOST,
            Start::AwaitHost => sys::TRC_START_AWAIT_HOST,
        };
        // SAFETY: The recorder is initialized.
        check(unsafe { sys::trc_rs_enable(start) })
    }

    /// Handles commands from the host, such as starting and stopping tracing.
    /// Call it regularly.
    pub fn poll(&mut self) -> Result<(), Error> {
        // SAFETY: The recorder is initialized.
        check(unsafe { sys::trc_rs_poll() })
    }

    /// Stops tracing, like the host's stop command. The host can start it
    /// again through [`poll`](Self::poll).
    ///
    /// Does nothing if tracing isn't running.
    pub fn stop(&mut self) {
        // SAFETY: The recorder is initialized.
        unsafe { sys::trc_rs_stop() }
    }

    /// Returns the error that the recorder reported, if any, and clears it.
    ///
    /// The recorder stops tracing on an error, such as nesting ISRs too
    /// deeply, and keeps the error until it's taken; until then, further
    /// errors are ignored and don't stop tracing. These errors are separate
    /// from the [`Error`]s that calls return.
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

/// A failed recorder call.
#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
#[non_exhaustive]
pub enum Error {
    /// [`init`] was already called.
    #[error("the recorder is already initialized")]
    AlreadyInitialized,
    /// [`Recorder::enable`] was already called.
    #[error("the recorder is already enabled")]
    AlreadyEnabled,
    /// The limits passed to [`Recorder::counter`] don't contain its initial
    /// value.
    #[error("the counter's limits don't contain its initial value")]
    InvalidLimits,
    /// The recorder reported a failure.
    #[error("the recorder reported a failure")]
    Failed,
}

pub(crate) fn check(result: sys::traceResult) -> Result<(), Error> {
    if result == sys::TRC_SUCCESS as sys::traceResult {
        Ok(())
    } else {
        Err(Error::Failed)
    }
}

/// Creates a recorder object with `create`, which writes its handle, and
/// returns the handle.
pub(crate) fn create(
    create: impl FnOnce(&mut sys::TraceHandleBaseType_t) -> sys::traceResult,
) -> Result<sys::TraceHandleBaseType_t, Error> {
    let mut handle = core::ptr::null_mut();
    check(create(&mut handle))?;
    Ok(handle)
}
