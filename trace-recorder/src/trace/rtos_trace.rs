//! A backend for [`rtos-trace`](rtos_trace), for RTOSes that report through it.
//!
//! ```ignore
//! use trace_recorder::trace::rtos_trace::RtosTraceAdapter;
//!
//! rtos_trace::global_trace! { RtosTraceAdapter }
//! ```
//!
//! The hooks take effect once [`init`](crate::init) succeeded; earlier ones are
//! dropped. Tasks are registered when the RTOS reports them, or when they're
//! first seen; each uses an entry slot.
//!
//! Not supported: starting and stopping tracing, which the
//! [`Recorder`](crate::Recorder) and the host control, telling ISRs apart
//! (they share one), executors or nested schedulers, the end of a ready state,
//! and markers.

use core::cell::RefCell;

use critical_section::Mutex;
use rtos_trace::{RtosTrace, TaskInfo};

use crate::sys;
use crate::task::Task;

const TASKS: usize = sys::TRC_CFG_ENTRY_SLOTS as usize;

static STATE: Mutex<RefCell<Option<State>>> = Mutex::new(RefCell::new(None));

/// The `rtos-trace` backend. Install it with `rtos_trace::global_trace!`.
#[derive(Debug)]
pub struct RtosTraceAdapter;

/// Returns the first error the adapter ran into, if any, and clears it.
#[must_use]
pub fn take_error() -> Option<&'static str> {
    critical_section::with(|cs| {
        STATE
            .borrow_ref_mut(cs)
            .as_mut()
            .and_then(|state| state.error.take())
    })
}

/// The adapter's state once the recorder is initialized.
struct State {
    /// RTOS task IDs and their tasks.
    tasks: [Option<(u32, Task)>; TASKS],
    /// The context that runs between tasks.
    scheduler: Task,
    /// Whether the scheduler is the context the recorder runs.
    in_scheduler: bool,
    /// The context that runs while no task is ready.
    idle: Task,
    /// The ISR all ISRs are recorded as.
    isr: sys::TraceISRHandle_t,
    /// The entered ISRs that didn't begin on the recorder because they nest
    /// too deeply.
    skipped_isrs: usize,
    error: Option<&'static str>,
}

// SAFETY: The handles point into the recorder's entry table, which lives for
// the whole program, and are only used inside the critical section.
unsafe impl Send for State {}

/// The scheduler and idle tasks, the idle task's name, and the ISR.
const ENTRIES: u32 = 4;

const _: () = assert!(
    sys::TRC_CFG_ENTRY_SLOTS >= ENTRIES,
    "the rtos-trace adapter needs 4 slots of the entry table"
);

const FITS: &str = "the adapter's entries fit the empty entry table";

/// Creates the adapter's tasks and ISR and enables the hooks. Called by
/// [`init`](crate::init) once the recorder is initialized.
pub(crate) fn initialize() {
    let scheduler = create_task("scheduler", 0).expect(FITS);
    let name = "IDLE";
    let idle = create_task(name, 0).expect(FITS);
    // SAFETY: The recorder is initialized and `name` is valid for reads of
    // `name.len()` bytes.
    let result = unsafe { sys::trc_rs_idle_register(name.as_ptr().cast(), name.len()) };
    assert!(crate::recorder::succeeded(result), "{FITS}");
    let name = "ISR";
    let isr = crate::recorder::create(|handle| {
        // SAFETY: As above, and `handle` is valid for writes.
        unsafe { sys::trc_rs_isr_register(name.as_ptr().cast(), name.len(), 0, handle) }
    })
    .expect(FITS);

    let state = State {
        tasks: [const { None }; TASKS],
        scheduler,
        in_scheduler: false,
        idle,
        isr,
        skipped_isrs: 0,
        error: None,
    };
    critical_section::with(|cs| STATE.replace(cs, Some(state)));
}

fn create_task(name: &str, priority: u32) -> Result<Task, crate::CreateError> {
    crate::recorder::create(|handle| {
        // SAFETY: The recorder is initialized, `name` is valid for reads of
        // `name.len()` bytes, and `handle` is valid for writes.
        unsafe { sys::trc_rs_task_create(name.as_ptr().cast(), name.len(), priority, handle) }
    })
    .map(Task)
}

/// Runs `f` with the state if the hooks are enabled.
fn with_state(f: impl FnOnce(&mut State)) {
    critical_section::with(|cs| {
        if let Some(state) = STATE.borrow_ref_mut(cs).as_mut() {
            f(state);
        }
    });
}

impl State {
    fn task(&self, id: u32) -> Option<&Task> {
        self.tasks
            .iter()
            .flatten()
            .find(|(task_id, _)| *task_id == id)
            .map(|(_, task)| task)
    }

    /// Returns the task with `id`, registering it as `name` if it's new.
    fn task_or_new(&mut self, id: u32, name: &str, priority: u32) -> Option<&Task> {
        if self.task(id).is_none() {
            // The recorder's entry table, which the adapter shares, fills up
            // before this one.
            let slot = self.tasks.iter_mut().find(|slot| slot.is_none());
            let registered = slot.is_some_and(|slot| match create_task(name, priority) {
                Ok(task) => {
                    *slot = Some((id, task));
                    true
                }
                Err(_) => false,
            });
            if !registered {
                self.fail("Registering an rtos-trace task failed");
                return None;
            }
        }
        self.task(id)
    }

    /// Returns the task with `id`, registering an unnamed one if it's new.
    fn seen(&mut self, id: u32) -> Option<&Task> {
        let mut name = *b"task 0x00000000";
        for (digit, shift) in name[7..].iter_mut().zip((0..8).rev()) {
            *digit = b"0123456789abcdef"[(id >> (shift * 4)) as usize & 0xf];
        }
        // The name is ASCII.
        let name = core::str::from_utf8(&name).unwrap_or("task");
        self.task_or_new(id, name, 0)
    }

    fn set_info(&mut self, id: u32, name: &str, priority: u32) {
        match self.task(id) {
            Some(task) => {
                task.set_name(name);
                task.set_priority(priority);
            }
            None => {
                self.task_or_new(id, name, priority);
            }
        }
    }

    /// Readies the scheduler before switching to it, so that each of its runs
    /// is a separate instance.
    fn switch_to_scheduler(&mut self) {
        if !self.in_scheduler {
            self.scheduler.ready();
            self.in_scheduler = true;
        }
        self.scheduler.switch_in();
    }

    fn fail(&mut self, error: &'static str) {
        self.error.get_or_insert(error);
    }
}

impl RtosTrace for RtosTraceAdapter {
    fn start() {}

    fn stop() {}

    fn task_new(id: u32) {
        with_state(|state| {
            state.seen(id);
        });
    }

    fn task_send_info(id: u32, info: TaskInfo) {
        with_state(|state| state.set_info(id, info.name, info.priority));
    }

    fn task_new_stackless(id: u32, name: &'static str, priority: u32) {
        with_state(|state| state.set_info(id, name, priority));
    }

    fn task_terminate(id: u32) {
        with_state(|state| {
            let slot = state
                .tasks
                .iter_mut()
                .find(|slot| matches!(slot, Some((task_id, _)) if *task_id == id));
            if let Some((_, task)) = slot.and_then(Option::take) {
                task.unregister();
            }
        });
    }

    fn task_exec_begin(id: u32) {
        with_state(|state| {
            if let Some(task) = state.seen(id) {
                task.switch_in();
                state.in_scheduler = false;
            }
        });
    }

    fn task_exec_end() {
        with_state(State::switch_to_scheduler);
    }

    fn task_ready_begin(id: u32) {
        with_state(|state| {
            if let Some(task) = state.seen(id) {
                task.ready();
            }
        });
    }

    fn task_ready_end(_id: u32) {}

    fn system_idle() {
        with_state(|state| {
            state.idle.switch_in();
            state.in_scheduler = false;
        });
    }

    fn isr_enter() {
        with_state(|state| {
            // SAFETY: The handle comes from `trc_rs_isr_register`.
            if !crate::recorder::succeeded(unsafe { sys::trc_rs_isr_begin(state.isr) }) {
                state.skipped_isrs += 1;
            }
        });
    }

    fn isr_exit() {
        exit_isr(false);
    }

    fn isr_exit_to_scheduler() {
        exit_isr(true);
    }

    fn name_marker(_id: u32, _name: &'static str) {}

    fn marker(_id: u32) {}

    fn marker_begin(_id: u32) {}

    fn marker_end(_id: u32) {}
}

fn exit_isr(switch_pending: bool) {
    with_state(|state| {
        if let Some(rest) = state.skipped_isrs.checked_sub(1) {
            state.skipped_isrs = rest;
        } else {
            // SAFETY: Ends nothing if no ISR began.
            let to_scheduler = unsafe { sys::trc_rs_isr_end(u32::from(switch_pending)) };
            if to_scheduler != 0 {
                state.switch_to_scheduler();
            }
        }
    });
}
