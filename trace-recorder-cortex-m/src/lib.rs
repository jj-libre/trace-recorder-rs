//! [`trace-recorder`](https://docs.rs/trace-recorder) integration for Cortex-M.
//!
//! For ARMv7-M and later cores; on other targets, the crate is empty.
//!
//! ```ignore
//! use trace_recorder_cortex_m::Dwt;
//!
//! trace_recorder::timestamp_source!(Dwt);
//!
//! Dwt::enable(clocks.sysclk().raw())?;
//! ```

#![no_std]

#[cfg(all(cortex_m, target_has_atomic = "32"))]
mod dwt;

#[cfg(all(cortex_m, target_has_atomic = "32"))]
pub use dwt::{Dwt, DwtError};
