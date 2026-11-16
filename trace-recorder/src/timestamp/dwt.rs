//! The DWT cycle counter of Cortex-M3 and later.

use core::sync::atomic::{AtomicU32, Ordering};

use cortex_m::peripheral::{DCB, DWT};

use super::TimestampSource;

/// DEMCR.TRCENA, the global enable of the DWT.
const DEMCR_TRCENA: u32 = 1 << 24;
/// DWT_CTRL.CYCCNTENA, the enable of the cycle counter.
const DWT_CTRL_CYCCNTENA: u32 = 1 << 0;

static FREQUENCY_HZ: AtomicU32 = AtomicU32::new(0);

/// The DWT cycle counter, which counts at the core clock.
///
/// ```ignore
/// use trace_recorder::timestamp::dwt::Dwt;
///
/// trace_recorder::timestamp_source!(Dwt);
///
/// assert!(Dwt::enable(clocks.sysclk().raw()));
/// ```
///
/// Needs the feature `cortex-m-dwt`. Each core has its own counter, so this
/// only supports a single core. Nothing else may reset or stop the counter
/// while tracing; for example, RTIC's DWT/SysTick monotonic resets it when it
/// starts, so it has to start first.
#[derive(Debug)]
pub struct Dwt;

impl Dwt {
    /// Starts the cycle counter, which counts at the core clock `frequency_hz`.
    ///
    /// Call it after configuring the clocks and before
    /// [`Recorder::enable`](crate::Recorder::enable); the core clock must stay
    /// at `frequency_hz` while tracing. Returns `false` and starts nothing if
    /// `frequency_hz` is 0 or the core has no cycle counter.
    #[must_use = "the counter doesn't run if this returns `false`"]
    pub fn enable(frequency_hz: u32) -> bool {
        if frequency_hz == 0 {
            return false;
        }
        let started = critical_section::with(|_| {
            enable_trace();
            DWT::unlock();
            if !DWT::has_cycle_counter() {
                return false;
            }
            // SAFETY: Only sets CYCCNTENA, as `DWT::enable_cycle_counter` does;
            // other users of the DWT set it the same way.
            unsafe { (*DWT::PTR).ctrl.modify(|ctrl| ctrl | DWT_CTRL_CYCCNTENA) };
            true
        });
        if started {
            FREQUENCY_HZ.store(frequency_hz, Ordering::Relaxed);
        }
        started
    }
}

/// Sets DEMCR.TRCENA, as `DCB::enable_trace` does. J-Link clears it when it
/// disconnects, which stops the DWT and makes its registers unreadable.
fn enable_trace() {
    // SAFETY: Only sets TRCENA, as `DCB::enable_trace` does; a debugger may
    // change DEMCR at any time anyway.
    unsafe {
        let dcb = &*DCB::PTR;
        if dcb.demcr.read() & DEMCR_TRCENA == 0 {
            dcb.demcr.modify(|demcr| demcr | DEMCR_TRCENA);
        }
    }
}

// SAFETY: `now` and `frequency_hz` only access registers and an atomic; they
// don't panic, block, or call into the recorder.
unsafe impl TimestampSource for Dwt {
    fn now(&self) -> u32 {
        enable_trace();
        DWT::cycle_count()
    }

    fn frequency_hz(&self) -> u32 {
        FREQUENCY_HZ.load(Ordering::Relaxed)
    }
}
