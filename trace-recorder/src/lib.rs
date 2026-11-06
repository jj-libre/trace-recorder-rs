//! Safe Rust API for Percepio TraceRecorder.

#![no_std]

mod critical_section;
pub mod stream_port;
pub mod timestamp;

pub use trace_recorder_sys as sys;
