//! Streams a user event every 100 ms once Tracealyzer starts recording.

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
    let channel = recorder.user_event_channel("main").unwrap();
    let mut recorder = recorder.enable(Start::FromHost);

    loop {
        channel.print("tick");
        // Without a kernel, the application has to poll for host commands
        // itself.
        recorder.poll();
        delay.delay_ms(100);
    }
}
