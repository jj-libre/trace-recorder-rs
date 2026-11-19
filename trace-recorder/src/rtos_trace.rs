//! A backend for [`rtos-trace`](rtos_trace), for RTOSes that report through it.
//!
//! ```ignore
//! use trace_recorder::rtos_trace::Adapter;
//!
//! rtos_trace::global_trace! { Adapter }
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

const CORES: usize = sys::TRC_CFG_CORE_COUNT as usize;
const TASKS: usize = sys::TRC_CFG_ENTRY_SLOTS as usize;

static STATE: Mutex<RefCell<Option<State>>> = Mutex::new(RefCell::new(None));

/// The `rtos-trace` backend. Install it with `rtos_trace::global_trace!`.
#[derive(Debug)]
pub struct Adapter;

/// Returns the first error the adapter ran into, if any, and clears it.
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
    /// The context that runs between tasks, per core.
    schedulers: [Task; CORES],
    /// The context that runs while no task is ready, per core.
    idles: [Task; CORES],
    /// The ISR all ISRs are recorded as.
    isr: sys::TraceISRHandle_t,
    /// Per core, the entered ISRs that didn't begin on the recorder because
    /// they nest too deeply.
    skipped_isrs: [usize; CORES],
    error: Option<&'static str>,
}

// SAFETY: The handles point into the recorder's entry table, which lives for
// the whole program, and are only used inside the critical section.
unsafe impl Send for State {}

/// Creates the adapter's tasks and ISR and enables the hooks. Called by
/// [`init`](crate::init) once the recorder is initialized.
pub(crate) fn initialize() -> Result<(), crate::Error> {
    let name = "IDLE";
    let mut schedulers = [const { None }; CORES];
    let mut idles = [const { None }; CORES];
    for (scheduler, idle) in schedulers.iter_mut().zip(&mut idles) {
        *scheduler = Some(create_task("scheduler", 0)?);
        *idle = Some(create_task(name, 0)?);
    }
    // SAFETY: The recorder is initialized and `name` is valid for reads of
    // `name.len()` bytes.
    crate::recorder::check(unsafe { sys::trc_rs_idle_register(name.as_ptr().cast(), name.len()) })?;
    let name = "ISR";
    let isr = crate::recorder::create(|handle| {
        // SAFETY: As above, and `handle` is valid for writes.
        unsafe { sys::trc_rs_isr_register(name.as_ptr().cast(), name.len(), 0, handle) }
    })?;

    let state = State {
        tasks: [const { None }; TASKS],
        schedulers: schedulers.map(|scheduler| scheduler.unwrap()),
        idles: idles.map(|idle| idle.unwrap()),
        isr,
        skipped_isrs: [0; CORES],
        error: None,
    };
    critical_section::with(|cs| STATE.replace(cs, Some(state)));
    Ok(())
}

fn create_task(name: &str, priority: u32) -> Result<Task, crate::Error> {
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

fn core() -> usize {
    // SAFETY: Only reads the current core.
    (unsafe { sys::trc_rs_current_core() }) as usize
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
            // SAFETY: The handle comes from `create_task`, and `name` is
            // valid for reads of `name.len()` bytes.
            Some(task) => unsafe {
                sys::trc_rs_task_set_info(task.0, name.as_ptr().cast(), name.len(), priority)
            },
            None => {
                self.task_or_new(id, name, priority);
            }
        }
    }

    fn fail(&mut self, error: &'static str) {
        self.error.get_or_insert(error);
    }
}

impl RtosTrace for Adapter {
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
            }
        });
    }

    fn task_exec_end() {
        with_state(|state| state.schedulers[core()].switch_in());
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
        with_state(|state| state.idles[core()].switch_in());
    }

    fn isr_enter() {
        with_state(|state| {
            // SAFETY: The handle comes from `trc_rs_isr_register`.
            if unsafe { sys::trc_rs_isr_begin(state.isr) } < 0 {
                state.skipped_isrs[core()] += 1;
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
        let core = core();
        let skipped = &mut state.skipped_isrs[core];
        match skipped.checked_sub(1) {
            Some(rest) => *skipped = rest,
            None => {
                // SAFETY: Ends nothing if no ISR began on this core.
                let to_scheduler =
                    unsafe { sys::trc_rs_isr_end(core as u32, u32::from(switch_pending)) };
                if to_scheduler != 0 {
                    state.schedulers[core].switch_in();
                }
            }
        }
    });
}
