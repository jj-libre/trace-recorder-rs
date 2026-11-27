//! User events: application logging into the trace, shown in Tracealyzer as
//! labels grouped by channel.
//!
//! - [`UserEventChannel::print`] records plain text.
//! - [`printf!`](crate::printf) copies a format and its arguments into the
//!   event.
//! - [`fixed_format!`](crate::fixed_format) registers a format once, so that
//!   [`UserEventChannel::print_fixed`] records only its handle.
//! - [`print_compact!`](crate::print_compact) records the addresses of channel
//!   and format, which Tracealyzer reads from the program's ELF file.

mod compact;
mod fixed;
mod format;
mod printf;

pub use compact::{ElfError, check_channel, check_compact_format, nul_terminated, print_compact};
pub use fixed::{FixedArgs, FixedFormat, fixed_signature};
pub use format::{PrintfArg, word};
pub use printf::check_format;

use crate::{CreateError, Recorder, sys};

impl<S> Recorder<S> {
    /// Registers a user event channel.
    ///
    /// Each channel uses one slot of the recorder's entry table. The name ends
    /// at its first NUL byte, if any, and long names are truncated. A channel
    /// registered while tracing runs gets its name in Tracealyzer only if the
    /// event that records the name isn't dropped, so register channels before
    /// tracing starts.
    ///
    /// Does nothing if user events are disabled.
    ///
    /// # Errors
    ///
    /// [`CreateError::EntryTableFull`] if the entry table is full.
    pub fn user_event_channel(&self, name: &str) -> Result<UserEventChannel, CreateError> {
        self.register_string(name).map(UserEventChannel)
    }

    /// Registers a string for the `%s` placeholder of [`printf!`](crate::printf)
    /// and [`UserEventChannel::print_fixed`].
    ///
    /// Each string uses one slot of the recorder's entry table, even if the
    /// same text is registered again. The text ends at its first NUL byte, if
    /// any, and long text is truncated. A string registered while tracing runs
    /// gets its text in Tracealyzer only if the event that records the text
    /// isn't dropped, so register strings before tracing starts.
    ///
    /// Does nothing if user events are disabled.
    ///
    /// # Errors
    ///
    /// [`CreateError::EntryTableFull`] if the entry table is full.
    pub fn trace_string(&self, text: &str) -> Result<TraceString, CreateError> {
        self.register_string(text).map(TraceString)
    }

    fn register_string(&self, text: &str) -> Result<sys::TraceStringHandle_t, CreateError> {
        crate::recorder::create(|handle| {
            // SAFETY: The recorder is initialized, `text` is valid for reads of
            // `text.len()` bytes, and `handle` is valid for writes.
            unsafe { sys::trc_rs_string_register(text.as_ptr().cast(), text.len(), handle) }
        })
    }
}

/// A user event channel, returned by [`Recorder::user_event_channel`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct UserEventChannel(sys::TraceStringHandle_t);

// SAFETY: The handle is null or points into the recorder's entry table,
// which lives for the whole program. It is only passed to `trc_rs_print`,
// `trc_rs_printf` and `trc_rs_print_fixed`, which run inside the recorder's
// critical section.
unsafe impl Send for UserEventChannel {}
// SAFETY: See `Send`.
unsafe impl Sync for UserEventChannel {}

impl UserEventChannel {
    /// Records `message` as a user event on this channel. The message ends at
    /// its first NUL byte, if any, and long messages are truncated.
    ///
    /// Can be called from interrupt handlers. The event is dropped if tracing
    /// isn't running or there's no room for it.
    pub fn print(&self, message: &str) {
        // SAFETY: The handle comes from `Recorder::user_event_channel`, and
        // `message` is valid for reads of `message.len()` bytes.
        unsafe { sys::trc_rs_print(self.0, message.as_ptr().cast(), message.len()) }
    }
}

/// A string for the `%s` placeholder of [`printf!`](crate::printf) and
/// [`UserEventChannel::print_fixed`], returned by [`Recorder::trace_string`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TraceString(sys::TraceStringHandle_t);

// SAFETY: The handle is null or points into the recorder's entry table,
// which lives for the whole program. It is only recorded as an argument and
// never dereferenced.
unsafe impl Send for TraceString {}
// SAFETY: See `Send`.
unsafe impl Sync for TraceString {}

const MAX_ARGUMENTS: usize = sys::TRC_RS_PRINTF_MAX_ARGS as usize;
const MAX_FORMAT_LENGTH: usize = sys::TRC_RS_PRINT_MAX_LENGTH as usize;
const MAX_FIXED_ARGUMENTS: usize = sys::TRC_RS_PRINT_FIXED_MAX_ARGS as usize;
const MAX_SYMBOL_LENGTH: usize = sys::TRC_CFG_ENTRY_SYMBOL_MAX_LENGTH as usize;

mod sealed {
    pub trait Sealed {}
}
