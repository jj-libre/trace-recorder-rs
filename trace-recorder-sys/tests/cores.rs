//! Shim functions and stream port writes on the last core, which is the only
//! one with a single core, and with more, one that code assuming core 0 misses.

mod common;

use std::ffi::c_void;
use std::ptr;
use std::sync::atomic::Ordering;

use trace_recorder_sys as sys;

static TASK: u8 = 0;

fn task_address() -> *mut c_void {
    ptr::from_ref(&TASK).cast_mut().cast()
}

#[track_caller]
fn assert_succeeds(result: sys::traceResult) {
    assert_eq!(result, sys::traceResult::from(sys::TRC_SUCCESS));
}

fn register_task() -> sys::TraceTaskHandle_t {
    let (name, mut task) = ("task", ptr::null_mut());
    // SAFETY: The recorder is initialized, `name` is valid for `name.len()`
    // bytes, and `task` is valid for writes.
    assert_succeeds(unsafe {
        sys::trc_rs_task_register(
            task_address(),
            name.as_ptr().cast(),
            name.len(),
            1,
            &raw mut task,
        )
    });
    task
}

fn enter_isr() {
    let (name, mut isr) = ("isr", ptr::null_mut());
    // SAFETY: The recorder is initialized, `name` is valid for `name.len()`
    // bytes, `isr` is valid for writes, and the registered ISR is valid.
    unsafe {
        assert_succeeds(sys::trc_rs_isr_register(
            name.as_ptr().cast(),
            name.len(),
            1,
            &raw mut isr,
        ));
        assert_succeeds(sys::trc_rs_isr_begin(isr));
    }
}

#[test]
fn test_writes_have_the_writing_core_as_channel() {
    common::init();
    common::enable();

    // SAFETY: The recorder is enabled.
    assert_succeeds(unsafe { sys::trc_rs_task_instance_finished_now() });

    assert_eq!(common::last_channel(), common::LAST_CORE);
}

#[test]
fn test_write_channel_is_kept_only_with_multistream() {
    let data = [0_u8; 4];
    let mut written = 0;

    // SAFETY: `data` is valid for reads of its length, and `written` for writes.
    assert_succeeds(unsafe {
        sys::xTraceStreamPortWriteData(
            data.as_ptr().cast_mut().cast(),
            data.len() as u32,
            1,
            &raw mut written,
        )
    });

    assert_eq!(common::last_channel(), sys::TRC_RS_STREAM_PORT_MULTISTREAM);
}

#[test]
fn test_isr_end_reports_pending_switch() {
    common::init();
    enter_isr();

    // SAFETY: The recorder is initialized.
    let to_scheduler = unsafe { sys::trc_rs_isr_end(1) };

    assert_eq!(to_scheduler, 1);
}

#[test]
fn test_task_instance_does_not_finish_inside_isr() {
    common::init();
    common::enable();
    let task = register_task();
    // SAFETY: The recorder is initialized.
    assert_succeeds(unsafe { sys::trc_rs_task_set_current(task_address()) });
    enter_isr();

    // SAFETY: The task handle is valid.
    unsafe { sys::trc_rs_task_instance_finished(task) };

    assert_eq!(common::last_event_code(), sys::PSF_EVENT_ISR_BEGIN);
}

#[test]
fn test_unregistering_on_first_core_clears_task_on_last_core() {
    common::init();
    let task = register_task();
    // SAFETY: The recorder is initialized, and the core exists.
    assert_succeeds(unsafe {
        sys::trc_rs_task_set_current_on_core(common::LAST_CORE, task_address())
    });
    common::CORE.store(0, Ordering::Relaxed);

    // SAFETY: The task handle is valid.
    unsafe { sys::trc_rs_task_unregister(task) };

    // SAFETY: The recorder is initialized, and the core exists.
    let current = unsafe { sys::trc_rs_task_get_current_on_core_return(common::LAST_CORE) };
    assert_ne!(current, task_address());
}
