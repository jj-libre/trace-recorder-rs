//! Cycles a state machine through three states every 100 ms once Tracealyzer
//! starts recording.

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
    let machine = recorder.state_machine("main").unwrap();
    let idle = machine.state("idle").unwrap();
    let waiting = machine.state("waiting").unwrap();
    let working = machine.state("working").unwrap();
    idle.enter();
    let mut recorder = recorder.enable(Start::FromHost);

    loop {
        waiting.enter();
        delay.delay_ms(10);
        working.enter();
        delay.delay_ms(50);
        idle.enter();

        recorder.poll();
        delay.delay_ms(40);
    }
}
