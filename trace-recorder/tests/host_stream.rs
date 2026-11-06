//! Records a short trace on the host and checks the emitted stream.
//! Needs user events, which the default configuration includes.

mod psf;

use std::sync::{Mutex, OnceLock};
use std::time::Instant;

use trace_recorder::stream_port::StreamPort;
use trace_recorder::sys;
use trace_recorder::timestamp::TimestampSource;

struct HostClock;

// SAFETY: `now` and `frequency_hz` don't panic, block, or call into the recorder.
unsafe impl TimestampSource for HostClock {
    fn now() -> u32 {
        static START: OnceLock<Instant> = OnceLock::new();
        START.get_or_init(Instant::now).elapsed().as_micros() as u32
    }

    fn frequency_hz() -> u32 {
        1_000_000
    }
}

trace_recorder::timestamp_source!(HostClock);

static STREAM: Mutex<Vec<u8>> = Mutex::new(Vec::new());

struct VecStreamPort;

// SAFETY: `STREAM` is only locked here and after recording has finished, so
// the lock never blocks while the recorder holds its critical section.
unsafe impl StreamPort for VecStreamPort {
    fn write(_channel: u32, data: &[u8]) -> bool {
        STREAM.lock().unwrap().extend_from_slice(data);
        true
    }

    fn read(_buf: &mut [u8]) -> usize {
        0
    }
}

trace_recorder::stream_port!(VecStreamPort);

#[test]
fn test_records_user_event() {
    let success = sys::TRC_SUCCESS as sys::traceResult;

    // SAFETY: Single-threaded use of the recorder, initialized before use;
    // all strings are NUL-terminated and outlive the calls.
    unsafe {
        assert_eq!(sys::xTraceInitialize(), success);
        assert_eq!(sys::xTraceEnable(sys::TRC_START), success);

        let mut channel = core::ptr::null_mut();
        assert_eq!(
            sys::xTraceStringRegister(c"host".as_ptr(), &mut channel),
            success
        );
        assert_eq!(sys::xTracePrint(channel, c"hello".as_ptr()), success);

        assert_eq!(sys::xTraceDisable(), success);
    }

    let stream = STREAM.lock().unwrap().clone();
    std::fs::write(
        std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("host_stream.psf"),
        &stream,
    )
    .unwrap();

    let trace = psf::decode(&stream);

    assert_eq!(u32::from(trace.header.platform), sys::TRACE_KERNEL_VERSION);
    let platform_cfg = core::ffi::CStr::from_bytes_with_nul(sys::TRC_PLATFORM_CFG).unwrap();
    assert_eq!(
        trace.header.platform_cfg.as_bytes(),
        platform_cfg.to_bytes()
    );
    assert_eq!(trace.header.word_size, size_of::<usize>());
    assert_eq!(trace.timestamp.kind, sys::TRC_FREE_RUNNING_32BIT_INCR);
    assert_eq!(trace.timestamp.frequency, 1_000_000);

    let main = trace.entries.iter().find(|entry| entry.symbol == "main");
    let main = main.expect("no entry for the startup task").address;

    for pair in trace.events.windows(2) {
        assert_eq!(
            pair[1].count,
            pair[0].count.wrapping_add(1),
            "lost an event"
        );
        assert!(
            pair[1].timestamp >= pair[0].timestamp,
            "time went backwards"
        );
    }

    let codes: Vec<u32> = trace.events.iter().map(|event| event.code.into()).collect();
    assert_eq!(
        codes,
        [
            sys::PSF_EVENT_TRACE_START,
            sys::PSF_EVENT_OBJ_NAME,
            sys::PSF_EVENT_USER_EVENT + 1,
        ]
    );

    let [start, name, print] = &trace.events[..] else {
        unreachable!()
    };
    assert_eq!(start.word(0), main);
    assert_eq!(name.string(1), "host");
    assert_eq!(print.word(0), name.word(0));
    assert_eq!(print.string(1), "hello");
}
