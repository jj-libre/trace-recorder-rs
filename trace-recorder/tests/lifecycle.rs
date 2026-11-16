//! Initializes, enables, polls and stops the recorder on the host.
//! Needs the recorder enabled, as in the default configuration.

use std::sync::atomic::{AtomicUsize, Ordering};

use trace_recorder::stream_port::StreamPort;
use trace_recorder::timestamp::TimestampSource;
use trace_recorder::{Error, Start};

struct ZeroClock;

// SAFETY: `now` and `frequency_hz` don't panic, block, or call into the recorder.
unsafe impl TimestampSource for ZeroClock {
    fn now(&self) -> u32 {
        0
    }

    fn frequency_hz(&self) -> u32 {
        1
    }
}

trace_recorder::timestamp_source!(ZeroClock);

static WRITTEN: AtomicUsize = AtomicUsize::new(0);

struct CountingStreamPort;

// SAFETY: `write` and `read` don't panic, block, or call into the recorder.
unsafe impl StreamPort for CountingStreamPort {
    fn write(&self, _core: u32, data: &[u8]) -> bool {
        WRITTEN.fetch_add(data.len(), Ordering::Relaxed);
        true
    }

    fn read(&self, _buf: &mut [u8]) -> usize {
        0
    }
}

trace_recorder::stream_port!(CountingStreamPort);

#[test]
fn test_lifecycle() {
    let mut recorder = trace_recorder::init().unwrap();
    assert_eq!(
        trace_recorder::init().unwrap_err(),
        Error::AlreadyInitialized
    );

    recorder.stop();
    recorder.enable(Start::Now).unwrap();
    assert!(
        WRITTEN.load(Ordering::Relaxed) > 0,
        "no trace start was written"
    );
    assert_eq!(recorder.enable(Start::Now), Err(Error::AlreadyEnabled));

    recorder.poll().unwrap();

    let channel = recorder.user_event_channel("main").unwrap();
    recorder.stop();
    recorder.stop();
    let written = WRITTEN.load(Ordering::Relaxed);
    channel.print("dropped");
    recorder.poll().unwrap();
    assert_eq!(
        WRITTEN.load(Ordering::Relaxed),
        written,
        "wrote after stopping"
    );
    assert_eq!(recorder.take_error(), None);
}
