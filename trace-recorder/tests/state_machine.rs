//! State machines and their states.

mod common;
mod psf;
mod stream;

use trace_recorder::{Start, sys};

#[test]
fn test_state_belongs_to_its_machine() {
    let recorder = common::init();
    let motor = recorder.state_machine("motor").unwrap();
    motor.state("idle").unwrap();
    let _recorder = recorder.enable(Start::Now);

    let trace = stream::trace();
    let motor = trace.entry("motor").unwrap();
    assert_ne!(motor.options & sys::TRC_ENTRY_OPTION_STATE_MACHINE, 0);
    let idle = trace.entry("idle").unwrap();
    assert_ne!(idle.options & sys::TRC_ENTRY_OPTION_STATE_MACHINE_STATE, 0);
    assert_eq!(idle.states[0], motor.address);
}

#[test]
fn test_machine_starts_without_state() {
    let recorder = common::init();
    let motor = recorder.state_machine("motor").unwrap();
    motor.state("idle").unwrap();

    let _recorder = recorder.enable(Start::Now);

    assert_eq!(stream::trace().entry("motor").unwrap().states[0], 0);
}

#[test]
fn test_enter_records_state_change() {
    let recorder = common::init();
    let motor = recorder.state_machine("motor").unwrap();
    let running = motor.state("running").unwrap();
    let _recorder = recorder.enable(Start::Now);

    running.enter();

    let trace = stream::trace();
    let [change] = trace
        .exactly(&[sys::PSF_EVENT_STATEMACHINE_STATECHANGE])
        .unwrap();
    assert_eq!(change.word(0), trace.entry("motor").unwrap().address);
    assert_eq!(change.word(1), trace.entry("running").unwrap().address);
}

#[test]
fn test_state_entered_before_tracing_is_current_when_it_starts() {
    let recorder = common::init();
    let motor = recorder.state_machine("motor").unwrap();
    let running = motor.state("running").unwrap();

    running.enter();
    let _recorder = recorder.enable(Start::Now);

    let trace = stream::trace();
    assert_eq!(
        trace.entry("motor").unwrap().states[0],
        trace.entry("running").unwrap().address
    );
}
