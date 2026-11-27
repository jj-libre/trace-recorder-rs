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
fn test_limit_callback_is_not_called_within_limits() {
    let recorder = common::init();
    let level = recorder.counter("level", 0, -10..=10).unwrap();
    recorder.set_counter_limit_callback(record_call);

    level.set(10);

    assert!(CALLS.lock().unwrap().is_empty());
}

#[test]
fn test_limit_callback_gets_counter_and_value_above_upper_limit() {
    let recorder = common::init();
    let level = recorder.counter("level", 0, -10..=10).unwrap();
    recorder.set_counter_limit_callback(record_call);

    level.set(11);

    assert_eq!(*CALLS.lock().unwrap(), [(level, 11)]);
}

#[test]
fn test_limit_callback_gets_counter_and_value_below_lower_limit() {
    let recorder = common::init();
    let level = recorder.counter("level", 0, -10..=10).unwrap();
    recorder.set_counter_limit_callback(record_call);

    level.set(-11);

    assert_eq!(*CALLS.lock().unwrap(), [(level, -11)]);
}

#[test]
fn test_limit_callback_receives_counter_that_exceeded_limit() {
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
fn test_counter_entry_holds_initial_value_and_normalized_limits() {
    let recorder = common::init();
    let limits = (Bound::Excluded(-11), Bound::Excluded(11));
    recorder.counter("bounded", -5, limits).unwrap();

    let _recorder = recorder.enable(Start::Now);

    let trace = stream::trace();
    let states = [trace.word(-5), trace.word(-10), trace.word(10)];
    assert_eq!(trace.entry("bounded").unwrap().states, states);
}

#[test]
fn test_counter_entry_is_marked_as_counter() {
    let recorder = common::init();
    recorder.counter("level", 0, ..).unwrap();

    let _recorder = recorder.enable(Start::Now);

    let options = stream::trace().entry("level").unwrap().options;
    assert_ne!(options & sys::TRC_ENTRY_OPTION_COUNTER, 0);
}

#[test]
fn test_unbounded_counter_entry_holds_full_i32_range() {
    let recorder = common::init();
    recorder.counter("unbounded", 0, ..).unwrap();

    let _recorder = recorder.enable(Start::Now);

    let trace = stream::trace();
    let states = [trace.word(0), trace.word(i32::MIN), trace.word(i32::MAX)];
    assert_eq!(trace.entry("unbounded").unwrap().states, states);
}

#[test]
fn test_counter_rejects_initial_value_outside_limits() {
    let recorder = common::init();

    let result = recorder.counter("invalid", 11, -10..=10);

    assert_eq!(result.unwrap_err(), CounterError::InvalidLimits);
}

#[test]
fn test_counter_rejects_empty_limits() {
    let recorder = common::init();

    let result = recorder.counter("empty", 0, ..i32::MIN);

    assert_eq!(result.unwrap_err(), CounterError::InvalidLimits);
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
fn test_limits_normalize_exclusive_end() {
    let recorder = common::init();

    let level = recorder.counter("level", 0, -11..11).unwrap();

    assert_eq!(level.limits(), -11..=10);
}

#[test]
fn test_unbounded_limits_cover_full_i32_range() {
    let recorder = common::init();

    let level = recorder.counter("level", 0, ..).unwrap();

    assert_eq!(level.limits(), i32::MIN..=i32::MAX);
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
    let [change] = trace.exactly(&[sys::PSF_EVENT_COUNTER_CHANGE]).unwrap();
    assert_eq!(change.word(0), trace.entry("level").unwrap().address);
    assert_eq!(change.word(1), trace.word(-7));
    assert!(
        trace
            .events(&[sys::PSF_EVENT_COUNTER_LIMIT_EXCEEDED])
            .is_empty()
    );
}

fn assert_recorded_as_exceeded(trace: &psf::Trace) {
    let codes = [
        sys::PSF_EVENT_COUNTER_CHANGE,
        sys::PSF_EVENT_COUNTER_LIMIT_EXCEEDED,
    ];
    let events: Vec<_> = trace
        .events(&codes)
        .iter()
        .map(|event| (u32::from(event.code), event.word(0)))
        .collect();
    let level = trace.entry("level").unwrap().address;
    let exceeded = [
        (sys::PSF_EVENT_COUNTER_CHANGE, level),
        (sys::PSF_EVENT_COUNTER_LIMIT_EXCEEDED, level),
    ];
    assert_eq!(events, exceeded);
}

#[test]
fn test_value_above_upper_limit_is_recorded_as_exceeded() {
    let recorder = common::init();
    let level = recorder.counter("level", 0, -10..=10).unwrap();
    let _recorder = recorder.enable(Start::Now);

    level.set(11);

    assert_recorded_as_exceeded(&stream::trace());
}

#[test]
fn test_value_below_lower_limit_is_recorded_as_exceeded() {
    let recorder = common::init();
    let level = recorder.counter("level", 0, -10..=10).unwrap();
    let _recorder = recorder.enable(Start::Now);

    level.set(-11);

    assert_recorded_as_exceeded(&stream::trace());
}

const LONG_NAME: &str = "counter with a forty character long name";

#[test]
fn test_long_name_is_truncated_in_entry_table() {
    let recorder = common::init();
    recorder.counter(LONG_NAME, 0, ..).unwrap();

    let _recorder = recorder.enable(Start::Now);

    let symbol_length = sys::TRC_CFG_ENTRY_SYMBOL_MAX_LENGTH as usize;
    assert!(stream::trace().entry(&LONG_NAME[..symbol_length]).is_some());
}

#[test]
fn test_long_name_is_warned_about_when_polled() {
    let recorder = common::init();
    recorder.counter(LONG_NAME, 0, ..).unwrap();
    let mut recorder = recorder.enable(Start::Now);

    recorder.poll();

    let trace = stream::trace();
    let codes = [sys::PSF_EVENT_OBJ_NAME, psf::PRINT];
    let [channel, warning] = trace.exactly(&codes).unwrap();
    assert_eq!(channel.string(1), "#WFR");
    assert_eq!(warning.word(0), channel.word(0));
    assert_eq!(
        warning.string(1),
        "Exceeded TRC_CFG_ENTRY_SYMBOL_MAX_LENGTH"
    );
}
