# trace-recorder-sys

[![crates.io](https://img.shields.io/crates/v/trace-recorder-sys.svg)](https://crates.io/crates/trace-recorder-sys)
[![docs.rs](https://docs.rs/trace-recorder-sys/badge.svg)](https://docs.rs/trace-recorder-sys)

Raw FFI bindings to [Percepio TraceRecorder](https://github.com/percepio/TraceRecorderSource)
v4.12.0. Builds the bundled recorder with its BareMetal kernel port.

Use [`trace-recorder`](https://crates.io/crates/trace-recorder) instead, which
provides the timestamps, critical sections, and stream port this crate leaves
to Rust.

## Configuration

`TRACE_RECORDER_CONFIG` names a C header that sets TraceRecorder options. See
the [crate documentation](https://docs.rs/trace-recorder-sys).

## Requirements

Building needs libclang for bindgen and a C compiler for the target, such as
`arm-none-eabi-gcc` with newlib.

## License

Licensed under the [Apache License, Version 2.0](LICENSE-APACHE), like the
bundled TraceRecorder.
