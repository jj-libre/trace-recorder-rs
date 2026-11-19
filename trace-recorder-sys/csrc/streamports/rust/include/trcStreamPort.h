/*
 * Stream port backed by Rust: trace data and host commands are passed to
 * symbols that the Rust side defines.
 */

#ifndef TRC_STREAM_PORT_H
#define TRC_STREAM_PORT_H

#if (TRC_USE_TRACEALYZER_RECORDER == 1)

#include <stdbool.h>
#include <stdint.h>
#include <trcTypes.h>
#include <trcStreamPortConfig.h>

/* All cores share one stream, which chunked transfers can cut mid-event. */
#if ((TRC_CFG_CORE_COUNT) > 1) && ((TRC_CFG_STREAM_PORT_USE_INTERNAL_BUFFER) == 1) && \
	((TRC_CFG_STREAM_PORT_INTERNAL_BUFFER_TRANSFER_MODE) == TRC_INTERNAL_EVENT_BUFFER_OPTION_TRANSFER_MODE_CHUNKED)
#error "Chunked transfers of the internal buffer need a single core"
#endif

#ifdef __cplusplus
extern "C" {
#endif

bool trc_rs_stream_port_write(uint32_t core, const void* data, uint32_t size);
uint32_t trc_rs_stream_port_read(void* data, uint32_t size);
void trc_rs_stream_port_begin(void);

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
