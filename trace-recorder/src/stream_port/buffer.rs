//! A stream port that buffers the trace in RAM for any transport.

use core::cell::RefCell;

use critical_section::Mutex;

use super::StreamPort;
use crate::sys;

/// The most bytes the recorder writes at once when tracing starts, which a
/// [`StreamBuffer`] has to hold.
pub const MIN_START_CAPACITY: usize = sys::TRC_RS_START_DATA_SIZE as usize;

/// The most host command bytes a [`StreamBuffer`] holds until the recorder reads
/// them.
const COMMAND_CAPACITY: usize = 32;

/// A stream port that buffers up to `N` bytes of the trace in RAM, for
/// transports the application drives itself, such as a UART.
///
/// ```ignore
/// use trace_recorder::stream_port::buffer::StreamBuffer;
///
/// static TRACE: StreamBuffer<4096> = StreamBuffer::new();
/// trace_recorder::stream_port!(TRACE);
///
/// let mut chunk = [0; 128];
/// let len = TRACE.pop_trace(&mut chunk);
/// uart.write(&chunk[..len]);
///
/// let accepted = TRACE.push_commands(&received);
/// // Push `received[accepted..]` again later.
/// ```
///
/// `N` has to be at least [`MIN_START_CAPACITY`]; smaller buffers don't
/// compile. Events that don't fit are dropped. Needs
/// `TRC_CFG_STREAM_PORT_USE_INTERNAL_BUFFER` 0, the default.
///
/// The buffer is cleared every time tracing starts, so that the start data
/// fits. Data popped before that may still reach the host after the new
/// start.
///
/// [`pop_trace`](Self::pop_trace) and [`push_commands`](Self::push_commands)
/// copy inside a critical section, so keep chunks small, such as 64 to 256
/// bytes. With [`Start::AwaitHost`](crate::Start::AwaitHost),
/// [`Recorder::enable`](crate::Recorder::enable) blocks until the host's start
/// command arrives; [`push_commands`](Self::push_commands) then has to run in
/// an interrupt handler, on another core, or in an independent executor.
#[derive(Debug)]
pub struct StreamBuffer<const N: usize> {
    trace: Mutex<RefCell<Ring<N>>>,
    commands: Mutex<RefCell<Ring<COMMAND_CAPACITY>>>,
}

impl<const N: usize> StreamBuffer<N> {
    #[allow(
        clippy::absurd_extreme_comparisons,
        reason = "MIN_START_CAPACITY is 0 with the recorder disabled"
    )]
    const VALID: () = {
        assert!(
            N >= MIN_START_CAPACITY,
            "the buffer can't hold the data written when tracing starts"
        );
        assert!(
            sys::TRC_RS_USE_INTERNAL_BUFFER == 0,
            "the buffer needs TRC_CFG_STREAM_PORT_USE_INTERNAL_BUFFER 0"
        );
    };

    /// Creates an empty buffer.
    ///
    /// ```compile_fail
    /// use trace_recorder::stream_port::buffer::{StreamBuffer, MIN_START_CAPACITY};
    ///
    /// static TRACE: StreamBuffer<{ MIN_START_CAPACITY - 1 }> = StreamBuffer::new();
    /// ```
    #[must_use]
    pub const fn new() -> Self {
        let () = Self::VALID;
        Self {
            trace: Mutex::new(RefCell::new(Ring::new())),
            commands: Mutex::new(RefCell::new(Ring::new())),
        }
    }

    /// Pops buffered trace bytes into `buf` and returns how many it popped.
    #[must_use = "the popped bytes are lost without their length"]
    pub fn pop_trace(&self, buf: &mut [u8]) -> usize {
        critical_section::with(|cs| self.trace.borrow_ref_mut(cs).pop(buf))
    }

    /// Buffers host command bytes and returns how many fit; push the rest
    /// again later.
    #[must_use = "bytes that don't fit have to be pushed again"]
    pub fn push_commands(&self, bytes: &[u8]) -> usize {
        critical_section::with(|cs| {
            let mut commands = self.commands.borrow_ref_mut(cs);
            let len = bytes.len().min(commands.free());
            commands.push(&bytes[..len]);
            len
        })
    }
}

impl<const N: usize> Default for StreamBuffer<N> {
    fn default() -> Self {
        Self::new()
    }
}

// SAFETY: Both rings are only accessed inside a critical section, which also
// keeps their borrows exclusive. Nothing here blocks, allocates, or calls into
// the recorder.
unsafe impl<const N: usize> StreamPort for StreamBuffer<N> {
    fn write(&self, data: &[u8]) -> bool {
        critical_section::with(|cs| {
            let mut trace = self.trace.borrow_ref_mut(cs);
            let fits = data.len() <= trace.free();
            if fits {
                trace.push(data);
            }
            fits
        })
    }

    fn read(&self, buf: &mut [u8]) -> usize {
        critical_section::with(|cs| self.commands.borrow_ref_mut(cs).pop(buf))
    }

    fn begin(&self) {
        critical_section::with(|cs| self.trace.borrow_ref_mut(cs).clear());
    }
}

#[derive(Debug)]
struct Ring<const N: usize> {
    bytes: [u8; N],
    start: usize,
    len: usize,
}

impl<const N: usize> Ring<N> {
    const fn new() -> Self {
        Self {
            bytes: [0; N],
            start: 0,
            len: 0,
        }
    }

    fn free(&self) -> usize {
        N - self.len
    }

    /// Appends `data`, which has to fit.
    fn push(&mut self, data: &[u8]) {
        let end = wrap::<N>(self.start + self.len);
        let (first, second) = data.split_at(data.len().min(N - end));
        self.bytes[end..end + first.len()].copy_from_slice(first);
        self.bytes[..second.len()].copy_from_slice(second);
        self.len += data.len();
    }

    /// Moves bytes from the front into `buf` and returns their count.
    fn pop(&mut self, buf: &mut [u8]) -> usize {
        let len = buf.len().min(self.len);
        let first = len.min(N - self.start);
        buf[..first].copy_from_slice(&self.bytes[self.start..self.start + first]);
        buf[first..len].copy_from_slice(&self.bytes[..len - first]);
        self.start = wrap::<N>(self.start + len);
        self.len -= len;
        len
    }

    fn clear(&mut self) {
        self.start = 0;
        self.len = 0;
    }
}

/// Maps an index below `2 * N` into the ring.
fn wrap<const N: usize>(index: usize) -> usize {
    if index >= N { index - N } else { index }
}

#[cfg(test)]
mod tests {
    use super::{MIN_START_CAPACITY, Ring, StreamBuffer};

    #[test]
    fn test_default_buffer_is_empty() {
        let buffer = StreamBuffer::<MIN_START_CAPACITY>::default();

        let popped = buffer.pop_trace(&mut [0; 8]);

        assert_eq!(popped, 0);
    }

    #[test]
    fn test_ring_pops_oldest_bytes_first() {
        let mut ring = Ring::<4>::new();
        ring.push(&[1, 2, 3]);
        let mut buf = [0; 2];

        let popped = ring.pop(&mut buf);

        assert_eq!((popped, buf), (2, [1, 2]));
    }

    /// Holds `[3, 4, 5, 6]`, wrapped around the end of its bytes.
    fn wrapped_ring() -> Ring<4> {
        let mut ring = Ring::<4>::new();
        ring.push(&[1, 2, 3]);
        ring.pop(&mut [0; 2]);
        ring.push(&[4, 5, 6]);
        ring
    }

    #[test]
    fn test_ring_pops_in_order_across_wrap() {
        let mut ring = wrapped_ring();
        let mut buf = [0; 4];

        let popped = ring.pop(&mut buf);

        assert_eq!((popped, buf), (4, [3, 4, 5, 6]));
    }

    #[test]
    fn test_full_ring_has_no_space() {
        let ring = wrapped_ring();

        let free = ring.free();

        assert_eq!(free, 0);
    }

    #[test]
    fn test_ring_is_empty_after_popping_all_bytes() {
        let mut ring = wrapped_ring();
        ring.pop(&mut [0; 4]);

        let popped = ring.pop(&mut [0; 4]);

        assert_eq!(popped, 0);
    }

    #[test]
    fn test_zero_capacity_ring_has_no_space() {
        let mut ring = Ring::<0>::new();

        ring.push(&[]);

        assert_eq!(ring.free(), 0);
    }

    #[test]
    fn test_zero_capacity_ring_pops_nothing() {
        let mut ring = Ring::<0>::new();

        let popped = ring.pop(&mut [0; 4]);

        assert_eq!(popped, 0);
    }
}
