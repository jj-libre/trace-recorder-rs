//! Extensions: event types of your own, which Tracealyzer shows as an XML
//! file describes them.
//!
//! An extension reserves a range of event codes. Its events are numbered
//! from 0, and each holds up to 6 words. Tracealyzer looks for the file
//! `<name>-v<major>.<minor>.<patch>.xml` in the folders of its "Definition
//! File Paths" setting, which describes each event by this number: its
//! parameters and how to show it. TraceRecorder's `extras/ExtensionExample`
//! has an example file; without it, Tracealyzer shows the events as unknown.

use crate::{Recorder, sys};

impl<S> Recorder<S> {
    /// Creates an extension with `event_count` events.
    ///
    /// Uses one slot of the recorder's entry table and `event_count` of the
    /// event codes, which all extensions share. An extension created while
    /// tracing runs reaches Tracealyzer only if the event that records it
    /// isn't dropped, so create extensions before tracing starts.
    ///
    /// Does nothing if the recorder is disabled.
    ///
    /// # Errors
    ///
    /// A failed call uses neither a slot nor codes.
    ///
    /// - [`ExtensionError::InvalidName`] if the name is empty, contains a NUL
    ///   byte, or is longer than `TRC_CFG_ENTRY_SYMBOL_MAX_LENGTH` bytes, 28
    ///   by default, as Tracealyzer wouldn't find the XML file then.
    /// - [`ExtensionError::NoEvents`] if `event_count` is 0.
    /// - [`ExtensionError::EventCodesExhausted`] if too few event codes are
    ///   left.
    /// - [`ExtensionError::EntryTableFull`] if the entry table is full.
    pub fn extension(
        &self,
        name: &str,
        version: ExtensionVersion,
        event_count: u32,
    ) -> Result<Extension, ExtensionError> {
        if !crate::recorder::is_whole_entry_name(name) {
            return Err(ExtensionError::InvalidName);
        }
        if event_count == 0 {
            return Err(ExtensionError::NoEvents);
        }
        let mut base = 0;
        // SAFETY: The recorder is initialized, `name` is valid for reads of
        // `name.len()` bytes, and `base` is valid for writes.
        let result = unsafe {
            sys::trc_rs_extension_create(
                name.as_ptr().cast(),
                name.len(),
                version.major,
                version.minor,
                version.patch,
                event_count,
                &raw mut base,
            )
        };
        match result {
            r if crate::recorder::succeeded(r) => Ok(Extension {
                base,
                count: event_count,
            }),
            r if r == sys::traceResult::from(sys::TRC_RS_EVENT_CODES_EXHAUSTED) => {
                Err(ExtensionError::EventCodesExhausted)
            }
            _ => Err(ExtensionError::EntryTableFull),
        }
    }
}

/// The version of an [`Extension`], part of its XML file's name.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ExtensionVersion {
    /// Major version.
    pub major: u8,
    /// Minor version.
    pub minor: u8,
    /// Patch version.
    pub patch: u16,
}

impl ExtensionVersion {
    /// Creates the version `major.minor.patch`.
    #[must_use]
    pub const fn new(major: u8, minor: u8, patch: u16) -> Self {
        Self {
            major,
            minor,
            patch,
        }
    }
}

/// A failed [`Recorder::extension`] call.
#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
#[non_exhaustive]
pub enum ExtensionError {
    /// The name is empty, contains a NUL byte, or is too long.
    #[error("the extension's name is empty, contains a NUL byte, or is too long")]
    InvalidName,
    /// The extension has no events.
    #[error("the extension has no events")]
    NoEvents,
    /// Too few event codes are left for the extension's events.
    #[error("too few event codes are left for the extension")]
    EventCodesExhausted,
    /// The recorder's entry table has no free slot.
    #[error("the recorder's entry table is full")]
    EntryTableFull,
}

/// An extension, returned by [`Recorder::extension`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Extension {
    base: u32,
    count: u32,
}

impl Extension {
    /// The event with the number `id`, or `None` if the extension has no
    /// such event.
    #[must_use]
    pub fn event(&self, id: u32) -> Option<ExtensionEvent> {
        (id < self.count).then_some(ExtensionEvent(self.base + id))
    }
}

/// A word of an [`ExtensionEvent`]: as wide as a pointer on the target.
pub type ExtensionWord = sys::TraceUnsignedBaseType_t;

/// An event of an [`Extension`], returned by [`Extension::event`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ExtensionEvent(u32);

impl ExtensionEvent {
    /// Records the event with `words`, at most 6 of them.
    ///
    /// Can be called from interrupt handlers. The event is dropped if tracing
    /// isn't running or there's no room for it.
    ///
    /// ```compile_fail
    /// fn record(event: trace_recorder::extension::ExtensionEvent) {
    ///     event.record([1, 2, 3, 4, 5, 6, 7]);
    /// }
    /// ```
    pub fn record(&self, words: impl ExtensionWords) {
        let words = words.as_slice();
        // SAFETY: `words` holds at most as many words as the shim reads.
        unsafe { sys::trc_rs_extension_record(self.0, words.len(), words.as_ptr()) }
    }
}

/// The words of an [`ExtensionEvent`]: an array of at most 6
/// [`ExtensionWord`]s.
#[diagnostic::on_unimplemented(
    message = "`{Self}` isn't an array of at most 6 extension words",
    note = "an extension event holds at most 6 words"
)]
pub trait ExtensionWords: sealed::Sealed {
    /// The words.
    #[doc(hidden)]
    fn as_slice(&self) -> &[ExtensionWord];
}

mod sealed {
    pub trait Sealed {}
}

macro_rules! extension_words {
    ($($count:literal),*) => {$(
        impl sealed::Sealed for [ExtensionWord; $count] {}

        impl ExtensionWords for [ExtensionWord; $count] {
            fn as_slice(&self) -> &[ExtensionWord] {
                self
            }
        }
    )*};
}

extension_words!(0, 1, 2, 3, 4, 5, 6);
