//! Interval channels and their instances.

mod common;
mod psf;
mod stream;

use trace_recorder::{Start, sys};

#[test]
fn test_interval_channel_belongs_to_its_set() {
    let recorder = common::init();
    let io = recorder.interval_channel_set("io").unwrap();
    io.channel("spi").unwrap();
    let _recorder = recorder.enable(Start::Now);

    let trace = stream::trace();
    let io = trace.entry("io").unwrap();
    assert_ne!(io.options & sys::TRC_ENTRY_OPTION_INTERVAL_CHANNEL_SET, 0);
    let spi = trace.entry("spi").unwrap();
    assert_ne!(spi.options & sys::TRC_ENTRY_OPTION_INTERVAL_CHANNEL, 0);
    assert_eq!(spi.states[0], io.address);
}

#[test]
fn test_interval_start_records_channel_and_value() {
    let recorder = common::init();
    let io = recorder.interval_channel_set("io").unwrap();
    let spi = io.channel("spi").unwrap();
    let _recorder = recorder.enable(Start::Now);

    let _interval = spi.start(7);

    let trace = stream::trace();
    let [start] = trace.exactly(&[sys::PSF_EVENT_INTERVAL_START]).unwrap();
    assert_eq!(start.word(0), trace.entry("spi").unwrap().address);
    assert_eq!(start.word(2), 7);
}

#[test]
fn test_interval_start_time_is_not_after_its_event() {
    let recorder = common::init();
    let io = recorder.interval_channel_set("io").unwrap();
    let spi = io.channel("spi").unwrap();
    let _recorder = recorder.enable(Start::Now);

    let _interval = spi.start(1);

    let trace = stream::trace();
    let [start] = trace.exactly(&[sys::PSF_EVENT_INTERVAL_START]).unwrap();
    assert!(start.word(1) <= u64::from(start.timestamp));
}

#[test]
fn test_interval_stop_records_channel() {
    let recorder = common::init();
    let io = recorder.interval_channel_set("io").unwrap();
    let spi = io.channel("spi").unwrap();
    let _recorder = recorder.enable(Start::Now);

    spi.start(1).stop();

    let trace = stream::trace();
    let [stop] = trace.exactly(&[sys::PSF_EVENT_INTERVAL_STOP]).unwrap();
    assert_eq!(stop.word(0), trace.entry("spi").unwrap().address);
}

#[test]
fn test_overlapping_interval_stops_reference_their_start_times() {
    let recorder = common::init();
    let io = recorder.interval_channel_set("io").unwrap();
    let spi = io.channel("spi").unwrap();
    let _recorder = recorder.enable(Start::Now);

    let first = spi.start(1);
    common::wait_for_next_tick();
    let second = spi.start(2);
    second.stop();
    first.stop();

    let trace = stream::trace();
    let codes = [sys::PSF_EVENT_INTERVAL_START, sys::PSF_EVENT_INTERVAL_STOP];
    let [start_first, start_second, stop_second, stop_first] = trace.exactly(&codes).unwrap();
    assert_ne!(start_second.word(1), start_first.word(1));
    assert_eq!(stop_second.word(1), start_second.word(1));
    assert_eq!(stop_first.word(1), start_first.word(1));
}
