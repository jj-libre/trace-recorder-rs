# trace-recorder-cortex-m

[![crates.io](https://img.shields.io/crates/v/trace-recorder-cortex-m.svg)](https://crates.io/crates/trace-recorder-cortex-m)
[![docs.rs](https://docs.rs/trace-recorder-cortex-m/badge.svg)](https://docs.rs/trace-recorder-cortex-m)
[![license](https://img.shields.io/crates/l/trace-recorder-cortex-m.svg)](#license)

<!-- cargo-rdme start -->

[`trace-recorder`](https://docs.rs/trace-recorder) integration for
Cortex-M: `Dwt`, a timestamp source on the DWT cycle counter of ARMv7-M and
later cores. On other targets, the crate is empty.

```rust
use trace_recorder_cortex_m::dwt::Dwt;

trace_recorder::timestamp_source!(Dwt);

Dwt::enable(clocks.sysclk().raw())?;
```

<!-- cargo-rdme end -->

## License

Licensed under either of [Apache License, Version 2.0](LICENSE-APACHE) or
[MIT license](LICENSE-MIT) at your option.
