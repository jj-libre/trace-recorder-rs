//! Raises a counter by one every 100 ms once Tracealyzer starts recording,
//! and resets it after it has been above its limit of 8 once.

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
    let level = recorder.counter("level", 0, 0..=8).unwrap();
    let mut recorder = recorder.enable(Start::FromHost);

    loop {
        level.add(1);
        if level.get() > 8 {
            level.set(0);
        }

        recorder.poll();
        delay.delay_ms(100);
    }
}
