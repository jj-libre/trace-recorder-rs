//! The ITM as a stream port.

use cortex_m::peripheral::itm::Stim;
use cortex_m::peripheral::{DCB, ITM};
use trace_recorder::stream_port::StreamPort;

/// DEMCR.TRCENA, the global enable of the ITM.
const DEMCR_TRCENA: u32 = 1 << 24;
/// ITM_TCR.ITMENA, the enable of the ITM.
const ITM_TCR_ITMENA: u32 = 1 << 0;

/// A stream port on a stimulus port of the ITM, which a debug probe reads
/// through SWO or a parallel trace port. It only sends, so tracing has to start
/// with [`Start::Now`](trace_recorder::Start::Now), and the probe has to
/// capture from reset to receive the trace header.
///
/// The probe enables the ITM, the stimulus port, and the trace output; until
/// then, and whenever it disables them, the port discards the trace, also the
/// rest of a write it disables midway. Writes wait while the stimulus port's
/// FIFO is full, which stalls the recorder until the probe drains it; a higher
/// SWO baud rate shortens that. The ITM keeps its configuration across a system
/// reset, so without a probe draining it, the first write after the reset, in
/// [`Recorder::enable`](trace_recorder::Recorder::enable), may wait forever.
///
/// While tracing, nothing else may write to the stimulus port, and nothing may
/// hold a reference to the port, TER, TCR, or DEMCR, such as one through the
/// `ITM` or `DCB` peripheral.
#[derive(Debug)]
pub struct Itm {
    port: u8,
}

impl Itm {
    /// The stream port on stimulus port `port`, which the probe has to enable.
    /// Port 0 usually carries text output; TraceRecorder's own ITM stream port
    /// uses port 1.
    #[must_use]
    pub const fn new(port: u8) -> Self {
        Self { port }
    }

    /// Sends `data`, or the part of it before the stimulus port is disabled.
    /// Call it inside a critical section.
    fn send(&self, data: &[u8]) {
        // SAFETY: Inside the critical section, no other `send` references the
        // stimulus port, and while tracing, nothing else does either.
        let stim = unsafe { &mut (*ITM::PTR).stim[usize::from(self.port)] };
        let mut words = data.chunks_exact(4);
        for word in &mut words {
            if !self.wait(stim) {
                return;
            }
            stim.write_u32(u32::from_le_bytes([word[0], word[1], word[2], word[3]]));
        }
        for &byte in words.remainder() {
            if !self.wait(stim) {
                return;
            }
            stim.write_u8(byte);
        }
    }

    /// Waits until the stimulus port takes data, and returns `false` if it is
    /// disabled while full.
    fn wait(&self, stim: &Stim) -> bool {
        while !stim.is_fifo_ready() {
            if !self.is_enabled() {
                return false;
            }
        }
        true
    }

    fn is_enabled(&self) -> bool {
        // SAFETY: Only reads DEMCR, TCR, and TER, which nothing else references
        // mutably while tracing.
        unsafe {
            (*DCB::PTR).demcr.read() & DEMCR_TRCENA != 0
                && (*ITM::PTR).tcr.read() & ITM_TCR_ITMENA != 0
                && (*ITM::PTR).ter[usize::from(self.port / 32)].read() & (1 << (self.port % 32))
                    != 0
        }
    }
}

// SAFETY: Neither method panics, allocates, or calls into the recorder; `write`
// only waits for the probe to drain the ITM.
unsafe impl StreamPort for Itm {
    fn write(&self, data: &[u8]) -> bool {
        critical_section::with(|_| self.send(data));
        true
    }

    fn read(&self, _buf: &mut [u8]) -> usize {
        0
    }
}
