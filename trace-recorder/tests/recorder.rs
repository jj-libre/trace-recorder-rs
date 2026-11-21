//! Initializing, enabling and stopping the recorder, the host's commands, and
//! the trace header.

mod common;
mod psf;
mod stream;

use trace_recorder::{EnableError, InitError, Start, sys};

fn started() -> bool {
    let trace = stream::trace();
    trace.events(&[sys::PSF_EVENT_TRACE_START]).len() == 1
}

#[test]
fn test_init_fails_when_already_initialized() {
    let _recorder = common::init();
    assert_eq!(
        trace_recorder::init().unwrap_err(),
        InitError::AlreadyInitialized
    );
}

#[test]
fn test_enable_fails_when_already_enabled() {
    let mut recorder = common::init();
    recorder.enable(Start::Now).unwrap();
    assert_eq!(
        recorder.enable(Start::Now),
        Err(EnableError::AlreadyEnabled)
    );
}

#[test]
fn test_stop_before_enable_does_not_prevent_start() {
    let mut recorder = common::init();
    recorder.stop();

    recorder.enable(Start::Now).unwrap();

    assert!(started());
}

#[test]
fn test_stop_prevents_subsequent_events_from_being_written() {
    let mut recorder = common::init();
    recorder.enable(Start::Now).unwrap();
    let channel = recorder.user_event_channel("main").unwrap();

    recorder.stop();
    let written = stream::written();
    channel.print("dropped");
    recorder.poll();

    assert_eq!(stream::written(), written);
}

#[test]
fn test_start_from_host_waits_for_complete_start_command() {
    let mut recorder = common::init();
    recorder.enable(Start::FromHost).unwrap();

    stream::send_from_host(&common::START[..1]);
    recorder.poll();
    assert_eq!(stream::written(), 0, "started on a partial command");

    stream::send_from_host(&common::START[1..]);
    recorder.poll();
    assert!(started(), "didn't start on the complete command");
}

#[test]
fn test_enable_awaiting_host_returns_once_started() {
    let mut recorder = common::init();
    stream::send_from_host(&common::START);
    recorder.enable(Start::AwaitHost).unwrap();
    assert!(started(), "returned without starting");
}

#[test]
fn test_stop_command_takes_effect_only_when_complete() {
    let mut recorder = common::init();
    recorder.enable(Start::Now).unwrap();
    let channel = recorder.user_event_channel("main").unwrap();

    stream::send_from_host(&common::STOP[..5]);
    recorder.poll();
    let written = stream::written();
    channel.print("traced");
    assert!(stream::written() > written, "stopped on a partial command");

    stream::send_from_host(&common::STOP[5..]);
    recorder.poll();
    let written = stream::written();
    channel.print("dropped");
    assert_eq!(
        stream::written(),
        written,
        "didn't stop on the complete command"
    );
}

#[test]
fn test_trace_header_describes_platform_and_timestamps() {
    let mut recorder = common::init();
    recorder.enable(Start::Now).unwrap();

    let trace = stream::trace();
    assert_eq!(u32::from(trace.header.platform), sys::TRACE_KERNEL_VERSION);
    let platform_cfg = core::ffi::CStr::from_bytes_with_nul(sys::TRC_PLATFORM_CFG).unwrap();
    assert_eq!(
        trace.header.platform_cfg.as_bytes(),
        platform_cfg.to_bytes()
    );
    assert_eq!(trace.header.word_size, size_of::<usize>());
    assert_eq!(trace.timestamp.kind, sys::TRC_FREE_RUNNING_32BIT_INCR);
    assert_eq!(trace.timestamp.frequency, 1_000_000);
}

#[test]
fn test_trace_starts_in_main_task() {
    let mut recorder = common::init();
    recorder.enable(Start::Now).unwrap();

    let trace = stream::trace();
    let [start] = trace.events(&[sys::PSF_EVENT_TRACE_START])[..] else {
        panic!("expected one trace start");
    };
    assert_eq!(start.word(0), trace.entry("main").address);
}

#[test]
fn test_events_are_numbered_consecutively_in_time_order() {
    let mut recorder = common::init();
    recorder.enable(Start::Now).unwrap();
    let channel = recorder.user_event_channel("main").unwrap();

    channel.print("first");
    common::wait_for_next_tick();
    channel.print("second");

    let trace = stream::trace();
    let counts: Vec<u16> = trace.events.iter().map(|event| event.count).collect();
    let first = counts[0];
    let consecutive: Vec<u16> = (0..counts.len())
        .map(|offset| first.wrapping_add(offset as u16))
        .collect();
    assert_eq!(counts, consecutive, "lost an event");
    let timestamps: Vec<u32> = trace.events.iter().map(|event| event.timestamp).collect();
    assert!(timestamps.is_sorted(), "time went backwards");
    let [first, second] = trace.events(&[psf::PRINT])[..] else {
        panic!("expected two prints");
    };
    assert!(second.timestamp > first.timestamp, "time stood still");
}
