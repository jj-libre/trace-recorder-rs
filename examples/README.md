# Examples

Each example is its own workspace and flashes with [probe-rs](https://probe.rs).
Run it from its directory:

| Example | Run | Shows |
| --- | --- | --- |
| [Bare metal](bare-metal/nucleo-g431rb) | `cargo run --release --bin print` (or `interval`, `task`, `isr`, `uart`) | User events, intervals, tasks, and an interrupt over RTT, and user events over a UART |
| [Embassy](embassy/rtos-trace/nucleo-g431rb) | `cargo run --release` | Embassy tasks, an interrupt, and idle time, reported through `rtos-trace` |
