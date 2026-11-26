# Bare metal on the Pico 2's RISC-V cores

`cargo run --release` shows a user event, with timestamps from the cores'
`mcycle` counter. It flashes with
[picotool](https://github.com/raspberrypi/picotool) while the Pico 2 is in
BOOTSEL mode, and needs a RISC-V GCC with newlib, such as
[xPack's](https://xpack-dev-tools.github.io/riscv-none-elf-gcc-xpack/).

The trace streams over the USB serial port, so it needs no debug probe.
