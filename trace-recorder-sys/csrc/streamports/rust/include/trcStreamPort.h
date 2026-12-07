/*
 * Stream port backed by Rust: trace data and host commands are passed to
 * symbols that the Rust side defines.
 */

#ifndef TRC_STREAM_PORT_H
#define TRC_STREAM_PORT_H

#include <stdbool.h>
#include <stdint.h>

/* 1 if writes come from one channel per core, which the configuration asks for
 * by defining TRC_STREAM_PORT_MULTISTREAM_SUPPORT, like with upstream's ports. */
#ifdef TRC_STREAM_PORT_MULTISTREAM_SUPPORT
#define TRC_RS_STREAM_PORT_MULTISTREAM 1
#else
#define TRC_RS_STREAM_PORT_MULTISTREAM 0
#endif

#ifdef __cplusplus
extern "C" {
#endif

bool trc_rs_stream_port_write(const void* data, uint32_t size, uint32_t channel);
uint32_t trc_rs_stream_port_read(void* data, uint32_t size);
void trc_rs_stream_port_begin(void);

#ifdef __cplusplus
}
#endif

#if (TRC_USE_TRACEALYZER_RECORDER == 1)

#include <trcTypes.h>
#include <trcStreamPortConfig.h>

#ifdef __cplusplus
extern "C" {
#endif

typedef struct TraceStreamPortBuffer
{
	TraceUnsignedBaseType_t reserved;
} TraceStreamPortBuffer_t;

traceResult xTraceStreamPortInitialize(TraceStreamPortBuffer_t* pxBuffer);
traceResult xTraceStreamPortWriteData(void* pvData, uint32_t uiSize, uint32_t uiChannel, int32_t* piBytesWritten);
traceResult xTraceStreamPortReadData(void* pvData, uint32_t uiSize, int32_t* piBytesRead);

#define xTraceStreamPortOnEnable(uiStartOption) ((void)(uiStartOption), TRC_SUCCESS)
#define xTraceStreamPortOnDisable() (TRC_SUCCESS)
#define xTraceStreamPortOnTraceBegin() (trc_rs_stream_port_begin(), TRC_SUCCESS)
#define xTraceStreamPortOnTraceEnd() (TRC_SUCCESS)

#ifdef __cplusplus
}
#endif

#endif /* (TRC_USE_TRACEALYZER_RECORDER == 1) */

#endif /* TRC_STREAM_PORT_H */
