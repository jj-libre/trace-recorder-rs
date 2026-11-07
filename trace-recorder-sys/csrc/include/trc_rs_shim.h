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
traceResult trc_rs_channel_register(const char* name, size_t length, TraceStringHandle_t* channel);
void trc_rs_print(TraceStringHandle_t channel, const char* message, size_t length);
traceResult trc_rs_counter_create(const char* name, size_t length, int32_t initial, int32_t lower, int32_t upper, TraceCounterHandle_t* counter);
void trc_rs_counter_set(TraceCounterHandle_t counter, int32_t value);
int32_t trc_rs_counter_get(TraceCounterHandle_t counter);

#ifdef __cplusplus
}
#endif

#endif /* TRC_RS_SHIM_H */
