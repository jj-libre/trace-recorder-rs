# trace-recorder-cortex-m

[![crates.io](https://img.shields.io/crates/v/trace-recorder-cortex-m.svg)](https://crates.io/crates/trace-recorder-cortex-m)
[![docs.rs](https://docs.rs/trace-recorder-cortex-m/badge.svg)](https://docs.rs/trace-recorder-cortex-m)
[![license](https://img.shields.io/crates/l/trace-recorder-cortex-m.svg)](#license)

<!-- cargo-rdme start -->

[`trace-recorder`](https://docs.rs/trace-recorder) integration for
Cortex-M: `Dwt`, a timestamp source on the DWT cycle counter of ARMv7-M and
later cores, and `Itm`, a stream port on the ITM, which ARMv7-M and ARMv8-M
Mainline cores may have. On other targets, the crate is empty.

```rust
use trace_recorder_cortex_m::dwt::Dwt;
use trace_recorder_cortex_m::itm::Itm;

static ITM: Itm = Itm::new(1);

trace_recorder::timestamp_source!(Dwt);
trace_recorder::stream_port!(ITM);

Dwt::enable(clocks.sysclk().raw())?;
```

<!-- cargo-rdme end -->

## License

Licensed under either of [Apache License, Version 2.0](LICENSE-APACHE) or
[MIT license](LICENSE-MIT) at your option.
