//! Counters, plotted in Tracealyzer over time.

use core::ops::{Bound, RangeBounds, RangeInclusive};
use core::{ptr, slice, str};

use crate::{Recorder, sys};

impl<S> Recorder<S> {
    /// Creates a counter with an initial value and limits.
    ///
    /// `limits` can be any range, such as `0..=255`, `0..256`, `0..` or `..`;
    /// a missing bound means no limit on that side.
    ///
    /// Each counter uses one slot of the recorder's entry table; this fails if
    /// the table is full, or with [`CounterError::InvalidLimits`] if `limits` doesn't
    /// contain `initial`. The name ends at its first NUL byte, if any, and long
    /// names are truncated.
    ///
    /// Does nothing if the recorder is disabled.
    pub fn counter(
        &self,
        name: &str,
        initial: i32,
        limits: impl RangeBounds<i32>,
    ) -> Result<Counter, CounterError> {
        let lower = match limits.start_bound() {
            Bound::Included(&lower) => Some(lower),
            Bound::Excluded(&lower) => lower.checked_add(1),
            Bound::Unbounded => Some(i32::MIN),
        };
        let upper = match limits.end_bound() {
            Bound::Included(&upper) => Some(upper),
            Bound::Excluded(&upper) => upper.checked_sub(1),
            Bound::Unbounded => Some(i32::MAX),
        };
        let (Some(lower), Some(upper)) = (lower, upper) else {
            return Err(CounterError::InvalidLimits);
        };
        if !(lower..=upper).contains(&initial) {
            return Err(CounterError::InvalidLimits);
        }
        crate::recorder::create(|handle| {
            // SAFETY: The recorder is initialized, `name` is valid for reads of
            // `name.len()` bytes, and `handle` is valid for writes.
            unsafe {
                sys::trc_rs_counter_create(
                    name.as_ptr().cast(),
                    name.len(),
                    initial,
                    lower,
                    upper,
                    handle,
                )
            }
        })
        .map(Counter)
        .map_err(|_| CounterError::EntryTableFull)
    }
}

/// A failed [`Recorder::counter`] call.
#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
#[non_exhaustive]
pub enum CounterError {
    /// The limits don't contain the initial value.
    #[error("the counter's limits don't contain its initial value")]
    InvalidLimits,
    /// The recorder's entry table has no free slot.
    #[error("the recorder's entry table is full")]
    EntryTableFull,
}

/// A counter, returned by [`Recorder::counter`].
///
/// Values outside the counter's limits are marked in Tracealyzer. The value is
/// kept while tracing isn't running; only the events are dropped then.
#[derive(Clone, Copy, Debug)]
pub struct Counter(sys::TraceCounterHandle_t);

// SAFETY: The handle is null or points into the recorder's entry table,
// which lives for the whole program. The value is only read and set inside
// the recorder's critical section; the limits and the name don't change after
// the counter is created.
unsafe impl Send for Counter {}
// SAFETY: See `Send`.
unsafe impl Sync for Counter {}

impl Counter {
    /// Sets the counter to `value`.
    ///
    /// Can be called from interrupt handlers.
    pub fn set(&self, value: i32) {
        // SAFETY: The handle comes from `Recorder::counter`.
        unsafe { sys::trc_rs_counter_set(self.0, value) }
    }

    /// Returns the counter's value; always `0` if the recorder is disabled.
    ///
    /// Can be called from interrupt handlers.
    pub fn get(&self) -> i32 {
        critical_section::with(|_| {
            // SAFETY: The handle comes from `Recorder::counter`.
            unsafe { sys::trc_rs_counter_get(self.0) }
        })
    }

    /// Adds `value` to the counter, wrapping around on overflow.
    ///
    /// Can be called from interrupt handlers.
    pub fn add(&self, value: i32) {
        self.update(|current| current.wrapping_add(value));
    }

    /// Subtracts `value` from the counter, wrapping around on overflow.
    ///
    /// Can be called from interrupt handlers.
    pub fn sub(&self, value: i32) {
        self.update(|current| current.wrapping_sub(value));
    }

    /// Adds 1 to the counter, as [`add`](Self::add) does.
    pub fn increase(&self) {
        self.add(1);
    }

    /// Subtracts 1 from the counter, as [`sub`](Self::sub) does.
    pub fn decrease(&self) {
        self.sub(1);
    }

    /// Returns the counter's limits; always `0..=0` if the recorder is
    /// disabled.
    pub fn limits(&self) -> RangeInclusive<i32> {
        let (mut lower, mut upper) = (0, 0);
        // SAFETY: The handle comes from `Recorder::counter`, and `lower` and
        // `upper` are valid for writes.
        unsafe { sys::trc_rs_counter_limits(self.0, &mut lower, &mut upper) };
        lower..=upper
    }

    /// Returns the counter's name as the recorder stores it: truncated to
    /// `TRC_CFG_ENTRY_SYMBOL_MAX_LENGTH` bytes, 28 by default, without a
    /// character the truncation split. Empty if the recorder is disabled.
    pub fn name(&self) -> &'static str {
        let mut name = ptr::null();
        // SAFETY: The handle comes from `Recorder::counter`, and `name` is
        // valid for writes.
        let length = unsafe { sys::trc_rs_counter_name(self.0, &mut name) };
        // SAFETY: The shim returns `length` readable bytes of the entry table,
        // which lives for the whole program. Counters are never deleted, so
        // the recorder doesn't write them again.
        let bytes = unsafe { slice::from_raw_parts(name.cast::<u8>(), length) };
        // Truncation may have split the last character.
        str::from_utf8(bytes).unwrap_or_else(|error| {
            str::from_utf8(&bytes[..error.valid_up_to()]).unwrap_or_default()
        })
    }

    /// Sets the counter to `f` of its value. The recorder's critical section
    /// is this one, so the read and the set happen as one step.
    fn update(&self, f: impl FnOnce(i32) -> i32) {
        critical_section::with(|_| {
            // SAFETY: The handle comes from `Recorder::counter`.
            let current = unsafe { sys::trc_rs_counter_get(self.0) };
            // SAFETY: As above.
            unsafe { sys::trc_rs_counter_set(self.0, f(current)) }
        });
    }
}
