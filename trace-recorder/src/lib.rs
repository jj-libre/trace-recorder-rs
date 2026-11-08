//! Safe Rust API for Percepio TraceRecorder.

#![no_std]

mod counter;
mod critical_section;
mod isr;
mod recorder;
pub mod stream_port;
pub mod timestamp;
mod user_event;

pub use counter::Counter;
pub use isr::{Isr, IsrGuard};
pub use recorder::{Error, Recorder, Start, init};
pub use user_event::Channel;

pub use trace_recorder_sys as sys;
