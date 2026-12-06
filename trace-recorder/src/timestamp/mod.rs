//! Timestamp source for the recorder.

/// A free-running, up-counting 32-bit counter.
///
/// Install exactly one with [`timestamp_source!`](crate::timestamp_source).
///
/// # Safety
///
/// [`now`](Self::now) is called inside the recorder's critical section, possibly
/// from interrupt handlers, and [`frequency_hz`](Self::frequency_hz) when
/// tracing starts. Neither may panic, block, allocate, or call into the
/// recorder; with a [`TracedAllocator`](crate::heap::TracedAllocator),
/// allocating calls into the recorder.
pub unsafe trait TimestampSource: Sync {
    /// Current counter value, wrapping at `2^32`.
    fn now(&self) -> u32;

    /// Counter frequency in Hz, not 0. Read when tracing starts for the first
    /// time.
    fn frequency_hz(&self) -> u32;
}

/// Installs a [`TimestampSource`] for the recorder, given by the path of a
/// static, a constant, or a unit struct.
///
/// ```ignore
/// trace_recorder::timestamp_source!(MyCounter);
/// ```
#[macro_export]
macro_rules! timestamp_source {
    ($source:path) => {
        const _: () = {
            fn __trc_rs_source() -> &'static impl $crate::timestamp::TimestampSource {
                &$source
            }

            #[unsafe(no_mangle)]
            extern "C" fn trc_rs_timestamp_now() -> u32 {
                $crate::timestamp::TimestampSource::now(__trc_rs_source())
            }

            #[unsafe(no_mangle)]
            extern "C" fn trc_rs_timestamp_frequency_hz() -> u32 {
                $crate::timestamp::TimestampSource::frequency_hz(__trc_rs_source())
            }

            // Only compile if the signatures match the C declarations.
            let _ = [$crate::sys::trc_rs_timestamp_now, trc_rs_timestamp_now];
            let _ = [
                $crate::sys::trc_rs_timestamp_frequency_hz,
                trc_rs_timestamp_frequency_hz,
            ];
        };
    };
}
