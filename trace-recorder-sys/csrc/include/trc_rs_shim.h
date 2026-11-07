/*
 * Functions that the Rust side calls instead of upstream's API. Depending on
 * the configuration, upstream's API consists partly of macros, which bindgen
 * can't see; these functions exist in every configuration.
 */

#ifndef TRC_RS_SHIM_H
#define TRC_RS_SHIM_H

#include <stdint.h>
#include <trcRecorder.h>

#ifdef __cplusplus
extern "C" {
#endif

traceResult trc_rs_initialize(void);
traceResult trc_rs_enable(uint32_t start);
traceResult trc_rs_poll(void);

#ifdef __cplusplus
}
#endif

#endif /* TRC_RS_SHIM_H */
