//! Switches between two tasks in the main loop, as a cooperative scheduler
//! would, once Tracealyzer starts recording.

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

static SENSOR: u8 = 0;
static LOGGER: u8 = 0;

fn id(task: &'static u8) -> NonZeroUsize {
    NonNull::from(task).addr()
}

#[entry]
fn main() -> ! {
    let mut delay = Delay::new(nucleo_g431rb::init(), CORE_CLOCK_HZ);
    nucleo_g431rb::init_rtt();

    let mut recorder = trace_recorder::init().unwrap();
    let sensor = recorder.register_task(id(&SENSOR), "sensor", 2).unwrap();
    let logger = recorder.register_task(id(&LOGGER), "logger", 1).unwrap();
    recorder.enable(Start::FromHost).unwrap();

    loop {
        sensor.switch_in();
        delay.delay_ms(5);
        logger.ready();
        delay.delay_ms(5);

        logger.switch_in();
        recorder.poll().unwrap();
        delay.delay_ms(90);
    }
}
