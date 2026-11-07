//! Safe Rust API for Percepio TraceRecorder.

#![no_std]

mod critical_section;
mod recorder;
pub mod stream_port;
pub mod timestamp;
mod user_event;

pub use recorder::{Error, Recorder, Start, init};
pub use user_event::Channel;

pub use trace_recorder_sys as sys;
