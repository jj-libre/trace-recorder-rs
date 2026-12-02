//! The compile-time check of formats and arguments that the formatted prints
//! share.

use super::{MAX_ARGUMENTS, TraceString, sealed};
use crate::sys;

/// Converts each argument of [`printf!`](crate::printf) to a word, checking it
/// against the kind of its placeholder.
#[doc(hidden)]
#[macro_export]
macro_rules! __printf_words {
    ($kinds:ident; ($($index:tt)*); [$($word:expr,)*];) => {
        [$($word,)*]
    };
    ($kinds:ident; ($($index:tt)*); [$($word:expr,)*]; $arg:expr, $($rest:expr,)*) => {
        $crate::__printf_words!(
            $kinds;
            ($($index)* + 1);
            [$($word,)* $crate::user_event::format::word::<{ $kinds[$($index)*] }, _>($arg),];
            $($rest,)*
        )
    };
}

/// The placeholders of a format: how many there are, and for each whether it
/// is `%s`.
pub(super) struct Placeholders {
    pub(super) count: usize,
    pub(super) strings: [bool; MAX_ARGUMENTS],
}

/// Panics with `too_many` if `format` has more than `max` placeholders, which
/// must be at most `MAX_ARGUMENTS`, and unless all its placeholders are valid
/// and it has no NUL bytes.
pub(super) const fn placeholders(format: &str, max: usize, too_many: &str) -> Placeholders {
    let bytes = format.as_bytes();
    let mut placeholders = Placeholders {
        count: 0,
        strings: [false; MAX_ARGUMENTS],
    };
    let mut i = 0;
    while i < bytes.len() {
        match bytes[i] {
            0 => panic!("the format contains a NUL byte"),
            b'%' if i + 1 < bytes.len() && bytes[i + 1] == b'%' => i += 1,
            b'%' => {
                i += 1;
                let width = i;
                while i < bytes.len() && bytes[i].is_ascii_digit() {
                    i += 1;
                }
                assert!(
                    i < bytes.len() && matches!(bytes[i], b'd' | b'u' | b'x' | b'X' | b's'),
                    "the format has a placeholder other than %d, %u, %x, %X, %s or %%"
                );
                let string = bytes[i] == b's';
                assert!(!string || i == width, "the format has a width for %s");
                assert!(placeholders.count < max, "{}", too_many);
                placeholders.strings[placeholders.count] = string;
                placeholders.count += 1;
            }
            _ => {}
        }
        i += 1;
    }
    placeholders
}

/// Panics unless `placeholders` has `ARGS` placeholders. Returns for each
/// whether it is `%s`.
pub(super) const fn kinds<const ARGS: usize>(placeholders: &Placeholders) -> [bool; ARGS] {
    assert!(
        placeholders.count == ARGS,
        "the number of arguments differs from the number of placeholders"
    );
    let mut kinds = [false; ARGS];
    let mut i = 0;
    while i < ARGS {
        kinds[i] = placeholders.strings[i];
        i += 1;
    }
    kinds
}

/// An argument that [`printf!`](crate::printf),
/// [`UserEventChannel::print_fixed`](super::UserEventChannel::print_fixed) and
/// [`print_compact!`](crate::print_compact) take: an integer of up to 32 bits
/// for `%d`, `%u`, `%x` and `%X`, or a [`TraceString`] for `%s`.
#[diagnostic::on_unimplemented(
    message = "`{Self}` doesn't fit this placeholder",
    note = "`%s` takes a `TraceString`; `%d`, `%u`, `%x` and `%X` take an integer of up to 32 bits"
)]
pub trait PrintfArg<const STRING: bool>: sealed::Sealed {
    /// Converts the argument to the word the recorder stores; signed integers
    /// are sign-extended.
    #[doc(hidden)]
    fn word(self) -> sys::TraceUnsignedBaseType_t;
}

/// Converts an argument of [`printf!`](crate::printf) for a placeholder of
/// the kind `STRING`.
///
/// ```compile_fail
/// fn log(channel: trace_recorder::user_event::UserEventChannel, text: trace_recorder::user_event::TraceString) {
///     trace_recorder::printf!(channel, "%d", text);
/// }
/// ```
#[doc(hidden)]
pub fn word<const STRING: bool, T: PrintfArg<STRING>>(arg: T) -> sys::TraceUnsignedBaseType_t {
    arg.word()
}

macro_rules! printf_arg {
    ($($integer:ty),*) => {$(
        impl sealed::Sealed for $integer {}

        #[allow(clippy::cast_lossless, reason = "signed integers are sign-extended")]
        impl PrintfArg<false> for $integer {
            fn word(self) -> sys::TraceUnsignedBaseType_t {
                self as sys::TraceUnsignedBaseType_t
            }
        }
    )*};
}

printf_arg!(u8, u16, u32, i8, i16, i32);

impl sealed::Sealed for TraceString {}

impl PrintfArg<true> for TraceString {
    fn word(self) -> sys::TraceUnsignedBaseType_t {
        self.0.addr() as sys::TraceUnsignedBaseType_t
    }
}
