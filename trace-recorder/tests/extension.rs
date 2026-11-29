//! Extensions and their events.

mod common;
mod psf;
mod stream;

use trace_recorder::extension::{ExtensionError, ExtensionEvent, ExtensionVersion, ExtensionWord};
use trace_recorder::{Recorder, Start, sys};

const VERSION: ExtensionVersion = ExtensionVersion::new(1, 2, 3);

/// One more than the highest event code.
const CODE_LIMIT: u32 = sys::TRC_RS_EVENT_CODE_LIMIT;

#[test]
fn test_extension_created_before_enable_is_in_entry_table() {
    let recorder = common::init();
    let version = ExtensionVersion::new(1, 2, 3);
    recorder.extension("ext", version, 4).unwrap();

    let _recorder = recorder.enable(Start::Now);

    let trace = stream::trace();
    let extension = trace.entry("ext").unwrap();
    assert_ne!(extension.options & sys::TRC_ENTRY_OPTION_EXTENSION, 0);
    assert_eq!(
        extension.states[..3],
        [0x0102_0003, u64::from(sys::TRC_EVENT_LAST_ID + 1), 4]
    );
}

#[test]
fn test_extension_event_records_code_and_words() {
    let recorder = common::init();
    let extension = recorder.extension("ext", VERSION, 4).unwrap();
    let event = extension.event(3).unwrap();
    let _recorder = recorder.enable(Start::Now);

    event.record([1, ExtensionWord::MAX]);

    let trace = stream::trace();
    let code = sys::TRC_EVENT_LAST_ID + 1 + 3;
    let [recorded] = trace.exactly(&[code]).unwrap();
    assert_eq!(recorded.word(0), 1);
    assert_eq!(recorded.word(1), trace.word(-1));
}

fn enabled_event() -> (Recorder, ExtensionEvent) {
    let recorder = common::init();
    let extension = recorder.extension("ext", VERSION, 1).unwrap();
    let event = extension.event(0).unwrap();
    (recorder.enable(Start::Now), event)
}

fn recorded_words() -> Vec<u64> {
    let trace = stream::trace();
    let [event] = trace.exactly(&[sys::TRC_EVENT_LAST_ID + 1]).unwrap();
    event.words()
}

#[test]
fn test_extension_event_records_no_words() {
    let (_recorder, event) = enabled_event();

    event.record([]);

    assert_eq!(recorded_words(), []);
}

#[test]
fn test_extension_event_records_one_word() {
    let (_recorder, event) = enabled_event();

    event.record([1]);

    assert_eq!(recorded_words(), [1]);
}

#[test]
fn test_extension_event_records_two_words() {
    let (_recorder, event) = enabled_event();

    event.record([1, 2]);

    assert_eq!(recorded_words(), [1, 2]);
}

#[test]
fn test_extension_event_records_three_words() {
    let (_recorder, event) = enabled_event();

    event.record([1, 2, 3]);

    assert_eq!(recorded_words(), [1, 2, 3]);
}

#[test]
fn test_extension_event_records_four_words() {
    let (_recorder, event) = enabled_event();

    event.record([1, 2, 3, 4]);

    assert_eq!(recorded_words(), [1, 2, 3, 4]);
}

#[test]
fn test_extension_event_records_five_words() {
    let (_recorder, event) = enabled_event();

    event.record([1, 2, 3, 4, 5]);

    assert_eq!(recorded_words(), [1, 2, 3, 4, 5]);
}

#[test]
fn test_extension_event_records_six_words() {
    let (_recorder, event) = enabled_event();

    event.record([1, 2, 3, 4, 5, 6]);

    assert_eq!(recorded_words(), [1, 2, 3, 4, 5, 6]);
}

#[test]
fn test_second_extension_event_codes_start_after_first_extension() {
    let recorder = common::init();
    recorder.extension("first", VERSION, 4).unwrap();
    let event = recorder
        .extension("second", VERSION, 2)
        .unwrap()
        .event(1)
        .unwrap();
    let _recorder = recorder.enable(Start::Now);

    event.record([]);

    let trace = stream::trace();
    let base = sys::TRC_EVENT_LAST_ID + 1 + 4;
    assert_eq!(trace.entry("second").unwrap().states[1], u64::from(base));
    assert_eq!(trace.events(&[base + 1]).len(), 1);
}

#[test]
fn test_extension_has_no_event_beyond_its_count() {
    let recorder = common::init();
    let extension = recorder.extension("ext", VERSION, 4).unwrap();

    assert!(extension.event(3).is_some());
    assert!(extension.event(4).is_none());
}

#[test]
fn test_extension_without_events_is_rejected() {
    let recorder = common::init();

    let extension = recorder.extension("ext", VERSION, 0);

    assert_eq!(extension.unwrap_err(), ExtensionError::NoEvents);
}

#[test]
fn test_extension_with_empty_name_is_rejected() {
    let recorder = common::init();

    let extension = recorder.extension("", VERSION, 1);

    assert_eq!(extension.unwrap_err(), ExtensionError::InvalidName);
}

#[test]
fn test_extension_with_name_longer_than_limit_is_rejected() {
    let name = "x".repeat(sys::TRC_CFG_ENTRY_SYMBOL_MAX_LENGTH as usize + 1);
    let recorder = common::init();

    let extension = recorder.extension(&name, VERSION, 1);

    assert_eq!(extension.unwrap_err(), ExtensionError::InvalidName);
}

#[test]
fn test_extension_beyond_event_codes_is_rejected() {
    let recorder = common::init();

    let extension = recorder.extension("ext", VERSION, u32::MAX);

    assert_eq!(extension.unwrap_err(), ExtensionError::EventCodesExhausted);
}

#[test]
fn test_extensions_together_beyond_event_codes_are_rejected() {
    let recorder = common::init();
    let left = CODE_LIMIT - (sys::TRC_EVENT_LAST_ID + 1);
    recorder.extension("first", VERSION, left - 1).unwrap();

    let second = recorder.extension("second", VERSION, 2);

    assert_eq!(second.unwrap_err(), ExtensionError::EventCodesExhausted);
}

#[test]
fn test_rejected_extension_uses_no_event_codes() {
    let recorder = common::init();
    let left = CODE_LIMIT - (sys::TRC_EVENT_LAST_ID + 1);
    recorder.extension("first", VERSION, left + 1).unwrap_err();

    let second = recorder.extension("second", VERSION, left).unwrap();

    assert!(second.event(left - 1).is_some());
}

#[test]
fn test_last_event_code_is_recorded() {
    let recorder = common::init();
    let left = CODE_LIMIT - (sys::TRC_EVENT_LAST_ID + 1);
    let extension = recorder.extension("ext", VERSION, left).unwrap();
    let last = extension.event(left - 1).unwrap();
    let _recorder = recorder.enable(Start::Now);

    last.record([7]);

    let trace = stream::trace();
    let [recorded] = trace.exactly(&[CODE_LIMIT - 1]).unwrap();
    assert_eq!(recorded.word(0), 7);
}

#[test]
fn test_extension_beyond_full_entry_table_fails() {
    let recorder = common::init();
    common::fill_entry_table(&recorder);

    let extension = recorder.extension("ext", VERSION, 1);

    assert_eq!(extension.unwrap_err(), ExtensionError::EntryTableFull);
}
