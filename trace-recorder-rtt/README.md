# trace-recorder-rtt

[![crates.io](https://img.shields.io/crates/v/trace-recorder-rtt.svg)](https://crates.io/crates/trace-recorder-rtt)
[![docs.rs](https://docs.rs/trace-recorder-rtt/badge.svg)](https://docs.rs/trace-recorder-rtt)
[![license](https://img.shields.io/crates/l/trace-recorder-rtt.svg)](#license)

<!-- cargo-rdme start -->

A [`trace-recorder`](https://docs.rs/trace-recorder) stream port over RTT
channels from [`rtt-target`](https://crates.io/crates/rtt-target): [`Rtt`](https://docs.rs/trace-recorder-rtt/latest/trace_recorder_rtt/struct.Rtt.html).

```rust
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
trace_recorder_rtt::Rtt::init(channels.up.1, channels.down.1);

trace_recorder::stream_port!(trace_recorder_rtt::Rtt);
```

<!-- cargo-rdme end -->

## License

Licensed under either of [Apache License, Version 2.0](LICENSE-APACHE) or
[MIT license](LICENSE-MIT) at your option.
