# Bare metal on the Nucleo-G431RB

One binary per feature, each streaming over RTT except `uart` and `itm`. Run
one with `cargo run --release --bin <binary>`; it flashes with
[probe-rs](https://probe.rs).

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
| `itm` | User events over ITM and SWO instead of RTT |
