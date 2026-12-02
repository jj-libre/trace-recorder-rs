//! Compact prints and the ELF file they depend on.

mod common;
mod psf;
mod stream;

use std::ffi::{CStr, c_char};

use psf::Event;
use trace_recorder::user_event::compact::{
    ElfError, check_channel, check_compact_format, nul_terminated,
};
use trace_recorder::{Start, sys};

/// The NUL-terminated string at the address in word `index` of `event`.
fn string_at(event: &Event, index: usize) -> &'static str {
    // SAFETY: The word is the address of a static, NUL-terminated string
    // that `print_compact!` created in this process.
    let string = unsafe { CStr::from_ptr(event.word(index) as usize as *const c_char) };
    string.to_str().unwrap()
}

#[test]
fn test_print_compact_records_channel_format_and_arguments() {
    let recorder = common::init();
    let busy = recorder.trace_string("busy").unwrap();
    let _recorder = recorder.enable(Start::Now);

    trace_recorder::print_compact!("adc", "%u %s %d", 1, busy, -2);

    let trace = stream::trace();
    let [print] = trace
        .exactly(&[sys::PSF_EVENT_USER_EVENT_FIXED + 3])
        .unwrap();
    assert_eq!(string_at(print, 0), "adc");
    assert_eq!(string_at(print, 1), "%u %s %d");
    let arguments: Vec<_> = (2..5).map(|i| print.word(i)).collect();
    assert_eq!(
        arguments,
        [1, trace.entry("busy").unwrap().address, trace.word(-2)]
    );
}

#[test]
fn test_print_compact_without_arguments_records_format() {
    let _recorder = common::init().enable(Start::Now);

    trace_recorder::print_compact!("adc", "ready");

    let trace = stream::trace();
    let [print] = trace.exactly(&[sys::PSF_EVENT_USER_EVENT_FIXED]).unwrap();
    assert_eq!(string_at(print, 1), "ready");
}

#[test]
fn test_print_compact_accepts_const_channel_and_format() {
    const CHANNEL: &str = "adc";
    const FORMAT: &str = "tick %u";
    let _recorder = common::init().enable(Start::Now);

    trace_recorder::print_compact!(CHANNEL, FORMAT, 3);

    let trace = stream::trace();
    let [print] = trace
        .exactly(&[sys::PSF_EVENT_USER_EVENT_FIXED + 1])
        .unwrap();
    assert_eq!(string_at(print, 0), CHANNEL);
    assert_eq!(string_at(print, 1), FORMAT);
    assert_eq!(print.word(2), 3);
}

#[test]
fn test_elf_registered_before_enable_is_in_entry_table() {
    let recorder = common::init();
    recorder.register_elf("firmware").unwrap();

    let _recorder = recorder.enable(Start::Now);

    let trace = stream::trace();
    let elf = trace.entry("firmware").unwrap();
    assert_ne!(elf.options & sys::TRC_ENTRY_OPTION_DEPENDENCY, 0);
    assert_eq!(elf.states[0], u64::from(sys::TRC_DEPENDENCY_TYPE_ELF));
}

#[test]
fn test_elf_name_at_length_limit_is_registered_whole() {
    let name = "x".repeat(sys::TRC_CFG_ENTRY_SYMBOL_MAX_LENGTH as usize);
    let recorder = common::init();
    recorder.register_elf(&name).unwrap();

    let _recorder = recorder.enable(Start::Now);

    let trace = stream::trace();
    assert_eq!(trace.entry(&name).unwrap().symbol, name);
}

#[test]
fn test_elf_name_longer_than_limit_is_rejected() {
    let name = "x".repeat(sys::TRC_CFG_ENTRY_SYMBOL_MAX_LENGTH as usize + 1);
    let recorder = common::init();

    assert_eq!(recorder.register_elf(&name), Err(ElfError::InvalidName));
}

#[test]
fn test_empty_elf_name_is_rejected() {
    let recorder = common::init();

    assert_eq!(recorder.register_elf(""), Err(ElfError::InvalidName));
}

#[test]
fn test_elf_name_with_nul_byte_is_rejected() {
    let recorder = common::init();

    assert_eq!(
        recorder.register_elf("firm\0ware"),
        Err(ElfError::InvalidName)
    );
}

#[test]
fn test_elf_beyond_full_entry_table_fails() {
    let recorder = common::init();
    common::fill_entry_table(&recorder);

    assert_eq!(
        recorder.register_elf("firmware"),
        Err(ElfError::EntryTableFull)
    );
}

#[test]
fn test_compact_format_marks_string_placeholders() {
    assert_eq!(check_compact_format("%s %d"), [true, false]);
}

#[test]
#[should_panic(expected = "more than 4 placeholders")]
fn test_compact_format_with_five_placeholders_is_rejected() {
    let _ = check_compact_format::<5>("%d %d %d %d %d");
}

#[test]
#[should_panic(expected = "number of arguments differs")]
fn test_compact_format_with_missing_argument_is_rejected() {
    let _ = check_compact_format::<0>("%d");
}

#[test]
fn test_channel_without_nul_byte_is_accepted() {
    check_channel("adc");
}

#[test]
#[should_panic(expected = "channel contains a NUL byte")]
fn test_channel_with_nul_byte_is_rejected() {
    check_channel("ad\0c");
}

#[test]
fn test_nul_terminated_appends_nul_byte() {
    assert_eq!(nul_terminated("adc"), *b"adc\0");
}
