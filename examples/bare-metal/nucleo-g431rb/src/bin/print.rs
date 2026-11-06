//! Streams a user event every 100 ms once Tracealyzer starts recording.

#![no_std]
#![no_main]

use cortex_m_rt::entry;
use trace_recorder::sys;

#[entry]
fn main() -> ! {
    let mut delay = nucleo_g431rb::init();

    let mut channel = core::ptr::null_mut();
    // SAFETY: The recorder is initialized before use; strings are NUL-terminated
    // and 'static.
    unsafe {
        sys::xTraceInitialize();
        sys::xTraceEnable(sys::TRC_START_FROM_HOST);
        sys::xTraceStringRegister(c"main".as_ptr(), &mut channel);
    }

    loop {
        // SAFETY: `channel` was registered above. Without a kernel, the
        // application has to poll for host commands itself.
        unsafe {
            sys::xTracePrint(channel, c"tick".as_ptr());
            sys::xTraceTzCtrl();
        }
        delay.delay_ms(100);
    }
}
