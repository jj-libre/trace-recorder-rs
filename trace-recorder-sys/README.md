# trace-recorder-sys

[![crates.io](https://img.shields.io/crates/v/trace-recorder-sys.svg)](https://crates.io/crates/trace-recorder-sys)
[![docs.rs](https://docs.rs/trace-recorder-sys/badge.svg)](https://docs.rs/trace-recorder-sys)
[![license](https://img.shields.io/crates/l/trace-recorder-sys.svg)](#license)

<!-- cargo-rdme start -->

Raw FFI bindings to [Percepio TraceRecorder](https://github.com/percepio/TraceRecorderSource)
v4.12.0. Builds the bundled recorder with its BareMetal kernel port.

Use [`trace-recorder`](https://docs.rs/trace-recorder) instead, which
provides the timestamps, critical sections, and stream port this crate
leaves to Rust. The `trc_rs_timestamp_*`, `trc_rs_critical_section_*`, and
`trc_rs_stream_port_*` functions are defined by `trace-recorder`; this crate
only declares them.

## Configuration

`TRACE_RECORDER_CONFIG` names a C header that sets TraceRecorder options,
like a C project's `trcConfig.h`:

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

The header is included before the default configuration headers under
`csrc/`, which set every option it leaves out. Timestamps and critical
sections come from Rust, so it must not define the hardware port macros of
`trc_rs_port.h`. With `TRC_RECORDER_BUFFER_ALLOCATION_DYNAMIC`, upstream
uses the result of `malloc` unchecked, so the allocation must succeed.

### Multiple cores

`TRC_CFG_CORE_COUNT` may be up to 14. Above 1, the header must define
`TRC_CFG_GET_CURRENT_CORE()` to return the index of the calling core. The
critical section must then exclude all cores, and the timestamps must be
comparable across them. The recorder must be initialized, enabled, and
polled from one core.

`trc_rs_stream_port_write` gets the writing core as its channel only if the
header defines `TRC_STREAM_PORT_MULTISTREAM_SUPPORT`, which marks the trace
as one stream per core; [`TRC_RS_STREAM_PORT_MULTISTREAM`](https://docs.rs/trace-recorder-sys/latest/trace_recorder_sys/const.TRC_RS_STREAM_PORT_MULTISTREAM.html) is 1 then.
Otherwise, the channel is always 0 and the writes form one stream.

## Requirements

Building needs libclang for bindgen and a C compiler for the target, such
as `arm-none-eabi-gcc` with newlib.

<!-- cargo-rdme end -->

## License

Licensed under the [Apache License, Version 2.0](LICENSE-APACHE), like the
bundled TraceRecorder.
