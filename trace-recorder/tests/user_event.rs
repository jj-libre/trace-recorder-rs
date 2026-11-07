//! Registers a user event channel and prints to it on the host.
//! Needs user events, which the default configuration includes.

use std::sync::atomic::{AtomicUsize, Ordering};

use trace_recorder::Start;
use trace_recorder::stream_port::StreamPort;
use trace_recorder::timestamp::TimestampSource;

struct ZeroClock;

// SAFETY: `now` and `frequency_hz` don't panic, block, or call into the recorder.
unsafe impl TimestampSource for ZeroClock {
    fn now() -> u32 {
        0
    }

    fn frequency_hz() -> u32 {
        1
    }
}

trace_recorder::timestamp_source!(ZeroClock);

static WRITTEN: AtomicUsize = AtomicUsize::new(0);

struct CountingStreamPort;

// SAFETY: `write` and `read` don't panic, block, or call into the recorder.
unsafe impl StreamPort for CountingStreamPort {
    fn write(_channel: u32, data: &[u8]) -> bool {
        WRITTEN.fetch_add(data.len(), Ordering::Relaxed);
        true
    }

    fn read(_buf: &mut [u8]) -> usize {
        0
    }
}

trace_recorder::stream_port!(CountingStreamPort);

#[test]
fn test_print() {
    let mut recorder = trace_recorder::init().unwrap();
    let channel = recorder.channel(c"main").unwrap();
    recorder.enable(Start::Now).unwrap();

    let before = WRITTEN.load(Ordering::Relaxed);
    channel.print(c"hello");
    assert!(
        WRITTEN.load(Ordering::Relaxed) > before,
        "no user event was written"
    );
}
