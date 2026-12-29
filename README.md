# trace-recorder-rs

[![CI](https://github.com/jj-libre/trace-recorder-rs/actions/workflows/ci.yml/badge.svg)](https://github.com/jj-libre/trace-recorder-rs/actions/workflows/ci.yml)
[![coverage](https://codecov.io/gh/jj-libre/trace-recorder-rs/graph/badge.svg)](https://app.codecov.io/gh/jj-libre/trace-recorder-rs)

Rust support for [Percepio TraceRecorder](https://github.com/percepio/TraceRecorderSource),
which streams traces from bare-metal targets to
[Tracealyzer](https://percepio.com/tracealyzer/).

![Overview](resources/img/overview/overview.svg)

## Crates

### Core

| Crate | | |
| --- | --- | --- |
| [`trace-recorder`](trace-recorder) | Safe `no_std` API | [![crates.io](https://img.shields.io/crates/v/trace-recorder.svg)](https://crates.io/crates/trace-recorder) [![docs.rs](https://docs.rs/trace-recorder/badge.svg)](https://docs.rs/trace-recorder) |
| [`trace-recorder-sys`](trace-recorder-sys) | Raw FFI bindings | [![crates.io](https://img.shields.io/crates/v/trace-recorder-sys.svg)](https://crates.io/crates/trace-recorder-sys) [![docs.rs](https://docs.rs/trace-recorder-sys/badge.svg)](https://docs.rs/trace-recorder-sys) |

### Integrations

| Crate | | |
| --- | --- | --- |
| [`trace-recorder-rtt`](trace-recorder-rtt) | RTT stream port | [![crates.io](https://img.shields.io/crates/v/trace-recorder-rtt.svg)](https://crates.io/crates/trace-recorder-rtt) [![docs.rs](https://docs.rs/trace-recorder-rtt/badge.svg)](https://docs.rs/trace-recorder-rtt) |
| [`trace-recorder-cortex-m`](trace-recorder-cortex-m) | Cortex-M integration | [![crates.io](https://img.shields.io/crates/v/trace-recorder-cortex-m.svg)](https://crates.io/crates/trace-recorder-cortex-m) [![docs.rs](https://docs.rs/trace-recorder-cortex-m/badge.svg)](https://docs.rs/trace-recorder-cortex-m) |
| [`trace-recorder-riscv`](trace-recorder-riscv) | RISC-V integration | [![crates.io](https://img.shields.io/crates/v/trace-recorder-riscv.svg)](https://crates.io/crates/trace-recorder-riscv) [![docs.rs](https://docs.rs/trace-recorder-riscv/badge.svg)](https://docs.rs/trace-recorder-riscv) |
| [`trace-recorder-embassy`](trace-recorder-embassy) | Embassy integration | [![crates.io](https://img.shields.io/crates/v/trace-recorder-embassy.svg)](https://crates.io/crates/trace-recorder-embassy) [![docs.rs](https://docs.rs/trace-recorder-embassy/badge.svg)](https://docs.rs/trace-recorder-embassy) |

## Examples

The [`examples`](examples) use the crates on real boards.

## License

`trace-recorder-sys` bundles TraceRecorder and is licensed under the
[Apache License, Version 2.0](LICENSE-APACHE). The other crates are licensed
under either of [Apache License, Version 2.0](LICENSE-APACHE) or
[MIT license](LICENSE-MIT) at your option.
