//! User event channels and prints.

mod common;
mod psf;
mod stream;

use psf::PRINT;
use trace_recorder::user_event::check_format;
use trace_recorder::{CreateError, Start, sys};

#[test]
fn test_print_references_channel_registered_before_enable() {
    let recorder = common::init();
    let channel = recorder.user_event_channel("early").unwrap();
    let _recorder = recorder.enable(Start::Now);

    channel.print("hello");

    let trace = stream::trace();
    let [print] = trace.events(&[PRINT])[..] else {
        panic!("expected one print");
    };
    assert_eq!(print.word(0), trace.entry("early").address);
    assert_eq!(print.string(1), "hello");
}

#[test]
fn test_print_references_channel_registered_after_enable() {
    let recorder = common::init().enable(Start::Now);
    let channel = recorder.user_event_channel("late").unwrap();

    channel.print("world");

    let trace = stream::trace();
    let [name, print] = trace.events(&[sys::PSF_EVENT_OBJ_NAME, PRINT])[..] else {
        panic!("expected the channel's name, then one print");
    };
    assert_eq!(name.string(1), "late");
    assert_eq!(print.word(0), name.word(0));
    assert_eq!(print.string(1), "world");
}

#[test]
fn test_channel_beyond_full_entry_table_fails() {
    let recorder = common::init();
    common::fill_entry_table(&recorder);

    let channel = recorder.user_event_channel("main");

    assert_eq!(channel.unwrap_err(), CreateError::EntryTableFull);
}

#[test]
fn test_printf_records_arguments_and_format() {
    let recorder = common::init();
    let channel = recorder.user_event_channel("adc").unwrap();
    let _recorder = recorder.enable(Start::Now);

    trace_recorder::printf!(channel, "%d and %u", -1, 2);

    let trace = stream::trace();
    let [print] = trace.events(&[sys::PSF_EVENT_USER_EVENT + 3])[..] else {
        panic!("expected one print with two arguments");
    };
    assert_eq!(print.word(0), trace.entry("adc").address);
    assert_eq!(print.word(1), trace.word(-1));
    assert_eq!(print.word(2), 2);
    assert_eq!(print.string(3), "%d and %u");
}

#[test]
fn test_printf_records_five_arguments() {
    let recorder = common::init().enable(Start::Now);
    let channel = recorder.user_event_channel("adc").unwrap();

    trace_recorder::printf!(channel, "%u %u %u %u %u", 1, 2, 3, 4, 5);

    let trace = stream::trace();
    let [print] = trace.events(&[sys::PSF_EVENT_USER_EVENT + 6])[..] else {
        panic!("expected one print with five arguments");
    };
    let args: Vec<_> = (1..=5).map(|i| print.word(i)).collect();
    assert_eq!(args, [1, 2, 3, 4, 5]);
}

#[test]
fn test_printf_escaped_percent_takes_no_argument() {
    let recorder = common::init().enable(Start::Now);
    let channel = recorder.user_event_channel("adc").unwrap();

    trace_recorder::printf!(channel, "100%%");

    let trace = stream::trace();
    let [print] = trace.events(&[PRINT])[..] else {
        panic!("expected one print without arguments");
    };
    assert_eq!(print.string(1), "100%%");
}

#[test]
fn test_format_with_padded_placeholders_is_valid() {
    check_format("%05d %4x %X %u %%", 4);
}

#[test]
fn test_format_at_limit_is_valid() {
    check_format(&"x".repeat(128), 0);
}

#[test]
#[should_panic(expected = "placeholder other than")]
fn test_format_with_string_placeholder_is_rejected() {
    check_format("%s", 1);
}

#[test]
#[should_panic(expected = "placeholder other than")]
fn test_format_with_trailing_percent_is_rejected() {
    check_format("100%", 0);
}

#[test]
#[should_panic(expected = "number of arguments differs")]
fn test_format_with_missing_argument_is_rejected() {
    check_format("%d and %d", 1);
}

#[test]
#[should_panic(expected = "more than 5 placeholders")]
fn test_format_with_six_placeholders_is_rejected() {
    check_format("%d %d %d %d %d %d", 6);
}

#[test]
#[should_panic(expected = "NUL byte")]
fn test_format_with_nul_byte_is_rejected() {
    check_format("%d\0%d", 2);
}

#[test]
#[should_panic(expected = "longer than 128 bytes")]
fn test_format_longer_than_limit_is_rejected() {
    check_format(&"x".repeat(129), 0);
}
