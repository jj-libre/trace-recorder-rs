//! Task registration and switches.

mod common;
mod psf;
mod stream;

use std::num::NonZeroUsize;
use std::ptr::NonNull;

use psf::Scheduling::{Activate, Ready};
use trace_recorder::isr::Isr;
use trace_recorder::task::TaskError;
use trace_recorder::{Start, sys};

const NO_TASK_ID: usize = 2;

static WORKER: u8 = 0;
static HELPER: u8 = 0;
static TIMER: Isr = Isr::new("timer", 2);

fn id(task: &'static u8) -> NonZeroUsize {
    NonNull::from(task).addr()
}

fn address(task: &'static u8) -> u64 {
    id(task).get() as u64
}

#[test]
fn test_task_registered_before_enable_is_in_entry_table() {
    let recorder = common::init();
    recorder.register_task(id(&WORKER), "worker", 3).unwrap();

    let _recorder = recorder.enable(Start::Now);

    let trace = stream::trace();
    let worker = trace.entry("worker");
    assert_eq!(worker.address, address(&WORKER));
    assert_eq!(worker.states[0], 3);
}

#[test]
fn test_task_registered_after_enable_is_created() {
    let recorder = common::init().enable(Start::Now);

    recorder.register_task(id(&HELPER), "helper", 4).unwrap();

    let trace = stream::trace();
    let codes = [sys::PSF_EVENT_OBJ_NAME, sys::PSF_EVENT_TASK_CREATE];
    let [name, create] = trace.events(&codes)[..] else {
        panic!("expected a name and a create event");
    };
    assert_eq!(name.word(0), address(&HELPER));
    assert_eq!(name.string(1), "helper");
    assert_eq!(create.word(0), address(&HELPER));
    assert_eq!(create.word(1), 4);
}

#[test]
fn test_registering_task_with_duplicate_id_fails() {
    let recorder = common::init();
    recorder.register_task(id(&WORKER), "worker", 3).unwrap();

    let duplicate = recorder.register_task(id(&WORKER), "again", 1);

    assert_eq!(duplicate.unwrap_err(), TaskError::IdUnavailable);
}

#[test]
fn test_registering_task_with_reserved_id_fails() {
    let recorder = common::init();

    let reserved = recorder.register_task(NonZeroUsize::new(NO_TASK_ID).unwrap(), "none", 1);

    assert_eq!(reserved.unwrap_err(), TaskError::IdUnavailable);
}

#[test]
fn test_registering_task_beyond_full_entry_table_fails() {
    let recorder = common::init();
    common::fill_entry_table(&recorder);

    let worker = recorder.register_task(id(&WORKER), "worker", 3);

    assert_eq!(worker.unwrap_err(), TaskError::EntryTableFull);
}

#[test]
fn test_ready_and_switches_are_recorded_in_order() {
    let recorder = common::init();
    let worker = recorder.register_task(id(&WORKER), "worker", 3).unwrap();
    let helper = recorder.register_task(id(&HELPER), "helper", 4).unwrap();
    let _recorder = recorder.enable(Start::Now);

    worker.ready();
    worker.switch_in();
    helper.switch_in();

    let trace = stream::trace();
    let scheduling = trace.scheduling();
    assert_eq!(
        scheduling,
        [Ready("worker"), Activate("worker"), Activate("helper")]
    );
}

#[test]
fn test_switch_records_task_priority() {
    let recorder = common::init();
    let worker = recorder.register_task(id(&WORKER), "worker", 3).unwrap();
    let _recorder = recorder.enable(Start::Now);

    worker.switch_in();

    let trace = stream::trace();
    let [switch] = trace.events(&[sys::PSF_EVENT_TASK_ACTIVATE])[..] else {
        panic!("expected one switch");
    };
    assert_eq!(switch.word(1), 3);
}

#[test]
fn test_task_renamed_before_enable_is_in_entry_table() {
    let recorder = common::init();
    let worker = recorder.register_task(id(&WORKER), "worker", 3).unwrap();
    worker.set_name("renamed");

    let _recorder = recorder.enable(Start::Now);

    let trace = stream::trace();
    assert_eq!(trace.entry("renamed").address, address(&WORKER));
}

#[test]
fn test_renaming_task_while_tracing_records_name() {
    let recorder = common::init();
    let worker = recorder.register_task(id(&WORKER), "worker", 3).unwrap();
    let _recorder = recorder.enable(Start::Now);

    worker.set_name("renamed");

    let trace = stream::trace();
    let [name] = trace.events(&[sys::PSF_EVENT_OBJ_NAME])[..] else {
        panic!("expected one name event");
    };
    assert_eq!(name.word(0), address(&WORKER));
    assert_eq!(name.string(1), "renamed");
}

#[test]
fn test_changing_priority_while_tracing_records_it() {
    let recorder = common::init();
    let worker = recorder.register_task(id(&WORKER), "worker", 3).unwrap();
    let _recorder = recorder.enable(Start::Now);

    worker.set_priority(5);

    let trace = stream::trace();
    let [priority] = trace.events(&[sys::PSF_EVENT_TASK_PRIORITY])[..] else {
        panic!("expected one priority event");
    };
    assert_eq!(priority.word(0), address(&WORKER));
    assert_eq!(priority.word(1), 5);
}

#[test]
fn test_switch_records_changed_priority() {
    let recorder = common::init();
    let worker = recorder.register_task(id(&WORKER), "worker", 3).unwrap();
    let _recorder = recorder.enable(Start::Now);

    worker.set_priority(5);
    worker.switch_in();

    let trace = stream::trace();
    let [switch] = trace.events(&[sys::PSF_EVENT_TASK_ACTIVATE])[..] else {
        panic!("expected one switch");
    };
    assert_eq!(switch.word(1), 5);
}

#[test]
fn test_finishing_instance_of_current_task_is_recorded() {
    let recorder = common::init();
    let worker = recorder.register_task(id(&WORKER), "worker", 3).unwrap();
    let _recorder = recorder.enable(Start::Now);

    worker.switch_in();
    worker.finish_instance();

    let trace = stream::trace();
    assert_eq!(trace.events(&[sys::PSF_EVENT_IFE_DIRECT]).len(), 1);
}

#[test]
fn test_finishing_instance_of_other_task_is_ignored() {
    let recorder = common::init();
    let worker = recorder.register_task(id(&WORKER), "worker", 3).unwrap();
    let helper = recorder.register_task(id(&HELPER), "helper", 4).unwrap();
    let _recorder = recorder.enable(Start::Now);

    worker.switch_in();
    helper.finish_instance();

    let trace = stream::trace();
    assert!(trace.events(&[sys::PSF_EVENT_IFE_DIRECT]).is_empty());
}

#[test]
fn test_finishing_instance_inside_isr_is_ignored() {
    let recorder = common::init();
    let worker = recorder.register_task(id(&WORKER), "worker", 3).unwrap();
    recorder.register_isr(&TIMER).unwrap();
    let _recorder = recorder.enable(Start::Now);
    worker.switch_in();

    let _isr = TIMER.enter();
    worker.finish_instance();

    let trace = stream::trace();
    assert!(trace.events(&[sys::PSF_EVENT_IFE_DIRECT]).is_empty());
}

#[test]
fn test_unregistering_task_emits_delete_and_allows_reregistration() {
    let recorder = common::init().enable(Start::Now);

    let helper = recorder.register_task(id(&HELPER), "helper", 4).unwrap();
    helper.switch_in();
    helper.unregister();
    let helper = recorder.register_task(id(&HELPER), "helper", 4).unwrap();
    helper.switch_in();

    let trace = stream::trace();
    let codes = [sys::PSF_EVENT_TASK_CREATE, sys::PSF_EVENT_TASK_DELETE];
    let lifecycle: Vec<_> = trace
        .events(&codes)
        .iter()
        .map(|event| (u32::from(event.code), event.word(0)))
        .collect();
    let helper = address(&HELPER);
    let expected = [
        (sys::PSF_EVENT_TASK_CREATE, helper),
        (sys::PSF_EVENT_TASK_DELETE, helper),
        (sys::PSF_EVENT_TASK_CREATE, helper),
    ];
    assert_eq!(lifecycle, expected);
    let scheduling = trace.scheduling();
    assert_eq!(scheduling, [Activate("helper"), Activate("helper")]);
}
