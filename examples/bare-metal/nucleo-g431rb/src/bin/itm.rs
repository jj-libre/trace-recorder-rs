//! Streams a user event every 100 ms over ITM stimulus port 1, from reset on.
//! OpenOCD flashes it and captures SWO from reset, and `itmdump` from the
//! `itm` crate extracts the port's data for Tracealyzer:
//!
//! ```text
//! cargo build --release --bin itm
//! openocd -f board/st_nucleo_g4.cfg -c "init; program target/thumbv7em-none-eabihf/release/itm verify; reset halt; stm32g4x.tpiu configure -protocol uart -traceclk 16000000 -pin-freq 2000000 -formatter 0 -output itm.bin; stm32g4x.tpiu enable; itm port 1 on; resume; sleep 10000; shutdown"
//! itmdump -f itm.bin -s 1 > itm.psf
//! ```

#![no_std]
#![no_main]

use cortex_m::delay::Delay;
use cortex_m_rt::entry;
use nucleo_g431rb::{Board, CORE_CLOCK_HZ};
use trace_recorder::Start;
use trace_recorder_cortex_m::itm::Itm;

static ITM: Itm = Itm::new(1);

trace_recorder::stream_port!(ITM);

#[entry]
fn main() -> ! {
    let board = Board::init();
    let mut delay = Delay::new(board.syst, CORE_CLOCK_HZ);

    let recorder = trace_recorder::init().unwrap();
    let channel = recorder.user_event_channel("main").unwrap();
    let _recorder = recorder.enable(Start::Now);

    loop {
        channel.print("tick");
        delay.delay_ms(100);
    }
}
