//! A [`trace-recorder`](https://docs.rs/trace-recorder) stream port over RTT
//! channels from [`rtt-target`](https://crates.io/crates/rtt-target): [`Rtt`].
//!
//! ```ignore
//! let channels = rtt_target::rtt_init! {
//!     up: {
//!         0: { size: 256, name: "Terminal" }
//!         1: { size: 2048, name: "TzData" }
//!     }
//!     down: {
//!         0: { size: 16, name: "Terminal" }
//!         1: { size: 32, name: "TzCtrl" }
//!     }
//! };
//! trace_recorder_rtt::Rtt::init(channels.up.1, channels.down.1);
//!
//! trace_recorder::stream_port!(trace_recorder_rtt::Rtt);
//! ```

#![no_std]

use core::cell::RefCell;

use critical_section::Mutex;
use rtt_target::{ChannelMode, DownChannel, UpChannel};
use trace_recorder::stream_port::StreamPort;

static CHANNELS: Mutex<RefCell<Option<(UpChannel, DownChannel)>>> = Mutex::new(RefCell::new(None));

/// A stream port over the RTT channels the application creates with
/// `rtt-target`. Tracealyzer expects the channels at index 1 by default.
///
/// Every time tracing starts, the recorder writes the trace header and its
/// entry table, retrying until the up channel takes them. With
/// [`Start::FromHost`](trace_recorder::Start::FromHost), that happens when
/// Tracealyzer starts recording, so the probe drains the channel; it still
/// stalls if the probe stops reading. With
/// [`Start::Now`](trace_recorder::Start::Now) and no probe reading, all of it
/// has to fit into the channel.
///
/// Writes don't block: each one sets the up channel to `NoBlockSkip` first,
/// because a probe may change the mode. Only a probe that switches it to a
/// blocking mode during a write can make that write wait for it.
#[derive(Debug)]
pub struct Rtt;

impl Rtt {
    /// Hands the channels to the stream port. Call it before
    /// [`init`](trace_recorder::init); writes fail until then.
    pub fn init(up: UpChannel, down: DownChannel) {
        critical_section::with(|cs| {
            CHANNELS.replace(cs, Some((up, down)));
        });
    }
}

// SAFETY: The channels are only accessed inside a critical section, and the
// RTT calls don't panic or call into the recorder. They only wait if a probe
// switches the up channel to a blocking mode during a write.
unsafe impl StreamPort for Rtt {
    fn write(&self, data: &[u8]) -> bool {
        critical_section::with(|cs| {
            CHANNELS.borrow_ref_mut(cs).as_mut().is_some_and(|(up, _)| {
                // Only this mode writes all or nothing, and a probe may change
                // it.
                up.set_mode(ChannelMode::NoBlockSkip);
                up.write(data) == data.len()
            })
        })
    }

    fn read(&self, buf: &mut [u8]) -> usize {
        critical_section::with(|cs| {
            CHANNELS
                .borrow_ref_mut(cs)
                .as_mut()
                .map_or(0, |(_, down)| down.read(buf))
        })
    }
}
