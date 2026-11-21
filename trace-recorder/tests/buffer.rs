//! Streaming through a `StreamBuffer` of the minimum capacity.

mod common;
mod psf;

use trace_recorder::stream_port::buffer::{MIN_START_CAPACITY, StreamBuffer};
use trace_recorder::{Recorder, Start, sys};

static TRACE: StreamBuffer<MIN_START_CAPACITY> = StreamBuffer::new();

trace_recorder::stream_port!(TRACE);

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

fn assert_complete_start(data: &[u8]) {
    assert_eq!(data.len(), MIN_START_CAPACITY);
    let trace = psf::decode(data);
    assert_eq!(trace.entries.len(), sys::TRC_ENTRY_TABLE_SLOTS as usize);
    let codes: Vec<u32> = trace.events.iter().map(|event| event.code.into()).collect();
    assert_eq!(codes, [sys::PSF_EVENT_TRACE_START]);
}

fn fill_entry_table(recorder: &Recorder) {
    let mut count = 0;
    while recorder.counter(&format!("counter {count}"), 0, ..).is_ok() {
        count += 1;
    }
}

#[test]
fn test_minimum_buffer_holds_complete_start_data() {
    let mut recorder = common::init();
    fill_entry_table(&recorder);

    recorder.enable(Start::Now).unwrap();

    assert_complete_start(&drain());
}

#[test]
fn test_minimum_buffer_restarts_with_complete_start_data_when_full() {
    let mut recorder = common::init();
    let channel = recorder.user_event_channel("main").unwrap();
    fill_entry_table(&recorder);
    recorder.enable(Start::Now).unwrap();
    drain();

    common::repeat(MIN_START_CAPACITY, || channel.print("fill"));
    assert_eq!(TRACE.push_commands(&common::STOP), common::STOP.len());
    recorder.poll().unwrap();
    assert_eq!(TRACE.push_commands(&common::START), common::START.len());
    recorder.poll().unwrap();

    assert_complete_start(&drain());
}

#[test]
fn test_push_commands_accepts_at_most_command_capacity() {
    let ignored = [0; 40];
    assert_eq!(TRACE.push_commands(&ignored), 32);
    assert_eq!(TRACE.push_commands(&ignored), 0);
}
