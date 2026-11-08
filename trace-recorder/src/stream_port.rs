//! Stream port that carries the trace to the host and its commands back.

#[cfg(feature = "rtt")]
mod rtt;

#[cfg(feature = "rtt")]
pub use rtt::Rtt;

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
/// Neither method may panic, block, allocate, or call into the recorder,
/// directly or through traced code.
pub unsafe trait StreamPort {
    /// Writes `data` completely and returns `true`, or writes nothing and
    /// returns `false`. Partial writes corrupt the stream.
    ///
    /// `channel` is the core the data belongs to.
    fn write(channel: u32, data: &[u8]) -> bool;

    /// Reads pending host commands into `buf` and returns the number of bytes
    /// read, or `0` if nothing is pending.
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
                channel: u32,
                data: *const ::core::ffi::c_void,
                size: u32,
            ) -> bool {
                if size == 0 {
                    return true;
                }
                // SAFETY: The recorder passes a buffer valid for `size` bytes.
                let data =
                    unsafe { ::core::slice::from_raw_parts(data.cast::<u8>(), size as usize) };
                <$port as $crate::stream_port::StreamPort>::write(channel, data)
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
                let read = <$port as $crate::stream_port::StreamPort>::read(buf).min(buf.len());
                read as u32
            }
        };
    };
}
