//! Board setup shared by the examples: DWT timestamps and an RTT stream port.

#![no_std]

use core::cell::RefCell;

use cortex_m::delay::Delay;
use cortex_m::peripheral::{DCB, DWT};
use critical_section::Mutex;
use panic_halt as _;
use rtt_target::{ChannelMode, DownChannel, UpChannel, rtt_init};
use trace_recorder::stream_port::StreamPort;
use trace_recorder::timestamp::TimestampSource;

/// Core clock after reset (HSI16).
pub const CORE_CLOCK_HZ: u32 = 16_000_000;

/// DEMCR.TRCENA, the global enable of the DWT.
const DEMCR_TRCENA: u32 = 1 << 24;

struct Dwt;

// SAFETY: Reading the cycle counter doesn't panic, block, or call into the recorder.
unsafe impl TimestampSource for Dwt {
    /// Reads the DWT cycle counter.
    ///
    /// J-Link clears DEMCR.TRCENA when it disconnects, which stops the DWT and
    /// makes its registers unreadable, so the bit is set again if needed.
    fn now() -> u32 {
        // SAFETY: DEMCR is always accessible; only TRCENA is changed.
        unsafe {
            let dcb = &*DCB::PTR;
            if dcb.demcr.read() & DEMCR_TRCENA == 0 {
                dcb.demcr.modify(|demcr| demcr | DEMCR_TRCENA);
            }
        }
        DWT::cycle_count()
    }

    fn frequency_hz() -> u32 {
        CORE_CLOCK_HZ
    }
}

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
/// (up and down channel 1), and returns a SysTick delay.
///
/// # Panics
///
/// Panics if called more than once.
pub fn init() -> Delay {
    let mut cp = cortex_m::Peripherals::take().unwrap();
    cp.DCB.enable_trace();
    cp.DWT.enable_cycle_counter();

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

    Delay::new(cp.SYST, CORE_CLOCK_HZ)
}
