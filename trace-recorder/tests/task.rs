//! Task registration and switches.

mod common;
mod psf;
mod stream;

use std::num::NonZeroUsize;
use std::ptr::NonNull;

use psf::Scheduling::{Activate, Ready};
use trace_recorder::task::TaskError;
use trace_recorder::{Start, sys};

const NO_TASK_ID: usize = 2;

static SENSOR: u8 = 0;
static LOGGER: u8 = 0;

fn id(task: &'static u8) -> NonZeroUsize {
    NonNull::from(task).addr()
}

fn address(task: &'static u8) -> u64 {
    id(task).get() as u64
}

#[test]
fn test_task_registered_before_enable_is_in_entry_table() {
    let mut recorder = common::init();
    recorder.register_task(id(&SENSOR), "sensor", 3).unwrap();

    recorder.enable(Start::Now).unwrap();

    let trace = stream::trace();
    let sensor = trace.entry("sensor");
    assert_eq!(sensor.address, address(&SENSOR));
    assert_eq!(sensor.states[0], 3);
}

#[test]
fn test_task_registered_after_enable_is_created() {
    let mut recorder = common::init();
    recorder.enable(Start::Now).unwrap();

    recorder.register_task(id(&LOGGER), "logger", 4).unwrap();

    let trace = stream::trace();
    let codes = [sys::PSF_EVENT_OBJ_NAME, sys::PSF_EVENT_TASK_CREATE];
    let [name, create] = trace.events(&codes)[..] else {
        panic!("expected a name and a create event");
    };
    assert_eq!(name.word(0), address(&LOGGER));
    assert_eq!(name.string(1), "logger");
    assert_eq!(create.word(0), address(&LOGGER));
    assert_eq!(create.word(1), 4);
}

#[test]
fn test_registering_task_with_duplicate_id_fails() {
    let recorder = common::init();
    recorder.register_task(id(&SENSOR), "sensor", 3).unwrap();

    let duplicate = recorder.register_task(id(&SENSOR), "again", 1);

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

    let sensor = recorder.register_task(id(&SENSOR), "sensor", 3);

    assert_eq!(sensor.unwrap_err(), TaskError::EntryTableFull);
}

#[test]
fn test_ready_and_switches_are_recorded_in_order() {
    let mut recorder = common::init();
    let sensor = recorder.register_task(id(&SENSOR), "sensor", 3).unwrap();
    let logger = recorder.register_task(id(&LOGGER), "logger", 4).unwrap();
    recorder.enable(Start::Now).unwrap();

    sensor.ready();
    sensor.switch_in();
    logger.switch_in();

    let trace = stream::trace();
    let scheduling = trace.scheduling();
    assert_eq!(
        scheduling,
        [Ready("sensor"), Activate("sensor"), Activate("logger")]
    );
}

#[test]
fn test_switch_records_task_priority() {
    let mut recorder = common::init();
    let sensor = recorder.register_task(id(&SENSOR), "sensor", 3).unwrap();
    recorder.enable(Start::Now).unwrap();

    sensor.switch_in();

    let trace = stream::trace();
    let [switch] = trace.events(&[sys::PSF_EVENT_TASK_ACTIVATE])[..] else {
        panic!("expected one switch");
    };
    assert_eq!(switch.word(1), 3);
}

#[test]
fn test_unregistering_task_emits_delete_and_allows_reregistration() {
    let mut recorder = common::init();
    recorder.enable(Start::Now).unwrap();

    let logger = recorder.register_task(id(&LOGGER), "logger", 4).unwrap();
    logger.switch_in();
    logger.unregister();
    let logger = recorder.register_task(id(&LOGGER), "logger", 4).unwrap();
    logger.switch_in();

    let trace = stream::trace();
    let codes = [sys::PSF_EVENT_TASK_CREATE, sys::PSF_EVENT_TASK_DELETE];
    let lifecycle: Vec<_> = trace
        .events(&codes)
        .iter()
        .map(|event| (u32::from(event.code), event.word(0)))
        .collect();
    let logger = address(&LOGGER);
    let expected = [
        (sys::PSF_EVENT_TASK_CREATE, logger),
        (sys::PSF_EVENT_TASK_DELETE, logger),
        (sys::PSF_EVENT_TASK_CREATE, logger),
    ];
    assert_eq!(lifecycle, expected);
    let scheduling = trace.scheduling();
    assert_eq!(scheduling, [Activate("logger"), Activate("logger")]);
}
