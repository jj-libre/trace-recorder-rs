//! Streams a user event every 100 ms once Tracealyzer starts recording.

#![no_std]
#![no_main]

use cortex_m_rt::entry;
use trace_recorder::Start;

#[entry]
fn main() -> ! {
    let mut delay = nucleo_g431rb::init();

    let mut recorder = trace_recorder::init().unwrap();
    let channel = recorder.channel(c"main").unwrap();
    recorder.enable(Start::FromHost).unwrap();

    loop {
        channel.print(c"tick");
        // Without a kernel, the application has to poll for host commands
        // itself.
        recorder.poll().unwrap();
        delay.delay_ms(100);
    }
}
