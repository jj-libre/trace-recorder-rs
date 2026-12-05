//! [`trace-recorder`](https://docs.rs/trace-recorder) integration for
//! Cortex-M: `Dwt`, a timestamp source on the DWT cycle counter of ARMv7-M and
//! later cores, and `Itm`, a stream port on the ITM, which ARMv7-M and ARMv8-M
//! Mainline cores may have. On other targets, the crate is empty.
//!
//! ```ignore
//! use trace_recorder_cortex_m::dwt::Dwt;
//! use trace_recorder_cortex_m::itm::Itm;
//!
//! static ITM: Itm = Itm::new(1);
//!
//! trace_recorder::timestamp_source!(Dwt);
//! trace_recorder::stream_port!(ITM);
//!
//! Dwt::enable(clocks.sysclk().raw())?;
//! ```

#![no_std]

#[cfg(all(cortex_m, target_has_atomic = "32"))]
pub mod dwt;
#[cfg(itm)]
pub mod itm;
