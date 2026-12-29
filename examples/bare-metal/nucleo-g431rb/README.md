# Bare metal on the Nucleo-G431RB

One binary per feature, each streaming over RTT except `uart` and `itm`. Run
one with `cargo run --release --bin <binary>`; it flashes with
[probe-rs](https://probe.rs).

| Binary | Shows |
| --- | --- |
| [`print`](src/bin/print.rs) | User events |
| [`printf`](src/bin/printf.rs) | User events with a format, a number and a registered string |
| [`fixed_format`](src/bin/fixed_format.rs) | User events with a format registered once |
| [`compact`](src/bin/compact.rs) | User events whose text Tracealyzer reads from the ELF file |
| [`counter`](src/bin/counter.rs) | A counter and its limits |
| [`interval`](src/bin/interval.rs) | Intervals |
| [`state_machine`](src/bin/state_machine.rs) | A state machine |
| [`task`](src/bin/task.rs) | Tasks of a cooperative scheduler |
| [`runnable`](src/bin/runnable.rs) | A runnable of the `main` task |
| [`isr`](src/bin/isr.rs) | An interrupt |
| [`heap`](src/bin/heap.rs) | Heap usage through a traced global allocator |
| [`extension`](src/bin/extension.rs) | Events of TraceRecorder's extension example |
| [`uart`](src/bin/uart.rs) | User events over a UART instead of RTT |
| [`itm`](src/bin/itm.rs) | User events over ITM and SWO instead of RTT |
