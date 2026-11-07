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

#ifdef __cplusplus
}
#endif

#endif /* TRC_RS_SHIM_H */
