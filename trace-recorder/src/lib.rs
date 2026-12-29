//! Safe `no_std` API for [Percepio TraceRecorder](https://github.com/percepio/TraceRecorderSource),
//! which streams traces from bare-metal targets to
//! [Tracealyzer](https://percepio.com/tracealyzer/).
//!
//! # Usage
//!
//! ```toml
//! # Cargo.toml
//! [dependencies]
//! trace-recorder = "0.1"
//! trace-recorder-cortex-m = "0.1"
//! trace-recorder-rtt = "0.1"
//! rtt-target = "0.6"
//! ```
//!
//! ```ignore
//! // src/main.rs
//! use trace_recorder::Start;
//! use trace_recorder_cortex_m::dwt::Dwt;
//! use trace_recorder_rtt::Rtt;
//!
//! trace_recorder::timestamp_source!(Dwt);
//! trace_recorder::stream_port!(Rtt);
//!
//! #[cortex_m_rt::entry]
//! fn main() -> ! {
//!     Dwt::enable(16_000_000).unwrap();
//!     let channels = rtt_target::rtt_init! {
//!         up: {
//!             0: { size: 256, name: "Terminal" }
//!             1: { size: 2048, name: "TzData" }
//!         }
//!         down: {
//!             0: { size: 16, name: "Terminal" }
//!             1: { size: 32, name: "TzCtrl" }
//!         }
//!     };
//!     Rtt::init(channels.up.1, channels.down.1);
//!
//!     let recorder = trace_recorder::init().unwrap();
//!     let channel = recorder.user_event_channel("main").unwrap();
//!     let mut recorder = recorder.enable(Start::FromHost);
//!
//!     loop {
//!         channel.print("tick");
//!         recorder.poll();
//!     }
//! }
//! ```
//!
//! The application installs one timestamp source with [`timestamp_source!`]
//! and one stream port with [`stream_port!`](macro@stream_port), and provides a
//! [`critical-section`](https://crates.io/crates/critical-section)
//! implementation, e.g. `cortex-m`'s `critical-section-single-core`.
//!
//! # Tracing
//!
//! | Events | API | Cargo feature |
//! | --- | --- | --- |
//! | User events | [`Recorder::user_event_channel`] | |
//! | Counters | [`Recorder::counter`] | |
//! | Intervals | [`Recorder::interval_channel_set`], [`IntervalChannelSet::channel`](interval::IntervalChannelSet::channel) | |
//! | State machines | [`Recorder::state_machine`], [`StateMachine::state`](state_machine::StateMachine::state) | |
//! | Interrupts | [`Recorder::register_isr`] | |
//! | Tasks | [`Recorder::register_task`] | |
//! | Runnables | [`Recorder::runnable`] | |
//! | Heap usage | [`Recorder::heap`], [`TracedAllocator`](heap::TracedAllocator) for a `GlobalAlloc` | |
//! | Heap usage of an `allocator-api2` allocator | [`TracedAllocator`](heap::TracedAllocator) | `heap-allocator-api2` |
//! | Event types of your own, described by an XML file | [`Recorder::extension`], [`Extension::event`](extension::Extension::event) | |
//! | Tasks, interrupts, and idle time from an RTOS | [`RtosTraceAdapter`](trace::rtos_trace::RtosTraceAdapter), a backend for [`rtos-trace`](https://crates.io/crates/rtos-trace) | `trace-rtos-trace` |
//!
//! # Timestamp sources
//!
//! | Source | Description | Crate |
//! | --- | --- | --- |
//! | `Dwt` | DWT cycle counter of ARMv7-M and later cores | [`trace-recorder-cortex-m`](https://docs.rs/trace-recorder-cortex-m) |
//! | `Mcycle` | `mcycle` cycle counter of RISC-V cores in machine mode | [`trace-recorder-riscv`](https://docs.rs/trace-recorder-riscv) |
//! | `EmbassyTime` | Tick counter of the Embassy time driver, on any chip | [`trace-recorder-embassy`](https://docs.rs/trace-recorder-embassy) |
//! | Custom | Implement [`TimestampSource`](timestamp::TimestampSource) for a free-running 32-bit counter | |
//!
//! # Stream ports
//!
//! | Port | Description | Crate |
//! | --- | --- | --- |
//! | `Rtt` | RTT channels from `rtt-target`, read by a debug probe | [`trace-recorder-rtt`](https://docs.rs/trace-recorder-rtt) |
//! | `Itm` | ITM stimulus port of ARMv7-M and ARMv8-M Mainline cores, read by a debug probe through SWO or a trace port | [`trace-recorder-cortex-m`](https://docs.rs/trace-recorder-cortex-m) |
//! | [`StreamBuffer`](stream_port::buffer::StreamBuffer) | A buffer the application drains to any transport, such as a UART | |
//! | Custom | Implement [`StreamPort`](stream_port::StreamPort) | |
//!
//! # Configuration
//!
//! `TRACE_RECORDER_CONFIG` names a C header that sets TraceRecorder options:
//!
//! ```toml
//! # .cargo/config.toml
//! [env]
//! TRACE_RECORDER_CONFIG = { value = "trc_config.h", relative = true }
//! ```
//!
//! ```c
//! // trc_config.h
//! #define TRC_CFG_ENTRY_SLOTS 16
//! // ...
//! ```
//!
//! See [`trace-recorder-sys`](sys) for what it may set. This crate needs
//! static recorder allocation, `TRC_CFG_RECORDER_DATA_INIT` 1, and one core,
//! the defaults, and doesn't build otherwise. `TRC_CFG_GET_CURRENT_CORE()`, if
//! set, must return 0. `TRC_CFG_RECORDER_DATA_ATTRIBUTE`
//! places the recorder data in a section of its own, which must be zeroed
//! before [`init`], like `.bss`.
//!
//! # Requirements
//!
//! Building needs libclang for bindgen and a C compiler for the target, such
//! as `arm-none-eabi-gcc` with newlib.
//!
//! # Limitations
//!
//! - Single core only.
//! - Streaming only, no snapshot mode.
//! - TraceRecorder's BareMetal kernel port only: tasks are reported by the
//!   application or through `rtos-trace`.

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
