//! Prints with a format registered once, so that each event holds only the
//! format's handle.

use super::format::placeholders;
use super::{MAX_FIXED_ARGUMENTS, MAX_SYMBOL_LENGTH, PrintfArg, UserEventChannel, sealed};
use crate::{CreateError, Recorder, sys};

impl<S> Recorder<S> {
    /// Registers a format for [`UserEventChannel::print_fixed`]; see
    /// [`fixed_format!`](crate::fixed_format).
    #[doc(hidden)]
    pub fn register_fixed_format<const SIGNATURE: u8>(
        &self,
        format: &str,
    ) -> Result<FixedFormat<SIGNATURE>, CreateError> {
        self.register_string(format).map(FixedFormat)
    }
}

impl UserEventChannel {
    /// Records a user event on this channel whose text Tracealyzer formats
    /// from a [`FixedFormat`] and `args`, a tuple with one argument per
    /// placeholder.
    ///
    /// Unlike [`printf!`](crate::printf), the event holds only the handles of
    /// the channel and the format and the arguments, not the format's text.
    ///
    /// Can be called from interrupt handlers. The event is dropped if tracing
    /// isn't running or there's no room for it.
    ///
    /// ```compile_fail
    /// fn log(
    ///     channel: trace_recorder::user_event::UserEventChannel,
    ///     reading: trace_recorder::fixed_format_type!("%u"),
    /// ) {
    ///     channel.print_fixed(reading, (1, 2));
    /// }
    /// ```
    ///
    /// ```compile_fail
    /// fn log(
    ///     channel: trace_recorder::user_event::UserEventChannel,
    ///     reading: trace_recorder::fixed_format_type!("%s"),
    /// ) {
    ///     channel.print_fixed(reading, (1,));
    /// }
    /// ```
    pub fn print_fixed<const SIGNATURE: u8>(
        &self,
        format: FixedFormat<SIGNATURE>,
        args: impl FixedArgs<SIGNATURE>,
    ) {
        let (words, count) = args.words();
        // SAFETY: Both handles come from `Recorder::register_string`, and
        // `words` holds `count` arguments.
        unsafe { sys::trc_rs_print_fixed(self.0, format.0, count, words.as_ptr()) }
    }
}

/// A format registered with [`fixed_format!`](crate::fixed_format) for
/// [`UserEventChannel::print_fixed`].
///
/// `SIGNATURE` encodes the placeholders: bit `n` marks `n` placeholders, and
/// bit `i < n` is set if placeholder `i` is `%s`. Name the type with
/// [`fixed_format_type!`](crate::fixed_format_type). Formats with the same
/// placeholders have the same type.
#[derive(Clone, Copy, Debug)]
pub struct FixedFormat<const SIGNATURE: u8>(sys::TraceStringHandle_t);

// SAFETY: The handle is null or points into the recorder's entry table,
// which lives for the whole program. It is only passed to
// `trc_rs_print_fixed`, which runs inside the recorder's critical section.
unsafe impl<const SIGNATURE: u8> Send for FixedFormat<SIGNATURE> {}
// SAFETY: See `Send`.
unsafe impl<const SIGNATURE: u8> Sync for FixedFormat<SIGNATURE> {}

/// Registers a format for [`UserEventChannel::print_fixed`] and returns a
/// `Result<FixedFormat<_>, CreateError>`.
///
/// The format has the placeholders of [`printf!`](crate::printf), but at most
/// 4 of them, and must be a string literal or constant without NUL bytes of
/// at most `TRC_CFG_ENTRY_SYMBOL_MAX_LENGTH` bytes, 28 by default. Anything
/// else fails the build.
///
/// Each call registers the format again and uses one slot of the recorder's
/// entry table; this fails if the table is full. So create formats once, at
/// startup, not in a loop. A format registered while tracing runs gets its
/// text in Tracealyzer only if the event that records the text isn't dropped;
/// otherwise Tracealyzer can't show the events that use it. So register
/// formats before tracing starts.
///
/// Name the type of a format with [`fixed_format_type!`](crate::fixed_format_type),
/// using a constant for the format:
///
/// ```ignore
/// const READING: &str = "ADC %u: %d mV";
/// type Reading = trace_recorder::fixed_format_type!(READING);
///
/// let reading: Reading = trace_recorder::fixed_format!(recorder, READING)?;
/// channel.print_fixed(reading, (id, millivolts));
/// ```
#[macro_export]
macro_rules! fixed_format {
    ($recorder:expr, $format:expr $(,)?) => {
        $recorder.register_fixed_format::<{ $crate::user_event::fixed_signature($format) }>($format)
    };
}

/// The type of the [`FixedFormat`] that [`fixed_format!`](crate::fixed_format)
/// returns for a format.
#[macro_export]
macro_rules! fixed_format_type {
    ($format:expr $(,)?) => {
        $crate::user_event::FixedFormat<{ $crate::user_event::fixed_signature($format) }>
    };
}

/// Panics unless `format` is a valid format for
/// [`fixed_format!`](crate::fixed_format). Returns the signature of its
/// [`FixedFormat`].
#[doc(hidden)]
pub const fn fixed_signature(format: &str) -> u8 {
    assert!(
        format.len() <= MAX_SYMBOL_LENGTH,
        "the format is longer than TRC_CFG_ENTRY_SYMBOL_MAX_LENGTH"
    );
    let placeholders = placeholders(
        format,
        MAX_FIXED_ARGUMENTS,
        "the format has more than 4 placeholders",
    );
    let mut signature = 1 << placeholders.count;
    let mut i = 0;
    while i < placeholders.strings.len() {
        if placeholders.strings[i] {
            signature += 1 << i;
        }
        i += 1;
    }
    signature
}

/// The arguments of [`UserEventChannel::print_fixed`] for a format with the
/// signature `SIGNATURE`: a tuple with a [`PrintfArg`] for each placeholder.
#[diagnostic::on_unimplemented(
    message = "the arguments `{Self}` don't fit the placeholders of this fixed format",
    note = "pass a tuple with one argument per placeholder: a `TraceString` for `%s`, an integer of up to 32 bits for the others"
)]
pub trait FixedArgs<const SIGNATURE: u8>: sealed::Sealed {
    /// Converts the arguments to the words the recorder stores and returns
    /// them with their number.
    #[doc(hidden)]
    fn words(self) -> ([sys::TraceUnsignedBaseType_t; MAX_FIXED_ARGUMENTS], usize);
}

impl sealed::Sealed for () {}
impl<A> sealed::Sealed for (A,) {}
impl<A, B> sealed::Sealed for (A, B) {}
impl<A, B, C> sealed::Sealed for (A, B, C) {}
impl<A, B, C, D> sealed::Sealed for (A, B, C, D) {}

/// Implements `FixedArgs` for each tuple of up to 4 arguments and each choice
/// of number or string per argument, walking the tree of these choices.
macro_rules! fixed_args {
    (@impl $signature:expr; $($arg:ident $string:tt $index:tt)*) => {
        impl<$($arg: PrintfArg<$string>),*> FixedArgs<{ $signature }> for ($($arg,)*) {
            #[allow(unused_mut)]
            fn words(self) -> ([sys::TraceUnsignedBaseType_t; MAX_FIXED_ARGUMENTS], usize) {
                let mut words = [0; MAX_FIXED_ARGUMENTS];
                let mut count = 0;
                $(
                    words[$index] = self.$index.word();
                    count += 1;
                )*
                (words, count)
            }
        }
    };
    (@node [$($done:tt)*] $strings:expr; $count:expr; []) => {
        fixed_args!(@impl $strings | (1 << $count); $($done)*);
    };
    (@node [$($done:tt)*] $strings:expr; $count:expr; [$arg:ident $index:tt $($rest:tt)*]) => {
        fixed_args!(@impl $strings | (1 << $count); $($done)*);
        fixed_args!(@node [$($done)* $arg false $index] $strings; $count + 1; [$($rest)*]);
        fixed_args!(@node [$($done)* $arg true $index] $strings | (1 << $count); $count + 1; [$($rest)*]);
    };
}

fixed_args!(@node [] 0u8; 0; [A 0 B 1 C 2 D 3]);
