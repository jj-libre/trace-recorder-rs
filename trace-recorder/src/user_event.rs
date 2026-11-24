//! User events, shown in Tracealyzer grouped by channel.

use crate::{CreateError, Recorder, sys};

impl<S> Recorder<S> {
    /// Registers a user event channel.
    ///
    /// Each channel uses one slot of the recorder's entry table; this fails if
    /// the table is full. The name ends at its first NUL byte, if any, and
    /// long names are truncated. A channel registered while tracing runs gets
    /// its name in Tracealyzer only if the event that records the name isn't
    /// dropped, so register channels before tracing starts.
    ///
    /// Does nothing if user events are disabled.
    pub fn user_event_channel(&self, name: &str) -> Result<UserEventChannel, CreateError> {
        self.register_string(name).map(UserEventChannel)
    }

    /// Registers a string for the `%s` placeholder of [`printf!`](crate::printf)
    /// and [`UserEventChannel::print_fixed`].
    ///
    /// Each string uses one slot of the recorder's entry table, even if the
    /// same text is registered again; this fails if the table is full. The
    /// text ends at its first NUL byte, if any, and long text is truncated. A
    /// string registered while tracing runs gets its text in Tracealyzer only
    /// if the event that records the text isn't dropped, so register strings
    /// before tracing starts.
    ///
    /// Does nothing if user events are disabled.
    pub fn trace_string(&self, text: &str) -> Result<TraceString, CreateError> {
        self.register_string(text).map(TraceString)
    }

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
    /// Uses one slot of the recorder's entry table. Fails with
    /// [`ElfError::InvalidName`] if the name is empty, contains a NUL byte, or
    /// is longer than `TRC_CFG_ENTRY_SYMBOL_MAX_LENGTH` bytes, 28 by default,
    /// as Tracealyzer wouldn't find the file then; with
    /// [`ElfError::EntryTableFull`] if the table is full.
    ///
    /// Does nothing if the recorder is disabled.
    pub fn register_elf(&self, name: &str) -> Result<(), ElfError> {
        if name.is_empty() || name.len() > MAX_SYMBOL_LENGTH || name.contains('\0') {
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

    /// Registers a format for [`UserEventChannel::print_fixed`]; see
    /// [`fixed_format!`](crate::fixed_format).
    #[doc(hidden)]
    pub fn register_fixed_format<const SIGNATURE: u8>(
        &self,
        format: &str,
    ) -> Result<FixedFormat<SIGNATURE>, CreateError> {
        self.register_string(format).map(FixedFormat)
    }

    fn register_string(&self, text: &str) -> Result<sys::TraceStringHandle_t, CreateError> {
        crate::recorder::create(|handle| {
            // SAFETY: The recorder is initialized, `text` is valid for reads of
            // `text.len()` bytes, and `handle` is valid for writes.
            unsafe { sys::trc_rs_string_register(text.as_ptr().cast(), text.len(), handle) }
        })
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

/// A user event channel, returned by [`Recorder::user_event_channel`].
#[derive(Clone, Copy, Debug)]
pub struct UserEventChannel(sys::TraceStringHandle_t);

// SAFETY: The handle is null or points into the recorder's entry table,
// which lives for the whole program. It is only passed to `trc_rs_print`,
// `trc_rs_printf` and `trc_rs_print_fixed`, which run inside the recorder's
// critical section.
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

/// A string for the `%s` placeholder of [`printf!`](crate::printf) and
/// [`UserEventChannel::print_fixed`], returned by [`Recorder::trace_string`].
#[derive(Clone, Copy, Debug)]
pub struct TraceString(sys::TraceStringHandle_t);

// SAFETY: The handle is null or points into the recorder's entry table,
// which lives for the whole program. It is only recorded as an argument and
// never dereferenced.
unsafe impl Send for TraceString {}
// SAFETY: See `Send`.
unsafe impl Sync for TraceString {}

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

const MAX_ARGUMENTS: usize = sys::TRC_RS_PRINTF_MAX_ARGS as usize;
const MAX_FORMAT_LENGTH: usize = sys::TRC_RS_PRINT_MAX_LENGTH as usize;
const MAX_FIXED_ARGUMENTS: usize = sys::TRC_RS_PRINT_FIXED_MAX_ARGS as usize;
const MAX_SYMBOL_LENGTH: usize = sys::TRC_CFG_ENTRY_SYMBOL_MAX_LENGTH as usize;

/// Records a user event on a [`UserEventChannel`] whose text Tracealyzer
/// formats from a printf-style format and up to 5 arguments.
///
/// Tracealyzer formats the text when it shows the trace, so the format uses
/// its placeholders, not Rust's: `%d` (signed), `%u` (unsigned), `%x` and `%X`
/// (hexadecimal), each with an optional width and zero padding such as `%05d`,
/// `%s` for a [`TraceString`], and `%%` for a percent sign. The format must be
/// a string literal or constant of at most 128 bytes without NUL bytes. Other
/// placeholders, a number of arguments that differs from the number of
/// placeholders, or a [`TraceString`] where a number belongs or the other way
/// round fail the build.
///
/// The arguments for numbers are integers of up to 32 bits, signed or
/// unsigned for any number placeholder; see [`PrintfArg`]. The format and the
/// arguments take at most 52 bytes on 32-bit targets and 112 bytes on 64-bit
/// ones; the rest of the format is cut off. For shorter events, see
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
            $crate::user_event::check_compact_format($format);
        const _: () = $crate::user_event::check_channel($channel);
        static __CHANNEL: [u8; $channel.len() + 1] = $crate::user_event::nul_terminated($channel);
        static __FORMAT: [u8; $format.len() + 1] = $crate::user_event::nul_terminated($format);
        $crate::user_event::print_compact(
            &__CHANNEL,
            &__FORMAT,
            &$crate::__printf_words!(__KINDS; (0); []; $($arg,)*),
        )
    }};
}

/// The placeholders of a format: how many there are, and for each whether it
/// is `%s`.
struct Placeholders {
    count: usize,
    strings: [bool; MAX_ARGUMENTS],
}

/// Panics with `too_many` if `format` has more than `max` placeholders, which
/// must be at most `MAX_ARGUMENTS`, and unless all its placeholders are valid
/// and it has no NUL bytes.
const fn placeholders(format: &str, max: usize, too_many: &str) -> Placeholders {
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
                if placeholders.count == max {
                    panic!("{}", too_many);
                }
                placeholders.strings[placeholders.count] = string;
                placeholders.count += 1;
            }
            _ => {}
        }
        i += 1;
    }
    placeholders
}

/// Panics unless `format` is a valid format for [`printf!`](crate::printf)
/// with `ARGS` arguments. Returns for each placeholder whether it is `%s`.
#[doc(hidden)]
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

/// Panics unless `format` is a valid format for
/// [`print_compact!`](crate::print_compact) with `ARGS` arguments. Returns for
/// each placeholder whether it is `%s`.
///
/// ```compile_fail
/// trace_recorder::print_compact!("adc", "%d %d %d %d %d", 1, 2, 3, 4, 5);
/// ```
#[doc(hidden)]
pub const fn check_compact_format<const ARGS: usize>(format: &str) -> [bool; ARGS] {
    kinds(&placeholders(
        format,
        MAX_FIXED_ARGUMENTS,
        "the format has more than 4 placeholders",
    ))
}

/// Panics unless `placeholders` has `ARGS` placeholders. Returns for each
/// whether it is `%s`.
const fn kinds<const ARGS: usize>(placeholders: &Placeholders) -> [bool; ARGS] {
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
        )
    }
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

/// An argument that [`printf!`](crate::printf),
/// [`UserEventChannel::print_fixed`] and [`print_compact!`](crate::print_compact)
/// take: an integer of up to 32 bits for
/// `%d`, `%u`, `%x` and `%X` (`STRING` is `false`), or a [`TraceString`] for
/// `%s` (`STRING` is `true`).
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

mod sealed {
    pub trait Sealed {}

    impl Sealed for () {}
    impl<A> Sealed for (A,) {}
    impl<A, B> Sealed for (A, B) {}
    impl<A, B, C> Sealed for (A, B, C) {}
    impl<A, B, C, D> Sealed for (A, B, C, D) {}
}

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
