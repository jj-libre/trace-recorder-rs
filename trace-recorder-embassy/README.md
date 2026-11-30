# trace-recorder-embassy

[![crates.io](https://img.shields.io/crates/v/trace-recorder-embassy.svg)](https://crates.io/crates/trace-recorder-embassy)
[![docs.rs](https://docs.rs/trace-recorder-embassy/badge.svg)](https://docs.rs/trace-recorder-embassy)

[`trace-recorder`](https://crates.io/crates/trace-recorder) integration for
[Embassy](https://embassy.dev): `EmbassyTime`, a timestamp source on the tick
counter of the Embassy time driver.

```rust
trace_recorder::timestamp_source!(trace_recorder_embassy::EmbassyTime);
```

## License

Licensed under either of [Apache License, Version 2.0](LICENSE-APACHE) or
[MIT license](LICENSE-MIT) at your option.
