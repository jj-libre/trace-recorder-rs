//! Stream port that carries the trace to the host and its commands back.

pub mod buffer;

use core::cell::Cell;
use core::ffi::c_void;
use core::slice;

use critical_section::Mutex;

/// The size of a host command.
const COMMAND_SIZE: usize = 8;

/// The part of a host command read so far, and its length.
static COMMAND: Mutex<Cell<([u8; COMMAND_SIZE], usize)>> =
    Mutex::new(Cell::new(([0; COMMAND_SIZE], 0)));

/// Passes `size` bytes at `data` from the recorder to `port`.
///
/// # Safety
///
/// `data` must be valid for reads of `size` bytes, unless `size` is 0.
#[doc(hidden)]
pub unsafe fn write(port: &impl StreamPort, data: *const c_void, size: u32) -> bool {
    if size == 0 {
        return true;
    }
    // SAFETY: Guaranteed by the caller.
    let data = unsafe { slice::from_raw_parts(data.cast::<u8>(), size as usize) };
    port.write(data)
}

/// Reads from `port` until a whole host command arrived, because the recorder
/// ignores partial ones, and copies it to `data`. Returns its size then, and
/// `0` otherwise or if `size` is too small for a command.
///
/// # Safety
///
/// `data` must be valid for writes of `size` bytes.
#[doc(hidden)]
pub unsafe fn read(port: &impl StreamPort, data: *mut c_void, size: u32) -> u32 {
    if (size as usize) < COMMAND_SIZE {
        return 0;
    }
    // SAFETY: Guaranteed by the caller, and `size` is at least `COMMAND_SIZE`.
    let buf = unsafe { &mut *data.cast::<[u8; COMMAND_SIZE]>() };
    let (mut command, mut len) = critical_section::with(|cs| COMMAND.borrow(cs).get());
    len += port.read(&mut command[len..]);
    let read = if len == COMMAND_SIZE {
        *buf = command;
        len = 0;
        COMMAND_SIZE as u32
    } else {
        0
    };
    critical_section::with(|cs| COMMAND.borrow(cs).set((command, len)));
    read
}

/// Receives trace data from the recorder and returns host commands to it.
///
/// Install exactly one with [`stream_port!`](macro@crate::stream_port).
///
/// # Safety
///
/// [`write`](Self::write) is called inside the recorder's critical section,
/// possibly from interrupt handlers, and so is [`begin`](Self::begin).
/// [`read`](Self::read) is called outside of it, when the recorder checks for
/// host commands, so a `write` can interrupt it; state shared between them must
/// be synchronized.
///
/// No method may panic, allocate, or call into the recorder, directly or
/// through traced code. They may only wait for something outside the program,
/// such as a probe, which stalls the recorder meanwhile.
pub unsafe trait StreamPort: Sync {
    /// Writes `data` completely and returns `true`, or writes nothing and
    /// returns `false`. Partial writes corrupt the stream; only a port whose
    /// host can't receive the stream may discard data, also part of it, and
    /// return `true`.
    fn write(&self, data: &[u8]) -> bool;

    /// Reads pending host commands into `buf` and returns the number of bytes
    /// read, at most `buf.len()`, or `0` if nothing is pending. Commands may
    /// arrive in parts.
    fn read(&self, buf: &mut [u8]) -> usize;

    /// Called when tracing starts, right before the recorder writes the trace
    /// header. Does nothing by default.
    fn begin(&self) {}
}

/// Installs a [`StreamPort`] for the recorder, given by the path of a static,
/// a constant, or a unit struct.
///
/// ```ignore
/// trace_recorder::stream_port!(MyStreamPort);
/// ```
#[macro_export]
macro_rules! stream_port {
    ($port:path) => {
        const _: () = {
            fn __trc_rs_port() -> &'static impl $crate::stream_port::StreamPort {
                &$port
            }

            /// # Safety
            ///
            /// `data` must be valid for reads of `size` bytes.
            #[unsafe(no_mangle)]
            unsafe extern "C" fn trc_rs_stream_port_write(
                data: *const ::core::ffi::c_void,
                size: u32,
                _channel: u32,
            ) -> bool {
                // SAFETY: The recorder passes a buffer valid for `size` bytes.
                unsafe { $crate::stream_port::write(__trc_rs_port(), data, size) }
            }

            /// # Safety
            ///
            /// `data` must be valid for writes of `size` bytes.
            #[unsafe(no_mangle)]
            unsafe extern "C" fn trc_rs_stream_port_read(
                data: *mut ::core::ffi::c_void,
                size: u32,
            ) -> u32 {
                // SAFETY: The recorder passes a buffer valid for `size` bytes.
                unsafe { $crate::stream_port::read(__trc_rs_port(), data, size) }
            }

            #[unsafe(no_mangle)]
            extern "C" fn trc_rs_stream_port_begin() {
                $crate::stream_port::StreamPort::begin(__trc_rs_port())
            }

            // Only compile if the signatures match the C declarations.
            let _ = [
                $crate::sys::trc_rs_stream_port_write,
                trc_rs_stream_port_write,
            ];
            let _ = [
                $crate::sys::trc_rs_stream_port_read,
                trc_rs_stream_port_read,
            ];
            let _ = [
                $crate::sys::trc_rs_stream_port_begin,
                trc_rs_stream_port_begin,
            ];
        };
    };
}

#[cfg(test)]
mod tests {
    use core::ptr;

    use super::buffer::{MIN_START_CAPACITY, StreamBuffer};
    use super::{COMMAND_SIZE, read, write};

    #[test]
    fn test_empty_write_succeeds_without_data() {
        let port = StreamBuffer::<MIN_START_CAPACITY>::new();

        // SAFETY: `size` is 0.
        let written = unsafe { write(&port, ptr::null(), 0) };

        assert!(written);
        assert_eq!(port.pop_trace(&mut [0; 1]), 0);
    }

    #[test]
    fn test_read_into_buffer_smaller_than_command_reads_nothing() {
        let port = StreamBuffer::<MIN_START_CAPACITY>::new();
        let _ = port.push_commands(&[0x55; COMMAND_SIZE]);
        let mut buf = [0xAA; COMMAND_SIZE - 1];

        // SAFETY: `buf` is valid for writes of its length.
        let read = unsafe { read(&port, buf.as_mut_ptr().cast(), buf.len() as u32) };

        assert_eq!(read, 0);
        assert_eq!(buf, [0xAA; COMMAND_SIZE - 1]);
    }
}
