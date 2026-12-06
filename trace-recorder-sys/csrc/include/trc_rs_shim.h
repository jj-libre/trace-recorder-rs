/*
 * Functions that the Rust side calls instead of upstream's API. They exist in
 * every configuration and guard against upstream behavior that safe Rust can't
 * allow.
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

/* ISRs */
traceResult trc_rs_isr_register(const char* name, size_t length, uint32_t priority, TraceISRHandle_t* isr);
traceResult trc_rs_isr_begin(TraceISRHandle_t isr);
uint32_t trc_rs_isr_end(uint32_t switch_pending);

/* Intervals */
traceResult trc_rs_interval_channel_set_create(const char* name, size_t length, TraceIntervalChannelSetHandle_t* set);
traceResult trc_rs_interval_channel_create(TraceIntervalChannelSetHandle_t set, const char* name, size_t length, TraceIntervalChannelHandle_t* channel);
TraceIntervalInstanceHandle_t trc_rs_interval_start(TraceIntervalChannelHandle_t channel, uint32_t value);
void trc_rs_interval_stop(TraceIntervalChannelHandle_t channel, TraceIntervalInstanceHandle_t instance);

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

/* Runnables */
traceResult trc_rs_runnable_register(const char* name, size_t length, TraceRunnableHandle_t* runnable);
traceResult trc_rs_runnable_start(TraceRunnableHandle_t runnable);
void trc_rs_runnable_stop(void);

/* Heap */
traceResult trc_rs_heap_create(const char* name, size_t length, TraceHeapHandle_t* heap);
void trc_rs_heap_alloc(TraceHeapHandle_t heap, void* address, TraceUnsignedBaseType_t size);
void trc_rs_heap_free(TraceHeapHandle_t heap, void* address, TraceUnsignedBaseType_t size);

/* Extensions */
traceResult trc_rs_extension_create(const char* name, size_t length, uint8_t major, uint8_t minor, uint16_t patch, uint32_t count, uint32_t* base);
void trc_rs_extension_record(uint32_t code, size_t count, const TraceUnsignedBaseType_t* words);

#ifdef __cplusplus
}
#endif

#endif /* TRC_RS_SHIM_H */
