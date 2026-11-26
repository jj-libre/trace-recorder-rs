# Bern RTOS on the Nucleo-G431RB

`cargo run --release` shows Bern RTOS threads, interrupts, and idle time,
reported through `rtos-trace`. It flashes with [probe-rs](https://probe.rs) and
streams over RTT.

Bern runs threads unprivileged, so only privileged code may call the recorder:
`main` before the kernel starts, and interrupt handlers.
