//! Streams a user event every 100 ms once Tracealyzer starts recording,
//! alternating between "tick" and "tock".

#![no_std]
#![no_main]

use cortex_m::delay::Delay;
use cortex_m_rt::entry;
use nucleo_g431rb::CORE_CLOCK_HZ;
use trace_recorder::Start;
use trace_recorder::stream_port::rtt::Rtt;

trace_recorder::stream_port!(Rtt);

#[entry]
fn main() -> ! {
    let mut delay = Delay::new(nucleo_g431rb::init(), CORE_CLOCK_HZ);
    nucleo_g431rb::init_rtt();

    let recorder = trace_recorder::init().unwrap();
    let channel = recorder.user_event_channel("main").unwrap();
    let words = [
        recorder.trace_string("tick").unwrap(),
        recorder.trace_string("tock").unwrap(),
    ];
    let format = trace_recorder::fixed_format!(recorder, "%s %u").unwrap();
    let mut recorder = recorder.enable(Start::FromHost);

    let mut count: u32 = 0;
    loop {
        channel.print_fixed(format, (words[count as usize % 2], count));
        count = count.wrapping_add(1);
        // Without a kernel, the application has to poll for host commands
        // itself.
        recorder.poll();
        delay.delay_ms(100);
    }
}
