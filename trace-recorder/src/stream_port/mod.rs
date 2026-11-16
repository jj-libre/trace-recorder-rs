//! Stream port that carries the trace to the host and its commands back.

#[cfg(feature = "rtt")]
pub mod rtt;

use core::cell::Cell;

use critical_section::Mutex;

/// The size of a host command.
const COMMAND_SIZE: usize = 8;

/// The part of a host command read so far, and its length.
static COMMAND: Mutex<Cell<([u8; COMMAND_SIZE], usize)>> =
    Mutex::new(Cell::new(([0; COMMAND_SIZE], 0)));

/// Reads from `P` until a whole host command arrived, because the recorder
/// ignores partial ones, and copies it into `buf`. Returns its size then, and
/// `0` otherwise.
#[doc(hidden)]
pub fn read_command<P: StreamPort>(buf: &mut [u8]) -> usize {
    let Some(buf) = buf.get_mut(..COMMAND_SIZE) else {
        return 0;
    };
    let (mut command, mut len) = critical_section::with(|cs| COMMAND.borrow(cs).get());
    len += P::read(&mut command[len..]).min(COMMAND_SIZE - len);
    let read = if len == COMMAND_SIZE {
        buf.copy_from_slice(&command);
        len = 0;
        COMMAND_SIZE
    } else {
        0
    };
    critical_section::with(|cs| COMMAND.borrow(cs).set((command, len)));
    read
}

/// Receives trace data from the recorder and returns host commands to it.
///
/// Install exactly one implementation with [`stream_port!`](macro@crate::stream_port).
///
/// # Safety
///
/// [`write`](Self::write) is called inside the recorder's critical section,
/// possibly from interrupt handlers. [`read`](Self::read) is called outside of
/// it, when the recorder checks for host commands, so a `write` can interrupt
/// it; state shared between the two must be synchronized.
///
/// Neither method may panic, allocate, or call into the recorder, directly or
/// through traced code. They may only wait for something outside the program,
/// such as a probe, which stalls the recorder meanwhile.
pub unsafe trait StreamPort {
    /// Writes `data` completely and returns `true`, or writes nothing and
    /// returns `false`. Partial writes corrupt the stream.
    ///
    /// `core` is the core the data belongs to.
    fn write(core: u32, data: &[u8]) -> bool;

    /// Reads pending host commands into `buf` and returns the number of bytes
    /// read, at most `buf.len()`, or `0` if nothing is pending. Commands may
    /// arrive in parts.
    fn read(buf: &mut [u8]) -> usize;
}

/// Installs a [`StreamPort`] for the recorder.
///
/// ```ignore
/// trace_recorder::stream_port!(MyStreamPort);
/// ```
#[macro_export]
macro_rules! stream_port {
    ($port:ty) => {
        const _: () = {
            /// # Safety
            ///
            /// `data` must be valid for reads of `size` bytes.
            #[unsafe(no_mangle)]
            unsafe extern "C" fn trc_rs_stream_port_write(
                core: u32,
                data: *const ::core::ffi::c_void,
                size: u32,
            ) -> bool {
                if size == 0 {
                    return true;
                }
                // SAFETY: The recorder passes a buffer valid for `size` bytes.
                let data =
                    unsafe { ::core::slice::from_raw_parts(data.cast::<u8>(), size as usize) };
                <$port as $crate::stream_port::StreamPort>::write(core, data)
            }

            /// # Safety
            ///
            /// `data` must be valid for writes of `size` bytes.
            #[unsafe(no_mangle)]
            unsafe extern "C" fn trc_rs_stream_port_read(
                data: *mut ::core::ffi::c_void,
                size: u32,
            ) -> u32 {
                if size == 0 {
                    return 0;
                }
                // SAFETY: The recorder passes a buffer valid for `size` bytes.
                let buf =
                    unsafe { ::core::slice::from_raw_parts_mut(data.cast::<u8>(), size as usize) };
                $crate::stream_port::read_command::<$port>(buf) as u32
            }
        };
    };
}
