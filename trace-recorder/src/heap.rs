//! Heap usage, shown in Tracealyzer's memory heap views.
//!
//! Tracealyzer shows the allocations and frees of all heaps as one heap,
//! "System Heap", as the events don't tell heaps apart.
//! So create one [`Heap`] and record all allocations on it:
//!
//! - wrap the global allocator, or any other, in a [`TracedAllocator`];
//! - from allocator hooks and C code, record through a [`HeapSlot`];
//! - from code that owns the heap, record on the [`Heap`] itself.
//!
//! Tracealyzer computes the heap's usage from the events since tracing
//! started, in requested bytes without the allocator's overhead. Blocks
//! allocated before then, and dropped events, skew it; freeing such a block
//! makes the usage drop below the actual value, even below zero. So start
//! tracing before the first allocation if possible.
//!
//! Recording calls the [`TimestampSource`](crate::timestamp::TimestampSource),
//! the [`StreamPort`](crate::stream_port::StreamPort) and the
//! [`critical-section`](https://crates.io/crates/critical-section)
//! implementation. If one of them allocated through a traced allocator, it
//! would record from inside the allocator and recurse; they must not
//! allocate.

use core::alloc::{GlobalAlloc, Layout};
use core::ffi::c_void;
use core::ptr;
use core::sync::atomic::{AtomicPtr, Ordering};

use crate::{CreateError, Recorder, sys};

impl<S> Recorder<S> {
    /// Creates a heap to record allocations on.
    ///
    /// Each heap uses one slot of the recorder's entry table. The name ends at
    /// its first NUL byte, if any, and long names are truncated. Tracealyzer
    /// shows every heap as "System Heap"; see the
    /// [module documentation](crate::heap).
    ///
    /// Does nothing if heaps are disabled.
    ///
    /// # Errors
    ///
    /// [`CreateError::EntryTableFull`] if the entry table is full.
    pub fn heap(&self, name: &str) -> Result<Heap, CreateError> {
        crate::recorder::create(|handle| {
            // SAFETY: The recorder is initialized, `name` is valid for reads of
            // `name.len()` bytes, and `handle` is valid for writes.
            unsafe { sys::trc_rs_heap_create(name.as_ptr().cast(), name.len(), handle) }
        })
        .map(Heap)
    }
}

/// A heap, returned by [`Recorder::heap`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Heap(sys::TraceHeapHandle_t);

// SAFETY: The handle is null or points into the recorder's entry table,
// which lives for the whole program. It is only passed to
// `trc_rs_heap_alloc` and `trc_rs_heap_free`, which run inside the
// recorder's critical section.
unsafe impl Send for Heap {}
// SAFETY: See `Send`.
unsafe impl Sync for Heap {}

impl Heap {
    /// Records that `size` bytes were allocated at `address`, or that an
    /// allocation of `size` bytes failed if `address` is null.
    ///
    /// Record it after the allocation. The address isn't dereferenced. Can be
    /// called from interrupt handlers. The event is dropped if tracing isn't
    /// running or there's no room for it.
    pub fn record_alloc(&self, address: *mut u8, size: usize) {
        // SAFETY: The handle comes from `Recorder::heap`.
        unsafe {
            sys::trc_rs_heap_alloc(self.0, address.cast(), size as sys::TraceUnsignedBaseType_t);
        }
    }

    /// Records that the `size` bytes allocated at `address` are freed.
    ///
    /// Record it before the block is freed, so that the address can't be
    /// allocated again before this event. The address isn't dereferenced. Can
    /// be called from interrupt handlers. The event is dropped if tracing
    /// isn't running or there's no room for it.
    pub fn record_free(&self, address: *mut u8, size: usize) {
        // SAFETY: The handle comes from `Recorder::heap`.
        unsafe {
            sys::trc_rs_heap_free(self.0, address.cast(), size as sys::TraceUnsignedBaseType_t);
        }
    }
}

/// A place for a [`Heap`] that can be a `static`, for code that can't hold
/// the heap itself, such as allocator hooks.
///
/// Records nothing until a heap is attached.
///
/// ```ignore
/// static HEAP: HeapSlot = HeapSlot::new();
///
/// HEAP.attach(recorder.heap("heap")?);
///
/// extern "C" fn on_alloc(address: *mut u8, size: usize) {
///     HEAP.record_alloc(address, size);
/// }
/// ```
#[derive(Debug, Default)]
pub struct HeapSlot(AtomicPtr<c_void>);

impl HeapSlot {
    /// Creates a slot without a heap.
    #[must_use]
    pub const fn new() -> Self {
        Self(AtomicPtr::new(ptr::null_mut()))
    }

    /// Records on `heap` from now on, instead of on the heap attached before,
    /// if any.
    pub fn attach(&self, heap: Heap) {
        self.0.store(heap.0, Ordering::Release);
    }

    /// Records an allocation on the attached heap; see [`Heap::record_alloc`].
    pub fn record_alloc(&self, address: *mut u8, size: usize) {
        if let Some(heap) = self.heap() {
            heap.record_alloc(address, size);
        }
    }

    /// Records a free on the attached heap; see [`Heap::record_free`].
    pub fn record_free(&self, address: *mut u8, size: usize) {
        if let Some(heap) = self.heap() {
            heap.record_free(address, size);
        }
    }

    fn heap(&self) -> Option<Heap> {
        let handle = self.0.load(Ordering::Acquire);
        (!handle.is_null()).then_some(Heap(handle))
    }
}

/// An allocator that records its allocations and frees on a [`Heap`].
///
/// It implements [`GlobalAlloc`], and with the `heap-allocator-api2` feature
/// `allocator_api2::alloc::Allocator` of `allocator-api2`, for an allocator
/// that implements it.
/// It records nothing until a heap is attached, so it can wrap the global
/// allocator, which exists before the recorder:
///
/// ```ignore
/// #[global_allocator]
/// static ALLOCATOR: TracedAllocator<LlffHeap> = TracedAllocator::new(LlffHeap::empty());
///
/// unsafe { ALLOCATOR.allocator().init(start, size) }
/// let recorder = trace_recorder::init()?;
/// ALLOCATOR.attach(recorder.heap("heap")?);
/// ```
///
/// Reallocating, growing and shrinking allocate a new block, copy, and free
/// the old one, so they're recorded as an allocation and a free. They don't
/// use the wrapped allocator's own versions: both blocks exist for a moment,
/// so on a nearly full heap they can fail where the wrapped allocator would
/// have resized in place.
#[derive(Debug)]
pub struct TracedAllocator<A> {
    allocator: A,
    heap: HeapSlot,
}

impl<A> TracedAllocator<A> {
    /// Wraps `allocator`, without a heap.
    pub const fn new(allocator: A) -> Self {
        Self {
            allocator,
            heap: HeapSlot::new(),
        }
    }

    /// Records on `heap` from now on; see [`HeapSlot::attach`].
    pub fn attach(&self, heap: Heap) {
        self.heap.attach(heap);
    }

    /// The wrapped allocator.
    pub fn allocator(&self) -> &A {
        &self.allocator
    }
}

// SAFETY: Allocating and freeing are passed on to the wrapped allocator
// unchanged; recording only adds events.
unsafe impl<A: GlobalAlloc> GlobalAlloc for TracedAllocator<A> {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        // SAFETY: The caller upholds `GlobalAlloc::alloc`'s contract.
        let address = unsafe { self.allocator.alloc(layout) };
        self.heap.record_alloc(address, layout.size());
        address
    }

    unsafe fn dealloc(&self, address: *mut u8, layout: Layout) {
        self.heap.record_free(address, layout.size());
        // SAFETY: The caller upholds `GlobalAlloc::dealloc`'s contract, and
        // `address` came from the wrapped allocator.
        unsafe { self.allocator.dealloc(address, layout) }
    }
}

#[cfg(feature = "heap-allocator-api2")]
// SAFETY: Allocating and freeing are passed on to the wrapped allocator
// unchanged; recording only adds events.
unsafe impl<A: allocator_api2::alloc::Allocator> allocator_api2::alloc::Allocator
    for TracedAllocator<A>
{
    fn allocate(
        &self,
        layout: Layout,
    ) -> Result<core::ptr::NonNull<[u8]>, allocator_api2::alloc::AllocError> {
        let block = self.allocator.allocate(layout);
        // Zero-sized blocks need no unique address, so they can't be told
        // apart.
        if layout.size() != 0 {
            let address = block.map_or(ptr::null_mut(), |block| block.cast::<u8>().as_ptr());
            self.heap.record_alloc(address, layout.size());
        }
        block
    }

    unsafe fn deallocate(&self, address: core::ptr::NonNull<u8>, layout: Layout) {
        if layout.size() != 0 {
            self.heap.record_free(address.as_ptr(), layout.size());
        }
        // SAFETY: The caller upholds `Allocator::deallocate`'s contract, and
        // `address` came from the wrapped allocator.
        unsafe { self.allocator.deallocate(address, layout) }
    }
}
