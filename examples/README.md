# Examples

Each example is its own workspace and flashes with [probe-rs](https://probe.rs).
Run it from its directory.

## [Bare metal](bare-metal/nucleo-g431rb)

One binary per feature, each streaming over RTT except `uart`. Run one with
`cargo run --release --bin <binary>`.

| Binary | Shows |
| --- | --- |
| `print` | User events |
| `printf` | User events with a format, a number and a registered string |
| `fixed_format` | User events with a format registered once |
| `compact` | User events whose text Tracealyzer reads from the ELF file |
| `counter` | A counter and its limits |
| `interval` | Intervals |
| `state_machine` | A state machine |
| `task` | Tasks of a cooperative scheduler |
| `runnable` | A runnable of the `main` task |
| `isr` | An interrupt |
| `heap` | Heap usage through a traced global allocator |
| `extension` | Events of TraceRecorder's extension example |
| `uart` | User events over a UART instead of RTT |

## [Embassy](embassy/rtos-trace/nucleo-g431rb)

`cargo run --release` shows Embassy tasks, an interrupt, and idle time,
reported through `rtos-trace`.
