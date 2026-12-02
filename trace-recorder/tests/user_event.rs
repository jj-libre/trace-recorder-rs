//! User event channels and prints.

mod common;
mod psf;
mod stream;

use psf::PRINT;
use trace_recorder::user_event::fixed::fixed_signature;
use trace_recorder::user_event::printf::check_format;
use trace_recorder::{CreateError, Start, sys};

#[test]
fn test_print_references_channel_registered_before_enable() {
    let recorder = common::init();
    let channel = recorder.user_event_channel("early").unwrap();
    let _recorder = recorder.enable(Start::Now);

    channel.print("hello");

    let trace = stream::trace();
    let [print] = trace.exactly(&[PRINT]).unwrap();
    assert_eq!(print.word(0), trace.entry("early").unwrap().address);
    assert_eq!(print.string(1), "hello");
}

#[test]
fn test_print_references_channel_registered_after_enable() {
    let recorder = common::init().enable(Start::Now);
    let channel = recorder.user_event_channel("late").unwrap();

    channel.print("world");

    let trace = stream::trace();
    let [name, print] = trace.exactly(&[sys::PSF_EVENT_OBJ_NAME, PRINT]).unwrap();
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
    let [print] = trace.exactly(&[sys::PSF_EVENT_USER_EVENT + 3]).unwrap();
    assert_eq!(print.word(0), trace.entry("adc").unwrap().address);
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
    let [print] = trace.exactly(&[sys::PSF_EVENT_USER_EVENT + 6]).unwrap();
    let args: Vec<_> = (1..=5).map(|i| print.word(i)).collect();
    assert_eq!(args, [1, 2, 3, 4, 5]);
}

#[test]
fn test_printf_escaped_percent_takes_no_argument() {
    let recorder = common::init().enable(Start::Now);
    let channel = recorder.user_event_channel("adc").unwrap();

    trace_recorder::printf!(channel, "100%%");

    let trace = stream::trace();
    let [print] = trace.exactly(&[PRINT]).unwrap();
    assert_eq!(print.string(1), "100%%");
}

#[test]
fn test_printf_references_string_registered_before_enable() {
    let recorder = common::init();
    let channel = recorder.user_event_channel("adc").unwrap();
    let busy = recorder.trace_string("busy").unwrap();
    let _recorder = recorder.enable(Start::Now);

    trace_recorder::printf!(channel, "%s", busy);

    let trace = stream::trace();
    let [print] = trace.exactly(&[sys::PSF_EVENT_USER_EVENT + 2]).unwrap();
    assert_eq!(print.word(1), trace.entry("busy").unwrap().address);
}

#[test]
fn test_printf_references_string_registered_after_enable() {
    let recorder = common::init();
    let channel = recorder.user_event_channel("adc").unwrap();
    let recorder = recorder.enable(Start::Now);
    let busy = recorder.trace_string("busy").unwrap();

    trace_recorder::printf!(channel, "%s", busy);

    let trace = stream::trace();
    let [name, print] = trace
        .exactly(&[sys::PSF_EVENT_OBJ_NAME, sys::PSF_EVENT_USER_EVENT + 2])
        .unwrap();
    assert_eq!(name.string(1), "busy");
    assert_eq!(print.word(1), name.word(0));
}

#[test]
fn test_printf_records_mixed_arguments_in_order() {
    let recorder = common::init();
    let channel = recorder.user_event_channel("adc").unwrap();
    let idle = recorder.trace_string("idle").unwrap();
    let busy = recorder.trace_string("busy").unwrap();
    let _recorder = recorder.enable(Start::Now);

    trace_recorder::printf!(channel, "%u %s %d %s", 1, idle, -2, busy);

    let trace = stream::trace();
    let [print] = trace.exactly(&[sys::PSF_EVENT_USER_EVENT + 5]).unwrap();
    let args: Vec<_> = (1..=4).map(|i| print.word(i)).collect();
    assert_eq!(
        args,
        [
            1,
            trace.entry("idle").unwrap().address,
            trace.word(-2),
            trace.entry("busy").unwrap().address,
        ]
    );
}

#[test]
fn test_string_beyond_full_entry_table_fails() {
    let recorder = common::init();
    common::fill_entry_table(&recorder);

    let string = recorder.trace_string("busy");

    assert_eq!(string.unwrap_err(), CreateError::EntryTableFull);
}

#[test]
fn test_printf_accepts_const_format() {
    const FORMAT: &str = "%u%%";
    let recorder = common::init().enable(Start::Now);
    let channel = recorder.user_event_channel("adc").unwrap();

    trace_recorder::printf!(channel, FORMAT, 7);

    let trace = stream::trace();
    let [print] = trace.exactly(&[sys::PSF_EVENT_USER_EVENT + 2]).unwrap();
    assert_eq!(print.word(1), 7);
    assert_eq!(print.string(2), FORMAT);
}

#[test]
fn test_print_fixed_records_format_and_arguments() {
    let recorder = common::init();
    let channel = recorder.user_event_channel("adc").unwrap();
    let idle = recorder.trace_string("idle").unwrap();
    let busy = recorder.trace_string("busy").unwrap();
    let format = trace_recorder::fixed_format!(recorder, "%u %s %d %s").unwrap();
    let _recorder = recorder.enable(Start::Now);

    channel.print_fixed(format, (1, idle, -2, busy));

    let trace = stream::trace();
    let [print] = trace
        .exactly(&[sys::PSF_EVENT_USER_EVENT_FIXED + 4])
        .unwrap();
    let words: Vec<_> = (0..6).map(|i| print.word(i)).collect();
    assert_eq!(
        words,
        [
            trace.entry("adc").unwrap().address,
            trace.entry("%u %s %d %s").unwrap().address,
            1,
            trace.entry("idle").unwrap().address,
            trace.word(-2),
            trace.entry("busy").unwrap().address,
        ]
    );
}

#[test]
fn test_print_fixed_without_arguments_records_format() {
    let recorder = common::init();
    let channel = recorder.user_event_channel("adc").unwrap();
    let format = trace_recorder::fixed_format!(recorder, "ready").unwrap();
    let _recorder = recorder.enable(Start::Now);

    channel.print_fixed(format, ());

    let trace = stream::trace();
    let [print] = trace.exactly(&[sys::PSF_EVENT_USER_EVENT_FIXED]).unwrap();
    assert_eq!(print.word(1), trace.entry("ready").unwrap().address);
}

fn recorded_fixed_arguments() -> Vec<u64> {
    let trace = stream::trace();
    let codes: Vec<_> = (0..=4)
        .map(|n| sys::PSF_EVENT_USER_EVENT_FIXED + n)
        .collect();
    let [print] = trace.exactly(&codes).unwrap();
    print.words()[2..].to_vec()
}

#[test]
fn test_print_fixed_records_no_arguments() {
    let recorder = common::init();
    let channel = recorder.user_event_channel("adc").unwrap();
    let format = trace_recorder::fixed_format!(recorder, "none").unwrap();
    let _recorder = recorder.enable(Start::Now);

    channel.print_fixed(format, ());

    assert_eq!(recorded_fixed_arguments(), []);
}

#[test]
fn test_print_fixed_records_one_argument() {
    let recorder = common::init();
    let channel = recorder.user_event_channel("adc").unwrap();
    let format = trace_recorder::fixed_format!(recorder, "%u").unwrap();
    let _recorder = recorder.enable(Start::Now);

    channel.print_fixed(format, (1,));

    assert_eq!(recorded_fixed_arguments(), [1]);
}

#[test]
fn test_print_fixed_records_two_arguments() {
    let recorder = common::init();
    let channel = recorder.user_event_channel("adc").unwrap();
    let format = trace_recorder::fixed_format!(recorder, "%u %u").unwrap();
    let _recorder = recorder.enable(Start::Now);

    channel.print_fixed(format, (1, 2));

    assert_eq!(recorded_fixed_arguments(), [1, 2]);
}

#[test]
fn test_print_fixed_records_three_arguments() {
    let recorder = common::init();
    let channel = recorder.user_event_channel("adc").unwrap();
    let format = trace_recorder::fixed_format!(recorder, "%u %u %u").unwrap();
    let _recorder = recorder.enable(Start::Now);

    channel.print_fixed(format, (1, 2, 3));

    assert_eq!(recorded_fixed_arguments(), [1, 2, 3]);
}

#[test]
fn test_print_fixed_records_four_arguments() {
    let recorder = common::init();
    let channel = recorder.user_event_channel("adc").unwrap();
    let format = trace_recorder::fixed_format!(recorder, "%u %u %u %u").unwrap();
    let _recorder = recorder.enable(Start::Now);

    channel.print_fixed(format, (1, 2, 3, 4));

    assert_eq!(recorded_fixed_arguments(), [1, 2, 3, 4]);
}

#[test]
fn test_print_fixed_references_format_registered_after_enable() {
    const TICK: &str = "tick %u";
    type Tick = trace_recorder::fixed_format_type!(TICK);
    let recorder = common::init();
    let channel = recorder.user_event_channel("adc").unwrap();
    let recorder = recorder.enable(Start::Now);
    let format: Tick = trace_recorder::fixed_format!(recorder, TICK).unwrap();

    channel.print_fixed(format, (3,));

    let trace = stream::trace();
    let [name, print] = trace
        .exactly(&[sys::PSF_EVENT_OBJ_NAME, sys::PSF_EVENT_USER_EVENT_FIXED + 1])
        .unwrap();
    assert_eq!(name.string(1), "tick %u");
    assert_eq!(print.word(1), name.word(0));
}

#[test]
fn test_fixed_format_at_length_limit_is_registered_whole() {
    const FORMAT: &str = "%u bytes, as many as fit in.";
    const _: () = assert!(FORMAT.len() == sys::TRC_CFG_ENTRY_SYMBOL_MAX_LENGTH as usize);
    let recorder = common::init();
    trace_recorder::fixed_format!(recorder, FORMAT).unwrap();

    let _recorder = recorder.enable(Start::Now);

    assert_eq!(stream::trace().entry(FORMAT).unwrap().symbol, FORMAT);
}

#[test]
fn test_fixed_format_beyond_full_entry_table_fails() {
    let recorder = common::init();
    common::fill_entry_table(&recorder);

    let format = trace_recorder::fixed_format!(recorder, "tick %u");

    assert_eq!(format.unwrap_err(), CreateError::EntryTableFull);
}

#[test]
fn test_fixed_signature_marks_count_and_strings() {
    assert_eq!(fixed_signature("%s %d %s"), 0b1101);
}

#[test]
fn test_fixed_signature_without_placeholders_marks_none() {
    assert_eq!(fixed_signature("ready"), 0b1);
}

#[test]
#[should_panic(expected = "more than 4 placeholders")]
fn test_fixed_format_with_five_placeholders_is_rejected() {
    let _ = fixed_signature("%d %d %d %d %d");
}

#[test]
#[should_panic(expected = "longer than TRC_CFG_ENTRY_SYMBOL_MAX_LENGTH")]
fn test_fixed_format_longer_than_limit_is_rejected() {
    let _ = fixed_signature(&"x".repeat(sys::TRC_CFG_ENTRY_SYMBOL_MAX_LENGTH as usize + 1));
}

#[test]
fn test_format_with_padded_placeholders_is_valid() {
    assert_eq!(check_format("%05d %4x %X %u %%"), [false; 4]);
}

#[test]
fn test_format_marks_string_placeholders() {
    assert_eq!(check_format("%s %d %s"), [true, false, true]);
}

#[test]
fn test_format_at_limit_is_valid() {
    assert_eq!(check_format(&"x".repeat(128)), []);
}

#[test]
#[should_panic(expected = "placeholder other than")]
fn test_format_with_float_placeholder_is_rejected() {
    let _ = check_format::<1>("%f");
}

#[test]
#[should_panic(expected = "width for %s")]
fn test_format_with_padded_string_placeholder_is_rejected() {
    let _ = check_format::<1>("%5s");
}

#[test]
#[should_panic(expected = "placeholder other than")]
fn test_format_with_trailing_percent_is_rejected() {
    let _ = check_format::<0>("100%");
}

#[test]
#[should_panic(expected = "number of arguments differs")]
fn test_format_with_missing_argument_is_rejected() {
    let _ = check_format::<1>("%d and %d");
}

#[test]
#[should_panic(expected = "number of arguments differs")]
fn test_format_with_extra_argument_is_rejected() {
    let _ = check_format::<2>("%d");
}

#[test]
#[should_panic(expected = "more than 5 placeholders")]
fn test_format_with_six_placeholders_is_rejected() {
    let _ = check_format::<6>("%d %d %d %d %d %d");
}

#[test]
#[should_panic(expected = "NUL byte")]
fn test_format_with_nul_byte_is_rejected() {
    let _ = check_format::<2>("%d\0%d");
}

#[test]
#[should_panic(expected = "longer than 128 bytes")]
fn test_format_longer_than_limit_is_rejected() {
    let _ = check_format::<0>(&"x".repeat(129));
}
