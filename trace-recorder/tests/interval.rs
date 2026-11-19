//! Interval channels and their instances.

mod common;
mod psf;
mod stream;

use trace_recorder::{Start, sys};

#[test]
fn test_interval_channel_belongs_to_its_set() {
    let mut recorder = common::init();
    let io = recorder.interval_channel_set("io").unwrap();
    recorder.interval_channel(&io, "spi").unwrap();
    recorder.enable(Start::Now).unwrap();

    let trace = stream::trace();
    let io = trace.entry("io");
    assert_ne!(io.options & sys::TRC_ENTRY_OPTION_INTERVAL_CHANNEL_SET, 0);
    let spi = trace.entry("spi");
    assert_ne!(spi.options & sys::TRC_ENTRY_OPTION_INTERVAL_CHANNEL, 0);
    assert_eq!(spi.states[0], io.address);
}

#[test]
fn test_overlapping_instances_are_identified_by_their_start_time() {
    let mut recorder = common::init();
    let io = recorder.interval_channel_set("io").unwrap();
    let spi = recorder.interval_channel(&io, "spi").unwrap();
    recorder.enable(Start::Now).unwrap();

    let first = spi.start(1);
    common::wait_for_next_tick();
    let second = spi.start(2);
    second.stop();
    first.stop();

    let trace = stream::trace();
    let codes = [sys::PSF_EVENT_INTERVAL_START, sys::PSF_EVENT_INTERVAL_STOP];
    let events = trace.events(&codes);
    let [start_first, start_second, stop_second, stop_first] = events[..] else {
        panic!("expected two starts, then two stops");
    };
    let channels: Vec<_> = events.iter().map(|event| event.word(0)).collect();
    assert_eq!(channels, [trace.entry("spi").address; 4]);
    assert_eq!(start_first.word(2), 1);
    assert_eq!(start_second.word(2), 2);
    assert!(start_first.word(1) <= u64::from(start_first.timestamp));
    assert_ne!(start_second.word(1), start_first.word(1));
    assert_eq!(stop_second.word(1), start_second.word(1));
    assert_eq!(stop_first.word(1), start_first.word(1));
}
