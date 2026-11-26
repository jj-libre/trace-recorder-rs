//! Counters, and how long names are recorded.

mod common;
mod psf;
mod stream;

use std::ops::Bound;
use std::sync::{Mutex, OnceLock};

use trace_recorder::counter::{Counter, CounterError};
use trace_recorder::{Start, sys};

static CALLS: Mutex<Vec<(Counter, i32)>> = Mutex::new(Vec::new());
static OTHER_CALLS: Mutex<Vec<(Counter, i32)>> = Mutex::new(Vec::new());
static NAMES: Mutex<Vec<&str>> = Mutex::new(Vec::new());

fn record_call(counter: Counter, value: i32) {
    CALLS.lock().unwrap().push((counter, value));
}

fn record_other_call(counter: Counter, value: i32) {
    OTHER_CALLS.lock().unwrap().push((counter, value));
}

fn record_name(counter: Counter, _value: i32) {
    NAMES.lock().unwrap().push(counter.name());
}

#[test]
fn test_limit_callback_gets_counter_and_value_beyond_limits() {
    let recorder = common::init();
    let level = recorder.counter("level", 0, -10..=10).unwrap();
    recorder.set_counter_limit_callback(record_call);

    level.set(10);
    level.set(11);
    level.set(-11);

    assert_eq!(*CALLS.lock().unwrap(), [(level, 11), (level, -11)]);
}

#[test]
fn test_limit_callback_tells_counters_apart() {
    let recorder = common::init();
    let first = recorder.counter("first", 0, 0..=1).unwrap();
    let second = recorder.counter("second", 0, 0..=1).unwrap();
    recorder.set_counter_limit_callback(record_call);
    let _recorder = recorder.enable(Start::Now);

    second.add(2);

    let calls = CALLS.lock().unwrap();
    assert_eq!(*calls, [(second, 2)]);
    assert_ne!(calls[0].0, first);
}

#[test]
fn test_replaced_limit_callback_is_not_called() {
    let recorder = common::init();
    let level = recorder.counter("level", 0, 0..=1).unwrap();
    recorder.set_counter_limit_callback(record_call);

    recorder.set_counter_limit_callback(record_other_call);
    level.set(2);

    assert!(CALLS.lock().unwrap().is_empty());
    assert_eq!(*OTHER_CALLS.lock().unwrap(), [(level, 2)]);
}

#[test]
fn test_limit_callback_is_not_called_for_earlier_values() {
    let recorder = common::init();
    let level = recorder.counter("level", 0, 0..=1).unwrap();
    level.set(2);

    recorder.set_counter_limit_callback(record_call);

    assert!(CALLS.lock().unwrap().is_empty());
}

static SECOND: OnceLock<Counter> = OnceLock::new();

fn record_and_exceed_second(counter: Counter, value: i32) {
    record_call(counter, value);
    let second = SECOND.get().unwrap();
    if counter != *second {
        second.set(2);
    }
}

#[test]
fn test_limit_callback_is_called_again_from_itself() {
    let recorder = common::init();
    let first = recorder.counter("first", 0, 0..=1).unwrap();
    let second = *SECOND.get_or_init(|| recorder.counter("second", 0, 0..=1).unwrap());
    recorder.set_counter_limit_callback(record_and_exceed_second);

    first.set(2);

    assert_eq!(*CALLS.lock().unwrap(), [(first, 2), (second, 2)]);
}

#[test]
fn test_limit_callback_can_use_the_counter() {
    let recorder = common::init();
    let level = recorder.counter("level", 0, 0..=1).unwrap();
    recorder.set_counter_limit_callback(record_name);

    level.set(2);

    assert_eq!(*NAMES.lock().unwrap(), ["level"]);
}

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
