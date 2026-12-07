#include <trcRecorder.h>

#if (TRC_USE_TRACEALYZER_RECORDER == 1)

traceResult xTraceStreamPortInitialize(TraceStreamPortBuffer_t* pxBuffer)
{
	return (pxBuffer != 0) ? TRC_SUCCESS : TRC_FAIL;
}

/* All or nothing: a partial write would corrupt the stream framing. */
traceResult xTraceStreamPortWriteData(void* pvData, uint32_t uiSize, uint32_t uiChannel, int32_t* piBytesWritten)
{
#if (TRC_RS_STREAM_PORT_MULTISTREAM == 0)
	uiChannel = 0u;
#endif
	if (trc_rs_stream_port_write(pvData, uiSize, uiChannel))
	{
		*piBytesWritten = (int32_t)uiSize;
		return TRC_SUCCESS;
	}

	*piBytesWritten = 0;
	return TRC_FAIL;
}

traceResult xTraceStreamPortReadData(void* pvData, uint32_t uiSize, int32_t* piBytesRead)
{
	*piBytesRead = (int32_t)trc_rs_stream_port_read(pvData, uiSize);
	return TRC_SUCCESS;
}

#endif /* (TRC_USE_TRACEALYZER_RECORDER == 1) */
