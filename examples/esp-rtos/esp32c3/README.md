# esp-rtos on the ESP32-C3

`cargo run --release` shows esp-rtos threads and idle time, reported through
`rtos-trace`. It flashes with [espflash](https://github.com/esp-rs/espflash) and
needs a RISC-V GCC with newlib, such as
[xPack's](https://xpack-dev-tools.github.io/riscv-none-elf-gcc-xpack/).

The trace streams over the USB serial port. Turn off "Enable RTS" and "Enable
DTR" in Tracealyzer; otherwise the program stops when Tracealyzer closes the
port, until the next reset.
