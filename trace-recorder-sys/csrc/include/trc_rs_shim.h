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

#ifdef __cplusplus
extern "C" {
#endif

traceResult trc_rs_initialize(void);
traceResult trc_rs_enable(uint32_t start);
traceResult trc_rs_poll(void);
void trc_rs_stop(void);
const char* trc_rs_take_error(void);
traceResult trc_rs_user_event_channel_register(const char* name, size_t length, TraceStringHandle_t* channel);
void trc_rs_print(TraceStringHandle_t channel, const char* message, size_t length);
traceResult trc_rs_counter_create(const char* name, size_t length, int32_t initial, int32_t lower, int32_t upper, TraceCounterHandle_t* counter);
void trc_rs_counter_set(TraceCounterHandle_t counter, int32_t value);
int32_t trc_rs_counter_get(TraceCounterHandle_t counter);
traceResult trc_rs_isr_register(const char* name, size_t length, uint32_t priority, TraceISRHandle_t* isr);
int32_t trc_rs_isr_begin(TraceISRHandle_t isr);
void trc_rs_isr_end(int32_t core);
traceResult trc_rs_interval_channel_set_create(const char* name, size_t length, TraceIntervalChannelSetHandle_t* set);
traceResult trc_rs_interval_channel_create(TraceIntervalChannelSetHandle_t set, const char* name, size_t length, TraceIntervalChannelHandle_t* channel);
TraceIntervalInstanceHandle_t trc_rs_interval_start(TraceIntervalChannelHandle_t channel, uint32_t value);
void trc_rs_interval_stop(TraceIntervalChannelHandle_t channel, TraceIntervalInstanceHandle_t instance);
traceResult trc_rs_task_register(void* id, const char* name, size_t length, uint32_t priority, TraceTaskHandle_t* task);
void trc_rs_task_unregister(TraceTaskHandle_t task);
void trc_rs_task_ready(TraceTaskHandle_t task);
void trc_rs_task_switch(TraceTaskHandle_t task);

#ifdef __cplusplus
}
#endif

#endif /* TRC_RS_SHIM_H */
