//! Traces a SysTick interrupt every 10 ms, and a user event from the main loop
//! every ten ticks. Tracealyzer shows both once it starts recording.

#![no_std]
#![no_main]

use core::sync::atomic::{AtomicU32, Ordering};

use cortex_m::peripheral::syst::SystClkSource;
use cortex_m_rt::{entry, exception};
use nucleo_g431rb::CORE_CLOCK_HZ;
use trace_recorder::Start;
use trace_recorder::isr::Isr;
use trace_recorder::stream_port::rtt::Rtt;

trace_recorder::stream_port!(Rtt);

/// SysTick has priority 0 after reset.
static SYSTICK: Isr = Isr::new("SysTick", 0);

static TICKS: AtomicU32 = AtomicU32::new(0);

#[entry]
fn main() -> ! {
    let mut syst = nucleo_g431rb::init();
    nucleo_g431rb::init_rtt();

    let mut recorder = trace_recorder::init().unwrap();
    let channel = recorder.user_event_channel("main").unwrap();
    recorder.register_isr(&SYSTICK).unwrap();
    recorder.enable(Start::FromHost).unwrap();

    // Every 10 ms.
    syst.set_clock_source(SystClkSource::Core);
    syst.set_reload(CORE_CLOCK_HZ / 100 - 1);
    syst.clear_current();
    syst.enable_interrupt();
    syst.enable_counter();

    loop {
        if TICKS.load(Ordering::Relaxed) >= 10 {
            TICKS.fetch_sub(10, Ordering::Relaxed);
            channel.print("ten ticks");
        }
        // Without a kernel, the application has to poll for host commands
        // itself.
        recorder.poll().unwrap();
    }
}

#[exception]
fn SysTick() {
    let _isr = SYSTICK.enter();
    TICKS.fetch_add(1, Ordering::Relaxed);
}
