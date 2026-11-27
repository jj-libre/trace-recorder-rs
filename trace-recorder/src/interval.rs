//! Intervals: spans of time on named channels, grouped into channel sets.

use crate::{CreateError, Recorder, sys};

impl<S> Recorder<S> {
    /// Creates a set of interval channels.
    ///
    /// Each set uses one slot of the recorder's entry table. The name ends at
    /// its first NUL byte, if any, and long names are truncated.
    ///
    /// Does nothing if the recorder is disabled.
    ///
    /// # Errors
    ///
    /// [`CreateError::EntryTableFull`] if the entry table is full.
    pub fn interval_channel_set(&self, name: &str) -> Result<IntervalChannelSet, CreateError> {
        crate::recorder::create(|handle| {
            // SAFETY: The recorder is initialized, `name` is valid for reads of
            // `name.len()` bytes, and `handle` is valid for writes.
            unsafe {
                sys::trc_rs_interval_channel_set_create(name.as_ptr().cast(), name.len(), handle)
            }
        })
        .map(IntervalChannelSet)
    }
}

/// A set of interval channels, returned by
/// [`Recorder::interval_channel_set`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct IntervalChannelSet(sys::TraceIntervalChannelSetHandle_t);

// SAFETY: The handle is null or points into the recorder's entry table,
// which lives for the whole program. It is only passed to
// `trc_rs_interval_channel_create`, which runs inside the recorder's critical
// section.
unsafe impl Send for IntervalChannelSet {}
// SAFETY: See `Send`.
unsafe impl Sync for IntervalChannelSet {}

impl IntervalChannelSet {
    /// Creates an interval channel in this set.
    ///
    /// Each channel uses one slot of the recorder's entry table. The name ends
    /// at its first NUL byte, if any, and long names are truncated.
    ///
    /// Does nothing if the recorder is disabled.
    ///
    /// # Errors
    ///
    /// [`CreateError::EntryTableFull`] if the entry table is full.
    pub fn channel(&self, name: &str) -> Result<IntervalChannel, CreateError> {
        crate::recorder::create(|handle| {
            // SAFETY: The recorder is initialized, because the set handle comes
            // from `Recorder::interval_channel_set`. `name` is valid for reads
            // of `name.len()` bytes, and `handle` is valid for writes.
            unsafe {
                sys::trc_rs_interval_channel_create(
                    self.0,
                    name.as_ptr().cast(),
                    name.len(),
                    handle,
                )
            }
        })
        .map(IntervalChannel)
    }
}

/// An interval channel, returned by [`IntervalChannelSet::channel`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct IntervalChannel(sys::TraceIntervalChannelHandle_t);

// SAFETY: The handle is null or points into the recorder's entry table,
// which lives for the whole program. It is only passed to
// `trc_rs_interval_start` and `trc_rs_interval_stop`, which run inside the
// recorder's critical section.
unsafe impl Send for IntervalChannel {}
// SAFETY: See `Send`.
unsafe impl Sync for IntervalChannel {}

impl IntervalChannel {
    /// Starts an interval on this channel; it ends with [`Interval::stop`].
    ///
    /// `value` is recorded with the start and can tell instances apart. The
    /// trace identifies an instance by its start timestamp, so instances on
    /// one channel that start at the same timestamp can't be told apart.
    ///
    /// Can be called from interrupt handlers. The event is dropped if tracing
    /// isn't running or there's no room for it.
    pub fn start(&self, value: u32) -> Interval {
        // SAFETY: The handle comes from `IntervalChannelSet::channel`.
        let id = unsafe { sys::trc_rs_interval_start(self.0, value) };
        Interval {
            channel: self.0,
            id,
        }
    }
}

/// A started interval, returned by [`IntervalChannel::start`].
///
/// Dropping it doesn't stop the interval.
#[must_use = "the interval only ends with `stop`"]
#[derive(Debug)]
pub struct Interval {
    channel: sys::TraceIntervalChannelHandle_t,
    id: sys::TraceIntervalInstanceHandle_t,
}

// SAFETY: The channel handle is as in `IntervalChannel`; the id is only a value.
unsafe impl Send for Interval {}

impl Interval {
    /// Stops the interval, also from another context than the one that
    /// started it.
    ///
    /// Can be called from interrupt handlers. The event is dropped if tracing
    /// isn't running or there's no room for it.
    pub fn stop(self) {
        // SAFETY: The channel handle comes from `IntervalChannelSet::channel`.
        unsafe { sys::trc_rs_interval_stop(self.channel, self.id) }
    }
}
