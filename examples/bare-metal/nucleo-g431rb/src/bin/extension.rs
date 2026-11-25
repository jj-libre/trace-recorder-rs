//! Records the four events of TraceRecorder's `MyExtension` example every
//! 100 ms once Tracealyzer starts recording. Tracealyzer shows them as
//! `MY_EVENT_A` to `MY_EVENT_D` with `MyExtension-v1.2.3.xml`: add its folder,
//! `trace-recorder-sys/vendor/TraceRecorderSource/extras/ExtensionExample/cfg`,
//! to Tracealyzer's "Definition File Paths" setting.

#![no_std]
#![no_main]

use cortex_m::delay::Delay;
use cortex_m_rt::entry;
use nucleo_g431rb::{Board, CORE_CLOCK_HZ};
use trace_recorder::Start;
use trace_recorder::extension::ExtensionVersion;
use trace_recorder::stream_port::rtt::Rtt;

trace_recorder::stream_port!(Rtt);

#[entry]
fn main() -> ! {
    let board = Board::init();
    let mut delay = Delay::new(board.syst, CORE_CLOCK_HZ);
    nucleo_g431rb::init_rtt();

    let recorder = trace_recorder::init().unwrap();
    let version = ExtensionVersion {
        major: 1,
        minor: 2,
        patch: 3,
    };
    let extension = recorder.extension("MyExtension", version, 4).unwrap();
    let [a, b, c, d] = [0, 1, 2, 3].map(|id| extension.event(id).unwrap());
    let mut recorder = recorder.enable(Start::FromHost);

    // The XML file describes this parameter as a queue's handle.
    let queue = 0x2000_0100;
    let mut count: u32 = 0;
    loop {
        a.record([]);
        b.record([count]);
        c.record([queue]);
        d.record([queue, count]);
        count = count.wrapping_add(1);

        recorder.poll();
        delay.delay_ms(100);
    }
}
