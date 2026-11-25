//! Traces a SysTick interrupt every 10 ms once Tracealyzer starts recording.

#![no_std]
#![no_main]

use cortex_m::peripheral::syst::SystClkSource;
use cortex_m_rt::{entry, exception};
use nucleo_g431rb::{Board, CORE_CLOCK_HZ};
use trace_recorder::Start;
use trace_recorder::isr::Isr;
use trace_recorder::stream_port::rtt::Rtt;

trace_recorder::stream_port!(Rtt);

/// SysTick has priority 0 after reset.
static SYSTICK: Isr = Isr::new("SysTick", 0);

#[entry]
fn main() -> ! {
    let board = Board::init();
    let mut syst = board.syst;
    nucleo_g431rb::init_rtt();

    let recorder = trace_recorder::init().unwrap();
    recorder.register_isr(&SYSTICK).unwrap();
    let mut recorder = recorder.enable(Start::FromHost);

    // Every 10 ms.
    syst.set_clock_source(SystClkSource::Core);
    syst.set_reload(CORE_CLOCK_HZ / 100 - 1);
    syst.clear_current();
    syst.enable_interrupt();
    syst.enable_counter();

    loop {
        // Without a kernel, the application has to poll for host commands
        // itself.
        recorder.poll();
    }
}

#[exception]
fn SysTick() {
    let _isr = SYSTICK.enter();
}
