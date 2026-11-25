//! Waits for Tracealyzer to start recording, then allocates a block of
//! changing size every 100 ms through a traced global allocator, keeping the
//! last four.

#![no_std]
#![no_main]

extern crate alloc;

use alloc::vec::Vec;
use core::mem::MaybeUninit;

use cortex_m::delay::Delay;
use cortex_m_rt::entry;
use embedded_alloc::LlffHeap;
use nucleo_g431rb::{Board, CORE_CLOCK_HZ};
use trace_recorder::Start;
use trace_recorder::heap::TracedAllocator;
use trace_recorder::stream_port::rtt::Rtt;

trace_recorder::stream_port!(Rtt);

const HEAP_SIZE: usize = 4096;

#[global_allocator]
static ALLOCATOR: TracedAllocator<LlffHeap> = TracedAllocator::new(LlffHeap::empty());

#[entry]
fn main() -> ! {
    let board = Board::init();
    let mut delay = Delay::new(board.syst, CORE_CLOCK_HZ);
    nucleo_g431rb::init_rtt();

    static mut MEMORY: [MaybeUninit<u8>; HEAP_SIZE] = [MaybeUninit::uninit(); HEAP_SIZE];
    // SAFETY: Only the allocator uses the memory, and it's initialized once.
    unsafe {
        ALLOCATOR
            .allocator()
            .init(&raw mut MEMORY as usize, HEAP_SIZE)
    };

    let recorder = trace_recorder::init().unwrap();
    ALLOCATOR.attach(recorder.heap("heap").unwrap());
    // Allocating only once tracing runs keeps the heap's usage in Tracealyzer
    // accurate.
    let mut recorder = recorder.enable(Start::AwaitHost);

    let mut blocks: [Option<Vec<u8>>; 4] = Default::default();
    let mut count: usize = 0;
    loop {
        blocks[count % blocks.len()] = Some(Vec::with_capacity(64 * (count % 8 + 1)));
        count = count.wrapping_add(1);

        recorder.poll();
        delay.delay_ms(100);
    }
}
