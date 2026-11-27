//! The `mcycle` cycle counter of RISC-V cores.

use core::sync::atomic::{AtomicU32, Ordering};

use riscv::register::{mcountinhibit, mcycle};

use super::TimestampSource;

static FREQUENCY_HZ: AtomicU32 = AtomicU32::new(0);

/// The `mcycle` counter of RISC-V cores, which counts at the core clock.
///
/// ```ignore
/// use trace_recorder::timestamp::riscv_mcycle::Mcycle;
///
/// trace_recorder::timestamp_source!(Mcycle);
///
/// Mcycle::enable(clocks.system_clock.freq().to_Hz())?;
/// ```
///
/// Needs the feature `timestamp-riscv-mcycle`, machine mode, and the
/// `mcountinhibit` register, which cores implementing the privileged spec 1.11
/// or later have.
/// Some cores stop the counter at reset, such as the RP2350's Hazard3;
/// [`enable`](Self::enable) starts it. Nothing else may stop or reset it while
/// tracing.
#[derive(Debug)]
pub struct Mcycle;

impl Mcycle {
    /// Starts the cycle counter, which counts at the core clock `frequency_hz`.
    ///
    /// Call it after configuring the clocks and before
    /// [`Recorder::enable`](crate::Recorder::enable); the core clock must stay
    /// at `frequency_hz` while tracing.
    ///
    /// # Errors
    ///
    /// [`McycleError::ZeroFrequency`] if `frequency_hz` is 0; the counter
    /// isn't started then.
    pub fn enable(frequency_hz: u32) -> Result<(), McycleError> {
        if frequency_hz == 0 {
            return Err(McycleError::ZeroFrequency);
        }
        // SAFETY: Only clears `mcountinhibit.CY`, which starts `mcycle`.
        unsafe { mcountinhibit::clear_cy() };
        FREQUENCY_HZ.store(frequency_hz, Ordering::Relaxed);
        Ok(())
    }
}

/// A failed [`Mcycle::enable`] call.
#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
#[non_exhaustive]
pub enum McycleError {
    /// The given frequency is 0.
    #[error("the frequency is 0")]
    ZeroFrequency,
}

// SAFETY: `now` and `frequency_hz` only read a register and an atomic; they
// don't panic, block, allocate, or call into the recorder.
unsafe impl TimestampSource for Mcycle {
    fn now(&self) -> u32 {
        mcycle::read() as u32
    }

    fn frequency_hz(&self) -> u32 {
        FREQUENCY_HZ.load(Ordering::Relaxed)
    }
}
