//! Starts tracing with a host command that arrives in parts.
//! Needs the recorder enabled, as in the default configuration.

use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};

use trace_recorder::Start;
use trace_recorder::stream_port::StreamPort;
use trace_recorder::timestamp::TimestampSource;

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
static PENDING: Mutex<Vec<u8>> = Mutex::new(Vec::new());

struct HostStreamPort;

// SAFETY: `PENDING` is never locked while the recorder holds its critical
// section, and `write` and `read` don't panic or call into the recorder.
unsafe impl StreamPort for HostStreamPort {
    fn write(&self, _core: u32, data: &[u8]) -> bool {
        WRITTEN.fetch_add(data.len(), Ordering::Relaxed);
        true
    }

    fn read(&self, buf: &mut [u8]) -> usize {
        let mut pending = PENDING.lock().unwrap();
        let len = pending.len().min(buf.len());
        buf[..len].copy_from_slice(&pending[..len]);
        pending.drain(..len);
        len
    }
}

trace_recorder::stream_port!(HostStreamPort);

/// Sets the recorder active, with its checksum.
const START: [u8; 8] = [1, 1, 0, 0, 0, 0, 0xFD, 0xFF];
/// Sets the recorder inactive, with its checksum.
const STOP: [u8; 8] = [1, 0, 0, 0, 0, 0, 0xFE, 0xFF];

fn receive(bytes: &[u8]) {
    PENDING.lock().unwrap().extend_from_slice(bytes);
}

#[test]
fn test_partial_commands() {
    let mut recorder = trace_recorder::init().unwrap();
    recorder.enable(Start::FromHost).unwrap();

    receive(&START[..1]);
    recorder.poll().unwrap();
    assert_eq!(WRITTEN.load(Ordering::Relaxed), 0, "started early");

    receive(&START[1..]);
    recorder.poll().unwrap();
    assert!(WRITTEN.load(Ordering::Relaxed) > 0, "didn't start");

    let channel = recorder.user_event_channel("main").unwrap();
    receive(&STOP[..5]);
    recorder.poll().unwrap();
    let written = WRITTEN.load(Ordering::Relaxed);
    channel.print("traced");
    assert!(WRITTEN.load(Ordering::Relaxed) > written, "stopped early");

    receive(&STOP[5..]);
    recorder.poll().unwrap();
    let written = WRITTEN.load(Ordering::Relaxed);
    channel.print("dropped");
    assert_eq!(WRITTEN.load(Ordering::Relaxed), written, "didn't stop");
}
