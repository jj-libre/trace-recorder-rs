//! ISR registration and nesting.

mod common;
mod psf;
mod stream;

use std::iter;

use psf::Scheduling::{Activate, IsrBegin, IsrResume};
use trace_recorder::isr::{Isr, IsrGuard};
use trace_recorder::{Recorder, Start, sys};

static TIMER: Isr = Isr::new("timer", 2);
static UART: Isr = Isr::new("uart", 5);

#[test]
fn test_isr_registered_before_enable_is_in_entry_table() {
    let recorder = common::init();
    recorder.register_isr(&TIMER).unwrap();

    let _recorder = recorder.enable(Start::Now);

    let priority = stream::trace().entry("timer").unwrap().states[0];
    assert_eq!(priority, 2);
}

#[test]
fn test_isr_registered_after_enable_is_defined() {
    let recorder = common::init().enable(Start::Now);
    let uart = Isr::new("uart", 5);

    recorder.register_isr(&uart).unwrap();

    let trace = stream::trace();
    let [definition] = trace.exactly(&[sys::PSF_EVENT_DEFINE_ISR]).unwrap();
    assert_eq!(definition.word(1), 5);
    assert_eq!(definition.string(2), "uart");
}

#[test]
fn test_isr_registered_after_enable_is_recorded() {
    let recorder = common::init().enable(Start::Now);
    recorder.register_isr(&UART).unwrap();

    drop(UART.enter());

    let trace = stream::trace();
    let scheduling = trace.scheduling();
    assert_eq!(scheduling, [IsrBegin("uart"), Activate("main")]);
}

#[test]
fn test_registering_same_isr_twice_emits_no_second_definition() {
    let recorder = common::init();
    recorder.register_isr(&TIMER).unwrap();
    let recorder = recorder.enable(Start::Now);

    recorder.register_isr(&TIMER).unwrap();

    let trace = stream::trace();
    assert!(trace.events(&[sys::PSF_EVENT_DEFINE_ISR]).is_empty());
}

#[test]
fn test_unregistered_isr_records_nothing() {
    let _recorder = common::init().enable(Start::Now);
    let written = stream::written();

    drop(TIMER.enter());

    assert_eq!(stream::written(), written);
}

#[test]
fn test_nested_isr_resumes_outer_isr_then_task() {
    let recorder = common::init();
    recorder.register_isr(&TIMER).unwrap();
    recorder.register_isr(&UART).unwrap();
    let _recorder = recorder.enable(Start::Now);

    {
        let _timer = TIMER.enter();
        let _uart = UART.enter();
    }

    let trace = stream::trace();
    let scheduling = trace.scheduling();
    let nested = [
        IsrBegin("timer"),
        IsrBegin("uart"),
        IsrResume("timer"),
        Activate("main"),
    ];
    assert_eq!(scheduling, nested);
}

const MAX_NESTING: usize = sys::TRC_CFG_MAX_ISR_NESTING as usize;

fn start_with(isr: &Isr) -> Recorder {
    let recorder = common::init();
    recorder.register_isr(isr).unwrap();
    recorder.enable(Start::Now)
}

fn enter_nested(isr: &Isr, count: usize) -> Vec<IsrGuard> {
    iter::repeat_with(|| isr.enter()).take(count).collect()
}

#[test]
fn test_isr_beyond_nesting_limit_is_reported() {
    let mut recorder = start_with(&TIMER);

    let _guards = enter_nested(&TIMER, MAX_NESTING + 1);

    assert_eq!(recorder.take_error(), Some("Exceeded ISR nesting"));
}

#[test]
fn test_taken_error_is_cleared() {
    let mut recorder = start_with(&TIMER);
    let _guards = enter_nested(&TIMER, MAX_NESTING + 1);
    recorder.take_error();

    assert_eq!(recorder.take_error(), None);
}

#[test]
fn test_isr_beyond_nesting_limit_is_not_begun() {
    let _recorder = start_with(&TIMER);

    let _guards = enter_nested(&TIMER, MAX_NESTING + 1);

    assert_eq!(
        stream::trace().scheduling(),
        [IsrBegin("timer"); MAX_NESTING]
    );
}

#[test]
fn test_ending_isrs_beyond_nesting_limit_leaves_none_open() {
    let mut recorder = start_with(&TIMER);
    let guards = enter_nested(&TIMER, MAX_NESTING + 1);

    drop(guards);

    stream::restart(&mut recorder);
    drop(TIMER.enter());
    let trace = stream::trace();
    assert_eq!(trace.scheduling(), [IsrBegin("timer"), Activate("main")]);
}
