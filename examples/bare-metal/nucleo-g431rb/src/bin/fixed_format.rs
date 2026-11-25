//! Streams a count every 100 ms once Tracealyzer starts recording, with a
//! format registered once, so that each event holds only the format's handle
//! and the count.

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
    let format = trace_recorder::fixed_format!(recorder, "tick %u").unwrap();
    let mut recorder = recorder.enable(Start::FromHost);

    let mut count: u32 = 0;
    loop {
        channel.print_fixed(format, (count,));
        count = count.wrapping_add(1);

        recorder.poll();
        delay.delay_ms(100);
    }
}
