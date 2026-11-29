//! The Embassy time driver as timestamp source.

use std::sync::atomic::{AtomicU64, Ordering};
use std::task::Waker;

use embassy_time_driver::{Driver, TICK_HZ};
use trace_recorder::timestamp::TimestampSource;
use trace_recorder::timestamp::embassy_time::EmbassyTime;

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
