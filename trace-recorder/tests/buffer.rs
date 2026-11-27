//! Streaming through a `StreamBuffer` of the minimum capacity.

mod common;
mod psf;

use trace_recorder::stream_port::buffer::{MIN_START_CAPACITY, StreamBuffer};
use trace_recorder::{Start, sys};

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

#[test]
fn test_minimum_buffer_holds_complete_start_data() {
    let recorder = common::init();
    common::fill_entry_table(&recorder);

    let _recorder = recorder.enable(Start::Now);

    assert_complete_start(&drain());
}

#[test]
fn test_minimum_buffer_restarts_with_complete_start_data_when_full() {
    let recorder = common::init();
    let channel = recorder.user_event_channel("main").unwrap();
    common::fill_entry_table(&recorder);
    let mut recorder = recorder.enable(Start::Now);
    drain();

    common::repeat(MIN_START_CAPACITY, || channel.print("fill"));

    let _ = TRACE.push_commands(&common::STOP);
    recorder.poll();
    let _ = TRACE.push_commands(&common::START);
    recorder.poll();

    assert_complete_start(&drain());
}

#[test]
fn test_push_commands_accepts_only_command_capacity() {
    let accepted = TRACE.push_commands(&[0; 40]);

    assert_eq!(accepted, 32);
}

#[test]
fn test_push_commands_accepts_nothing_when_full() {
    let _ = TRACE.push_commands(&[0; 32]);

    let accepted = TRACE.push_commands(&[0; 1]);

    assert_eq!(accepted, 0);
}
