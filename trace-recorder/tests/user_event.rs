//! User event channels and prints.

mod common;
mod psf;
mod stream;

use psf::PRINT;
use trace_recorder::{CreateError, Start, sys};

#[test]
fn test_print_references_channel_registered_before_enable() {
    let mut recorder = common::init();
    let channel = recorder.user_event_channel("early").unwrap();
    recorder.enable(Start::Now).unwrap();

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
    let mut recorder = common::init();
    recorder.enable(Start::Now).unwrap();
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
