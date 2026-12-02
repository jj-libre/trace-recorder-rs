//! Prints whose channel and format Tracealyzer reads from the program's ELF
//! file.

use super::MAX_FIXED_ARGUMENTS;
use super::format::{kinds, placeholders};
use crate::{Recorder, sys};

impl<S> Recorder<S> {
    /// Registers this program's ELF file, from which Tracealyzer reads the
    /// channels and formats of [`print_compact!`](crate::print_compact).
    ///
    /// Tracealyzer looks for a file with exactly this name in the folders of
    /// its "Definition File Paths" setting, so pass the file's name, such as
    /// `env!("CARGO_BIN_NAME")`, and add its folder there. The file must be
    /// the one the target runs, at the addresses the ELF gives. An ELF file
    /// registered while tracing runs reaches Tracealyzer only if the event that
    /// records its name isn't dropped, so register it before tracing starts.
    ///
    /// Uses one slot of the recorder's entry table.
    ///
    /// Does nothing if the recorder is disabled.
    ///
    /// # Errors
    ///
    /// - [`ElfError::InvalidName`] if the name is empty, contains a NUL byte,
    ///   or is longer than `TRC_CFG_ENTRY_SYMBOL_MAX_LENGTH` bytes, 28 by
    ///   default, as Tracealyzer wouldn't find the file then.
    /// - [`ElfError::EntryTableFull`] if the entry table is full.
    pub fn register_elf(&self, name: &str) -> Result<(), ElfError> {
        if !crate::recorder::is_whole_entry_name(name) {
            return Err(ElfError::InvalidName);
        }
        // SAFETY: The recorder is initialized, and `name` is valid for reads of
        // `name.len()` bytes.
        let result = unsafe { sys::trc_rs_elf_register(name.as_ptr().cast(), name.len()) };
        if crate::recorder::succeeded(result) {
            Ok(())
        } else {
            Err(ElfError::EntryTableFull)
        }
    }
}

/// A failed [`Recorder::register_elf`] call.
#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
#[non_exhaustive]
pub enum ElfError {
    /// The name is empty, contains a NUL byte, or is too long.
    #[error("the ELF file's name is empty, contains a NUL byte, or is too long")]
    InvalidName,
    /// The recorder's entry table has no free slot.
    #[error("the recorder's entry table is full")]
    EntryTableFull,
}

/// Records a user event whose channel and format Tracealyzer reads from this
/// program's ELF file, which [`Recorder::register_elf`] names.
///
/// Like [`fixed_format!`](crate::fixed_format), the event holds up to 4
/// arguments but not the text; unlike it, the channel and format use no slots
/// of the recorder's entry table and need no registration. Both are string
/// literals or constants without NUL bytes; the format has the placeholders
/// of [`printf!`](crate::printf), at most 4 of them, and anything else fails
/// the build.
///
/// Tracealyzer can show these events only with the ELF file of the program
/// that recorded them; see [`Recorder::register_elf`].
///
/// Can be called from interrupt handlers. The event is dropped if tracing
/// isn't running or there's no room for it.
///
/// ```ignore
/// recorder.register_elf(env!("CARGO_BIN_NAME"))?;
/// trace_recorder::print_compact!("adc", "ADC %u: %d mV", id, millivolts);
/// ```
///
/// ```compile_fail
/// trace_recorder::print_compact!("adc", "%d and %d", 1);
/// ```
///
/// ```compile_fail
/// trace_recorder::print_compact!("adc", "%s", 1);
/// ```
#[macro_export]
macro_rules! print_compact {
    ($channel:expr, $format:expr $(, $arg:expr)* $(,)?) => {{
        const __KINDS: [bool; <[&str]>::len(&[$(stringify!($arg)),*])] =
            $crate::user_event::compact::check_compact_format($format);
        const _: () = $crate::user_event::compact::check_channel($channel);
        static __CHANNEL: [u8; $channel.len() + 1] = $crate::user_event::compact::nul_terminated($channel);
        static __FORMAT: [u8; $format.len() + 1] = $crate::user_event::compact::nul_terminated($format);
        $crate::user_event::compact::print_compact(
            &__CHANNEL,
            &__FORMAT,
            &$crate::__printf_words!(__KINDS; (0); []; $($arg,)*),
        )
    }};
}

/// Panics unless `format` is a valid format for
/// [`print_compact!`](crate::print_compact) with `ARGS` arguments. Returns for
/// each placeholder whether it is `%s`.
///
/// ```compile_fail
/// trace_recorder::print_compact!("adc", "%d %d %d %d %d", 1, 2, 3, 4, 5);
/// ```
#[doc(hidden)]
#[must_use]
pub const fn check_compact_format<const ARGS: usize>(format: &str) -> [bool; ARGS] {
    kinds(&placeholders(
        format,
        MAX_FIXED_ARGUMENTS,
        "the format has more than 4 placeholders",
    ))
}

/// Panics if the channel of [`print_compact!`](crate::print_compact) contains
/// a NUL byte.
///
/// ```compile_fail
/// trace_recorder::print_compact!("ad\0c", "ready");
/// ```
#[doc(hidden)]
pub const fn check_channel(channel: &str) {
    let bytes = channel.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        assert!(bytes[i] != 0, "the channel contains a NUL byte");
        i += 1;
    }
}

/// `text` followed by a NUL byte; `N` is one more than its length.
#[doc(hidden)]
#[must_use]
pub const fn nul_terminated<const N: usize>(text: &str) -> [u8; N] {
    let bytes = text.as_bytes();
    let mut terminated = [0; N];
    let mut i = 0;
    while i < bytes.len() {
        terminated[i] = bytes[i];
        i += 1;
    }
    terminated
}

/// Records a compact user event; see [`print_compact!`](crate::print_compact).
#[doc(hidden)]
pub fn print_compact(
    channel: &'static [u8],
    format: &'static [u8],
    args: &[sys::TraceUnsignedBaseType_t],
) {
    let mut words = [0; MAX_FIXED_ARGUMENTS];
    let count = args.len().min(MAX_FIXED_ARGUMENTS);
    words[..count].copy_from_slice(&args[..count]);
    // SAFETY: `trc_rs_print_fixed` only records the addresses of `channel` and
    // `format` and the first `count` words of `words`.
    unsafe {
        sys::trc_rs_print_fixed(
            channel.as_ptr().cast_mut().cast(),
            format.as_ptr().cast_mut().cast(),
            count,
            words.as_ptr(),
        );
    }
}
