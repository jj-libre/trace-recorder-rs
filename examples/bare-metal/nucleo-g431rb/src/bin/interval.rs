//! Records a 5 ms interval every 100 ms once Tracealyzer starts recording.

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
    let set = recorder.interval_channel_set("main").unwrap();
    let work = set.channel("work").unwrap();
    let mut recorder = recorder.enable(Start::FromHost);

    let mut count: u32 = 0;
    loop {
        let instance = work.start(count);
        delay.delay_ms(5);
        instance.stop();
        count = count.wrapping_add(1);

        recorder.poll();
        delay.delay_ms(95);
    }
}
