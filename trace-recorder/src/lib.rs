//! Safe Rust API for Percepio TraceRecorder.
//!
//! # Configuration
//!
//! TraceRecorder is configured with a C header; see [`sys`]. This crate needs
//! static recorder allocation and `TRC_CFG_RECORDER_DATA_INIT` 1, the
//! defaults, and doesn't build otherwise. `TRC_CFG_RECORDER_DATA_ATTRIBUTE`
//! places the recorder data in a section of its own, which must be zeroed
//! before [`init`], like `.bss`.

#![no_std]

pub mod counter;
mod critical_section;
pub mod extension;
pub mod heap;
pub mod interval;
pub mod isr;
pub mod recorder;
pub mod runnable;
pub mod state_machine;
pub mod stream_port;
pub mod task;
pub mod timestamp;
pub mod trace;
pub mod user_event;

pub use recorder::{CreateError, Enabled, InitError, Initialized, Recorder, Start, init};

pub use trace_recorder_sys as sys;
