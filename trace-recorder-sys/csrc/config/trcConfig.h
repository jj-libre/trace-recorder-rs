/*
 * Defaults for the TraceRecorder options that the header named by
 * TRACE_RECORDER_CONFIG leaves out.
 *
 * Only options that have an effect with the BareMetal kernel port are listed.
 */

#ifndef TRC_RS_CONFIG_H
#define TRC_RS_CONFIG_H

#include <stdint.h>
#include <trc_rs_port.h>

/* The header named by TRACE_RECORDER_CONFIG, if any. */
#ifdef TRC_RS_CONFIG_HEADER
#include TRC_RS_CONFIG_HEADER
#endif

/* 0: a lower number means a higher priority (e.g. Cortex-M). */
#ifndef TRC_IRQ_PRIORITY_ORDER
#define TRC_IRQ_PRIORITY_ORDER 0
#endif

/* Base types must be able to hold a pointer, since handles are passed as
 * event parameters. */
#if !defined(TRC_BASE_TYPE) && (UINTPTR_MAX > 0xFFFFFFFFu)
#define TRC_BASE_TYPE int64_t
#define TRC_UNSIGNED_BASE_TYPE uint64_t
#endif

/* The start event holds the current task of every core. Upstream cuts events
 * off at 16 words of the base type, of which the header takes 8 bytes, so 14
 * tasks fit with 32-bit words. */
#if defined(TRC_CFG_CORE_COUNT) && (((TRC_CFG_CORE_COUNT) < 1) || ((TRC_CFG_CORE_COUNT) > 14))
#error "TRC_CFG_CORE_COUNT must be from 1 to 14"
#endif

/* Upstream's default getter always returns core 0. */
#if defined(TRC_CFG_CORE_COUNT) && ((TRC_CFG_CORE_COUNT) > 1) && !defined(TRC_CFG_GET_CURRENT_CORE)
#error "TRC_CFG_CORE_COUNT above 1 needs TRC_CFG_GET_CURRENT_CORE()"
#endif

#ifndef TRC_CFG_INCLUDE_USER_EVENTS
#define TRC_CFG_INCLUDE_USER_EVENTS 1
#endif

#ifndef TRC_CFG_INCLUDE_ISR_TRACING
#define TRC_CFG_INCLUDE_ISR_TRACING 1
#endif

#ifndef TRC_CFG_INCLUDE_READY_EVENTS
#define TRC_CFG_INCLUDE_READY_EVENTS 1
#endif

/* Tasks, ISRs, objects, strings and channels each take a slot. */
#ifndef TRC_CFG_ENTRY_SLOTS
#define TRC_CFG_ENTRY_SLOTS 32
#endif

#ifndef TRC_CFG_ENTRY_SYMBOL_MAX_LENGTH
#define TRC_CFG_ENTRY_SYMBOL_MAX_LENGTH 28
#endif

#ifndef TRC_CFG_MAX_ISR_NESTING
#define TRC_CFG_MAX_ISR_NESTING 8
#endif

#ifndef TRC_CFG_ISR_TAILCHAINING_THRESHOLD
#define TRC_CFG_ISR_TAILCHAINING_THRESHOLD 0
#endif

#ifndef TRC_CFG_RECORDER_BUFFER_ALLOCATION
#define TRC_CFG_RECORDER_BUFFER_ALLOCATION TRC_RECORDER_BUFFER_ALLOCATION_STATIC
#endif

#ifndef TRC_CFG_RECORDER_DATA_INIT
#define TRC_CFG_RECORDER_DATA_INIT 1
#endif

#ifndef TRC_CFG_RECORDER_DATA_ATTRIBUTE
#define TRC_CFG_RECORDER_DATA_ATTRIBUTE
#endif

#ifndef TRC_CFG_USE_TRACE_ASSERT
#define TRC_CFG_USE_TRACE_ASSERT 0
#endif

#ifndef TRC_CFG_USE_GCC_STATEMENT_EXPR
#define TRC_CFG_USE_GCC_STATEMENT_EXPR 0
#endif

#endif /* TRC_RS_CONFIG_H */
