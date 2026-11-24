//! Safe Rust API for Percepio TraceRecorder.

#![no_std]

pub mod counter;
mod critical_section;
pub mod extension;
pub mod heap;
pub mod interval;
pub mod isr;
mod recorder;
#[cfg(feature = "rtos-trace")]
pub mod rtos_trace;
pub mod runnable;
pub mod state_machine;
pub mod stream_port;
pub mod task;
pub mod timestamp;
pub mod user_event;

pub use recorder::{CreateError, Enabled, InitError, Initialized, Recorder, Start, init};

pub use trace_recorder_sys as sys;
