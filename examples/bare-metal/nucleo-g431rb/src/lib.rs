//! Board setup shared by the examples: DWT timestamps and an RTT stream port.

#![no_std]

use cortex_m::peripheral::SYST;
use panic_halt as _;
use rtt_target::rtt_init;
use trace_recorder::stream_port::rtt::Rtt;
use trace_recorder::timestamp::dwt::Dwt;

/// Core clock after reset (HSI16).
pub const CORE_CLOCK_HZ: u32 = 16_000_000;

trace_recorder::timestamp_source!(Dwt);
trace_recorder::stream_port!(Rtt);

/// Starts the cycle counter, sets up the RTT channels Tracealyzer streams over
/// (up and down channel 1), and returns the SysTick timer.
///
/// # Panics
///
/// Panics if called more than once.
pub fn init() -> SYST {
    let cp = cortex_m::Peripherals::take().unwrap();
    assert!(Dwt::enable(CORE_CLOCK_HZ));

    let channels = rtt_init! {
        up: {
            0: { size: 256, name: "Terminal" }
            1: { size: 2048, name: "TzData" }
        }
        down: {
            0: { size: 16, name: "Terminal" }
            1: { size: 32, name: "TzCtrl" }
        }
    };
    Rtt::init(channels.up.1, channels.down.1);

    cp.SYST
}
