//! Streams through a buffer of the minimum capacity with a full entry table,
//! and restarts tracing while the buffer is full. Needs the recorder enabled,
//! as in the default configuration.

#[allow(dead_code, reason = "only the entries and events are checked")]
mod psf;

use std::sync::mpsc;
use std::thread;
use std::time::Duration;

use trace_recorder::stream_port::buffer::{Buffer, MIN_START_CAPACITY};
use trace_recorder::timestamp::TimestampSource;
use trace_recorder::{Start, sys};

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

static TRACE: Buffer<MIN_START_CAPACITY> = Buffer::new();

trace_recorder::stream_port!(TRACE);

/// Sets the recorder active, with its checksum.
const START: [u8; 8] = [1, 1, 0, 0, 0, 0, 0xFD, 0xFF];
/// Sets the recorder inactive, with its checksum.
const STOP: [u8; 8] = [1, 0, 0, 0, 0, 0, 0xFE, 0xFF];

fn drain() -> Vec<u8> {
    let mut data = Vec::new();
    let mut chunk = [0; 100];
    loop {
        let len = TRACE.drain_into(&mut chunk);
        if len == 0 {
            return data;
        }
        data.extend_from_slice(&chunk[..len]);
    }
}

fn check_start(data: &[u8]) {
    assert_eq!(data.len(), MIN_START_CAPACITY);
    let trace = psf::decode(data);
    assert_eq!(trace.entries.len(), sys::TRC_ENTRY_TABLE_SLOTS as usize);
    assert_eq!(trace.events.len(), 1);
    assert_eq!(u32::from(trace.events[0].code), sys::PSF_EVENT_TRACE_START);
}

fn run() {
    let mut recorder = trace_recorder::init().unwrap();
    let channel = recorder.user_event_channel("main").unwrap();
    let mut count = 0;
    while recorder.counter(&format!("counter {count}"), 0, ..).is_ok() {
        count += 1;
    }

    recorder.enable(Start::Now).unwrap();
    check_start(&drain());

    for _ in 0..MIN_START_CAPACITY {
        channel.print("fill");
    }
    assert_eq!(TRACE.push_commands(&STOP), STOP.len());
    recorder.poll().unwrap();
    assert_eq!(TRACE.push_commands(&START), START.len());
    recorder.poll().unwrap();
    check_start(&drain());

    let ignored = [0; 40];
    assert_eq!(TRACE.push_commands(&ignored), 32);
    assert_eq!(TRACE.push_commands(&ignored), 0);
}

#[test]
fn test_buffer() {
    let (done, finished) = mpsc::channel();
    let worker = thread::spawn(move || {
        run();
        done.send(()).unwrap();
    });
    match finished.recv_timeout(Duration::from_secs(10)) {
        Ok(()) => worker.join().unwrap(),
        Err(mpsc::RecvTimeoutError::Disconnected) => {
            std::panic::resume_unwind(worker.join().unwrap_err())
        }
        Err(mpsc::RecvTimeoutError::Timeout) => panic!("the recorder hangs"),
    }
}
