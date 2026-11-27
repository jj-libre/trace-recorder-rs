//! Heaps, heap slots and traced allocators.

mod common;
mod psf;
mod stream;

use std::alloc::{GlobalAlloc, Layout, System};
use std::ptr;
use std::sync::atomic::{AtomicUsize, Ordering};

use psf::Trace;
use trace_recorder::heap::{HeapSlot, TracedAllocator};
use trace_recorder::{CreateError, Start, sys};

const ADDRESS: *mut u8 = 0x1000 as *mut u8;

/// The code, address and size of each allocation and free.
fn allocations(trace: &Trace) -> Vec<(u32, u64, u64)> {
    let codes = [
        sys::PSF_EVENT_MALLOC,
        sys::PSF_EVENT_FREE,
        sys::PSF_EVENT_MALLOC_FAILED,
        sys::PSF_EVENT_FREE_FAILED,
    ];
    trace
        .events(&codes)
        .iter()
        .map(|event| (u32::from(event.code), event.word(0), event.word(1)))
        .collect()
}

struct Failing;

// SAFETY: It never returns a block.
unsafe impl GlobalAlloc for Failing {
    unsafe fn alloc(&self, _: Layout) -> *mut u8 {
        ptr::null_mut()
    }

    unsafe fn dealloc(&self, _: *mut u8, _: Layout) {}
}

/// Allocates from `System` and counts the frees.
#[derive(Default)]
struct Counting {
    frees: AtomicUsize,
}

// SAFETY: It passes everything on to `System`.
unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        // SAFETY: The caller upholds `GlobalAlloc::alloc`'s contract.
        unsafe { System.alloc(layout) }
    }

    unsafe fn dealloc(&self, address: *mut u8, layout: Layout) {
        self.frees.fetch_add(1, Ordering::Relaxed);
        // SAFETY: The caller upholds `GlobalAlloc::dealloc`'s contract.
        unsafe { System.dealloc(address, layout) }
    }
}

#[test]
fn test_heap_created_before_enable_is_in_entry_table() {
    let recorder = common::init();
    recorder.heap("heap").unwrap();

    let _recorder = recorder.enable(Start::Now);

    let trace = stream::trace();
    let heap = trace.entry("heap").unwrap();
    assert_ne!(heap.options & sys::TRC_ENTRY_OPTION_HEAP, 0);
    assert_eq!(heap.states[..3], [0, 0, 0]);
}

#[test]
fn test_heap_created_after_enable_records_name() {
    let recorder = common::init().enable(Start::Now);

    recorder.heap("heap").unwrap();

    let trace = stream::trace();
    let [name, create] = trace
        .exactly(&[sys::PSF_EVENT_OBJ_NAME, sys::PSF_EVENT_HEAP_CREATE])
        .unwrap();
    assert_eq!(name.string(1), "heap");
    assert_eq!(create.word(0), name.word(0));
}

#[test]
fn test_heap_beyond_full_entry_table_fails() {
    let recorder = common::init();
    common::fill_entry_table(&recorder);

    let heap = recorder.heap("heap");

    assert_eq!(heap.unwrap_err(), CreateError::EntryTableFull);
}

#[test]
fn test_heap_records_alloc() {
    let recorder = common::init().enable(Start::Now);
    let heap = recorder.heap("heap").unwrap();

    heap.record_alloc(ADDRESS, 16);

    let trace = stream::trace();
    assert_eq!(allocations(&trace), [(sys::PSF_EVENT_MALLOC, 0x1000, 16)]);
}

#[test]
fn test_heap_records_free() {
    let recorder = common::init().enable(Start::Now);
    let heap = recorder.heap("heap").unwrap();

    heap.record_free(ADDRESS, 16);

    let trace = stream::trace();
    assert_eq!(allocations(&trace), [(sys::PSF_EVENT_FREE, 0x1000, 16)]);
}

#[test]
fn test_heap_records_failed_alloc() {
    let recorder = common::init().enable(Start::Now);
    let heap = recorder.heap("heap").unwrap();

    heap.record_alloc(ptr::null_mut(), 16);

    let trace = stream::trace();
    assert_eq!(allocations(&trace), [(sys::PSF_EVENT_MALLOC_FAILED, 0, 16)]);
}

#[test]
fn test_heap_slot_without_heap_records_no_alloc() {
    let _recorder = common::init().enable(Start::Now);
    let slot = HeapSlot::new();

    slot.record_alloc(ADDRESS, 16);

    assert_eq!(allocations(&stream::trace()), []);
}

#[test]
fn test_heap_slot_without_heap_records_no_free() {
    let _recorder = common::init().enable(Start::Now);
    let slot = HeapSlot::new();

    slot.record_free(ADDRESS, 16);

    assert_eq!(allocations(&stream::trace()), []);
}

#[test]
fn test_heap_slot_records_alloc_on_attached_heap() {
    let recorder = common::init().enable(Start::Now);
    let slot = HeapSlot::new();
    slot.attach(recorder.heap("heap").unwrap());

    slot.record_alloc(ADDRESS, 16);

    let trace = stream::trace();
    assert_eq!(allocations(&trace), [(sys::PSF_EVENT_MALLOC, 0x1000, 16)]);
}

#[test]
fn test_heap_slot_records_free_on_attached_heap() {
    let recorder = common::init().enable(Start::Now);
    let slot = HeapSlot::new();
    slot.attach(recorder.heap("heap").unwrap());

    slot.record_free(ADDRESS, 16);

    let trace = stream::trace();
    assert_eq!(allocations(&trace), [(sys::PSF_EVENT_FREE, 0x1000, 16)]);
}

#[test]
fn test_traced_allocator_records_alloc() {
    let recorder = common::init().enable(Start::Now);
    let allocator = TracedAllocator::new(System);
    allocator.attach(recorder.heap("heap").unwrap());

    // SAFETY: The layout isn't zero-sized.
    let address = unsafe { allocator.alloc(Layout::from_size_align(24, 8).unwrap()) };

    let trace = stream::trace();
    assert_eq!(
        allocations(&trace),
        [(sys::PSF_EVENT_MALLOC, address as u64, 24)]
    );
}

#[test]
fn test_traced_allocator_records_dealloc() {
    let recorder = common::init().enable(Start::Now);
    let allocator = TracedAllocator::new(System);
    allocator.attach(recorder.heap("heap").unwrap());
    let layout = Layout::from_size_align(24, 8).unwrap();
    // SAFETY: The layout isn't zero-sized.
    let address = unsafe { allocator.alloc(layout) };
    assert!(!address.is_null());

    // SAFETY: `address` came from this allocator with `layout`.
    unsafe { allocator.dealloc(address, layout) };

    let trace = stream::trace();
    let free = (sys::PSF_EVENT_FREE, address as u64, 24);
    assert_eq!(allocations(&trace).last(), Some(&free));
}

#[test]
fn test_traced_allocator_records_failed_alloc() {
    let recorder = common::init().enable(Start::Now);
    let allocator = TracedAllocator::new(Failing);
    allocator.attach(recorder.heap("heap").unwrap());

    // SAFETY: The layout isn't zero-sized.
    unsafe { allocator.alloc(Layout::new::<u64>()) };

    let trace = stream::trace();
    assert_eq!(allocations(&trace), [(sys::PSF_EVENT_MALLOC_FAILED, 0, 8)]);
}

#[test]
fn test_traced_allocator_without_heap_records_no_alloc() {
    let _recorder = common::init().enable(Start::Now);
    let allocator = TracedAllocator::new(System);

    // SAFETY: The layout isn't zero-sized.
    unsafe { allocator.alloc(Layout::new::<u64>()) };

    assert_eq!(allocations(&stream::trace()), []);
}

#[test]
fn test_traced_allocator_without_heap_records_no_dealloc() {
    let _recorder = common::init().enable(Start::Now);
    let allocator = TracedAllocator::new(System);
    let layout = Layout::new::<u64>();
    // SAFETY: The layout isn't zero-sized.
    let address = unsafe { allocator.alloc(layout) };
    assert!(!address.is_null());

    // SAFETY: `address` came from this allocator with `layout`.
    unsafe { allocator.dealloc(address, layout) };

    assert_eq!(allocations(&stream::trace()), []);
}

#[test]
fn test_traced_allocator_realloc_records_new_block_before_freeing_old() {
    let recorder = common::init().enable(Start::Now);
    let allocator = TracedAllocator::new(System);
    allocator.attach(recorder.heap("heap").unwrap());
    let layout = Layout::from_size_align(8, 8).unwrap();
    // SAFETY: The layout isn't zero-sized.
    let old = unsafe { allocator.alloc(layout) };
    assert!(!old.is_null());

    // SAFETY: `old` came from this allocator with `layout`, and 32 isn't zero.
    let new = unsafe { allocator.realloc(old, layout, 32) };

    let trace = stream::trace();
    assert_eq!(
        allocations(&trace),
        [
            (sys::PSF_EVENT_MALLOC, old as u64, 8),
            (sys::PSF_EVENT_MALLOC, new as u64, 32),
            (sys::PSF_EVENT_FREE, old as u64, 8),
        ]
    );
}

#[test]
fn test_traced_allocator_frees_through_wrapped_allocator() {
    let allocator = TracedAllocator::new(Counting::default());
    let layout = Layout::new::<u64>();
    // SAFETY: The layout isn't zero-sized.
    let address = unsafe { allocator.alloc(layout) };
    assert!(!address.is_null());

    // SAFETY: `address` came from this allocator with `layout`.
    unsafe { allocator.dealloc(address, layout) };

    assert_eq!(allocator.allocator().frees.load(Ordering::Relaxed), 1);
}

#[cfg(feature = "heap-allocator-api2")]
mod allocator_api2 {
    use std::ptr::NonNull;
    use std::sync::atomic::{AtomicUsize, Ordering};

    use ::allocator_api2::alloc::{AllocError, Allocator, Global, Layout};

    use super::{allocations, common, stream};
    use trace_recorder::heap::TracedAllocator;
    use trace_recorder::{Start, sys};

    struct Failing;

    // SAFETY: It never returns a block.
    unsafe impl Allocator for Failing {
        fn allocate(&self, _: Layout) -> Result<NonNull<[u8]>, AllocError> {
            Err(AllocError)
        }

        unsafe fn deallocate(&self, _: NonNull<u8>, _: Layout) {}
    }

    /// Allocates from `Global` and counts the frees.
    #[derive(Default)]
    struct Counting {
        frees: AtomicUsize,
    }

    // SAFETY: It passes everything on to `Global`.
    unsafe impl Allocator for Counting {
        fn allocate(&self, layout: Layout) -> Result<NonNull<[u8]>, AllocError> {
            Global.allocate(layout)
        }

        unsafe fn deallocate(&self, address: NonNull<u8>, layout: Layout) {
            self.frees.fetch_add(1, Ordering::Relaxed);
            // SAFETY: The caller upholds `Allocator::deallocate`'s contract.
            unsafe { Global.deallocate(address, layout) }
        }
    }

    #[test]
    fn test_traced_allocator_frees_through_wrapped_allocator() {
        let allocator = TracedAllocator::new(Counting::default());
        let layout = Layout::new::<u64>();
        let block = allocator.allocate(layout).unwrap().cast::<u8>();

        // SAFETY: The block came from this allocator with `layout`.
        unsafe { allocator.deallocate(block, layout) };

        assert_eq!(allocator.allocator().frees.load(Ordering::Relaxed), 1);
    }

    #[test]
    fn test_traced_allocator_records_allocate() {
        let recorder = common::init().enable(Start::Now);
        let allocator = TracedAllocator::new(Global);
        allocator.attach(recorder.heap("heap").unwrap());

        let block = allocator.allocate(Layout::from_size_align(24, 8).unwrap());

        let address = block.unwrap().cast::<u8>().as_ptr() as u64;
        let trace = stream::trace();
        assert_eq!(allocations(&trace), [(sys::PSF_EVENT_MALLOC, address, 24)]);
    }

    #[test]
    fn test_traced_allocator_records_deallocate() {
        let recorder = common::init().enable(Start::Now);
        let allocator = TracedAllocator::new(Global);
        allocator.attach(recorder.heap("heap").unwrap());
        let layout = Layout::from_size_align(24, 8).unwrap();
        let block = allocator.allocate(layout).unwrap().cast::<u8>();

        // SAFETY: The block came from this allocator with `layout`.
        unsafe { allocator.deallocate(block, layout) };

        let trace = stream::trace();
        let free = (sys::PSF_EVENT_FREE, block.as_ptr() as u64, 24);
        assert_eq!(allocations(&trace).last(), Some(&free));
    }

    #[test]
    fn test_traced_allocator_skips_zero_sized_blocks() {
        let recorder = common::init().enable(Start::Now);
        let allocator = TracedAllocator::new(Global);
        allocator.attach(recorder.heap("heap").unwrap());
        let layout = Layout::from_size_align(0, 8).unwrap();

        let block = allocator.allocate(layout).unwrap().cast::<u8>();
        // SAFETY: The block came from this allocator with `layout`.
        unsafe { allocator.deallocate(block, layout) };

        let trace = stream::trace();
        assert_eq!(allocations(&trace), []);
    }

    #[test]
    fn test_traced_allocator_records_failed_allocate() {
        let recorder = common::init().enable(Start::Now);
        let allocator = TracedAllocator::new(Failing);
        allocator.attach(recorder.heap("heap").unwrap());

        let _ = allocator.allocate(Layout::new::<u64>());

        let trace = stream::trace();
        assert_eq!(allocations(&trace), [(sys::PSF_EVENT_MALLOC_FAILED, 0, 8)]);
    }

    #[test]
    fn test_traced_allocator_grow_records_new_block_before_freeing_old() {
        let recorder = common::init().enable(Start::Now);
        let allocator = TracedAllocator::new(Global);
        allocator.attach(recorder.heap("heap").unwrap());
        let old_layout = Layout::from_size_align(8, 8).unwrap();
        let new_layout = Layout::from_size_align(32, 8).unwrap();
        let old = allocator.allocate(old_layout).unwrap().cast::<u8>();

        // SAFETY: `old` came from this allocator with `old_layout`, which is
        // smaller than `new_layout`.
        let new = unsafe { allocator.grow(old, old_layout, new_layout) }
            .unwrap()
            .cast::<u8>();

        let trace = stream::trace();
        assert_eq!(
            allocations(&trace),
            [
                (sys::PSF_EVENT_MALLOC, old.as_ptr() as u64, 8),
                (sys::PSF_EVENT_MALLOC, new.as_ptr() as u64, 32),
                (sys::PSF_EVENT_FREE, old.as_ptr() as u64, 8),
            ]
        );
    }
}
