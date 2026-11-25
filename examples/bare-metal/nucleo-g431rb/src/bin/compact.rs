//! Streams a count every 100 ms once Tracealyzer starts recording, as a
//! compact user event whose channel and format Tracealyzer reads from this
//! program's ELF file. Add the folder of the built `compact` file to
//! Tracealyzer's "Definition File Paths" setting.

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
    recorder.register_elf(env!("CARGO_BIN_NAME")).unwrap();
    let mut recorder = recorder.enable(Start::FromHost);

    let mut count: u32 = 0;
    loop {
        trace_recorder::print_compact!("main", "tick %u", count);
        count = count.wrapping_add(1);

        recorder.poll();
        delay.delay_ms(100);
    }
}
