//! The symbols the recorder needs from Rust, kept as simple as possible.

use std::ffi::c_void;
use std::slice;
use std::sync::Mutex;
use std::sync::atomic::{AtomicU32, Ordering};

use trace_recorder_sys as sys;

pub static NOW: AtomicU32 = AtomicU32::new(0);

pub const LAST_CORE: u32 = sys::TRC_CFG_CORE_COUNT - 1;

/// The core that `TRC_CFG_GET_CURRENT_CORE()` returns with `two_cores.h`.
pub static CORE: AtomicU32 = AtomicU32::new(LAST_CORE);

static LAST_WRITE: Mutex<(u32, Vec<u8>)> = Mutex::new((0, Vec::new()));

#[unsafe(no_mangle)]
extern "C" fn test_current_core() -> u32 {
    CORE.load(Ordering::Relaxed)
}

#[unsafe(no_mangle)]
extern "C" fn trc_rs_timestamp_now() -> u32 {
    NOW.load(Ordering::Relaxed)
}

#[unsafe(no_mangle)]
extern "C" fn trc_rs_timestamp_frequency_hz() -> u32 {
    1_000_000
}

#[unsafe(no_mangle)]
extern "C" fn trc_rs_critical_section_acquire() -> u64 {
    0
}

#[unsafe(no_mangle)]
extern "C" fn trc_rs_critical_section_release(_: u64) {}

/// # Safety
///
/// `data` must be valid for reads of `size` bytes.
#[unsafe(no_mangle)]
unsafe extern "C" fn trc_rs_stream_port_write(
    data: *const c_void,
    size: u32,
    channel: u32,
) -> bool {
    // SAFETY: The recorder passes a buffer valid for `size` bytes.
    let data = unsafe { slice::from_raw_parts(data.cast::<u8>(), size as usize) };
    *LAST_WRITE.lock().unwrap() = (channel, data.to_vec());
    true
}

#[unsafe(no_mangle)]
extern "C" fn trc_rs_stream_port_read(_: *mut c_void, _: u32) -> u32 {
    0
}

#[unsafe(no_mangle)]
extern "C" fn trc_rs_stream_port_begin() {}

// Only compile if the signatures match the C declarations.
const _: () = {
    let _ = [sys::trc_rs_timestamp_now, trc_rs_timestamp_now];
    let _ = [
        sys::trc_rs_timestamp_frequency_hz,
        trc_rs_timestamp_frequency_hz,
    ];
    let _ = [
        sys::trc_rs_critical_section_acquire,
        trc_rs_critical_section_acquire,
    ];
    let _ = [
        sys::trc_rs_critical_section_release,
        trc_rs_critical_section_release,
    ];
    let _ = [sys::trc_rs_stream_port_write, trc_rs_stream_port_write];
    let _ = [sys::trc_rs_stream_port_read, trc_rs_stream_port_read];
    let _ = [sys::trc_rs_stream_port_begin, trc_rs_stream_port_begin];
};

pub fn init() {
    assert_eq!(
        std::env::var("NEXTEST").as_deref(),
        Ok("1"),
        "the host tests need `cargo nextest run`: the recorder initializes once per process"
    );
    // SAFETY: The symbols above provide what the recorder needs from Rust.
    let result = unsafe { sys::trc_rs_initialize() };
    assert_eq!(result, sys::traceResult::from(sys::TRC_SUCCESS));
}

pub fn enable() {
    // SAFETY: The recorder is initialized.
    let result = unsafe { sys::trc_rs_enable(sys::TRC_START) };
    assert_eq!(result, sys::traceResult::from(sys::TRC_SUCCESS));
}

/// The code and parameters of the event that the recorder wrote last.
pub fn last_event() -> (u32, Vec<sys::TraceUnsignedBaseType_t>) {
    const HEADER_SIZE: usize = size_of::<sys::TraceEvent0_t>();
    const WORD_SIZE: usize = size_of::<sys::TraceUnsignedBaseType_t>();
    let (_, data) = &*LAST_WRITE.lock().unwrap();
    let code = u32::from(u16::from_ne_bytes([data[0], data[1]])) % sys::TRC_RS_EVENT_CODE_LIMIT;
    let params = data[HEADER_SIZE..]
        .chunks_exact(WORD_SIZE)
        .map(|word| sys::TraceUnsignedBaseType_t::from_ne_bytes(word.try_into().unwrap()))
        .collect();
    (code, params)
}

pub fn last_event_code() -> u32 {
    last_event().0
}

/// The channel of the stream port write that came last.
#[allow(dead_code, reason = "not every test binary checks channels")]
pub fn last_channel() -> u32 {
    LAST_WRITE.lock().unwrap().0
}
