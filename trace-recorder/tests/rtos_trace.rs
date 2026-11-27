//! The `rtos-trace` hooks.

mod common;
mod psf;
mod stream;

use psf::Scheduling::{Activate, IsrBegin, IsrResume, Ready};
use rtos_trace::{TaskInfo, trace};
use trace_recorder::trace::rtos_trace::RtosTraceAdapter;
use trace_recorder::{Recorder, Start, sys};

rtos_trace::global_trace! { RtosTraceAdapter }

const TASK: u32 = 1;
const TASK_NAME_FROM_ID: &str = "task 0x00000001";

fn start() -> Recorder {
    common::init().enable(Start::Now)
}

#[test]
fn test_task_hooks_before_init_are_ignored() {
    trace::task_new(TASK);
    trace::task_exec_begin(TASK);

    let _recorder = start();

    assert!(stream::trace().scheduling().is_empty());
}

#[test]
fn test_isr_entered_before_init_is_not_ended_after_it() {
    trace::isr_enter();
    let _recorder = start();

    trace::isr_exit();

    assert!(stream::trace().scheduling().is_empty());
}

#[test]
fn test_hooks_before_init_report_no_error() {
    trace::task_new(TASK);
    trace::isr_enter();

    let _recorder = start();

    assert_eq!(trace_recorder::trace::rtos_trace::take_error(), None);
}

#[test]
fn test_new_task_is_created_without_running() {
    let _recorder = start();

    trace::task_new(TASK);

    let trace = stream::trace();
    assert_eq!(trace.events(&[sys::PSF_EVENT_TASK_CREATE]).len(), 1);
    assert!(trace.scheduling().is_empty());
}

#[test]
fn test_new_task_is_named_by_its_id() {
    let _recorder = start();

    trace::task_new(TASK);

    let trace = stream::trace();
    let [create] = trace.exactly(&[sys::PSF_EVENT_TASK_CREATE]).unwrap();
    let [name] = trace.exactly(&[sys::PSF_EVENT_OBJ_NAME]).unwrap();
    assert_eq!(name.word(0), create.word(0));
    assert_eq!(name.string(1), TASK_NAME_FROM_ID);
}

#[test]
fn test_task_is_named_by_its_info() {
    let _recorder = start();
    trace::task_new(TASK);
    let info = TaskInfo {
        name: "app",
        priority: 1,
        stack_base: 0,
        stack_size: 0,
    };

    trace::task_send_info(TASK, info);
    trace::task_exec_begin(TASK);

    assert_eq!(stream::trace().scheduling(), [Activate("app")]);
}

#[test]
fn test_stackless_task_is_named_on_creation() {
    let _recorder = start();

    trace::task_new_stackless(TASK, "worker", 2);
    trace::task_exec_begin(TASK);

    assert_eq!(stream::trace().scheduling(), [Activate("worker")]);
}

#[test]
fn test_unknown_task_is_named_by_its_id() {
    let _recorder = start();

    trace::task_exec_begin(0x1234_abcd);

    assert_eq!(stream::trace().scheduling(), [Activate("task 0x1234abcd")]);
}

#[test]
fn test_ready_hook_records_task_ready() {
    let _recorder = start();
    trace::task_new_stackless(TASK, "worker", 2);

    trace::task_ready_begin(TASK);

    assert_eq!(stream::trace().scheduling(), [Ready("worker")]);
}

#[test]
fn test_task_exit_readies_and_switches_to_scheduler() {
    let _recorder = start();

    trace::task_exec_begin(TASK);
    trace::task_exec_end();

    let trace = stream::trace();
    let scheduling = trace.scheduling();
    let exit = [
        Activate(TASK_NAME_FROM_ID),
        Ready("scheduler"),
        Activate("scheduler"),
    ];
    assert_eq!(scheduling, exit);
}

#[test]
fn test_isr_exit_to_scheduler_readies_and_switches_to_scheduler() {
    let _recorder = start();

    trace::isr_enter();
    trace::isr_exit_to_scheduler();

    let trace = stream::trace();
    let scheduling = trace.scheduling();
    let exit = [IsrBegin("ISR"), Ready("scheduler"), Activate("scheduler")];
    assert_eq!(scheduling, exit);
}

#[test]
fn test_running_scheduler_is_not_readied_again() {
    let _recorder = start();

    trace::isr_enter();
    trace::isr_exit_to_scheduler();
    trace::task_exec_end();

    let trace = stream::trace();
    let scheduling = trace.scheduling();
    let exit = [IsrBegin("ISR"), Ready("scheduler"), Activate("scheduler")];
    assert_eq!(scheduling, exit);
}

#[test]
fn test_scheduler_is_readied_again_after_task() {
    let _recorder = start();

    trace::task_exec_end();
    trace::task_exec_begin(TASK);
    trace::task_exec_end();

    let trace = stream::trace();
    let scheduling = trace.scheduling();
    let runs = [
        Ready("scheduler"),
        Activate("scheduler"),
        Activate(TASK_NAME_FROM_ID),
        Ready("scheduler"),
        Activate("scheduler"),
    ];
    assert_eq!(scheduling, runs);
}

#[test]
fn test_scheduler_is_readied_again_after_idle() {
    let _recorder = start();

    trace::task_exec_end();
    trace::system_idle();
    trace::task_exec_end();

    let trace = stream::trace();
    let scheduling = trace.scheduling();
    let runs = [
        Ready("scheduler"),
        Activate("scheduler"),
        Activate("IDLE"),
        Ready("scheduler"),
        Activate("scheduler"),
    ];
    assert_eq!(scheduling, runs);
}

#[test]
fn test_system_idle_switches_to_idle_task() {
    let _recorder = start();

    trace::system_idle();

    assert_eq!(stream::trace().scheduling(), [Activate("IDLE")]);
}

#[test]
fn test_idle_task_is_marked_as_idle() {
    let _recorder = start();

    let trace = stream::trace();

    let marks_idle = |entry: &psf::Entry| {
        entry.symbol == "IDLE" && entry.options & sys::TRC_ENTRY_OPTION_IDLE_NAME != 0
    };
    assert!(trace.entries.iter().any(marks_idle));
}

#[test]
fn test_terminated_task_is_deleted() {
    let _recorder = start();
    trace::task_new_stackless(TASK, "worker", 2);

    trace::task_terminate(TASK);

    let trace = stream::trace();
    let [create] = trace.exactly(&[sys::PSF_EVENT_TASK_CREATE]).unwrap();
    let [delete] = trace.exactly(&[sys::PSF_EVENT_TASK_DELETE]).unwrap();
    assert_eq!(delete.word(0), create.word(0));
}

#[test]
fn test_nested_isrs_resume_outer_isr_then_task() {
    let _recorder = start();

    trace::isr_enter();
    trace::isr_enter();
    trace::isr_exit();
    trace::isr_exit();

    let nested = [
        IsrBegin("ISR"),
        IsrBegin("ISR"),
        IsrResume("ISR"),
        Activate("main"),
    ];
    assert_eq!(stream::trace().scheduling(), nested);
}

#[test]
fn test_nested_isrs_share_one_entry() {
    let _recorder = start();

    trace::isr_enter();
    trace::isr_enter();

    let trace = stream::trace();
    let isrs = trace.entries.iter().filter(|entry| entry.symbol == "ISR");
    assert_eq!(isrs.count(), 1);
}

fn fill_entry_table() {
    (0..sys::TRC_ENTRY_TABLE_SLOTS).for_each(trace::task_new);
}

const BEYOND_TABLE: u32 = sys::TRC_ENTRY_TABLE_SLOTS;

#[test]
fn test_task_beyond_full_entry_table_reports_error() {
    let _recorder = start();

    fill_entry_table();

    let error = trace_recorder::trace::rtos_trace::take_error();
    assert_eq!(error, Some("Registering an rtos-trace task failed"));
}

#[test]
fn test_taken_error_is_cleared() {
    let _recorder = start();
    fill_entry_table();
    let _ = trace_recorder::trace::rtos_trace::take_error();

    let error = trace_recorder::trace::rtos_trace::take_error();

    assert_eq!(error, None);
}

#[test]
fn test_ready_hook_of_task_beyond_full_entry_table_is_ignored() {
    let _recorder = start();
    fill_entry_table();

    trace::task_ready_begin(BEYOND_TABLE);

    assert!(stream::trace().scheduling().is_empty());
}

#[test]
fn test_exec_hook_of_task_beyond_full_entry_table_is_ignored() {
    let _recorder = start();
    fill_entry_table();

    trace::task_exec_begin(BEYOND_TABLE);

    assert!(stream::trace().scheduling().is_empty());
}

#[test]
fn test_terminate_hook_of_task_beyond_full_entry_table_is_ignored() {
    let _recorder = start();
    fill_entry_table();

    trace::task_terminate(BEYOND_TABLE);

    let trace = stream::trace();
    assert!(trace.events(&[sys::PSF_EVENT_TASK_DELETE]).is_empty());
}

fn assert_records_nothing(hook: impl FnOnce()) {
    let _recorder = start();
    let written = stream::written();

    hook();

    assert_eq!(stream::written(), written);
}

#[test]
fn test_start_hook_records_nothing() {
    assert_records_nothing(trace::start);
}

#[test]
fn test_ready_end_hook_records_nothing() {
    assert_records_nothing(|| trace::task_ready_end(TASK));
}

#[test]
fn test_name_marker_hook_records_nothing() {
    assert_records_nothing(|| trace::name_marker(1, "marker"));
}

#[test]
fn test_marker_hook_records_nothing() {
    assert_records_nothing(|| trace::marker(1));
}

#[test]
fn test_marker_begin_hook_records_nothing() {
    assert_records_nothing(|| trace::marker_begin(1));
}

#[test]
fn test_marker_end_hook_records_nothing() {
    assert_records_nothing(|| trace::marker_end(1));
}

#[test]
fn test_stop_hook_does_not_stop_tracing() {
    let _recorder = start();

    trace::stop();
    trace::system_idle();

    assert_eq!(stream::trace().scheduling(), [Activate("IDLE")]);
}

const MAX_NESTING: usize = sys::TRC_CFG_MAX_ISR_NESTING as usize;

#[test]
fn test_exit_of_isr_beyond_nesting_limit_ends_nothing() {
    let mut recorder = start();
    common::repeat(MAX_NESTING + 1, trace::isr_enter);

    trace::isr_exit();

    stream::restart(&mut recorder);
    trace::isr_enter();
    assert!(stream::trace().scheduling().is_empty());
}

#[test]
fn test_exits_after_nesting_overflow_end_all_isrs() {
    let mut recorder = start();
    common::repeat(MAX_NESTING + 1, trace::isr_enter);

    common::repeat(MAX_NESTING + 1, trace::isr_exit);

    stream::restart(&mut recorder);
    trace::isr_enter();
    trace::isr_exit();
    let trace = stream::trace();
    assert_eq!(trace.scheduling(), [IsrBegin("ISR"), Activate("main")]);
}

#[test]
fn test_unbalanced_isr_exit_is_ignored() {
    let _recorder = start();

    trace::isr_exit();
    trace::isr_enter();
    trace::isr_enter();
    trace::isr_exit();

    let trace = stream::trace();
    let scheduling = trace.scheduling();
    let nested = [IsrBegin("ISR"), IsrBegin("ISR"), IsrResume("ISR")];
    assert_eq!(scheduling, nested, "the extra exit unbalanced the nesting");
}
