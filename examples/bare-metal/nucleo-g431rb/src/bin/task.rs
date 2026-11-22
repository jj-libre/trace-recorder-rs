//! Switches between two tasks in the main loop, as a cooperative scheduler
//! would, once Tracealyzer starts recording. Each run of the high-priority
//! task is split into two instances, and the first one runs a runnable.

#![no_std]
#![no_main]

use core::num::NonZeroUsize;
use core::ptr::NonNull;

use cortex_m::delay::Delay;
use cortex_m_rt::entry;
use nucleo_g431rb::CORE_CLOCK_HZ;
use trace_recorder::Start;
use trace_recorder::stream_port::rtt::Rtt;

trace_recorder::stream_port!(Rtt);

static HIGH: u8 = 0;
static LOW: u8 = 0;

fn id(task: &'static u8) -> NonZeroUsize {
    NonNull::from(task).addr()
}

#[entry]
fn main() -> ! {
    let mut delay = Delay::new(nucleo_g431rb::init(), CORE_CLOCK_HZ);
    nucleo_g431rb::init_rtt();

    let recorder = trace_recorder::init().unwrap();
    let high = recorder.register_task(id(&HIGH), "high", 2).unwrap();
    let low = recorder.register_task(id(&LOW), "low", 1).unwrap();
    let mut recorder = recorder.enable(Start::FromHost);
    high.switch_in();
    let step = recorder.runnable("step").unwrap();

    loop {
        high.switch_in();
        {
            let _step = step.start();
            delay.delay_ms(5);
        }
        high.finish_instance();
        delay.delay_ms(5);
        low.ready();
        delay.delay_ms(5);

        low.switch_in();
        recorder.poll();
        delay.delay_ms(85);
    }
}
