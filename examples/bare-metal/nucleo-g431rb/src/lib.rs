//! Board setup shared by the examples: DWT timestamps and the RTT channels.

#![no_std]

use cortex_m::peripheral::SYST;
use panic_halt as _;
use rtt_target::rtt_init;
// Links the interrupt vectors.
use stm32g4xx_hal as _;
use trace_recorder::stream_port::rtt::Rtt;
use trace_recorder::timestamp::cortex_m_dwt::Dwt;

/// Core clock after reset (HSI16).
pub const CORE_CLOCK_HZ: u32 = 16_000_000;

trace_recorder::timestamp_source!(Dwt);

/// The board's resources the examples use.
pub struct Board {
    pub syst: SYST,
}

impl Board {
    /// Takes the core peripherals and starts the cycle counter.
    ///
    /// # Panics
    ///
    /// Panics if called more than once, or if the core has no cycle counter.
    pub fn init() -> Self {
        let cp = cortex_m::Peripherals::take().unwrap();
        Dwt::enable(CORE_CLOCK_HZ).unwrap();
        Self { syst: cp.SYST }
    }
}

/// Sets up the RTT channels Tracealyzer streams over (up and down channel 1)
/// for [`Rtt`].
///
/// # Panics
///
/// Panics if called more than once.
pub fn init_rtt() {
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
}
