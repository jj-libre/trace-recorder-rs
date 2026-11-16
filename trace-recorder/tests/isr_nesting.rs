//! Nests ISRs deeper than the recorder allows and checks that the nesting
//! stays balanced and the error is reported. Needs the recorder enabled, as in the default configuration.

use trace_recorder::isr::Isr;
use trace_recorder::stream_port::StreamPort;
use trace_recorder::timestamp::TimestampSource;
use trace_recorder::{Start, sys};

struct ZeroClock;

// SAFETY: `now` and `frequency_hz` don't panic, block, or call into the recorder.
unsafe impl TimestampSource for ZeroClock {
    fn now(&self) -> u32 {
        0
    }

    fn frequency_hz(&self) -> u32 {
        1
    }
}

trace_recorder::timestamp_source!(ZeroClock);

struct NullStreamPort;

// SAFETY: `write` and `read` don't panic, block, or call into the recorder.
unsafe impl StreamPort for NullStreamPort {
    fn write(&self, _core: u32, _data: &[u8]) -> bool {
        true
    }

    fn read(&self, _buf: &mut [u8]) -> usize {
        0
    }
}

trace_recorder::stream_port!(NullStreamPort);

unsafe extern "C" {
    /// Set by the recorder during initialization.
    static mut pxTraceISRData: *mut sys::TraceISRData_t;
}

fn nesting() -> i32 {
    // SAFETY: The recorder is initialized, so the pointer is set and valid;
    // it's single-core, and this test is the only one touching it.
    unsafe { (*pxTraceISRData).cores[0].stackIndex }
}

static TIMER: Isr = Isr::new("timer", 2);

#[test]
fn test_overflow_stays_balanced() {
    let mut recorder = trace_recorder::init().unwrap();
    recorder.register_isr(&TIMER).unwrap();
    recorder.enable(Start::Now).unwrap();
    assert_eq!(recorder.take_error(), None);

    let max = sys::TRC_CFG_MAX_ISR_NESTING as i32;
    let mut guards: Vec<_> = (0..=max).map(|_| TIMER.enter()).collect();
    assert_eq!(nesting(), max - 1);
    assert_eq!(recorder.take_error(), Some("Exceeded ISR nesting"));
    assert_eq!(recorder.take_error(), None);

    while let Some(guard) = guards.pop() {
        drop(guard);
    }
    assert_eq!(nesting(), -1);

    let guard = TIMER.enter();
    assert_eq!(nesting(), 0);
    drop(guard);
    assert_eq!(nesting(), -1);
}
