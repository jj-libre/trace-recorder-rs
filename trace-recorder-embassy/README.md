# trace-recorder-embassy

[![crates.io](https://img.shields.io/crates/v/trace-recorder-embassy.svg)](https://crates.io/crates/trace-recorder-embassy)
[![docs.rs](https://docs.rs/trace-recorder-embassy/badge.svg)](https://docs.rs/trace-recorder-embassy)

<!-- cargo-rdme start -->

[`trace-recorder`](https://docs.rs/trace-recorder) integration for
[Embassy](https://embassy.dev): [`EmbassyTime`](https://docs.rs/trace-recorder-embassy/latest/trace_recorder_embassy/struct.EmbassyTime.html), a timestamp source on the
tick counter of the Embassy time driver.

```rust
trace_recorder::timestamp_source!(trace_recorder_embassy::EmbassyTime);
```

<!-- cargo-rdme end -->

## License

Licensed under either of [Apache License, Version 2.0](LICENSE-APACHE) or
[MIT license](LICENSE-MIT) at your option.
