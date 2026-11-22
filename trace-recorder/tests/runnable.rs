//! Runnables and their owning tasks.

mod common;
mod psf;
mod stream;

use std::num::NonZeroUsize;
use std::ptr::NonNull;

use trace_recorder::{CreateError, Start, sys};

static TASK: u8 = 0;

fn id(task: &'static u8) -> NonZeroUsize {
    NonNull::from(task).addr()
}

#[test]
fn test_runnable_created_before_enable_is_in_entry_table() {
    let recorder = common::init();
    let task = recorder.register_task(id(&TASK), "task", 3).unwrap();
    task.switch_in();
    recorder.runnable("step").unwrap();

    let _recorder = recorder.enable(Start::Now);

    let trace = stream::trace();
    let step = trace.entry("step");
    assert_ne!(step.options & sys::TRC_ENTRY_OPTION_RUNNABLE, 0);
    assert_eq!(step.states[0], id(&TASK).get() as u64);
}

#[test]
fn test_runnable_created_after_enable_records_name() {
    let recorder = common::init().enable(Start::Now);

    recorder.runnable("step").unwrap();

    let trace = stream::trace();
    let [register] = trace.events(&[sys::PSF_EVENT_RUNNABLE_REGISTER])[..] else {
        panic!("expected one register event");
    };
    assert_eq!(register.string(1), "step");
}

#[test]
fn test_runnable_start_and_stop_are_recorded() {
    let recorder = common::init();
    let step = recorder.runnable("step").unwrap();
    let _recorder = recorder.enable(Start::Now);

    drop(step.start());

    let trace = stream::trace();
    let codes = [sys::PSF_EVENT_RUNNABLE_START, sys::PSF_EVENT_RUNNABLE_STOP];
    let [start, stop] = trace.events(&codes)[..] else {
        panic!("expected a start and a stop");
    };
    assert_eq!(u32::from(start.code), sys::PSF_EVENT_RUNNABLE_START);
    assert_eq!(start.word(0), trace.entry("step").address);
    assert_eq!(u32::from(stop.code), sys::PSF_EVENT_RUNNABLE_STOP);
}

#[test]
fn test_runnable_started_before_enable_records_no_stop() {
    let recorder = common::init();
    let step = recorder.runnable("step").unwrap();
    let guard = step.start();

    let _recorder = recorder.enable(Start::Now);
    drop(guard);

    let trace = stream::trace();
    let codes = [sys::PSF_EVENT_RUNNABLE_START, sys::PSF_EVENT_RUNNABLE_STOP];
    assert!(trace.events(&codes).is_empty());
}

#[test]
fn test_runnable_beyond_full_entry_table_fails() {
    let recorder = common::init();
    common::fill_entry_table(&recorder);

    let step = recorder.runnable("step");

    assert_eq!(step.unwrap_err(), CreateError::EntryTableFull);
}
