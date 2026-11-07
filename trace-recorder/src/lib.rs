//! Safe Rust API for Percepio TraceRecorder.

#![no_std]

mod critical_section;
mod recorder;
pub mod stream_port;
pub mod timestamp;

pub use recorder::{Error, Recorder, Start, init};

pub use trace_recorder_sys as sys;
