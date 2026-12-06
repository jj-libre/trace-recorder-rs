//! Critical sections for the recorder, backed by the `critical-section` crate.
//!
//! The recorder stores the restore state in a `uint64_t` between the two calls.

use core::mem::{align_of, size_of};
use core::ptr;

use ::critical_section::RestoreState;

const _: () = assert!(
    size_of::<RestoreState>() <= size_of::<u64>()
        && align_of::<RestoreState>() <= align_of::<u64>(),
    "critical_section::RestoreState does not fit into the recorder's uint64_t"
);

// Only compile if the signatures match the C declarations.
const _: () = {
    let _ = [
        crate::sys::trc_rs_critical_section_acquire,
        trc_rs_critical_section_acquire,
    ];
    let _ = [
        crate::sys::trc_rs_critical_section_release,
        trc_rs_critical_section_release,
    ];
};

#[unsafe(no_mangle)]
extern "C" fn trc_rs_critical_section_acquire() -> u64 {
    // SAFETY: The recorder releases every acquired critical section with
    // `trc_rs_critical_section_release`, in reverse order of acquisition.
    let state = unsafe { ::critical_section::acquire() };
    let mut raw = 0u64;
    // SAFETY: `RestoreState` fits into `u64` (checked above); both pointers are
    // valid for `size_of::<RestoreState>()` bytes and don't overlap.
    unsafe {
        ptr::copy_nonoverlapping(
            ptr::from_ref(&state).cast::<u8>(),
            ptr::from_mut(&mut raw).cast::<u8>(),
            size_of::<RestoreState>(),
        );
    }
    raw
}

/// # Safety
///
/// `raw` must come from the matching `trc_rs_critical_section_acquire` call.
#[unsafe(no_mangle)]
unsafe extern "C" fn trc_rs_critical_section_release(raw: u64) {
    // SAFETY: `raw` holds the bytes of a `RestoreState` written by
    // `trc_rs_critical_section_acquire`; `u64` is at least as aligned.
    let state = unsafe { ptr::read(ptr::from_ref(&raw).cast::<RestoreState>()) };
    // SAFETY: `state` was returned by the matching `critical_section::acquire`.
    unsafe { ::critical_section::release(state) };
}

#[cfg(test)]
mod tests {
    extern crate std;

    use std::sync::mpsc;
    use std::thread;
    use std::time::Duration;

    use super::{trc_rs_critical_section_acquire, trc_rs_critical_section_release};

    /// Long enough for another thread to enter a free critical section.
    const TIMEOUT: Duration = Duration::from_secs(5);
    /// Long enough to show that another thread can't enter.
    const EXCLUDED: Duration = Duration::from_millis(100);

    /// Spawns a thread that signals once it entered a critical section, and
    /// returns once it's about to.
    fn enter_on_other_thread() -> mpsc::Receiver<()> {
        let (started, about_to_enter) = mpsc::channel();
        let (entered, receiver) = mpsc::channel();
        thread::spawn(move || {
            started.send(()).unwrap();
            critical_section::with(|_| entered.send(()).unwrap());
        });
        about_to_enter.recv().unwrap();
        receiver
    }

    #[test]
    fn test_critical_section_excludes_other_threads_until_released() {
        let raw = trc_rs_critical_section_acquire();
        let entered = enter_on_other_thread();
        assert!(
            entered.recv_timeout(EXCLUDED).is_err(),
            "another thread entered the critical section"
        );

        // SAFETY: `raw` comes from the matching acquire.
        unsafe { trc_rs_critical_section_release(raw) };
        assert!(
            entered.recv_timeout(TIMEOUT).is_ok(),
            "the critical section is still held"
        );
    }

    #[test]
    fn test_nested_release_keeps_outer_critical_section() {
        let entered = critical_section::with(|_| {
            let raw = trc_rs_critical_section_acquire();
            // SAFETY: `raw` comes from the matching acquire.
            unsafe { trc_rs_critical_section_release(raw) };
            let entered = enter_on_other_thread();
            assert!(
                entered.recv_timeout(EXCLUDED).is_err(),
                "the nested release ended the outer critical section"
            );
            entered
        });

        assert!(
            entered.recv_timeout(TIMEOUT).is_ok(),
            "the outer critical section is still held"
        );
    }
}
