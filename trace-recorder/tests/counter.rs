//! Counters, and how long names are recorded.

mod common;
mod psf;
mod stream;

use std::ops::Bound;

use trace_recorder::counter::CounterError;
use trace_recorder::{Start, sys};

#[test]
fn test_counter_entry_holds_initial_value_and_limits() {
    let recorder = common::init();
    let limits = (Bound::Excluded(-11), Bound::Excluded(11));
    recorder.counter("bounded", -5, limits).unwrap();
    recorder.counter("unbounded", 0, ..).unwrap();
    let _recorder = recorder.enable(Start::Now);

    let trace = stream::trace();
    let bounded = trace.entry("bounded");
    assert_eq!(
        bounded.states,
        [trace.word(-5), trace.word(-10), trace.word(10)]
    );
    assert_ne!(bounded.options & sys::TRC_ENTRY_OPTION_COUNTER, 0);
    let unbounded = trace.entry("unbounded");
    let full_range = [trace.word(0), trace.word(i32::MIN), trace.word(i32::MAX)];
    assert_eq!(unbounded.states, full_range);
}

#[test]
fn test_counter_rejects_initial_value_outside_limits() {
    let recorder = common::init();
    assert_eq!(
        recorder.counter("invalid", 11, -10..=10).unwrap_err(),
        CounterError::InvalidLimits
    );
    assert_eq!(
        recorder.counter("empty", 0, ..i32::MIN).unwrap_err(),
        CounterError::InvalidLimits
    );
}

#[test]
fn test_add_wraps_around_on_overflow() {
    let recorder = common::init();
    let level = recorder.counter("level", i32::MAX, ..).unwrap();

    level.add(1);

    assert_eq!(level.get(), i32::MIN);
}

#[test]
fn test_sub_wraps_around_on_overflow() {
    let recorder = common::init();
    let level = recorder.counter("level", i32::MIN, ..).unwrap();

    level.sub(1);

    assert_eq!(level.get(), i32::MAX);
}

#[test]
fn test_limits_are_the_given_range() {
    let recorder = common::init();

    let bounded = recorder.counter("bounded", 0, -11..11).unwrap();
    let unbounded = recorder.counter("unbounded", 0, ..).unwrap();

    assert_eq!(bounded.limits(), -11..=10);
    assert_eq!(unbounded.limits(), i32::MIN..=i32::MAX);
}

#[test]
fn test_name_is_the_given_name() {
    let recorder = common::init();

    let level = recorder.counter("level", 0, ..).unwrap();

    assert_eq!(level.name(), "level");
}

#[test]
fn test_name_outlasts_stopped_tracing() {
    let recorder = common::init();
    let level = recorder.counter("level", 0, ..).unwrap();
    let mut recorder = recorder.enable(Start::Now);

    recorder.stop();

    assert_eq!(level.name(), "level");
}

#[test]
fn test_long_name_is_truncated() {
    let recorder = common::init();

    let counter = recorder.counter(LONG_NAME, 0, ..).unwrap();

    let symbol_length = sys::TRC_CFG_ENTRY_SYMBOL_MAX_LENGTH as usize;
    assert_eq!(counter.name(), &LONG_NAME[..symbol_length]);
}

#[test]
fn test_truncated_name_drops_split_character() {
    let recorder = common::init();
    let whole = "a".repeat(sys::TRC_CFG_ENTRY_SYMBOL_MAX_LENGTH as usize - 1);

    let counter = recorder.counter(&format!("{whole}é"), 0, ..).unwrap();

    assert_eq!(counter.name(), whole);
}

#[test]
fn test_increase_adds_one() {
    let recorder = common::init();
    let level = recorder.counter("level", 0, ..).unwrap();

    level.increase();

    assert_eq!(level.get(), 1);
}

#[test]
fn test_decrease_subtracts_one() {
    let recorder = common::init();
    let level = recorder.counter("level", 0, ..).unwrap();

    level.decrease();

    assert_eq!(level.get(), -1);
}

#[test]
fn test_set_records_change_with_value() {
    let recorder = common::init();
    let level = recorder.counter("level", 0, -10..=10).unwrap();
    let _recorder = recorder.enable(Start::Now);

    level.set(-7);

    let trace = stream::trace();
    let [change] = trace.events(&[sys::PSF_EVENT_COUNTER_CHANGE])[..] else {
        panic!("expected one change");
    };
    assert_eq!(change.word(0), trace.entry("level").address);
    assert_eq!(change.word(1), trace.word(-7));
    assert!(
        trace
            .events(&[sys::PSF_EVENT_COUNTER_LIMIT_EXCEEDED])
            .is_empty()
    );
}

#[test]
fn test_values_beyond_limits_are_recorded_as_exceeded() {
    let recorder = common::init();
    let level = recorder.counter("level", 0, -10..=10).unwrap();
    let _recorder = recorder.enable(Start::Now);

    level.set(11);
    level.set(-11);

    let trace = stream::trace();
    let codes = [
        sys::PSF_EVENT_COUNTER_CHANGE,
        sys::PSF_EVENT_COUNTER_LIMIT_EXCEEDED,
    ];
    let events: Vec<_> = trace
        .events(&codes)
        .iter()
        .map(|event| (u32::from(event.code), event.word(0)))
        .collect();
    let level = trace.entry("level").address;
    let exceeded = [
        (sys::PSF_EVENT_COUNTER_CHANGE, level),
        (sys::PSF_EVENT_COUNTER_LIMIT_EXCEEDED, level),
        (sys::PSF_EVENT_COUNTER_CHANGE, level),
        (sys::PSF_EVENT_COUNTER_LIMIT_EXCEEDED, level),
    ];
    assert_eq!(events, exceeded);
}

const LONG_NAME: &str = "counter with a forty character long name";

#[test]
fn test_long_name_is_truncated_in_entry_table() {
    let recorder = common::init();
    recorder.counter(LONG_NAME, 0, ..).unwrap();

    let _recorder = recorder.enable(Start::Now);

    let symbol_length = sys::TRC_CFG_ENTRY_SYMBOL_MAX_LENGTH as usize;
    assert!(
        stream::trace()
            .find_entry(&LONG_NAME[..symbol_length])
            .is_some()
    );
}

#[test]
fn test_long_name_is_warned_about_when_polled() {
    let recorder = common::init();
    recorder.counter(LONG_NAME, 0, ..).unwrap();
    let mut recorder = recorder.enable(Start::Now);

    recorder.poll();

    let trace = stream::trace();
    let codes = [sys::PSF_EVENT_OBJ_NAME, psf::PRINT];
    let [channel, warning] = trace.events(&codes)[..] else {
        panic!("expected a warning channel and a warning on it");
    };
    assert_eq!(channel.string(1), "#WFR");
    assert_eq!(warning.word(0), channel.word(0));
    assert_eq!(
        warning.string(1),
        "Exceeded TRC_CFG_ENTRY_SYMBOL_MAX_LENGTH"
    );
}
