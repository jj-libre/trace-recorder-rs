//! Interrupt service routines, shown in Tracealyzer as their own contexts.

use core::ffi::c_void;
use core::marker::PhantomData;
use core::ptr;
use core::sync::atomic::{AtomicPtr, Ordering};

use crate::{Error, Recorder, sys};

impl Recorder {
    /// Registers `isr` so that [`Isr::enter`] records it.
    ///
    /// Each ISR uses one slot of the recorder's entry table; this fails if the
    /// table is full. Registering an ISR again does nothing.
    ///
    /// Does nothing if the recorder is disabled.
    pub fn register_isr(&self, isr: &Isr) -> Result<(), Error> {
        critical_section::with(|_| {
            if !isr.handle.load(Ordering::Relaxed).is_null() {
                return Ok(());
            }
            let mut handle = ptr::null_mut();
            // SAFETY: The recorder is initialized, `isr.name` is valid for
            // reads of `isr.name.len()` bytes, and `handle` is valid for writes.
            crate::recorder::check(unsafe {
                sys::trc_rs_isr_register(
                    isr.name.as_ptr().cast(),
                    isr.name.len(),
                    isr.priority,
                    &mut handle,
                )
            })?;
            isr.handle.store(handle, Ordering::Release);
            Ok(())
        })
    }
}

/// An interrupt service routine, registered with [`Recorder::register_isr`].
///
/// ```ignore
/// static UART: Isr = Isr::new("UART", 3);
///
/// recorder.register_isr(&UART)?;
///
/// #[interrupt]
/// fn USART1() {
///     let _isr = UART.enter();
///     // ...
/// }
/// ```
#[derive(Debug)]
pub struct Isr {
    name: &'static str,
    priority: u32,
    handle: AtomicPtr<c_void>,
}

impl Isr {
    /// Describes an ISR with its name and hardware priority, as shown in
    /// Tracealyzer. The name ends at its first NUL byte, if any, and long names
    /// are truncated.
    pub const fn new(name: &'static str, priority: u32) -> Self {
        Self {
            name,
            priority,
            handle: AtomicPtr::new(ptr::null_mut()),
        }
    }

    /// Records the start of the ISR; it ends when the returned guard is
    /// dropped. Guards of nested ISRs must be dropped in reverse order.
    ///
    /// Does nothing if the ISR isn't registered. If ISRs nest deeper than
    /// `TRC_CFG_MAX_ISR_NESTING`, the recorder reports an error and stops
    /// tracing.
    #[must_use = "the ISR ends when the guard is dropped"]
    pub fn enter(&self) -> IsrGuard {
        let handle = self.handle.load(Ordering::Acquire);
        let core = if handle.is_null() {
            -1
        } else {
            // SAFETY: The handle comes from `Recorder::register_isr`.
            unsafe { sys::trc_rs_isr_begin(handle) }
        };
        IsrGuard {
            core,
            _not_send: PhantomData,
        }
    }
}

/// Ends the ISR started by [`Isr::enter`] when dropped.
#[must_use = "the ISR ends when the guard is dropped"]
#[derive(Debug)]
pub struct IsrGuard {
    /// The core the ISR started on, or `-1` if it didn't start.
    core: i32,
    _not_send: PhantomData<*const ()>,
}

impl Drop for IsrGuard {
    fn drop(&mut self) {
        if self.core >= 0 {
            // SAFETY: The ISR started on `core`; the shim only ends it there.
            unsafe { sys::trc_rs_isr_end(self.core, 0) };
        }
    }
}
