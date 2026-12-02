//! Formatted prints whose format is copied into each event.

use super::format::{kinds, placeholders};
use super::{MAX_ARGUMENTS, MAX_FORMAT_LENGTH, UserEventChannel};
use crate::sys;

/// Records a user event on a [`UserEventChannel`] whose text Tracealyzer
/// formats from a printf-style format and up to 5 arguments.
///
/// Tracealyzer formats the text when it shows the trace, so the format uses
/// its placeholders, not Rust's: `%d` (signed), `%u` (unsigned), `%x` and `%X`
/// (hexadecimal), each with an optional width and zero padding such as `%05d`,
/// `%s` for a [`TraceString`](crate::user_event::TraceString), and `%%` for a
/// percent sign. The format must be a string literal or constant of at most
/// 128 bytes without NUL bytes. Other placeholders, a number of arguments that
/// differs from the number of placeholders, or a
/// [`TraceString`](crate::user_event::TraceString) where a number belongs or
/// the other way round fail the build.
///
/// The arguments for numbers are integers of up to 32 bits, signed or
/// unsigned for any number placeholder; see
/// [`PrintfArg`](crate::user_event::format::PrintfArg). The format and the arguments
/// take at most 52 bytes on 32-bit targets and 112 bytes on 64-bit ones; the
/// rest of the format is cut off. For shorter events, see
/// [`fixed_format!`](crate::fixed_format) and
/// [`print_compact!`](crate::print_compact).
///
/// Can be called from interrupt handlers. The event is dropped if tracing
/// isn't running or there's no room for it.
///
/// ```ignore
/// let busy = recorder.trace_string("busy")?;
/// trace_recorder::printf!(channel, "ADC %u: %d mV, %s", id, millivolts, busy);
/// ```
///
/// ```compile_fail
/// fn log(channel: trace_recorder::user_event::UserEventChannel) {
///     trace_recorder::printf!(channel, "%d and %d", 1);
/// }
/// ```
///
/// ```compile_fail
/// fn log(channel: trace_recorder::user_event::UserEventChannel) {
///     trace_recorder::printf!(channel, "%s", 1);
/// }
/// ```
#[macro_export]
macro_rules! printf {
    ($channel:expr, $format:expr $(, $arg:expr)* $(,)?) => {{
        const __KINDS: [bool; <[&str]>::len(&[$(stringify!($arg)),*])] =
            $crate::user_event::printf::check_format($format);
        $crate::user_event::UserEventChannel::printf(
            &$channel,
            $format,
            &$crate::__printf_words!(__KINDS; (0); []; $($arg,)*),
        )
    }};
}

impl UserEventChannel {
    /// Records a formatted user event; see [`printf!`](crate::printf).
    #[doc(hidden)]
    pub fn printf(&self, format: &str, args: &[sys::TraceUnsignedBaseType_t]) {
        let mut words = [0; MAX_ARGUMENTS];
        let count = args.len().min(MAX_ARGUMENTS);
        words[..count].copy_from_slice(&args[..count]);
        // SAFETY: The handle comes from `Recorder::user_event_channel`, `format`
        // is valid for reads of `format.len()` bytes, and `words` holds as many
        // arguments as upstream reads at most.
        unsafe { sys::trc_rs_printf(self.0, format.as_ptr().cast(), format.len(), words.as_ptr()) }
    }
}

/// Panics unless `format` is a valid format for [`printf!`](crate::printf)
/// with `ARGS` arguments. Returns for each placeholder whether it is `%s`.
#[doc(hidden)]
#[must_use]
pub const fn check_format<const ARGS: usize>(format: &str) -> [bool; ARGS] {
    assert!(
        format.len() <= MAX_FORMAT_LENGTH,
        "the format is longer than 128 bytes"
    );
    kinds(&placeholders(
        format,
        MAX_ARGUMENTS,
        "the format has more than 5 placeholders",
    ))
}
