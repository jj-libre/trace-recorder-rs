/*
 * Hardware port backed by Rust: timestamps and critical sections are
 * provided by symbols that the Rust side defines.
 */

#ifndef TRC_RS_PORT_H
#define TRC_RS_PORT_H

#include <stdint.h>

#ifdef __cplusplus
extern "C" {
#endif

uint32_t trc_rs_timestamp_now(void);
uint32_t trc_rs_timestamp_frequency_hz(void);

uint64_t trc_rs_critical_section_acquire(void);
void trc_rs_critical_section_release(uint64_t restore_state);

#ifdef __cplusplus
}
#endif

#define TRC_CFG_HARDWARE_PORT TRC_HARDWARE_PORT_APPLICATION_DEFINED

#define TRC_HWTC_TYPE TRC_FREE_RUNNING_32BIT_INCR
#define TRC_HWTC_COUNT trc_rs_timestamp_now()
#define TRC_HWTC_PERIOD 0
#define TRC_HWTC_FREQ_HZ trc_rs_timestamp_frequency_hz()

#define TRC_CFG_ALLOC_CRITICAL_SECTION() uint64_t TRACE_ALLOC_CRITICAL_SECTION_NAME;
#define TRC_CFG_ENTER_CRITICAL_SECTION() { TRACE_ALLOC_CRITICAL_SECTION_NAME = trc_rs_critical_section_acquire(); }
#define TRC_CFG_EXIT_CRITICAL_SECTION() { trc_rs_critical_section_release(TRACE_ALLOC_CRITICAL_SECTION_NAME); }

#endif /* TRC_RS_PORT_H */
