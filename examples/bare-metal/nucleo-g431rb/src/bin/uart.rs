//! Streams a user event about every 100 ms over LPUART1 at 115200 baud once
//! Tracealyzer starts recording. The on-board ST-LINK forwards LPUART1 to its
//! virtual COM port.

#![no_std]
#![no_main]

use cortex_m::delay::Delay;
use cortex_m_rt::entry;
use embedded_io::{Read, ReadReady, Write};
use nucleo_g431rb::{Board, CORE_CLOCK_HZ};
use stm32g4xx_hal::prelude::*;
use stm32g4xx_hal::rcc::Config;
use stm32g4xx_hal::serial::LowPowerConfig;
use stm32g4xx_hal::stm32;
use trace_recorder::Start;
use trace_recorder::stream_port::buffer::StreamBuffer;

static TRACE: StreamBuffer<4096> = StreamBuffer::new();

trace_recorder::stream_port!(TRACE);

#[entry]
fn main() -> ! {
    let board = Board::init();
    let mut delay = Delay::new(board.syst, CORE_CLOCK_HZ);

    let dp = stm32::Peripherals::take().unwrap();
    let pwr = dp.PWR.constrain().freeze();
    let mut rcc = dp.RCC.freeze(Config::hsi(), pwr);
    let gpioa = dp.GPIOA.split(&mut rcc);
    let config = LowPowerConfig::default()
        .baudrate(115_200.bps())
        .fifo_enable();
    let lpuart = dp
        .LPUART1
        .usart(
            gpioa.pa2.into_alternate(),
            gpioa.pa3.into_alternate(),
            config,
            &mut rcc,
        )
        .unwrap();
    let (mut tx, mut rx) = lpuart.split();

    let recorder = trace_recorder::init().unwrap();
    let channel = recorder.user_event_channel("main").unwrap();
    let mut recorder = recorder.enable(Start::FromHost);

    let mut chunk = [0; 128];
    let mut ms: u32 = 0;
    loop {
        if matches!(rx.read_ready(), Ok(true)) {
            let mut received = [0; 8];
            let len = rx.read(&mut received).unwrap_or(0);
            // `poll` empties the command buffer, so these bytes always fit.
            let pushed = TRACE.push_commands(&received[..len]);
            debug_assert_eq!(pushed, len);
        }
        recorder.poll();

        let len = TRACE.drain_into(&mut chunk);
        tx.write_all(&chunk[..len]).unwrap();

        if ms.is_multiple_of(100) {
            channel.print("tick");
        }
        ms = ms.wrapping_add(1);
        delay.delay_ms(1);
    }
}
