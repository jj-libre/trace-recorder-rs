#include <trc_rs_shim.h>

traceResult trc_rs_initialize(void)
{
#if (TRC_USE_TRACEALYZER_RECORDER == 1) && \
	(TRC_CFG_RECORDER_BUFFER_ALLOCATION == TRC_RECORDER_BUFFER_ALLOCATION_CUSTOM)
	/* Upstream would write through a null pointer without xTraceSetBuffer. */
	if (pxTraceRecorderData == 0)
	{
		return TRC_FAIL;
	}
#endif
	return xTraceInitialize();
}

traceResult trc_rs_enable(uint32_t start)
{
	return xTraceEnable(start);
}

traceResult trc_rs_poll(void)
{
#if (TRC_USE_TRACEALYZER_RECORDER == 1)
	return xTraceTzCtrl();
#else
	return TRC_SUCCESS;
#endif
}
