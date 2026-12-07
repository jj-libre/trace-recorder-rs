//! Upstream macros that the shim makes callable.

mod common;

use std::ffi::{CStr, c_void};
use std::ptr::{self, NonNull};
use std::sync::atomic::Ordering;

use trace_recorder_sys as sys;

static FIRST: u8 = 0;
static SECOND: u8 = 0;
static OBJECTS: [u8; sys::TRC_ENTRY_TABLE_SLOTS as usize + 1] =
    [0; sys::TRC_ENTRY_TABLE_SLOTS as usize + 1];

fn address(object: &'static u8) -> *mut c_void {
    ptr::from_ref(object).cast_mut().cast()
}

fn word(object: &'static u8) -> sys::TraceUnsignedBaseType_t {
    address(object).addr() as sys::TraceUnsignedBaseType_t
}

fn entry_word(entry: sys::TraceEntryHandle_t) -> sys::TraceUnsignedBaseType_t {
    // SAFETY: The entry handle is valid.
    unsafe { sys::trc_rs_entry_get_address_return(entry) }.addr() as sys::TraceUnsignedBaseType_t
}

fn success() -> sys::traceResult {
    sys::traceResult::from(sys::TRC_SUCCESS)
}

fn failure() -> sys::traceResult {
    sys::traceResult::from(sys::TRC_FAIL)
}

#[track_caller]
fn assert_succeeds(result: sys::traceResult) {
    assert_eq!(result, success());
}

fn is_initialized() -> bool {
    // SAFETY: Only reads a flag that exists before initialization.
    unsafe { sys::trc_rs_is_recorder_initialized() != 0 }
}

fn is_enabled() -> bool {
    // SAFETY: Only reads flags that exist before initialization.
    unsafe { sys::trc_rs_is_recorder_enabled() != 0 }
}

fn try_find(object: &'static u8) -> (sys::traceResult, sys::TraceEntryHandle_t) {
    let mut entry = ptr::null_mut();
    // SAFETY: The recorder is initialized, and `entry` is valid for writes.
    let result = unsafe { sys::xTraceEntryFind(address(object), &raw mut entry) };
    (result, entry)
}

fn find(object: &'static u8) -> sys::TraceEntryHandle_t {
    let (result, entry) = try_find(object);
    assert_succeeds(result);
    entry
}

fn try_create_entry(object: &'static u8) -> (sys::traceResult, sys::TraceEntryHandle_t) {
    let mut entry = NonNull::dangling().as_ptr();
    // SAFETY: The recorder is initialized, and `entry` is valid for writes.
    let result = unsafe { sys::trc_rs_entry_create_with_address(address(object), &raw mut entry) };
    (result, entry)
}

fn create_entry(object: &'static u8) -> sys::TraceEntryHandle_t {
    let (result, entry) = try_create_entry(object);
    assert_succeeds(result);
    entry
}

fn register_task(object: &'static u8, name: &str) -> sys::TraceEntryHandle_t {
    let mut task = ptr::null_mut();
    // SAFETY: The recorder is initialized, `name` is valid for `name.len()`
    // bytes, and `task` is valid for writes.
    let result = unsafe {
        sys::trc_rs_task_register(
            address(object),
            name.as_ptr().cast(),
            name.len(),
            1,
            &raw mut task,
        )
    };
    assert_succeeds(result);
    find(object)
}

fn entry_state(
    entry: sys::TraceEntryHandle_t,
    index: sys::TraceUnsignedBaseType_t,
) -> sys::TraceUnsignedBaseType_t {
    let mut state = 0;
    // SAFETY: The entry handle is valid, the index is below the state count,
    // and `state` is valid for writes.
    assert_succeeds(unsafe { sys::trc_rs_entry_get_state(entry, index, &raw mut state) });
    state
}

fn entry_options(entry: sys::TraceEntryHandle_t) -> u32 {
    let mut options = 0;
    // SAFETY: The entry handle is valid, and `options` is valid for writes.
    assert_succeeds(unsafe { sys::trc_rs_entry_get_options(entry, &raw mut options) });
    options
}

fn entry_symbol(entry: sys::TraceEntryHandle_t) -> String {
    let mut symbol = ptr::null();
    // SAFETY: The entry handle is valid, and `symbol` is valid for writes.
    assert_succeeds(unsafe { sys::trc_rs_entry_get_symbol(entry, &raw mut symbol) });
    // SAFETY: Entry symbols are NUL-terminated, and nothing changes the entry
    // while the symbol is copied.
    unsafe { CStr::from_ptr(symbol) }
        .to_str()
        .unwrap()
        .to_owned()
}

fn heap_state(heap: sys::TraceHeapHandle_t, index: u32) -> sys::TraceUnsignedBaseType_t {
    entry_state(heap, sys::TraceUnsignedBaseType_t::from(index))
}

fn enter_isr(name: &str) -> sys::TraceISRHandle_t {
    let mut isr = ptr::null_mut();
    // SAFETY: The recorder is initialized, `name` is valid for `name.len()`
    // bytes, `isr` is valid for writes, and the registered ISR is valid.
    unsafe {
        assert_succeeds(sys::trc_rs_isr_register(
            name.as_ptr().cast(),
            name.len(),
            1,
            &raw mut isr,
        ));
        assert_succeeds(sys::trc_rs_isr_begin(isr));
    }
    isr
}

fn isr_nesting() -> i32 {
    let mut nesting = 0;
    // SAFETY: The recorder is initialized, and `nesting` is valid for writes.
    assert_succeeds(unsafe { sys::trc_rs_isr_get_current_nesting(&raw mut nesting) });
    nesting
}

fn isr_nesting_returned() -> i32 {
    // SAFETY: The recorder is initialized.
    unsafe { sys::trc_rs_isr_get_current_nesting_returned() }
}

fn current_isr() -> (sys::traceResult, sys::TraceISRHandle_t) {
    let mut isr = NonNull::dangling().as_ptr();
    // SAFETY: The recorder is initialized, and `isr` is valid for writes.
    let result = unsafe { sys::trc_rs_isr_get_current(&raw mut isr) };
    (result, isr)
}

fn timestamp_at(now: u32) -> u32 {
    common::NOW.store(now, Ordering::Relaxed);
    let mut timestamp = 0;
    // SAFETY: The recorder is initialized, and `timestamp` is valid for writes.
    assert_succeeds(unsafe { sys::trc_rs_timestamp_get(&raw mut timestamp) });
    timestamp
}

fn create_heap() -> sys::TraceHeapHandle_t {
    let name = "heap";
    let mut heap = ptr::null_mut();
    // SAFETY: The recorder is initialized, `name` is valid for `name.len()`
    // bytes, and `heap` is valid for writes.
    let result =
        unsafe { sys::trc_rs_heap_create(name.as_ptr().cast(), name.len(), &raw mut heap) };
    assert_succeeds(result);
    heap
}

fn heap_states(heap: sys::TraceHeapHandle_t) -> [sys::TraceUnsignedBaseType_t; 3] {
    let (mut current, mut high_water_mark, mut max) = (0, 0, 0);
    // SAFETY: The heap handle is valid, and the outputs are valid for writes.
    unsafe {
        assert_succeeds(sys::trc_rs_heap_get_current(heap, &raw mut current));
        assert_succeeds(sys::trc_rs_heap_get_high_water_mark(
            heap,
            &raw mut high_water_mark,
        ));
        assert_succeeds(sys::trc_rs_heap_get_max(heap, &raw mut max));
    }
    [current, high_water_mark, max]
}

fn extension_base(extension: sys::TraceExtensionHandle_t) -> u32 {
    let mut base = 0;
    // SAFETY: The extension handle is valid, and `base` is valid for writes.
    assert_succeeds(unsafe { sys::xTraceExtensionGetBaseEventId(extension, &raw mut base) });
    base
}

#[test]
fn test_recorder_is_initialized_by_init() {
    assert!(!is_initialized());

    common::init();

    assert!(is_initialized());
}

#[test]
fn test_recorder_is_enabled_while_tracing() {
    common::init();
    assert!(!is_enabled());

    common::enable();
    assert!(is_enabled());

    // SAFETY: The recorder is initialized.
    unsafe { sys::trc_rs_stop() };
    assert!(!is_enabled());
}

#[test]
fn test_entries_created_with_address_are_found_by_it() {
    common::init();

    let first = create_entry(&FIRST);
    let second = create_entry(&SECOND);

    assert_eq!((find(&FIRST), find(&SECOND)), (first, second));
}

#[test]
fn test_entry_creation_beyond_full_table_fails_without_entry() {
    common::init();

    let failed = OBJECTS
        .iter()
        .map(try_create_entry)
        .find(|(result, _)| *result != success());

    assert_eq!(failed, Some((failure(), ptr::null_mut())));
}

#[test]
fn test_task_entries_have_task_addresses() {
    common::init();
    let entries = [
        register_task(&FIRST, "first"),
        register_task(&SECOND, "second"),
    ];

    let addresses = entries.map(|entry| {
        let mut task = ptr::null_mut();
        // SAFETY: The entry handle is valid, and `task` is valid for writes.
        assert_succeeds(unsafe { sys::trc_rs_entry_get_address(entry, &raw mut task) });
        task
    });

    assert_eq!(addresses, [address(&FIRST), address(&SECOND)]);
}

#[test]
fn test_task_entries_have_task_names() {
    common::init();
    let entries = [
        register_task(&FIRST, "first"),
        register_task(&SECOND, "second"),
    ];

    assert_eq!(entries.map(entry_symbol), ["first", "second"]);
}

#[test]
fn test_entry_states_are_set() {
    common::init();
    let first = create_entry(&FIRST);
    let second = create_entry(&SECOND);

    // SAFETY: The entry handles are valid, and the indices are below the state
    // count.
    unsafe {
        assert_succeeds(sys::trc_rs_entry_set_state(first, 1, 42));
        assert_succeeds(sys::trc_rs_entry_set_state(first, 2, 7));
        assert_succeeds(sys::trc_rs_entry_set_state(second, 1, 9));
    }

    assert_eq!(
        [
            entry_state(first, 1),
            entry_state(first, 2),
            entry_state(second, 1)
        ],
        [42, 7, 9]
    );
}

#[test]
fn test_entry_addresses_are_returned() {
    common::init();
    let entries = [create_entry(&FIRST), create_entry(&SECOND)];

    // SAFETY: The entry handles are valid.
    let addresses = entries.map(|entry| unsafe { sys::trc_rs_entry_get_address_return(entry) });

    assert_eq!(addresses, [address(&FIRST), address(&SECOND)]);
}

#[test]
fn test_entry_options_are_set_and_cleared() {
    common::init();
    let first = create_entry(&FIRST);
    let second = create_entry(&SECOND);

    // SAFETY: The entry handles are valid.
    unsafe {
        assert_succeeds(sys::trc_rs_entry_set_options(first, 0b110));
        assert_succeeds(sys::trc_rs_entry_set_options(second, 0b001));
        assert_succeeds(sys::trc_rs_entry_clear_options(first, 0b010));
    }

    assert_eq!(
        [entry_options(first), entry_options(second)],
        [0b100, 0b001]
    );
}

#[test]
fn test_objects_are_found_by_address() {
    common::init();
    let entries = [create_entry(&FIRST), create_entry(&SECOND)];

    let objects = [&FIRST, &SECOND].map(|object| {
        let mut handle = NonNull::dangling().as_ptr();
        // SAFETY: The recorder is initialized, and `handle` is valid for
        // writes.
        assert_succeeds(unsafe { sys::trc_rs_object_find(address(object), &raw mut handle) });
        handle
    });

    assert_eq!(objects, entries);
}

#[test]
fn test_object_has_address_and_name() {
    common::init();
    register_task(&FIRST, "first");
    let object = register_task(&SECOND, "second");
    let (mut task, mut name) = (ptr::null_mut(), ptr::null());

    // SAFETY: The object handle is valid, and the outputs are valid for
    // writes.
    let returned = unsafe {
        assert_succeeds(sys::trc_rs_object_get_address(object, &raw mut task));
        assert_succeeds(sys::trc_rs_object_get_name(object, &raw mut name));
        sys::trc_rs_object_get_address_return(object)
    };

    assert_eq!([task, returned], [address(&SECOND); 2]);
    // SAFETY: Entry symbols are NUL-terminated and live in the entry table.
    assert_eq!(unsafe { CStr::from_ptr(name) }, c"second");
}

#[test]
fn test_object_states_are_set() {
    common::init();
    let object = create_entry(&FIRST);

    // SAFETY: The object handle is valid, and the index is below the state
    // count.
    unsafe {
        assert_succeeds(sys::trc_rs_object_set_state(object, 5));
        assert_succeeds(sys::trc_rs_object_set_specific_state(object, 2, 6));
    }

    assert_eq!([entry_state(object, 0), entry_state(object, 2)], [5, 6]);
}

#[test]
fn test_object_specific_states_are_read() {
    common::init();
    let object = create_entry(&FIRST);
    let (mut first, mut second) = (0, 0);

    // SAFETY: The object handle is valid, the indices are below the state
    // count, and the outputs are valid for writes.
    unsafe {
        assert_succeeds(sys::trc_rs_entry_set_state(object, 1, 42));
        assert_succeeds(sys::trc_rs_entry_set_state(object, 2, 7));
        assert_succeeds(sys::trc_rs_object_get_specific_state(
            object,
            1,
            &raw mut first,
        ));
        assert_succeeds(sys::trc_rs_object_get_specific_state(
            object,
            2,
            &raw mut second,
        ));
    }

    assert_eq!([first, second], [42, 7]);
}

#[test]
fn test_object_options_are_set() {
    common::init();
    let object = create_entry(&FIRST);

    // SAFETY: The object handle is valid.
    assert_succeeds(unsafe { sys::trc_rs_object_set_options(object, 0b101) });

    assert_eq!(entry_options(object), 0b101);
}

#[test]
fn test_object_state_is_set_without_handle() {
    common::init();
    let entries = [create_entry(&FIRST), create_entry(&SECOND)];

    // SAFETY: The recorder is initialized.
    assert_succeeds(unsafe { sys::trc_rs_object_set_state_without_handle(address(&SECOND), 8) });

    assert_eq!(entries.map(|entry| entry_state(entry, 0)), [0, 8]);
}

#[test]
fn test_counter_is_added_to_increased_and_decreased() {
    common::init();
    let name = "counter";
    let mut counter = ptr::null_mut();
    // SAFETY: The recorder is initialized, `name` is valid for `name.len()`
    // bytes, and `counter` is valid for writes.
    assert_succeeds(unsafe {
        sys::trc_rs_counter_create(
            name.as_ptr().cast(),
            name.len(),
            10,
            -100,
            100,
            &raw mut counter,
        )
    });

    // SAFETY: The counter handle is valid.
    let values = unsafe {
        assert_succeeds(sys::trc_rs_counter_add(counter, 5));
        let added = sys::trc_rs_counter_get(counter);
        assert_succeeds(sys::trc_rs_counter_increase(counter));
        let increased = sys::trc_rs_counter_get(counter);
        assert_succeeds(sys::trc_rs_counter_decrease(counter));
        [added, increased, sys::trc_rs_counter_get(counter)]
    };

    assert_eq!(values, [15, 16, 15]);
}

#[test]
fn test_no_isr_is_current_outside_isrs() {
    common::init();

    assert_eq!([isr_nesting(), isr_nesting_returned()], [-1, -1]);
    assert_eq!(current_isr(), (failure(), ptr::null_mut()));
}

#[test]
fn test_innermost_isr_is_current() {
    common::init();
    enter_isr("outer");

    let inner = enter_isr("inner");

    assert_eq!([isr_nesting(), isr_nesting_returned()], [1, 1]);
    assert_eq!(current_isr(), (success(), inner));
}

#[test]
fn test_interval_channel_state_is_its_set() {
    common::init();
    let (set_name, channel_name) = ("set", "channel");
    let (mut set, mut channel, mut state) = (ptr::null_mut(), ptr::null_mut(), 0);

    // SAFETY: The recorder is initialized, the names are valid for their
    // lengths, the outputs are valid for writes, and `set` is valid when
    // creating `channel`.
    unsafe {
        assert_succeeds(sys::trc_rs_interval_channel_set_create(
            set_name.as_ptr().cast(),
            set_name.len(),
            &raw mut set,
        ));
        assert_succeeds(sys::trc_rs_interval_channel_create(
            set,
            channel_name.as_ptr().cast(),
            channel_name.len(),
            &raw mut channel,
        ));
        assert_succeeds(sys::trc_rs_interval_get_state(channel, &raw mut state));
    }

    assert_eq!(state, set.addr() as sys::TraceUnsignedBaseType_t);
}

#[test]
fn test_current_task_is_set() {
    common::init();
    let mut task = ptr::null_mut();

    // SAFETY: The recorder is initialized, and `task` is valid for writes.
    unsafe {
        assert_succeeds(sys::trc_rs_task_set_current(address(&FIRST)));
        assert_succeeds(sys::trc_rs_task_get_current(&raw mut task));
    }

    assert_eq!(task, address(&FIRST));
}

#[test]
fn test_current_task_is_returned() {
    common::init();

    // SAFETY: The recorder is initialized.
    let task = unsafe {
        assert_succeeds(sys::trc_rs_task_set_current(address(&FIRST)));
        sys::trc_rs_task_get_current_return()
    };

    assert_eq!(task, address(&FIRST));
}

#[test]
fn test_current_task_is_set_on_core() {
    common::init();

    // SAFETY: The recorder is initialized, and the core exists.
    let task = unsafe {
        assert_succeeds(sys::trc_rs_task_set_current_on_core(
            common::LAST_CORE,
            address(&FIRST),
        ));
        sys::trc_rs_task_get_current_return()
    };

    assert_eq!(task, address(&FIRST));
}

#[test]
fn test_current_task_is_returned_on_core() {
    common::init();
    let mut task = ptr::null_mut();

    // SAFETY: The recorder is initialized, the core exists, and `task` is valid
    // for writes.
    let returned = unsafe {
        assert_succeeds(sys::trc_rs_task_set_current(address(&FIRST)));
        assert_succeeds(sys::trc_rs_task_get_current_on_core(
            common::LAST_CORE,
            &raw mut task,
        ));
        sys::trc_rs_task_get_current_on_core_return(common::LAST_CORE)
    };

    assert_eq!([task, returned], [address(&FIRST); 2]);
}

#[test]
fn test_tasks_are_found_by_address() {
    common::init();
    let entries = [
        register_task(&FIRST, "first"),
        register_task(&SECOND, "second"),
    ];

    let tasks = [&FIRST, &SECOND].map(|object| {
        let mut task = NonNull::dangling().as_ptr();
        // SAFETY: The recorder is initialized, and `task` is valid for writes.
        assert_succeeds(unsafe { sys::trc_rs_task_find(address(object), &raw mut task) });
        task
    });

    assert_eq!(tasks, entries);
}

#[test]
fn test_task_has_address_and_name() {
    common::init();
    register_task(&FIRST, "first");
    let task = register_task(&SECOND, "second");
    let (mut id, mut name) = (ptr::null_mut(), ptr::null());

    // SAFETY: The task handle is valid, and the outputs are valid for writes.
    let returned = unsafe {
        assert_succeeds(sys::trc_rs_task_get_address(task, &raw mut id));
        assert_succeeds(sys::trc_rs_task_get_name(task, &raw mut name));
        sys::trc_rs_task_get_address_return(task)
    };

    assert_eq!([id, returned], [address(&SECOND); 2]);
    // SAFETY: Entry symbols are NUL-terminated and live in the entry table.
    assert_eq!(unsafe { CStr::from_ptr(name) }, c"second");
}

#[test]
fn test_task_registered_without_handle_has_name() {
    common::init();

    // SAFETY: The recorder is initialized, and the name is NUL-terminated.
    let result =
        unsafe { sys::trc_rs_task_register_without_handle(address(&FIRST), c"first".as_ptr(), 1) };

    assert_succeeds(result);
    assert_eq!(entry_symbol(find(&FIRST)), "first");
}

#[test]
fn test_task_unregistered_without_handle_is_gone() {
    common::init();
    register_task(&FIRST, "first");

    // SAFETY: The recorder is initialized.
    assert_succeeds(unsafe { sys::trc_rs_task_unregister_without_handle(address(&FIRST), 1) });

    assert_eq!(try_find(&FIRST).0, failure());
}

#[test]
fn test_task_name_is_set_without_handle() {
    common::init();
    let task = register_task(&FIRST, "first");

    // SAFETY: The recorder is initialized, and the name is NUL-terminated.
    let result =
        unsafe { sys::trc_rs_task_set_name_without_handle(address(&FIRST), c"renamed".as_ptr()) };

    assert_succeeds(result);
    assert_eq!(entry_symbol(task), "renamed");
}

#[test]
fn test_task_instance_finished_now_and_next_have_own_events() {
    common::init();
    common::enable();

    // SAFETY: The recorder is enabled.
    assert_succeeds(unsafe { sys::trc_rs_task_instance_finished_now() });
    let now = common::last_event_code();
    // SAFETY: The recorder is enabled.
    assert_succeeds(unsafe { sys::trc_rs_task_instance_finished_next() });
    let next = common::last_event_code();

    assert_eq!(
        [now, next],
        [sys::PSF_EVENT_IFE_DIRECT, sys::PSF_EVENT_IFE_NEXT]
    );
}

#[test]
fn test_thread_has_thread_events() {
    common::init();
    common::enable();
    let mut thread = ptr::null_mut();

    // SAFETY: The recorder is enabled, the name is NUL-terminated, and
    // `thread` is valid for writes.
    assert_succeeds(unsafe {
        sys::trc_rs_thread_register(c"thread".as_ptr(), 2, 5, &raw mut thread)
    });
    let create = common::last_event();
    let name = entry_symbol(thread);
    let id = entry_word(thread);
    // SAFETY: The thread handle is valid.
    assert_succeeds(unsafe { sys::trc_rs_thread_unregister(thread, 3) });
    let delete = common::last_event();

    assert_eq!(name, "thread");
    assert_eq!(create, (sys::PSF_EVENT_THREAD_CREATE, vec![id, 2, 5]));
    assert_eq!(delete, (sys::PSF_EVENT_THREAD_DELETE, vec![id, 3]));
}

#[test]
fn test_thread_without_handle_has_thread_events() {
    common::init();
    common::enable();

    // SAFETY: The recorder is enabled, and the name is NUL-terminated.
    assert_succeeds(unsafe {
        sys::trc_rs_thread_register_without_handle(address(&FIRST), c"thread".as_ptr(), 2, 5)
    });
    let create = common::last_event();
    let name = entry_symbol(find(&FIRST));
    // SAFETY: The recorder is enabled.
    assert_succeeds(unsafe { sys::trc_rs_thread_unregister_without_handle(address(&FIRST), 3) });
    let delete = common::last_event();

    assert_eq!(name, "thread");
    assert_eq!(
        create,
        (sys::PSF_EVENT_THREAD_CREATE, vec![word(&FIRST), 2, 5])
    );
    assert_eq!(
        delete,
        (sys::PSF_EVENT_THREAD_DELETE, vec![word(&FIRST), 3])
    );
    assert_eq!(try_find(&FIRST).0, failure());
}

#[test]
fn test_thread_priority_is_traced() {
    common::init();
    common::enable();
    let thread = register_task(&FIRST, "first");

    // SAFETY: The thread handle is valid.
    assert_succeeds(unsafe { sys::trc_rs_thread_set_priority(thread, 4) });

    assert_eq!(
        common::last_event(),
        (sys::PSF_EVENT_TASK_PRIORITY, vec![word(&FIRST), 4])
    );
}

#[test]
fn test_thread_priority_is_traced_without_handle() {
    common::init();
    common::enable();
    register_task(&FIRST, "first");

    // SAFETY: The recorder is enabled.
    assert_succeeds(unsafe { sys::trc_rs_thread_set_priority_without_handle(address(&FIRST), 4) });

    assert_eq!(
        common::last_event(),
        (sys::PSF_EVENT_TASK_PRIORITY, vec![word(&FIRST), 4])
    );
}

#[test]
fn test_thread_switch_is_traced() {
    common::init();
    common::enable();
    register_task(&FIRST, "first");

    // SAFETY: The recorder is enabled.
    assert_succeeds(unsafe { sys::trc_rs_thread_switch(address(&FIRST), 4) });

    assert_eq!(
        common::last_event(),
        (sys::PSF_EVENT_TASK_ACTIVATE, vec![word(&FIRST), 4])
    );
}

#[test]
fn test_thread_ready_is_traced() {
    common::init();
    common::enable();
    register_task(&FIRST, "first");

    // SAFETY: The recorder is enabled.
    assert_succeeds(unsafe { sys::trc_rs_thread_ready(address(&FIRST)) });

    assert_eq!(
        common::last_event(),
        (sys::PSF_EVENT_TASK_READY, vec![word(&FIRST)])
    );
}

#[test]
fn test_process_has_process_events() {
    common::init();
    common::enable();
    let mut process = ptr::null_mut();

    // SAFETY: The recorder is enabled, the name is NUL-terminated, and
    // `process` is valid for writes.
    assert_succeeds(unsafe {
        sys::trc_rs_process_register(c"process".as_ptr(), 2, &raw mut process)
    });
    let create = common::last_event();
    let name = entry_symbol(process);
    let id = entry_word(process);
    // SAFETY: The process handle is valid.
    assert_succeeds(unsafe { sys::trc_rs_process_unregister(process, 3) });
    let delete = common::last_event();

    assert_eq!(name, "process");
    assert_eq!(create, (sys::PSF_EVENT_PROCESS_CREATE, vec![id, 2]));
    assert_eq!(delete, (sys::PSF_EVENT_PROCESS_DELETE, vec![id, 3]));
}

#[test]
fn test_process_without_handle_has_process_events() {
    common::init();
    common::enable();

    // SAFETY: The recorder is enabled, and the name is NUL-terminated.
    assert_succeeds(unsafe {
        sys::trc_rs_process_register_without_handle(address(&FIRST), c"process".as_ptr(), 2)
    });
    let create = common::last_event();
    let name = entry_symbol(find(&FIRST));
    // SAFETY: The recorder is enabled.
    assert_succeeds(unsafe { sys::trc_rs_process_unregister_without_handle(address(&FIRST), 3) });
    let delete = common::last_event();

    assert_eq!(name, "process");
    assert_eq!(
        create,
        (sys::PSF_EVENT_PROCESS_CREATE, vec![word(&FIRST), 2])
    );
    assert_eq!(
        delete,
        (sys::PSF_EVENT_PROCESS_DELETE, vec![word(&FIRST), 3])
    );
    assert_eq!(try_find(&FIRST).0, failure());
}

#[test]
fn test_static_runnables_have_events_of_their_set() {
    common::init();
    let mut set = ptr::null_mut();
    // SAFETY: The recorder is initialized, the name is NUL-terminated, and
    // `set` is valid for writes.
    assert_succeeds(unsafe {
        sys::trc_rs_runnable_register_static_set(c"set".as_ptr(), 1, 0, 0, 2, &raw mut set)
    });
    common::enable();

    // SAFETY: The set handle is valid, and the ID is below its count.
    assert_succeeds(unsafe { sys::trc_rs_runnable_start_static(set, 1) });
    let start = common::last_event_code();
    // SAFETY: The recorder is enabled.
    assert_succeeds(unsafe { sys::trc_rs_runnable_stop_static() });
    let stop = common::last_event_code();

    assert_eq!(
        [start, stop],
        [extension_base(set) + 1, sys::PSF_EVENT_RUNNABLE_STOP]
    );
}

#[test]
fn test_heap_states_are_set() {
    common::init();
    let heap = create_heap();

    // SAFETY: The heap handle is valid.
    unsafe {
        assert_succeeds(sys::trc_rs_heap_set_current(heap, 1));
        assert_succeeds(sys::trc_rs_heap_set_high_water_mark(heap, 2));
        assert_succeeds(sys::trc_rs_heap_set_max(heap, 3));
    }

    assert_eq!(
        [
            heap_state(heap, sys::TRC_HEAP_STATE_INDEX_CURRENT),
            heap_state(heap, sys::TRC_HEAP_STATE_INDEX_HIGHWATERMARK),
            heap_state(heap, sys::TRC_HEAP_STATE_INDEX_MAX)
        ],
        [1, 2, 3]
    );
}

#[test]
fn test_heap_states_are_read() {
    common::init();
    let heap = create_heap();

    // SAFETY: The heap handle is valid, and the indices are below the state
    // count.
    unsafe {
        assert_succeeds(sys::trc_rs_entry_set_state(
            heap,
            sys::TRC_HEAP_STATE_INDEX_CURRENT.into(),
            1,
        ));
        assert_succeeds(sys::trc_rs_entry_set_state(
            heap,
            sys::TRC_HEAP_STATE_INDEX_HIGHWATERMARK.into(),
            2,
        ));
        assert_succeeds(sys::trc_rs_entry_set_state(
            heap,
            sys::TRC_HEAP_STATE_INDEX_MAX.into(),
            3,
        ));
    }

    assert_eq!(heap_states(heap), [1, 2, 3]);
}

#[test]
fn test_heap_states_follow_allocations() {
    common::init();
    let heap = create_heap();

    // SAFETY: The heap handle is valid.
    unsafe {
        sys::trc_rs_heap_alloc(heap, address(&FIRST), 100);
        sys::trc_rs_heap_alloc(heap, address(&SECOND), 50);
        sys::trc_rs_heap_free(heap, address(&FIRST), 100);
    }

    assert_eq!(heap_states(heap)[..2], [50, 150]);
}

#[test]
fn test_extension_event_ids_follow_its_base() {
    common::init();
    let mut extension = ptr::null_mut();
    // SAFETY: The recorder is initialized, the name is NUL-terminated, and
    // `extension` is valid for writes.
    assert_succeeds(unsafe {
        sys::xTraceExtensionCreate(c"extension".as_ptr(), 1, 0, 0, 4, &raw mut extension)
    });

    // SAFETY: The extension handle is valid.
    let id = unsafe { sys::trc_rs_extension_get_event_id(extension, 3) };

    assert_eq!(id, extension_base(extension) + 3);
}

#[test]
fn test_timestamp_comes_from_timestamp_source() {
    common::init();

    assert_eq!([timestamp_at(1234), timestamp_at(5678)], [1234, 5678]);
}

#[test]
fn test_decreasing_timestamp_counts_wraparound() {
    common::init();
    timestamp_at(1234);
    timestamp_at(5);
    let mut wraparounds = 0;

    // SAFETY: The recorder is initialized, and `wraparounds` is valid for
    // writes.
    assert_succeeds(unsafe { sys::trc_rs_timestamp_get_wraparounds(&raw mut wraparounds) });

    assert_eq!(wraparounds, 1);
}

#[test]
fn test_timestamp_frequency_period_and_os_tick_count_are_set() {
    common::init();
    let (mut frequency, mut period, mut count) = (0, 0, 0);

    // SAFETY: The recorder is initialized, and the outputs are valid for
    // writes.
    unsafe {
        assert_succeeds(sys::trc_rs_timestamp_set_frequency(48_000_000));
        assert_succeeds(sys::trc_rs_timestamp_set_period(1000));
        assert_succeeds(sys::trc_rs_timestamp_set_os_tick_count(7));
        assert_succeeds(sys::trc_rs_timestamp_get_frequency(&raw mut frequency));
        assert_succeeds(sys::trc_rs_timestamp_get_period(&raw mut period));
        assert_succeeds(sys::trc_rs_timestamp_get_os_tick_count(&raw mut count));
    }

    assert_eq!((frequency, period, count), (48_000_000, 1000, 7));
}
