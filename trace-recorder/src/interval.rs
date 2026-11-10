//! Intervals: spans of time on named channels, grouped into channel sets.

use core::ptr;

use crate::{Error, Recorder, sys};

impl Recorder {
    /// Creates a set of interval channels.
    ///
    /// Each set uses one slot of the recorder's entry table; this fails if the
    /// table is full. The name ends at its first NUL byte, if any, and long
    /// names are truncated.
    ///
    /// Does nothing if the recorder is disabled.
    pub fn interval_channel_set(&self, name: &str) -> Result<ChannelSet, Error> {
        let mut handle = ptr::null_mut();
        // SAFETY: The recorder is initialized, `name` is valid for reads of
        // `name.len()` bytes, and `handle` is valid for writes.
        crate::recorder::check(unsafe {
            sys::trc_rs_interval_channel_set_create(name.as_ptr().cast(), name.len(), &mut handle)
        })?;
        Ok(ChannelSet(handle))
    }

    /// Creates an interval channel in `set`.
    ///
    /// Each channel uses one slot of the recorder's entry table; this fails if
    /// the table is full. The name ends at its first NUL byte, if any, and
    /// long names are truncated.
    ///
    /// Does nothing if the recorder is disabled.
    pub fn interval_channel(&self, set: &ChannelSet, name: &str) -> Result<Channel, Error> {
        let mut handle = ptr::null_mut();
        // SAFETY: The recorder is initialized, the set handle comes from
        // `Recorder::interval_channel_set`, `name` is valid for reads of
        // `name.len()` bytes, and `handle` is valid for writes.
        crate::recorder::check(unsafe {
            sys::trc_rs_interval_channel_create(
                set.0,
                name.as_ptr().cast(),
                name.len(),
                &mut handle,
            )
        })?;
        Ok(Channel(handle))
    }
}

/// A set of interval channels, returned by
/// [`Recorder::interval_channel_set`].
#[derive(Clone, Copy, Debug)]
pub struct ChannelSet(sys::TraceIntervalChannelSetHandle_t);

// SAFETY: The handle is null or points into the recorder's entry table,
// which lives for the whole program. It is only passed to `trc_rs_interval_channel_create`,
// which runs inside the recorder's critical section.
unsafe impl Send for ChannelSet {}
// SAFETY: See `Send`.
unsafe impl Sync for ChannelSet {}

/// An interval channel, returned by [`Recorder::interval_channel`].
#[derive(Clone, Copy, Debug)]
pub struct Channel(sys::TraceIntervalChannelHandle_t);

// SAFETY: The handle is null or points into the recorder's entry table,
// which lives for the whole program. It is only passed to `trc_rs_interval_start` and
// `trc_rs_interval_stop`, which run inside the recorder's critical section.
unsafe impl Send for Channel {}
// SAFETY: See `Send`.
unsafe impl Sync for Channel {}

impl Channel {
    /// Starts an interval on this channel; it ends with [`Instance::stop`].
    ///
    /// `value` is recorded with the start and can tell instances apart. The
    /// trace identifies an instance by its start timestamp, so instances on
    /// one channel that start at the same timestamp can't be told apart.
    ///
    /// Can be called from interrupt handlers. The event is dropped if tracing
    /// isn't running or there's no room for it.
    pub fn start(&self, value: u32) -> Instance {
        // SAFETY: The handle comes from `Recorder::interval_channel`.
        let id = unsafe { sys::trc_rs_interval_start(self.0, value) };
        Instance {
            channel: self.0,
            id,
        }
    }
}

/// A started interval, returned by [`Channel::start`].
///
/// Dropping it doesn't stop the interval.
#[must_use = "the interval only ends with `stop`"]
#[derive(Debug)]
pub struct Instance {
    channel: sys::TraceIntervalChannelHandle_t,
    id: sys::TraceIntervalInstanceHandle_t,
}

// SAFETY: The channel handle is as in `Channel`; the id is only a value.
unsafe impl Send for Instance {}

impl Instance {
    /// Stops the interval, also from another context than the one that
    /// started it.
    ///
    /// Can be called from interrupt handlers. The event is dropped if tracing
    /// isn't running or there's no room for it.
    pub fn stop(self) {
        // SAFETY: The channel handle comes from `Recorder::interval_channel`.
        unsafe { sys::trc_rs_interval_stop(self.channel, self.id) }
    }
}
