//! Records a user event every 100 ms on the Pico 2's RISC-V cores, with
//! `mcycle` timestamps, and streams over the USB serial port once Tracealyzer
//! starts recording.

#![no_std]
#![no_main]

use core::ops::Range;

use hal::Clock;
use panic_halt as _;
use rp235x_hal as hal;
use trace_recorder::Start;
use trace_recorder::stream_port::buffer::StreamBuffer;
use trace_recorder::timestamp::riscv_mcycle::Mcycle;
use usb_device::class_prelude::UsbBusAllocator;
use usb_device::prelude::{StringDescriptors, UsbDeviceBuilder, UsbVidPid};
use usbd_serial::SerialPort;

#[unsafe(link_section = ".start_block")]
#[used]
static IMAGE_DEF: hal::block::ImageDef = hal::block::ImageDef::secure_exe();

/// The Pico 2's crystal.
const XTAL_FREQ_HZ: u32 = 12_000_000;

static TRACE: StreamBuffer<4096> = StreamBuffer::new();

trace_recorder::timestamp_source!(Mcycle);
trace_recorder::stream_port!(TRACE);

#[hal::entry]
fn main() -> ! {
    let mut pac = hal::pac::Peripherals::take().unwrap();
    let mut watchdog = hal::Watchdog::new(pac.WATCHDOG);
    let clocks = hal::clocks::init_clocks_and_plls(
        XTAL_FREQ_HZ,
        pac.XOSC,
        pac.CLOCKS,
        pac.PLL_SYS,
        pac.PLL_USB,
        &mut pac.RESETS,
        &mut watchdog,
    )
    .unwrap();
    let timer = hal::Timer::new_timer0(pac.TIMER0, &mut pac.RESETS, &clocks);
    Mcycle::enable(clocks.system_clock.freq().to_Hz()).unwrap();

    let recorder = trace_recorder::init().unwrap();
    let channel = recorder.user_event_channel("main").unwrap();
    let mut recorder = recorder.enable(Start::FromHost);

    let usb_bus = UsbBusAllocator::new(hal::usb::UsbBus::new(
        pac.USB,
        pac.USB_DPRAM,
        clocks.usb_clock,
        true,
        &mut pac.RESETS,
    ));
    let mut serial = SerialPort::new(&usb_bus);
    // obdev's shared VID/PID for CDC-ACM devices.
    let mut usb = UsbDeviceBuilder::new(&usb_bus, UsbVidPid(0x16c0, 0x27dd))
        .strings(&[StringDescriptors::default().product("trace-recorder")])
        .unwrap()
        .device_class(usbd_serial::USB_CLASS_CDC)
        .build();

    let mut chunk = [0; 64];
    // The part of `chunk` the serial port hasn't taken yet.
    let mut pending: Range<usize> = 0..0;
    let mut next_tick = timer.get_counter();
    loop {
        if usb.poll(&mut [&mut serial]) {
            let mut received = [0; 8];
            if let Ok(len) = serial.read(&mut received) {
                // `poll` empties the command buffer, so these bytes always fit.
                let pushed = TRACE.push_commands(&received[..len]);
                debug_assert_eq!(pushed, len);
            }
        }
        recorder.poll();

        if pending.is_empty() {
            pending = 0..TRACE.drain_into(&mut chunk);
        }
        if let Ok(written) = serial.write(&chunk[pending.clone()]) {
            pending.start += written;
        }

        if timer.get_counter() >= next_tick {
            channel.print("tick");
            next_tick += hal::fugit::MicrosDurationU64::millis(100);
        }
    }
}
