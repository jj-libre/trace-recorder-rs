//! Timestamp source for the recorder.

#[cfg(all(
    feature = "timestamp-cortex-m-dwt",
    not(docsrs),
    not(all(target_arch = "arm", target_os = "none"))
))]
compile_error!("feature `timestamp-cortex-m-dwt` needs a bare-metal Cortex-M target");

#[cfg(all(
    feature = "timestamp-cortex-m-dwt",
    not(docsrs),
    target_arch = "arm",
    target_os = "none",
    not(target_has_atomic = "32")
))]
compile_error!("feature `timestamp-cortex-m-dwt` needs a DWT cycle counter, which ARMv6-M lacks");

#[cfg(all(
    feature = "timestamp-cortex-m-dwt",
    any(
        docsrs,
        all(target_arch = "arm", target_os = "none", target_has_atomic = "32")
    )
))]
pub mod cortex_m_dwt;
#[cfg(feature = "timestamp-embassy-time")]
pub mod embassy_time;

#[cfg(all(
    feature = "timestamp-riscv-mcycle",
    not(docsrs),
    not(all(
        any(target_arch = "riscv32", target_arch = "riscv64"),
        target_os = "none"
    ))
))]
compile_error!("feature `timestamp-riscv-mcycle` needs a bare-metal RISC-V target");

#[cfg(all(
    feature = "timestamp-riscv-mcycle",
    any(
        docsrs,
        all(
            any(target_arch = "riscv32", target_arch = "riscv64"),
            target_os = "none"
        )
    )
))]
pub mod riscv_mcycle;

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
        };
    };
}
