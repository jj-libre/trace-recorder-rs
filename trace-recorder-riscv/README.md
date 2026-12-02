# trace-recorder-riscv

[![crates.io](https://img.shields.io/crates/v/trace-recorder-riscv.svg)](https://crates.io/crates/trace-recorder-riscv)
[![docs.rs](https://docs.rs/trace-recorder-riscv/badge.svg)](https://docs.rs/trace-recorder-riscv)
[![license](https://img.shields.io/crates/l/trace-recorder-riscv.svg)](#license)

<!-- cargo-rdme start -->

[`trace-recorder`](https://docs.rs/trace-recorder) integration for RISC-V:
`Mcycle`, a timestamp source on the `mcycle` cycle counter of cores in
machine mode on bare metal. On other targets, the crate is empty.

```rust
use trace_recorder_riscv::mcycle::Mcycle;

trace_recorder::timestamp_source!(Mcycle);

Mcycle::enable(clocks.system_clock.freq().to_Hz())?;
```

<!-- cargo-rdme end -->

## License

Licensed under either of [Apache License, Version 2.0](LICENSE-APACHE) or
[MIT license](LICENSE-MIT) at your option.
