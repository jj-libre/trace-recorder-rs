# trace-recorder

[![crates.io](https://img.shields.io/crates/v/trace-recorder.svg)](https://crates.io/crates/trace-recorder)
[![docs.rs](https://docs.rs/trace-recorder/badge.svg)](https://docs.rs/trace-recorder)
[![coverage](https://codecov.io/gh/jj-libre/trace-recorder-rs/graph/badge.svg?component=trace-recorder)](https://app.codecov.io/gh/jj-libre/trace-recorder-rs/tree/main/trace-recorder)
[![license](https://img.shields.io/crates/l/trace-recorder.svg)](#license)

<!-- cargo-rdme start -->

Safe `no_std` API for [Percepio TraceRecorder](https://github.com/percepio/TraceRecorderSource),
which streams traces from bare-metal targets to
[Tracealyzer](https://percepio.com/tracealyzer/).

## Usage

```toml
# Cargo.toml
[dependencies]
trace-recorder = "0.1"
trace-recorder-cortex-m = "0.1"
trace-recorder-rtt = "0.1"
rtt-target = "0.6"
```

```rust
// src/main.rs
use trace_recorder::Start;
use trace_recorder_cortex_m::dwt::Dwt;
use trace_recorder_rtt::Rtt;

trace_recorder::timestamp_source!(Dwt);
trace_recorder::stream_port!(Rtt);

#[cortex_m_rt::entry]
fn main() -> ! {
    Dwt::enable(16_000_000).unwrap();
    let channels = rtt_target::rtt_init! {
        up: {
            0: { size: 256, name: "Terminal" }
            1: { size: 2048, name: "TzData" }
        }
        down: {
            0: { size: 16, name: "Terminal" }
            1: { size: 32, name: "TzCtrl" }
        }
    };
    Rtt::init(channels.up.1, channels.down.1);

    let recorder = trace_recorder::init().unwrap();
    let channel = recorder.user_event_channel("main").unwrap();
    let mut recorder = recorder.enable(Start::FromHost);

    loop {
        channel.print("tick");
        recorder.poll();
    }
}
```

The application installs one timestamp source with [`timestamp_source!`](https://docs.rs/trace-recorder/latest/trace_recorder/macro.timestamp_source.html)
and one stream port with [`stream_port!`](https://docs.rs/trace-recorder/latest/trace_recorder/macro.stream_port.html), and provides a
[`critical-section`](https://crates.io/crates/critical-section)
implementation, e.g. `cortex-m`'s `critical-section-single-core`.

## Tracing

| Events | API | Cargo feature |
| --- | --- | --- |
| User events | [`Recorder::user_event_channel`](https://docs.rs/trace-recorder/latest/trace_recorder/recorder/struct.Recorder.html#method.user_event_channel) | |
| Counters | [`Recorder::counter`](https://docs.rs/trace-recorder/latest/trace_recorder/recorder/struct.Recorder.html#method.counter) | |
| Intervals | [`Recorder::interval_channel_set`](https://docs.rs/trace-recorder/latest/trace_recorder/recorder/struct.Recorder.html#method.interval_channel_set), [`IntervalChannelSet::channel`](https://docs.rs/trace-recorder/latest/trace_recorder/interval/struct.IntervalChannelSet.html#method.channel) | |
| State machines | [`Recorder::state_machine`](https://docs.rs/trace-recorder/latest/trace_recorder/recorder/struct.Recorder.html#method.state_machine), [`StateMachine::state`](https://docs.rs/trace-recorder/latest/trace_recorder/state_machine/struct.StateMachine.html#method.state) | |
| Interrupts | [`Recorder::register_isr`](https://docs.rs/trace-recorder/latest/trace_recorder/recorder/struct.Recorder.html#method.register_isr) | |
| Tasks | [`Recorder::register_task`](https://docs.rs/trace-recorder/latest/trace_recorder/recorder/struct.Recorder.html#method.register_task) | |
| Runnables | [`Recorder::runnable`](https://docs.rs/trace-recorder/latest/trace_recorder/recorder/struct.Recorder.html#method.runnable) | |
| Heap usage | [`Recorder::heap`](https://docs.rs/trace-recorder/latest/trace_recorder/recorder/struct.Recorder.html#method.heap), [`TracedAllocator`](https://docs.rs/trace-recorder/latest/trace_recorder/heap/struct.TracedAllocator.html) for a `GlobalAlloc` | |
| Heap usage of an `allocator-api2` allocator | [`TracedAllocator`](https://docs.rs/trace-recorder/latest/trace_recorder/heap/struct.TracedAllocator.html) | `heap-allocator-api2` |
| Event types of your own, described by an XML file | [`Recorder::extension`](https://docs.rs/trace-recorder/latest/trace_recorder/recorder/struct.Recorder.html#method.extension), [`Extension::event`](https://docs.rs/trace-recorder/latest/trace_recorder/extension/struct.Extension.html#method.event) | |
| Tasks, interrupts, and idle time from an RTOS | [`RtosTraceAdapter`](https://docs.rs/trace-recorder/latest/trace_recorder/trace/rtos_trace/struct.RtosTraceAdapter.html), a backend for [`rtos-trace`](https://crates.io/crates/rtos-trace) | `trace-rtos-trace` |

## Timestamp sources

| Source | Description | Crate |
| --- | --- | --- |
| `Dwt` | DWT cycle counter of ARMv7-M and later cores | [`trace-recorder-cortex-m`](https://docs.rs/trace-recorder-cortex-m) |
| `Mcycle` | `mcycle` cycle counter of RISC-V cores in machine mode | [`trace-recorder-riscv`](https://docs.rs/trace-recorder-riscv) |
| `EmbassyTime` | Tick counter of the Embassy time driver, on any chip | [`trace-recorder-embassy`](https://docs.rs/trace-recorder-embassy) |
| Custom | Implement [`TimestampSource`](https://docs.rs/trace-recorder/latest/trace_recorder/timestamp/trait.TimestampSource.html) for a free-running 32-bit counter | |

## Stream ports

| Port | Description | Crate |
| --- | --- | --- |
| `Rtt` | RTT channels from `rtt-target`, read by a debug probe | [`trace-recorder-rtt`](https://docs.rs/trace-recorder-rtt) |
| `Itm` | ITM stimulus port of ARMv7-M and ARMv8-M Mainline cores, read by a debug probe through SWO or a trace port | [`trace-recorder-cortex-m`](https://docs.rs/trace-recorder-cortex-m) |
| [`StreamBuffer`](https://docs.rs/trace-recorder/latest/trace_recorder/stream_port/buffer/struct.StreamBuffer.html) | A buffer the application drains to any transport, such as a UART | |
| Custom | Implement [`StreamPort`](https://docs.rs/trace-recorder/latest/trace_recorder/stream_port/trait.StreamPort.html) | |

## Configuration

`TRACE_RECORDER_CONFIG` names a C header that sets TraceRecorder options:

```toml
# .cargo/config.toml
[env]
TRACE_RECORDER_CONFIG = { value = "trc_config.h", relative = true }
```

```c
// trc_config.h
#define TRC_CFG_ENTRY_SLOTS 16
// ...
```

See [`trace-recorder-sys`](https://docs.rs/trace_recorder_sys/latest/trace_recorder_sys/) for what it may set. This crate needs
static recorder allocation, `TRC_CFG_RECORDER_DATA_INIT` 1, and one core,
the defaults, and doesn't build otherwise. `TRC_CFG_GET_CURRENT_CORE()`, if
set, must return 0. `TRC_CFG_RECORDER_DATA_ATTRIBUTE`
places the recorder data in a section of its own, which must be zeroed
before [`init`](https://docs.rs/trace-recorder/latest/trace_recorder/recorder/fn.init.html), like `.bss`.

## Requirements

Building needs libclang for bindgen and a C compiler for the target, such
as `arm-none-eabi-gcc` with newlib.

## Limitations

- Single core only.
- Streaming only, no snapshot mode.
- TraceRecorder's BareMetal kernel port only: tasks are reported by the
  application or through `rtos-trace`.

<!-- cargo-rdme end -->

## License

Licensed under either of [Apache License, Version 2.0](LICENSE-APACHE) or
[MIT license](LICENSE-MIT) at your option.
