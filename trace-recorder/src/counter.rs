//! Counters, plotted in Tracealyzer over time.

use core::cell::Cell;
use core::ops::{Bound, RangeBounds, RangeInclusive};
use core::{ptr, slice, str};

use critical_section::Mutex;

use crate::{Recorder, sys};

impl<S> Recorder<S> {
    /// Creates a counter with an initial value and limits.
    ///
    /// `limits` can be any range, such as `0..=255`, `0..256`, `0..` or `..`;
    /// a missing bound means no limit on that side. Each counter uses one slot
    /// of the recorder's entry table. The name ends at its first NUL byte, if
    /// any, and long names are truncated.
    ///
    /// Does nothing if the recorder is disabled.
    ///
    /// # Errors
    ///
    /// - [`CounterError::InvalidLimits`] if `limits` doesn't contain `initial`.
    /// - [`CounterError::EntryTableFull`] if the entry table is full.
    pub fn counter(
        &self,
        name: &str,
        initial: i32,
        limits: impl RangeBounds<i32>,
    ) -> Result<Counter, CounterError> {
        create(
            name,
            initial,
            limits.start_bound().cloned(),
            limits.end_bound().cloned(),
        )
    }

    /// Sets the [`LimitCallback`], replacing the previous one.
    pub fn set_counter_limit_callback(&self, callback: LimitCallback) {
        critical_section::with(|cs| {
            LIMIT_CALLBACK.borrow(cs).set(Some(callback));
            // SAFETY: The recorder is initialized, and `call_limit_callback`
            // matches the callback type.
            unsafe { sys::trc_rs_counter_set_callback(Some(call_limit_callback)) };
        });
    }
}

/// [`Recorder::counter`] without its generics.
fn create(
    name: &str,
    initial: i32,
    start: Bound<i32>,
    end: Bound<i32>,
) -> Result<Counter, CounterError> {
    let lower = match start {
        Bound::Included(lower) => Some(lower),
        Bound::Excluded(lower) => lower.checked_add(1),
        Bound::Unbounded => Some(i32::MIN),
    };
    let upper = match end {
        Bound::Included(upper) => Some(upper),
        Bound::Excluded(upper) => upper.checked_sub(1),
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

/// A function called with a counter and its new value whenever the counter is
/// set outside its limits, set by [`Recorder::set_counter_limit_callback`].
///
/// It runs inside the recorder's critical section, wherever the counter is
/// set, possibly in an interrupt handler, and also while tracing isn't
/// running. Keep it short and don't block in it. Setting any counter outside
/// its limits from it calls it again. A panic in it stops the program inside
/// the critical section.
pub type LimitCallback = fn(Counter, i32);

static LIMIT_CALLBACK: Mutex<Cell<Option<LimitCallback>>> = Mutex::new(Cell::new(None));

/// Called by the recorder inside its critical section when `handle`'s counter
/// was set outside its limits.
extern "C" fn call_limit_callback(handle: sys::TraceCounterHandle_t) {
    let counter = Counter(handle);
    let callback = critical_section::with(|cs| LIMIT_CALLBACK.borrow(cs).get())
        .expect("the callback is set before the recorder can call it");
    callback(counter, counter.get());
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
///
/// Copies of a counter compare equal; if the recorder is disabled, all
/// counters do.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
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
    #[must_use]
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
    #[must_use]
    pub fn limits(&self) -> RangeInclusive<i32> {
        let (mut lower, mut upper) = (0, 0);
        // SAFETY: The handle comes from `Recorder::counter`, and `lower` and
        // `upper` are valid for writes.
        unsafe { sys::trc_rs_counter_limits(self.0, &raw mut lower, &raw mut upper) };
        lower..=upper
    }

    /// Returns the counter's name as the recorder stores it: truncated to
    /// `TRC_CFG_ENTRY_SYMBOL_MAX_LENGTH` bytes, 28 by default, without a
    /// character the truncation split. Empty if the recorder is disabled.
    #[must_use]
    pub fn name(&self) -> &'static str {
        let mut name = ptr::null();
        // SAFETY: The handle comes from `Recorder::counter`, and `name` is
        // valid for writes.
        let length = unsafe { sys::trc_rs_counter_name(self.0, &raw mut name) };
        // SAFETY: The shim returns `length` readable bytes of the entry table,
        // which lives for the whole program. Counters are never deleted, so
        // the recorder doesn't write them again.
        let bytes = unsafe { slice::from_raw_parts(name.cast::<u8>(), length) };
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
