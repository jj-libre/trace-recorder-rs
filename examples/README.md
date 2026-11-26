# Examples

Each example is its own workspace and flashes with [probe-rs](https://probe.rs)
unless noted. Run it from its directory.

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

## [Bare metal on RISC-V](bare-metal/pico2-riscv)

`cargo run --release` shows a user event on the Pico 2's RISC-V cores, with
timestamps from their `mcycle` counter. It flashes with
[picotool](https://github.com/raspberrypi/picotool) while the Pico 2 is in
BOOTSEL mode, and needs a RISC-V GCC like the esp-rtos example.

The trace streams over the USB serial port, so it needs no debug probe.

## [Embassy](embassy/rtos-trace/nucleo-g431rb)

`cargo run --release` shows Embassy tasks, an interrupt, and idle time,
reported through `rtos-trace`.

## [Bern RTOS](bern-rtos/nucleo-g431rb)

`cargo run --release` shows Bern RTOS threads, interrupts, and idle time,
reported through `rtos-trace`. Bern runs threads unprivileged, so only
privileged code may call the recorder: `main` before the kernel starts, and
interrupt handlers.

## [esp-rtos](esp-rtos/esp32c3)

`cargo run --release` shows esp-rtos threads and idle time, reported through
`rtos-trace`. It flashes with [espflash](https://github.com/esp-rs/espflash) and
needs a RISC-V GCC with newlib, such as
[xPack's](https://xpack-dev-tools.github.io/riscv-none-elf-gcc-xpack/).

The trace streams over the USB serial port. Turn off "Enable RTS" and "Enable
DTR" in Tracealyzer; otherwise the program stops when Tracealyzer closes the
port, until the next reset.
