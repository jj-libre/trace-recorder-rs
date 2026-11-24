//! Setup and helpers shared by the host tests.

#![allow(dead_code, reason = "each test uses only some of it")]

use std::sync::OnceLock;
use std::time::Instant;

use trace_recorder::timestamp::TimestampSource;
use trace_recorder::{Initialized, Recorder, sys};

pub struct HostClock;

// SAFETY: `now` and `frequency_hz` don't panic, block, allocate, or call into
// the recorder.
unsafe impl TimestampSource for HostClock {
    fn now(&self) -> u32 {
        static START: OnceLock<Instant> = OnceLock::new();
        START.get_or_init(Instant::now).elapsed().as_micros() as u32
    }

    fn frequency_hz(&self) -> u32 {
        1_000_000
    }
}

trace_recorder::timestamp_source!(HostClock);

pub fn init() -> Recorder<Initialized> {
    assert_eq!(
        std::env::var("NEXTEST").as_deref(),
        Ok("1"),
        "the host tests need `cargo nextest run`: the recorder initializes once per process"
    );
    trace_recorder::init().unwrap()
}

pub const START: [u8; 8] = set_active(1);
pub const STOP: [u8; 8] = set_active(0);

/// The host command `CMD_SET_ACTIVE`.
const fn set_active(active: u8) -> [u8; 8] {
    const CODE: u8 = 1;
    let [low, high] = (0xFFFF - CODE as u16 - active as u16).to_le_bytes();
    [CODE, active, 0, 0, 0, 0, low, high]
}

pub fn fill_entry_table<S>(recorder: &Recorder<S>) {
    let mut count = 0;
    while recorder.counter(&format!("counter {count}"), 0, ..).is_ok() {
        count += 1;
    }
}

pub fn repeat(times: usize, mut f: impl FnMut()) {
    for _ in 0..times {
        f();
    }
}

pub fn wait_for_next_tick() {
    let now = HostClock.now();
    while HostClock.now() == now {}
}

unsafe extern "C" {
    static mut pxTraceISRData: *mut sys::TraceISRData_t;
}

pub fn nested_isrs() -> usize {
    // SAFETY: The recorder is initialized, so the pointer is valid, and
    // nothing else runs.
    let index = unsafe { (*pxTraceISRData).cores[0].stackIndex };
    (index + 1) as usize
}
