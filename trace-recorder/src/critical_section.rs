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
