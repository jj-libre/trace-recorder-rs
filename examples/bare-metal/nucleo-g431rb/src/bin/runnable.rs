//! Runs a 5 ms runnable every 100 ms once Tracealyzer starts recording. Its
//! owner is the `main` task, which enabling the recorder makes current.

#![no_std]
#![no_main]

use cortex_m::delay::Delay;
use cortex_m_rt::entry;
use nucleo_g431rb::{Board, CORE_CLOCK_HZ};
use trace_recorder::Start;
use trace_recorder::stream_port::rtt::Rtt;

trace_recorder::stream_port!(Rtt);

#[entry]
fn main() -> ! {
    let board = Board::init();
    let mut delay = Delay::new(board.syst, CORE_CLOCK_HZ);
    nucleo_g431rb::init_rtt();

    let recorder = trace_recorder::init().unwrap();
    let mut recorder = recorder.enable(Start::FromHost);
    let step = recorder.runnable("step").unwrap();

    loop {
        {
            let _step = step.start();
            delay.delay_ms(5);
        }

        recorder.poll();
        delay.delay_ms(95);
    }
}
