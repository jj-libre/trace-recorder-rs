//! Timestamp source for the recorder.

#[cfg(all(
    feature = "cortex-m-dwt",
    not(all(target_arch = "arm", target_os = "none"))
))]
compile_error!("feature `cortex-m-dwt` needs a bare-metal Cortex-M target");

#[cfg(all(
    feature = "cortex-m-dwt",
    target_arch = "arm",
    target_os = "none",
    not(target_has_atomic = "32")
))]
compile_error!("feature `cortex-m-dwt` needs a DWT cycle counter, which ARMv6-M lacks");

#[cfg(all(
    feature = "cortex-m-dwt",
    target_arch = "arm",
    target_os = "none",
    target_has_atomic = "32"
))]
mod dwt;

#[cfg(all(
    feature = "cortex-m-dwt",
    target_arch = "arm",
    target_os = "none",
    target_has_atomic = "32"
))]
pub use dwt::Dwt;

/// A free-running, up-counting 32-bit counter.
///
/// Install exactly one implementation with [`timestamp_source!`](crate::timestamp_source).
///
/// # Safety
///
/// [`now`](Self::now) is called inside the recorder's critical section, possibly
/// from interrupt handlers. It must not panic, block, or call into the recorder.
pub unsafe trait TimestampSource {
    /// Current counter value. Must increase monotonically and wrap at `2^32`.
    fn now() -> u32;

    /// Counter frequency in Hz. Read when tracing is enabled.
    fn frequency_hz() -> u32;
}

/// Installs a [`TimestampSource`] for the recorder.
///
/// ```ignore
/// trace_recorder::timestamp_source!(MyCounter);
/// ```
#[macro_export]
macro_rules! timestamp_source {
    ($source:ty) => {
        const _: () = {
            #[unsafe(no_mangle)]
            extern "C" fn trc_rs_timestamp_now() -> u32 {
                <$source as $crate::timestamp::TimestampSource>::now()
            }

            #[unsafe(no_mangle)]
            extern "C" fn trc_rs_timestamp_frequency_hz() -> u32 {
                <$source as $crate::timestamp::TimestampSource>::frequency_hz()
            }
        };
    };
}
