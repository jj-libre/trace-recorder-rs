//! Board setup shared by the examples: DWT timestamps and an RTT stream port.

#![no_std]

use core::cell::RefCell;

use cortex_m::peripheral::SYST;
use critical_section::Mutex;
use panic_halt as _;
use rtt_target::{ChannelMode, DownChannel, UpChannel, rtt_init};
use trace_recorder::stream_port::StreamPort;
use trace_recorder::timestamp::Dwt;

/// Core clock after reset (HSI16).
pub const CORE_CLOCK_HZ: u32 = 16_000_000;

trace_recorder::timestamp_source!(Dwt);

static RTT: Mutex<RefCell<Option<(UpChannel, DownChannel)>>> = Mutex::new(RefCell::new(None));

struct Rtt;

// SAFETY: Non-blocking RTT accesses; the channels are only borrowed here, and
// the recorder never re-enters the stream port.
unsafe impl StreamPort for Rtt {
    fn write(_channel: u32, data: &[u8]) -> bool {
        critical_section::with(|cs| {
            RTT.borrow_ref_mut(cs)
                .as_mut()
                .is_some_and(|(up, _)| up.write(data) == data.len())
        })
    }

    fn read(buf: &mut [u8]) -> usize {
        critical_section::with(|cs| {
            RTT.borrow_ref_mut(cs)
                .as_mut()
                .map_or(0, |(_, down)| down.read(buf))
        })
    }
}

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
            1: { size: 2048, mode: ChannelMode::NoBlockSkip, name: "TzData" }
        }
        down: {
            0: { size: 16, name: "Terminal" }
            1: { size: 32, name: "TzCtrl" }
        }
    };
    critical_section::with(|cs| {
        RTT.replace(cs, Some((channels.up.1, channels.down.1)));
    });

    cp.SYST
}
