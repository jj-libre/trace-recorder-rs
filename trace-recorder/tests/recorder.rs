//! Initializing, enabling and stopping the recorder, the host's commands, and
//! the trace header.

mod common;
mod psf;
mod stream;

use trace_recorder::user_event::UserEventChannel;
use trace_recorder::{InitError, Start, sys};

fn started() -> bool {
    let trace = stream::trace();
    trace.events(&[sys::PSF_EVENT_TRACE_START]).len() == 1
}

fn print_is_written(channel: UserEventChannel) -> bool {
    let written = stream::written();
    channel.print("probe");
    stream::written() > written
}

#[test]
fn test_init_fails_when_already_initialized() {
    let _recorder = common::init();

    let result = trace_recorder::init();

    assert_eq!(result.unwrap_err(), InitError::AlreadyInitialized);
}

#[test]
fn test_recorder_without_error_has_none_to_take() {
    let mut recorder = common::init().enable(Start::Now);

    assert_eq!(recorder.take_error(), None);
}

#[test]
fn test_stop_prevents_subsequent_events_from_being_written() {
    let mut recorder = common::init().enable(Start::Now);
    let channel = recorder.user_event_channel("main").unwrap();

    recorder.stop();
    recorder.poll();

    assert!(!print_is_written(channel));
}

#[test]
fn test_partial_start_command_does_not_start() {
    let mut recorder = common::init().enable(Start::FromHost);

    stream::send_from_host(&common::START[..1]);
    recorder.poll();

    assert_eq!(stream::written(), 0);
}

#[test]
fn test_start_command_split_across_reads_starts_when_complete() {
    let mut recorder = common::init().enable(Start::FromHost);
    stream::send_from_host(&common::START[..1]);
    recorder.poll();

    stream::send_from_host(&common::START[1..]);
    recorder.poll();

    assert!(started());
}

#[test]
fn test_enable_awaiting_host_returns_once_started() {
    let recorder = common::init();
    stream::send_from_host(&common::START);

    let _recorder = recorder.enable(Start::AwaitHost);

    assert!(started());
}

#[test]
fn test_partial_stop_command_does_not_stop() {
    let mut recorder = common::init().enable(Start::Now);
    let channel = recorder.user_event_channel("main").unwrap();

    stream::send_from_host(&common::STOP[..5]);
    recorder.poll();

    assert!(print_is_written(channel));
}

#[test]
fn test_stop_command_split_across_reads_stops_when_complete() {
    let mut recorder = common::init().enable(Start::Now);
    let channel = recorder.user_event_channel("main").unwrap();
    stream::send_from_host(&common::STOP[..5]);
    recorder.poll();

    stream::send_from_host(&common::STOP[5..]);
    recorder.poll();

    assert!(!print_is_written(channel));
}

#[test]
fn test_trace_header_names_platform() {
    let _recorder = common::init().enable(Start::Now);

    let trace = stream::trace();
    assert_eq!(u32::from(trace.header.platform), sys::TRACE_KERNEL_VERSION);
    let platform_cfg = core::ffi::CStr::from_bytes_with_nul(sys::TRC_PLATFORM_CFG).unwrap();
    assert_eq!(
        trace.header.platform_cfg.as_bytes(),
        platform_cfg.to_bytes()
    );
}

#[test]
fn test_trace_header_gives_word_size() {
    let _recorder = common::init().enable(Start::Now);

    assert_eq!(stream::trace().header.word_size, size_of::<usize>());
}

#[test]
fn test_trace_header_describes_timestamps() {
    let _recorder = common::init().enable(Start::Now);

    let trace = stream::trace();
    assert_eq!(trace.timestamp.kind, sys::TRC_FREE_RUNNING_32BIT_INCR);
    assert_eq!(trace.timestamp.frequency, 1_000_000);
}

#[test]
fn test_trace_starts_in_main_task() {
    let _recorder = common::init().enable(Start::Now);

    let trace = stream::trace();
    let [start] = trace.exactly(&[sys::PSF_EVENT_TRACE_START]).unwrap();
    assert_eq!(start.word(0), trace.entry("main").unwrap().address);
}

#[test]
fn test_event_counts_are_consecutive() {
    let recorder = common::init().enable(Start::Now);
    let channel = recorder.user_event_channel("main").unwrap();

    channel.print("first");
    channel.print("second");

    let trace = stream::trace();
    let counts: Vec<u16> = trace.events.iter().map(|event| event.count).collect();
    let consecutive: Vec<u16> = (0..counts.len())
        .map(|offset| counts[0].wrapping_add(offset as u16))
        .collect();
    assert_eq!(counts, consecutive);
}

#[test]
fn test_event_timestamps_do_not_decrease() {
    let recorder = common::init().enable(Start::Now);
    let channel = recorder.user_event_channel("main").unwrap();

    channel.print("first");
    channel.print("second");

    let trace = stream::trace();
    let timestamps: Vec<u32> = trace.events.iter().map(|event| event.timestamp).collect();
    assert!(timestamps.is_sorted());
}

#[test]
fn test_later_print_gets_later_timestamp() {
    let recorder = common::init().enable(Start::Now);
    let channel = recorder.user_event_channel("main").unwrap();

    channel.print("first");
    common::wait_for_next_tick();
    channel.print("second");

    let trace = stream::trace();
    let [first, second] = trace.exactly(&[psf::PRINT]).unwrap();
    assert!(second.timestamp > first.timestamp);
}
