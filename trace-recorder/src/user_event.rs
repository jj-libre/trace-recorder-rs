//! User events, shown in Tracealyzer grouped by channel.

use core::ptr;

use crate::{Error, Recorder, sys};

impl Recorder {
    /// Registers a user event channel.
    ///
    /// Each channel uses one slot of the recorder's entry table; this fails if
    /// the table is full. The name ends at its first NUL byte, if any, and
    /// long names are truncated.
    ///
    /// Does nothing if user events are disabled.
    pub fn user_event_channel(&self, name: &str) -> Result<Channel, Error> {
        let mut handle = ptr::null_mut();
        // SAFETY: The recorder is initialized, `name` is valid for reads of
        // `name.len()` bytes, and `handle` is valid for writes.
        crate::recorder::check(unsafe {
            sys::trc_rs_user_event_channel_register(name.as_ptr().cast(), name.len(), &mut handle)
        })?;
        Ok(Channel(handle))
    }
}

/// A user event channel, returned by [`Recorder::user_event_channel`].
#[derive(Clone, Copy, Debug)]
pub struct Channel(sys::TraceStringHandle_t);

// SAFETY: The handle is null or points into the recorder's entry table,
// which lives for the whole program. It is only passed to `trc_rs_print`,
// which runs inside the recorder's critical section.
unsafe impl Send for Channel {}
// SAFETY: See `Send`.
unsafe impl Sync for Channel {}

impl Channel {
    /// Records `message` as a user event on this channel. The message ends at
    /// its first NUL byte, if any, and long messages are truncated.
    ///
    /// Can be called from interrupt handlers. The event is dropped if tracing
    /// isn't running or there's no room for it.
    pub fn print(&self, message: &str) {
        // SAFETY: The handle comes from `Recorder::user_event_channel`, and `message` is
        // valid for reads of `message.len()` bytes.
        unsafe { sys::trc_rs_print(self.0, message.as_ptr().cast(), message.len()) }
    }
}
