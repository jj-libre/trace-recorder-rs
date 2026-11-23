//! User events, shown in Tracealyzer grouped by channel.

use crate::{CreateError, Recorder, sys};

impl<S> Recorder<S> {
    /// Registers a user event channel.
    ///
    /// Each channel uses one slot of the recorder's entry table; this fails if
    /// the table is full. The name ends at its first NUL byte, if any, and
    /// long names are truncated.
    ///
    /// Does nothing if user events are disabled.
    pub fn user_event_channel(&self, name: &str) -> Result<UserEventChannel, CreateError> {
        self.register_string(name).map(UserEventChannel)
    }

    /// Registers a string for the `%s` placeholder of [`printf!`](crate::printf).
    ///
    /// Each string uses one slot of the recorder's entry table, even if the
    /// same text is registered again; this fails if the table is full. The
    /// text ends at its first NUL byte, if any, and long text is truncated.
    ///
    /// Does nothing if user events are disabled.
    pub fn trace_string(&self, text: &str) -> Result<TraceString, CreateError> {
        self.register_string(text).map(TraceString)
    }

    fn register_string(&self, text: &str) -> Result<sys::TraceStringHandle_t, CreateError> {
        crate::recorder::create(|handle| {
            // SAFETY: The recorder is initialized, `text` is valid for reads of
            // `text.len()` bytes, and `handle` is valid for writes.
            unsafe { sys::trc_rs_string_register(text.as_ptr().cast(), text.len(), handle) }
        })
    }
}

/// A user event channel, returned by [`Recorder::user_event_channel`].
#[derive(Clone, Copy, Debug)]
pub struct UserEventChannel(sys::TraceStringHandle_t);

// SAFETY: The handle is null or points into the recorder's entry table,
// which lives for the whole program. It is only passed to `trc_rs_print` and
// `trc_rs_printf`, which run inside the recorder's critical section.
unsafe impl Send for UserEventChannel {}
// SAFETY: See `Send`.
unsafe impl Sync for UserEventChannel {}

impl UserEventChannel {
    /// Records `message` as a user event on this channel. The message ends at
    /// its first NUL byte, if any, and long messages are truncated.
    ///
    /// Can be called from interrupt handlers. The event is dropped if tracing
    /// isn't running or there's no room for it.
    pub fn print(&self, message: &str) {
        // SAFETY: The handle comes from `Recorder::user_event_channel`, and `message` is
        // valid for reads of `message.len()` bytes.
        unsafe { sys::trc_rs_print(self.0, message.as_ptr().cast(), message.len()) }
    }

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

/// A string for the `%s` placeholder of [`printf!`](crate::printf), returned
/// by [`Recorder::trace_string`].
#[derive(Clone, Copy, Debug)]
pub struct TraceString(sys::TraceStringHandle_t);

// SAFETY: The handle is null or points into the recorder's entry table,
// which lives for the whole program. It is only recorded as an argument and
// never dereferenced.
unsafe impl Send for TraceString {}
// SAFETY: See `Send`.
unsafe impl Sync for TraceString {}

const MAX_ARGUMENTS: usize = sys::TRC_RS_PRINTF_MAX_ARGS as usize;
const MAX_FORMAT_LENGTH: usize = sys::TRC_RS_PRINT_MAX_LENGTH as usize;

/// Records a user event on a [`UserEventChannel`] whose text Tracealyzer
/// formats from a printf-style format and up to 5 arguments.
///
/// Tracealyzer formats the text when it shows the trace, so the format uses
/// its placeholders, not Rust's: `%d` (signed), `%u` (unsigned), `%x` and `%X`
/// (hexadecimal), each with an optional width and zero padding such as `%05d`,
/// `%s` for a [`TraceString`], and `%%` for a percent sign. The format must be
/// a string literal of at most 128 bytes without NUL bytes. Other
/// placeholders, a number of arguments that differs from the number of
/// placeholders, or a [`TraceString`] where a number belongs or the other way
/// round fail the build.
///
/// The arguments for numbers are integers of up to 32 bits, signed or
/// unsigned for any number placeholder; see [`PrintfArg`]. The format and the
/// arguments take at most 52 bytes on 32-bit
/// targets and 112 bytes on 64-bit ones; the rest of the format is cut off.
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
    ($channel:expr, $format:literal $(, $arg:expr)* $(,)?) => {{
        const __KINDS: [bool; <[&str]>::len(&[$(stringify!($arg)),*])] =
            $crate::user_event::check_format($format);
        $crate::user_event::UserEventChannel::printf(
            &$channel,
            $format,
            &$crate::__printf_words!(__KINDS; (0); []; $($arg,)*),
        )
    }};
}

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
            [$($word,)* $crate::user_event::word::<{ $kinds[$($index)*] }, _>($arg),];
            $($rest,)*
        )
    };
}

/// Panics unless `format` is a valid format for [`printf!`](crate::printf)
/// with `ARGS` arguments. Returns for each placeholder whether it is `%s`.
#[doc(hidden)]
pub const fn check_format<const ARGS: usize>(format: &str) -> [bool; ARGS] {
    let bytes = format.as_bytes();
    assert!(
        bytes.len() <= MAX_FORMAT_LENGTH,
        "the format is longer than 128 bytes"
    );
    let mut kinds = [false; ARGS];
    let mut placeholders = 0;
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
                assert!(
                    placeholders < ARGS,
                    "the number of arguments differs from the number of placeholders"
                );
                kinds[placeholders] = string;
                placeholders += 1;
            }
            _ => {}
        }
        i += 1;
    }
    assert!(
        placeholders <= MAX_ARGUMENTS,
        "the format has more than 5 placeholders"
    );
    assert!(
        placeholders == ARGS,
        "the number of arguments differs from the number of placeholders"
    );
    kinds
}

/// An argument that [`printf!`](crate::printf) takes: an integer of up to 32
/// bits for `%d`, `%u`, `%x` and `%X` (`STRING` is `false`), or a
/// [`TraceString`] for `%s` (`STRING` is `true`).
#[diagnostic::on_unimplemented(
    message = "`{Self}` doesn't fit this placeholder of `printf!`",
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

mod sealed {
    pub trait Sealed {}
}

macro_rules! printf_arg {
    ($($integer:ty),*) => {$(
        impl sealed::Sealed for $integer {}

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
