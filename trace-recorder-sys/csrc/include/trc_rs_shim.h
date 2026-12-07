/*
 * Functions that the Rust side calls instead of upstream's API. They exist in
 * every configuration and guard against upstream behavior that safe Rust can't
 * allow. 
 * Those named after an upstream macro only make it callable with the same parameter requirements.
 */

#ifndef TRC_RS_SHIM_H
#define TRC_RS_SHIM_H

#include <stddef.h>
#include <stdint.h>
#include <trcRecorder.h>

#if (TRC_USE_TRACEALYZER_RECORDER == 1)
/* The most the recorder writes at once when tracing starts: the header, the
 * timestamp info, the entry table, and the start event. */
#define TRC_RS_START_DATA_SIZE \
	(sizeof(TraceHeaderBuffer_t) + \
	sizeof(TraceTimestampData_t) + \
	3 * sizeof(TraceUnsignedBaseType_t) + \
	(TRC_ENTRY_TABLE_SLOTS) * sizeof(TraceEntry_t) + \
	sizeof(TraceEvent0_t) + (TRC_CFG_CORE_COUNT) * sizeof(TraceUnsignedBaseType_t))
#define TRC_RS_USE_INTERNAL_BUFFER (TRC_USE_INTERNAL_BUFFER)
#else
#define TRC_RS_START_DATA_SIZE 0
#define TRC_RS_USE_INTERNAL_BUFFER 0
#endif

/* Returned by trc_rs_task_register if the ID is reserved or already in use. */
#define TRC_RS_ID_UNAVAILABLE 2

/* The most characters upstream takes from a message or format string. */
#define TRC_RS_PRINT_MAX_LENGTH 128u

/* The most arguments a format string takes. */
#define TRC_RS_PRINTF_MAX_ARGS 5u

/* The most arguments a registered format string takes. */
#define TRC_RS_PRINT_FIXED_MAX_ARGS 4u

/* Returned by trc_rs_extension_create if the event codes left are too few. */
#define TRC_RS_EVENT_CODES_EXHAUSTED 3

/* One more than the highest event code; the event header has 12 bits for it. */
#define TRC_RS_EVENT_CODE_LIMIT 0x1000u

/* The most words an extension event holds. */
#define TRC_RS_EXTENSION_MAX_WORDS 6u

#ifdef __cplusplus
extern "C" {
#endif

/* Recorder */
traceResult trc_rs_initialize(void);
traceResult trc_rs_enable(uint32_t start);
traceResult trc_rs_poll(void);
void trc_rs_stop(void);
const char* trc_rs_take_error(void);
uint32_t trc_rs_is_recorder_initialized(void);
uint32_t trc_rs_is_recorder_enabled(void);

/* Entries */
traceResult trc_rs_entry_create_with_address(void* address, TraceEntryHandle_t* entry);
traceResult trc_rs_entry_set_state(TraceEntryHandle_t entry, TraceUnsignedBaseType_t index, TraceUnsignedBaseType_t state);
traceResult trc_rs_entry_get_state(TraceEntryHandle_t entry, TraceUnsignedBaseType_t index, TraceUnsignedBaseType_t* state);
traceResult trc_rs_entry_set_options(TraceEntryHandle_t entry, uint32_t mask);
traceResult trc_rs_entry_clear_options(TraceEntryHandle_t entry, uint32_t mask);
traceResult trc_rs_entry_get_options(TraceEntryHandle_t entry, uint32_t* options);
traceResult trc_rs_entry_get_address(TraceEntryHandle_t entry, void** address);
traceResult trc_rs_entry_get_symbol(TraceEntryHandle_t entry, const char** symbol);
void* trc_rs_entry_get_address_return(TraceEntryHandle_t entry);

/* Objects */
traceResult trc_rs_object_find(void* address, TraceObjectHandle_t* object);
traceResult trc_rs_object_get_address(TraceObjectHandle_t object, void** address);
void* trc_rs_object_get_address_return(TraceObjectHandle_t object);
traceResult trc_rs_object_get_name(TraceObjectHandle_t object, const char** name);
traceResult trc_rs_object_set_state(TraceObjectHandle_t object, TraceUnsignedBaseType_t state);
traceResult trc_rs_object_set_specific_state(TraceObjectHandle_t object, uint32_t index, TraceUnsignedBaseType_t state);
traceResult trc_rs_object_get_specific_state(TraceObjectHandle_t object, uint32_t index, TraceUnsignedBaseType_t* state);
traceResult trc_rs_object_set_options(TraceObjectHandle_t object, uint32_t options);
traceResult trc_rs_object_set_state_without_handle(void* address, TraceUnsignedBaseType_t state);

/* Timestamps */
traceResult trc_rs_timestamp_get(uint32_t* timestamp);
traceResult trc_rs_timestamp_get_wraparounds(uint32_t* wraparounds);
traceResult trc_rs_timestamp_set_frequency(TraceUnsignedBaseType_t frequency);
traceResult trc_rs_timestamp_get_frequency(TraceUnsignedBaseType_t* frequency);
traceResult trc_rs_timestamp_set_period(uint32_t period);
traceResult trc_rs_timestamp_get_period(uint32_t* period);
traceResult trc_rs_timestamp_set_os_tick_count(uint32_t count);
traceResult trc_rs_timestamp_get_os_tick_count(uint32_t* count);

/* User events */
traceResult trc_rs_string_register(const char* text, size_t length, TraceStringHandle_t* string);
void trc_rs_print(TraceStringHandle_t channel, const char* message, size_t length);
void trc_rs_printf(TraceStringHandle_t channel, const char* format, size_t length, const TraceUnsignedBaseType_t* args);
void trc_rs_print_fixed(TraceStringHandle_t channel, TraceStringHandle_t format, size_t count, const TraceUnsignedBaseType_t* args);
traceResult trc_rs_elf_register(const char* name, size_t length);

/* Counters */
traceResult trc_rs_counter_create(const char* name, size_t length, int32_t initial, int32_t lower, int32_t upper, TraceCounterHandle_t* counter);
void trc_rs_counter_set(TraceCounterHandle_t counter, int32_t value);
int32_t trc_rs_counter_get(TraceCounterHandle_t counter);
void trc_rs_counter_set_callback(TraceCounterCallback_t callback);
void trc_rs_counter_limits(TraceCounterHandle_t counter, int32_t* lower, int32_t* upper);
size_t trc_rs_counter_name(TraceCounterHandle_t counter, const char** name);
traceResult trc_rs_counter_add(TraceCounterHandle_t counter, TraceBaseType_t value);
traceResult trc_rs_counter_increase(TraceCounterHandle_t counter);
traceResult trc_rs_counter_decrease(TraceCounterHandle_t counter);

/* ISRs */
traceResult trc_rs_isr_register(const char* name, size_t length, uint32_t priority, TraceISRHandle_t* isr);
traceResult trc_rs_isr_begin(TraceISRHandle_t isr);
uint32_t trc_rs_isr_end(uint32_t switch_pending);
traceResult trc_rs_isr_get_current(TraceISRHandle_t* isr);
traceResult trc_rs_isr_get_current_nesting(int32_t* nesting);
int32_t trc_rs_isr_get_current_nesting_returned(void);

/* Intervals */
traceResult trc_rs_interval_channel_set_create(const char* name, size_t length, TraceIntervalChannelSetHandle_t* set);
traceResult trc_rs_interval_channel_create(TraceIntervalChannelSetHandle_t set, const char* name, size_t length, TraceIntervalChannelHandle_t* channel);
TraceIntervalInstanceHandle_t trc_rs_interval_start(TraceIntervalChannelHandle_t channel, uint32_t value);
void trc_rs_interval_stop(TraceIntervalChannelHandle_t channel, TraceIntervalInstanceHandle_t instance);
traceResult trc_rs_interval_get_state(TraceIntervalChannelHandle_t channel, TraceUnsignedBaseType_t* state);

/* State machines */
traceResult trc_rs_state_machine_create(const char* name, size_t length, TraceStateMachineHandle_t* machine);
traceResult trc_rs_state_machine_state_create(TraceStateMachineHandle_t machine, const char* name, size_t length, TraceStateMachineStateHandle_t* state);
void trc_rs_state_machine_set_state(TraceStateMachineHandle_t machine, TraceStateMachineStateHandle_t state);

/* Tasks */
traceResult trc_rs_task_register(void* id, const char* name, size_t length, uint32_t priority, TraceTaskHandle_t* task);
void trc_rs_task_unregister(TraceTaskHandle_t task);
void trc_rs_task_ready(TraceTaskHandle_t task);
void trc_rs_task_switch(TraceTaskHandle_t task);
traceResult trc_rs_task_create(const char* name, size_t length, uint32_t priority, TraceTaskHandle_t* task);
void trc_rs_task_set_name(TraceTaskHandle_t task, const char* name, size_t length);
void trc_rs_task_set_priority(TraceTaskHandle_t task, uint32_t priority);
void trc_rs_task_instance_finished(TraceTaskHandle_t task);
traceResult trc_rs_idle_register(const char* name, size_t length);
traceResult trc_rs_task_set_current(void* task);
traceResult trc_rs_task_get_current(void** task);
void* trc_rs_task_get_current_return(void);
traceResult trc_rs_task_set_current_on_core(uint32_t core, void* task);
traceResult trc_rs_task_get_current_on_core(uint32_t core, void** task);
void* trc_rs_task_get_current_on_core_return(uint32_t core);
traceResult trc_rs_task_find(void* address, TraceTaskHandle_t* task);
traceResult trc_rs_task_get_address(TraceTaskHandle_t task, void** address);
void* trc_rs_task_get_address_return(TraceTaskHandle_t task);
traceResult trc_rs_task_get_name(TraceTaskHandle_t task, const char** name);
traceResult trc_rs_task_register_without_handle(void* address, const char* name, TraceUnsignedBaseType_t priority);
traceResult trc_rs_task_unregister_without_handle(void* address, TraceUnsignedBaseType_t priority);
traceResult trc_rs_task_set_name_without_handle(void* address, const char* name);
traceResult trc_rs_task_instance_finished_now(void);
traceResult trc_rs_task_instance_finished_next(void);

/* Threads and processes */
traceResult trc_rs_thread_register(const char* name, TraceUnsignedBaseType_t priority, TraceUnsignedBaseType_t process, TraceThreadHandle_t* thread);
traceResult trc_rs_thread_register_without_handle(void* address, const char* name, TraceUnsignedBaseType_t priority, TraceUnsignedBaseType_t process);
traceResult trc_rs_thread_unregister(TraceThreadHandle_t thread, TraceUnsignedBaseType_t priority);
traceResult trc_rs_thread_unregister_without_handle(void* address, TraceUnsignedBaseType_t priority);
traceResult trc_rs_thread_set_priority(TraceThreadHandle_t thread, TraceUnsignedBaseType_t priority);
traceResult trc_rs_thread_set_priority_without_handle(void* address, TraceUnsignedBaseType_t priority);
traceResult trc_rs_thread_switch(void* thread, TraceUnsignedBaseType_t priority);
traceResult trc_rs_thread_ready(void* thread);
traceResult trc_rs_process_register(const char* name, TraceUnsignedBaseType_t priority, TraceProcessHandle_t* process);
traceResult trc_rs_process_register_without_handle(void* address, const char* name, TraceUnsignedBaseType_t priority);
traceResult trc_rs_process_unregister(TraceProcessHandle_t process, TraceUnsignedBaseType_t priority);
traceResult trc_rs_process_unregister_without_handle(void* address, TraceUnsignedBaseType_t priority);

/* Runnables */
traceResult trc_rs_runnable_register(const char* name, size_t length, TraceRunnableHandle_t* runnable);
traceResult trc_rs_runnable_start(TraceRunnableHandle_t runnable);
void trc_rs_runnable_stop(void);
traceResult trc_rs_runnable_register_static_set(const char* name, uint8_t major, uint8_t minor, uint16_t patch, uint32_t count, TraceRunnableStaticSetHandle_t* set);
traceResult trc_rs_runnable_start_static(TraceRunnableStaticSetHandle_t set, uint32_t id);
traceResult trc_rs_runnable_stop_static(void);

/* Heap */
traceResult trc_rs_heap_create(const char* name, size_t length, TraceHeapHandle_t* heap);
void trc_rs_heap_alloc(TraceHeapHandle_t heap, void* address, TraceUnsignedBaseType_t size);
void trc_rs_heap_free(TraceHeapHandle_t heap, void* address, TraceUnsignedBaseType_t size);
traceResult trc_rs_heap_set_current(TraceHeapHandle_t heap, TraceUnsignedBaseType_t current);
traceResult trc_rs_heap_get_current(TraceHeapHandle_t heap, TraceUnsignedBaseType_t* current);
traceResult trc_rs_heap_set_high_water_mark(TraceHeapHandle_t heap, TraceUnsignedBaseType_t high_water_mark);
traceResult trc_rs_heap_get_high_water_mark(TraceHeapHandle_t heap, TraceUnsignedBaseType_t* high_water_mark);
traceResult trc_rs_heap_set_max(TraceHeapHandle_t heap, TraceUnsignedBaseType_t max);
traceResult trc_rs_heap_get_max(TraceHeapHandle_t heap, TraceUnsignedBaseType_t* max);

/* Extensions */
traceResult trc_rs_extension_create(const char* name, size_t length, uint8_t major, uint8_t minor, uint16_t patch, uint32_t count, uint32_t* base);
void trc_rs_extension_record(uint32_t code, size_t count, const TraceUnsignedBaseType_t* words);
uint32_t trc_rs_extension_get_event_id(TraceExtensionHandle_t extension, uint32_t id);

#ifdef __cplusplus
}
#endif

#endif /* TRC_RS_SHIM_H */
