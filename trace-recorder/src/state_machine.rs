//! State machines, shown in Tracealyzer with their states over time.

use crate::{CreateError, Recorder, sys};

impl<S> Recorder<S> {
    /// Creates a state machine, which has no state until one is entered.
    ///
    /// Each state machine uses one slot of the recorder's entry table. The
    /// name ends at its first NUL byte, if any, and long names are truncated.
    ///
    /// Does nothing if the recorder is disabled.
    ///
    /// # Errors
    ///
    /// [`CreateError::EntryTableFull`] if the entry table is full.
    pub fn state_machine(&self, name: &str) -> Result<StateMachine, CreateError> {
        crate::recorder::create(|handle| {
            // SAFETY: The recorder is initialized, `name` is valid for reads of
            // `name.len()` bytes, and `handle` is valid for writes.
            unsafe { sys::trc_rs_state_machine_create(name.as_ptr().cast(), name.len(), handle) }
        })
        .map(StateMachine)
    }
}

/// A state machine, returned by [`Recorder::state_machine`].
///
/// ```ignore
/// let motor = recorder.state_machine("motor")?;
/// let idle = motor.state("idle")?;
/// let running = motor.state("running")?;
///
/// running.enter();
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct StateMachine(sys::TraceStateMachineHandle_t);

// SAFETY: The handle is null or points into the recorder's entry table, which
// lives for the whole program. It is only passed to the shim's state machine
// functions, which run inside the recorder's critical section.
unsafe impl Send for StateMachine {}
// SAFETY: See `Send`.
unsafe impl Sync for StateMachine {}

impl StateMachine {
    /// Creates a state of this state machine.
    ///
    /// Each state uses one slot of the recorder's entry table. The name ends
    /// at its first NUL byte, if any, and long names are truncated.
    ///
    /// Does nothing if the recorder is disabled.
    ///
    /// # Errors
    ///
    /// [`CreateError::EntryTableFull`] if the entry table is full.
    pub fn state(&self, name: &str) -> Result<State, CreateError> {
        crate::recorder::create(|handle| {
            // SAFETY: The recorder is initialized, because the handle comes
            // from `Recorder::state_machine`. `name` is valid for reads of
            // `name.len()` bytes, and `handle` is valid for writes.
            unsafe {
                sys::trc_rs_state_machine_state_create(
                    self.0,
                    name.as_ptr().cast(),
                    name.len(),
                    handle,
                )
            }
        })
        .map(|state| State {
            machine: self.0,
            state,
        })
    }
}

/// A state of a state machine, returned by [`StateMachine::state`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct State {
    machine: sys::TraceStateMachineHandle_t,
    state: sys::TraceStateMachineStateHandle_t,
}

// SAFETY: Both handles are as in `StateMachine`.
unsafe impl Send for State {}
// SAFETY: See `Send`.
unsafe impl Sync for State {}

impl State {
    /// Makes this the current state of its state machine and records the
    /// change.
    ///
    /// Can be called from interrupt handlers. The state changes even while
    /// tracing isn't running, so a state entered before tracing starts shows
    /// as the current one then; only the event is dropped, also if there's no
    /// room for it.
    pub fn enter(&self) {
        // SAFETY: Both handles come from `StateMachine::state`.
        unsafe { sys::trc_rs_state_machine_set_state(self.machine, self.state) }
    }
}
