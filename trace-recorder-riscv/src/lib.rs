//! [`trace-recorder`](https://docs.rs/trace-recorder) integration for RISC-V:
//! `Mcycle`, a timestamp source on the `mcycle` cycle counter of cores in
//! machine mode on bare metal. On other targets, the crate is empty.
//!
//! ```ignore
//! use trace_recorder_riscv::Mcycle;
//!
//! trace_recorder::timestamp_source!(Mcycle);
//!
//! Mcycle::enable(clocks.system_clock.freq().to_Hz())?;
//! ```

#![no_std]

#[cfg(all(
    target_os = "none",
    any(target_arch = "riscv32", target_arch = "riscv64")
))]
mod mcycle;

#[cfg(all(
    target_os = "none",
    any(target_arch = "riscv32", target_arch = "riscv64")
))]
pub use mcycle::{Mcycle, McycleError};
