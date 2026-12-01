# trace-recorder

[![crates.io](https://img.shields.io/crates/v/trace-recorder.svg)](https://crates.io/crates/trace-recorder)
[![docs.rs](https://docs.rs/trace-recorder/badge.svg)](https://docs.rs/trace-recorder)

Safe `no_std` API for [Percepio TraceRecorder](https://github.com/percepio/TraceRecorderSource),
which streams traces from bare-metal targets to Tracealyzer.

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
use trace_recorder_cortex_m::Dwt;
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

The application installs one timestamp source and one stream port, and
provides a [`critical-section`](https://crates.io/crates/critical-section)
implementation, e.g. `cortex-m`'s `critical-section-single-core`.

## Tracing

| Events | API | Cargo feature |
| --- | --- | --- |
| User events | `Recorder::user_event_channel` | |
| Counters | `Recorder::counter` | |
| Intervals | `Recorder::interval_channel_set`, `IntervalChannelSet::channel` | |
| State machines | `Recorder::state_machine`, `StateMachine::state` | |
| Interrupts | `Recorder::register_isr` | |
| Tasks | `Recorder::register_task` | |
| Heap usage | `Recorder::heap`, `heap::TracedAllocator` for a `GlobalAlloc` | |
| Heap usage of an `allocator-api2` allocator | `heap::TracedAllocator` | `heap-allocator-api2` |
| Event types of your own, described by an XML file | `Recorder::extension`, `Extension::event` | |
| Tasks, interrupts, and idle time from an RTOS | `trace::rtos_trace::RtosTraceAdapter`, a backend for [`rtos-trace`](https://crates.io/crates/rtos-trace) | `trace-rtos-trace` |

## Timestamp sources

| Source | Description | Crate |
| --- | --- | --- |
| `trace_recorder_cortex_m::Dwt` | DWT cycle counter of ARMv7-M and later cores | [`trace-recorder-cortex-m`](https://crates.io/crates/trace-recorder-cortex-m) |
| `trace_recorder_riscv::Mcycle` | `mcycle` cycle counter of RISC-V cores in machine mode | [`trace-recorder-riscv`](https://crates.io/crates/trace-recorder-riscv) |
| `trace_recorder_embassy::EmbassyTime` | Tick counter of the Embassy time driver, on any chip | [`trace-recorder-embassy`](https://crates.io/crates/trace-recorder-embassy) |
| Custom | Implement `TimestampSource` for a free-running 32-bit counter | |

## Stream ports

| Port | Description | Crate |
| --- | --- | --- |
| `trace_recorder_rtt::Rtt` | RTT channels from `rtt-target`, read by a debug probe | [`trace-recorder-rtt`](https://crates.io/crates/trace-recorder-rtt) |
| `stream_port::buffer::StreamBuffer` | A buffer the application drains to any transport, such as a UART | |
| Custom | Implement `StreamPort` | |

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
```

See [`trace-recorder-sys`](https://docs.rs/trace-recorder-sys) for what it may
set.

## Requirements

Building needs libclang for bindgen and a C compiler for the target, such as
`arm-none-eabi-gcc` with newlib.

## Limitations

- Single core only.
- Streaming only, no snapshot mode.
- TraceRecorder's BareMetal kernel port only: tasks are reported by the
  application or through `rtos-trace`.

## License

Licensed under either of [Apache License, Version 2.0](LICENSE-APACHE) or
[MIT license](LICENSE-MIT) at your option.
