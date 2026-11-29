//! The tick counter of the Embassy time driver.

use super::TimestampSource;

const _: () = assert!(
    embassy_time_driver::TICK_HZ <= u32::MAX as u64,
    "the Embassy tick rate doesn't fit the recorder's 32-bit frequency"
);

/// The tick counter of the Embassy time driver, for any chip that has one.
///
/// ```ignore
/// use trace_recorder::timestamp::embassy_time::EmbassyTime;
///
/// trace_recorder::timestamp_source!(EmbassyTime);
/// ```
///
/// Needs the feature `timestamp-embassy-time`. The resolution is Embassy's
/// tick rate; timestamps keep the lower 32 bits of the tick count.
#[derive(Debug)]
pub struct EmbassyTime;

// SAFETY: The time driver's `now` never fails, by its contract; neither function
// allocates or calls into the recorder.
unsafe impl TimestampSource for EmbassyTime {
    fn now(&self) -> u32 {
        embassy_time_driver::now() as u32
    }

    fn frequency_hz(&self) -> u32 {
        embassy_time_driver::TICK_HZ as u32
    }
}
