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
/// Needs the feature `timestamp-embassy-time`. The resolution is Embassy's tick rate,
/// often 1 MHz; timestamps keep the lower 32 bits of the tick count.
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

#[cfg(test)]
mod tests {
    use core::sync::atomic::{AtomicU64, Ordering};
    use core::task::Waker;

    use embassy_time_driver::{Driver, TICK_HZ};

    use super::{EmbassyTime, TimestampSource};

    struct FakeDriver(AtomicU64);

    impl Driver for FakeDriver {
        fn now(&self) -> u64 {
            self.0.load(Ordering::Relaxed)
        }

        fn schedule_wake(&self, _at: u64, _waker: &Waker) {}
    }

    embassy_time_driver::time_driver_impl!(static DRIVER: FakeDriver = FakeDriver(AtomicU64::new(0)));

    #[test]
    fn test_now_keeps_lower_32_bits_of_ticks() {
        DRIVER.0.store(0x1_2345_6789, Ordering::Relaxed);

        assert_eq!(EmbassyTime.now(), 0x2345_6789);
    }

    #[test]
    fn test_frequency_is_tick_rate() {
        assert_eq!(u64::from(EmbassyTime.frequency_hz()), TICK_HZ);
    }
}
