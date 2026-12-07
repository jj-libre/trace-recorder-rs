#include <string.h>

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

void trc_rs_stop(void)
{
	(void)xTraceDisable();
}

const char* trc_rs_take_error(void)
{
#if (TRC_USE_TRACEALYZER_RECORDER == 1)
	const char* description = 0;
	TRACE_ALLOC_CRITICAL_SECTION();

	/* Upstream records, reads and clears the error without a critical section. */
	TRACE_ENTER_CRITICAL_SECTION();
	if (xTraceErrorGetLast(&description) == TRC_SUCCESS)
	{
		(void)xTraceErrorClear();
	}
	else
	{
		description = 0;
	}
	TRACE_EXIT_CRITICAL_SECTION();

	/* Upstream describes failed asserts with a format string. */
	if ((description != 0) && (strncmp(description, "ASSERT", 6u) == 0))
	{
		description = "Recorder assertion failed";
	}

	return description;
#else
	return 0;
#endif
}

uint32_t trc_rs_is_recorder_initialized(void)
{
	return xTraceIsRecorderInitialized() ? 1u : 0u;
}

uint32_t trc_rs_is_recorder_enabled(void)
{
	return xTraceIsRecorderEnabled() ? 1u : 0u;
}

traceResult trc_rs_entry_create_with_address(void* address, TraceEntryHandle_t* entry)
{
	*entry = 0;
	return xTraceEntryCreateWithAddress(address, entry);
}

traceResult trc_rs_entry_set_state(TraceEntryHandle_t entry, TraceUnsignedBaseType_t index, TraceUnsignedBaseType_t state)
{
	return xTraceEntrySetState(entry, index, state);
}

traceResult trc_rs_entry_get_state(TraceEntryHandle_t entry, TraceUnsignedBaseType_t index, TraceUnsignedBaseType_t* state)
{
	*state = 0;
	return xTraceEntryGetState(entry, index, state);
}

traceResult trc_rs_entry_set_options(TraceEntryHandle_t entry, uint32_t mask)
{
	return xTraceEntrySetOptions(entry, mask);
}

traceResult trc_rs_entry_clear_options(TraceEntryHandle_t entry, uint32_t mask)
{
	return xTraceEntryClearOptions(entry, mask);
}

traceResult trc_rs_entry_get_options(TraceEntryHandle_t entry, uint32_t* options)
{
	*options = 0;
	return xTraceEntryGetOptions(entry, options);
}

traceResult trc_rs_entry_get_address(TraceEntryHandle_t entry, void** address)
{
	*address = 0;
	return xTraceEntryGetAddress(entry, address);
}

traceResult trc_rs_entry_get_symbol(TraceEntryHandle_t entry, const char** symbol)
{
	*symbol = 0;
	return xTraceEntryGetSymbol(entry, symbol);
}

void* trc_rs_entry_get_address_return(TraceEntryHandle_t entry)
{
	return pvTraceEntryGetAddressReturn(entry);
}

traceResult trc_rs_object_find(void* address, TraceObjectHandle_t* object)
{
	*object = 0;
	return xTraceObjectFind(address, object);
}

traceResult trc_rs_object_get_address(TraceObjectHandle_t object, void** address)
{
	*address = 0;
	return xTraceObjectGetAddress(object, address);
}

void* trc_rs_object_get_address_return(TraceObjectHandle_t object)
{
	return pvTraceObjectGetAddressReturn(object);
}

traceResult trc_rs_object_get_name(TraceObjectHandle_t object, const char** name)
{
	*name = 0;
#if (TRC_USE_TRACEALYZER_RECORDER == 1)
	return xTraceObjectGetName(object, name);
#else
	(void)object;
	return TRC_SUCCESS;
#endif
}

traceResult trc_rs_object_set_state(TraceObjectHandle_t object, TraceUnsignedBaseType_t state)
{
	return xTraceObjectSetState(object, state);
}

traceResult trc_rs_object_set_specific_state(TraceObjectHandle_t object, uint32_t index, TraceUnsignedBaseType_t state)
{
	return xTraceObjectSetSpecificState(object, index, state);
}

traceResult trc_rs_object_get_specific_state(TraceObjectHandle_t object, uint32_t index, TraceUnsignedBaseType_t* state)
{
	*state = 0;
	return xTraceObjectGetSpecificState(object, index, state);
}

traceResult trc_rs_object_set_options(TraceObjectHandle_t object, uint32_t options)
{
	return xTraceObjectSetOptions(object, options);
}

traceResult trc_rs_object_set_state_without_handle(void* address, TraceUnsignedBaseType_t state)
{
	return xTraceObjectSetStateWithoutHandle(address, state);
}

traceResult trc_rs_timestamp_get(uint32_t* timestamp)
{
	*timestamp = 0;
	return xTraceTimestampGet(timestamp);
}

traceResult trc_rs_timestamp_get_wraparounds(uint32_t* wraparounds)
{
	*wraparounds = 0;
	return xTraceTimestampGetWraparounds(wraparounds);
}

traceResult trc_rs_timestamp_set_frequency(TraceUnsignedBaseType_t frequency)
{
	return xTraceTimestampSetFrequency(frequency);
}

traceResult trc_rs_timestamp_get_frequency(TraceUnsignedBaseType_t* frequency)
{
	*frequency = 0;
	return xTraceTimestampGetFrequency(frequency);
}

traceResult trc_rs_timestamp_set_period(uint32_t period)
{
	return xTraceTimestampSetPeriod(period);
}

traceResult trc_rs_timestamp_get_period(uint32_t* period)
{
	*period = 0;
	return xTraceTimestampGetPeriod(period);
}

traceResult trc_rs_timestamp_set_os_tick_count(uint32_t count)
{
	return xTraceTimestampSetOsTickCount(count);
}

traceResult trc_rs_timestamp_get_os_tick_count(uint32_t* count)
{
	*count = 0;
	return xTraceTimestampGetOsTickCount(count);
}

#if (TRC_USE_TRACEALYZER_RECORDER == 1)

/* The most characters upstream takes from the name of an object or ISR. */
#define TRC_RS_NAME_MAX_LENGTH 128u

/* Words that hold a string of the given length and its terminator. */
#define TRC_RS_STRING_WORDS(length) \
	(((length) + sizeof(TraceUnsignedBaseType_t)) / sizeof(TraceUnsignedBaseType_t))

/*
 * Upstream takes NUL-terminated strings and copies them in whole words,
 * reading past the terminator, so it gets a word-aligned, zero-padded copy.
 */
static void _copy_string(TraceUnsignedBaseType_t* buffer, size_t size, const char* string, size_t length)
{
	char* copy = (char*)buffer;
	size_t i;

	for (i = 0u; (i + 1u < size) && (i < length) && (string[i] != '\0'); i++)
	{
		copy[i] = string[i];
	}
	for (; i < size; i++)
	{
		copy[i] = '\0';
	}
}

#endif

/* Upstream checks whether tracing is enabled outside its critical section. */

traceResult trc_rs_string_register(const char* text, size_t length, TraceStringHandle_t* string)
{
	*string = 0;
#if (TRC_USE_TRACEALYZER_RECORDER == 1) && (TRC_CFG_INCLUDE_USER_EVENTS == 1)
	TraceUnsignedBaseType_t buffer[TRC_RS_STRING_WORDS(TRC_ENTRY_TABLE_SLOT_SYMBOL_SIZE)];
	TRACE_ALLOC_CRITICAL_SECTION();

	_copy_string(buffer, sizeof(buffer), text, length);

	TRACE_ENTER_CRITICAL_SECTION();
	/* Upstream fails until tracing starts, but registers the string anyway. */
	(void)xTraceStringRegister((const char*)buffer, string);
	TRACE_EXIT_CRITICAL_SECTION();

	return (*string != 0) ? TRC_SUCCESS : TRC_FAIL;
#else
	(void)text;
	(void)length;
	return TRC_SUCCESS;
#endif
}

void trc_rs_print(TraceStringHandle_t channel, const char* message, size_t length)
{
#if (TRC_USE_TRACEALYZER_RECORDER == 1) && (TRC_CFG_INCLUDE_USER_EVENTS == 1)
	TraceUnsignedBaseType_t buffer[TRC_RS_STRING_WORDS(TRC_RS_PRINT_MAX_LENGTH)];
	TRACE_ALLOC_CRITICAL_SECTION();

	_copy_string(buffer, sizeof(buffer), message, length);

	TRACE_ENTER_CRITICAL_SECTION();
	(void)xTracePrint(channel, (const char*)buffer);
	TRACE_EXIT_CRITICAL_SECTION();
#else
	(void)channel;
	(void)message;
	(void)length;
#endif
}

void trc_rs_printf(TraceStringHandle_t channel, const char* format, size_t length, const TraceUnsignedBaseType_t* args)
{
#if (TRC_USE_TRACEALYZER_RECORDER == 1) && (TRC_CFG_INCLUDE_USER_EVENTS == 1)
	TraceUnsignedBaseType_t buffer[TRC_RS_STRING_WORDS(TRC_RS_PRINT_MAX_LENGTH)];
	TRACE_ALLOC_CRITICAL_SECTION();

	_copy_string(buffer, sizeof(buffer), format, length);

	TRACE_ENTER_CRITICAL_SECTION();
	/* Upstream reads as many of the TRC_RS_PRINTF_MAX_ARGS arguments as the
	 * format has placeholders. */
	(void)xTracePrintF(channel, (const char*)buffer, args[0], args[1], args[2], args[3], args[4]);
	TRACE_EXIT_CRITICAL_SECTION();
#else
	(void)channel;
	(void)format;
	(void)length;
	(void)args;
#endif
}

void trc_rs_print_fixed(TraceStringHandle_t channel, TraceStringHandle_t format, size_t count, const TraceUnsignedBaseType_t* args)
{
#if (TRC_USE_TRACEALYZER_RECORDER == 1) && (TRC_CFG_INCLUDE_USER_EVENTS == 1)
	TRACE_ALLOC_CRITICAL_SECTION();

	TRACE_ENTER_CRITICAL_SECTION();
	switch (count)
	{
	case 0u:
		(void)xTracePrintF0(channel, format);
		break;
	case 1u:
		(void)xTracePrintF1(channel, format, args[0]);
		break;
	case 2u:
		(void)xTracePrintF2(channel, format, args[0], args[1]);
		break;
	case 3u:
		(void)xTracePrintF3(channel, format, args[0], args[1], args[2]);
		break;
	case 4u:
		(void)xTracePrintF4(channel, format, args[0], args[1], args[2], args[3]);
		break;
	default:
		break;
	}
	TRACE_EXIT_CRITICAL_SECTION();
#else
	(void)channel;
	(void)format;
	(void)count;
	(void)args;
#endif
}

traceResult trc_rs_elf_register(const char* name, size_t length)
{
#if (TRC_USE_TRACEALYZER_RECORDER == 1)
	TraceUnsignedBaseType_t buffer[TRC_RS_STRING_WORDS(TRC_ENTRY_TABLE_SLOT_SYMBOL_SIZE)];
	traceResult result;
	TRACE_ALLOC_CRITICAL_SECTION();

	_copy_string(buffer, sizeof(buffer), name, length);

	TRACE_ENTER_CRITICAL_SECTION();
	result = xTraceDependencyRegister((const char*)buffer, TRC_DEPENDENCY_TYPE_ELF);
	TRACE_EXIT_CRITICAL_SECTION();

	return result;
#else
	(void)name;
	(void)length;
	return TRC_SUCCESS;
#endif
}

traceResult trc_rs_counter_create(const char* name, size_t length, int32_t initial, int32_t lower, int32_t upper, TraceCounterHandle_t* counter)
{
	*counter = 0;
#if (TRC_USE_TRACEALYZER_RECORDER == 1)
	TraceUnsignedBaseType_t buffer[TRC_RS_STRING_WORDS(TRC_RS_NAME_MAX_LENGTH)];
	traceResult result;
	TRACE_ALLOC_CRITICAL_SECTION();

	_copy_string(buffer, sizeof(buffer), name, length);

	TRACE_ENTER_CRITICAL_SECTION();
	result = xTraceCounterCreate((const char*)buffer, initial, lower, upper, counter);
	TRACE_EXIT_CRITICAL_SECTION();

	return result;
#else
	(void)name;
	(void)length;
	(void)initial;
	(void)lower;
	(void)upper;
	return TRC_SUCCESS;
#endif
}

void trc_rs_counter_set(TraceCounterHandle_t counter, int32_t value)
{
#if (TRC_USE_TRACEALYZER_RECORDER == 1)
	TRACE_ALLOC_CRITICAL_SECTION();

	TRACE_ENTER_CRITICAL_SECTION();
	(void)xTraceCounterSet(counter, value);
	TRACE_EXIT_CRITICAL_SECTION();
#else
	(void)counter;
	(void)value;
#endif
}

int32_t trc_rs_counter_get(TraceCounterHandle_t counter)
{
#if (TRC_USE_TRACEALYZER_RECORDER == 1)
	TraceBaseType_t value = 0;

	(void)xTraceCounterGet(counter, &value);

	return (int32_t)value;
#else
	(void)counter;
	return 0;
#endif
}

void trc_rs_counter_set_callback(TraceCounterCallback_t callback)
{
#if (TRC_USE_TRACEALYZER_RECORDER == 1)
	(void)xTraceCounterSetCallback(callback);
#else
	(void)callback;
#endif
}

void trc_rs_counter_limits(TraceCounterHandle_t counter, int32_t* lower, int32_t* upper)
{
#if (TRC_USE_TRACEALYZER_RECORDER == 1)
	TraceBaseType_t value = 0;

	(void)xTraceCounterGetLowerLimit(counter, &value);
	*lower = (int32_t)value;
	(void)xTraceCounterGetUpperLimit(counter, &value);
	*upper = (int32_t)value;
#else
	(void)counter;
	*lower = 0;
	*upper = 0;
#endif
}

size_t trc_rs_counter_name(TraceCounterHandle_t counter, const char** name)
{
#if (TRC_USE_TRACEALYZER_RECORDER == 1)
	size_t length = 0;

	(void)xTraceCounterGetName(counter, name);
	/* A name that fills its entry isn't terminated. */
	while ((length < TRC_ENTRY_TABLE_SYMBOL_LENGTH) && ((*name)[length] != (char)0))
	{
		length++;
	}

	return length;
#else
	(void)counter;
	*name = "";
	return 0;
#endif
}

/* Upstream's xTraceCounterAdd uses a function it doesn't define. */
traceResult trc_rs_counter_add(TraceCounterHandle_t counter, TraceBaseType_t value)
{
	TraceBaseType_t current = 0;

	if (xTraceCounterGet(counter, &current) != TRC_SUCCESS)
	{
		return TRC_FAIL;
	}

	return xTraceCounterSet(counter, (TraceBaseType_t)((TraceUnsignedBaseType_t)current + (TraceUnsignedBaseType_t)value));
}

traceResult trc_rs_counter_increase(TraceCounterHandle_t counter)
{
	return trc_rs_counter_add(counter, 1);
}

traceResult trc_rs_counter_decrease(TraceCounterHandle_t counter)
{
	return trc_rs_counter_add(counter, -1);
}

traceResult trc_rs_isr_register(const char* name, size_t length, uint32_t priority, TraceISRHandle_t* isr)
{
	*isr = 0;
#if (TRC_USE_TRACEALYZER_RECORDER == 1)
	TraceUnsignedBaseType_t buffer[TRC_RS_STRING_WORDS(TRC_RS_NAME_MAX_LENGTH)];
	TRACE_ALLOC_CRITICAL_SECTION();

	_copy_string(buffer, sizeof(buffer), name, length);

	TRACE_ENTER_CRITICAL_SECTION();
	/* Upstream fails until tracing starts, but registers the ISR anyway. */
	(void)xTraceISRRegister((const char*)buffer, priority, isr);
	TRACE_EXIT_CRITICAL_SECTION();

	return (*isr != 0) ? TRC_SUCCESS : TRC_FAIL;
#else
	(void)name;
	(void)length;
	(void)priority;
	return TRC_SUCCESS;
#endif
}

traceResult trc_rs_isr_begin(TraceISRHandle_t isr)
{
#if (TRC_USE_TRACEALYZER_RECORDER == 1)
	traceResult result;
	TRACE_ALLOC_CRITICAL_SECTION();

	/* Upstream reports a nesting overflow outside its critical section. */
	TRACE_ENTER_CRITICAL_SECTION();
	result = xTraceISRBegin(isr);
	TRACE_EXIT_CRITICAL_SECTION();

	return result;
#else
	(void)isr;
	return TRC_FAIL;
#endif
}

/* Returns whether the outermost ISR ended with a task switch pending. */
uint32_t trc_rs_isr_end(uint32_t switch_pending)
{
#if (TRC_USE_TRACEALYZER_RECORDER == 1)
	uint32_t to_scheduler = 0u;
	TraceISRCoreData_t* data;
	TRACE_ALLOC_CRITICAL_SECTION();

	/* Upstream writes outside its ISR stack once more ISRs ended than began. */
	TRACE_ENTER_CRITICAL_SECTION();
	data = &pxTraceISRData->cores[TRC_CFG_GET_CURRENT_CORE()];
	if (data->stackIndex >= 0)
	{
		/* Upstream only tracks pending switches while it traces ISRs. */
		data->isPendingContextSwitch |= (switch_pending != 0u) ? 1u : 0u;
		(void)xTraceISREnd((TraceBaseType_t)(switch_pending != 0u));
		to_scheduler = ((data->stackIndex < 0) && (data->isPendingContextSwitch != 0u)) ? 1u : 0u;
	}
	TRACE_EXIT_CRITICAL_SECTION();

	return to_scheduler;
#else
	(void)switch_pending;
	return 0u;
#endif
}

traceResult trc_rs_isr_get_current(TraceISRHandle_t* isr)
{
	*isr = 0;
	return xTraceISRGetCurrent(isr);
}

traceResult trc_rs_isr_get_current_nesting(int32_t* nesting)
{
	*nesting = 0;
	return xTraceISRGetCurrentNesting(nesting);
}

int32_t trc_rs_isr_get_current_nesting_returned(void)
{
	return xTraceISRGetCurrentNestingReturned();
}

traceResult trc_rs_interval_channel_set_create(const char* name, size_t length, TraceIntervalChannelSetHandle_t* set)
{
	*set = 0;
#if (TRC_USE_TRACEALYZER_RECORDER == 1)
	TraceUnsignedBaseType_t buffer[TRC_RS_STRING_WORDS(TRC_RS_NAME_MAX_LENGTH)];
	traceResult result;
	TRACE_ALLOC_CRITICAL_SECTION();

	_copy_string(buffer, sizeof(buffer), name, length);

	TRACE_ENTER_CRITICAL_SECTION();
	result = xTraceIntervalChannelSetCreate((const char*)buffer, set);
	TRACE_EXIT_CRITICAL_SECTION();

	return result;
#else
	(void)name;
	(void)length;
	return TRC_SUCCESS;
#endif
}

traceResult trc_rs_interval_channel_create(TraceIntervalChannelSetHandle_t set, const char* name, size_t length, TraceIntervalChannelHandle_t* channel)
{
	*channel = 0;
#if (TRC_USE_TRACEALYZER_RECORDER == 1)
	TraceUnsignedBaseType_t buffer[TRC_RS_STRING_WORDS(TRC_RS_NAME_MAX_LENGTH)];
	traceResult result;
	TRACE_ALLOC_CRITICAL_SECTION();

	_copy_string(buffer, sizeof(buffer), name, length);

	TRACE_ENTER_CRITICAL_SECTION();
	result = xTraceIntervalChannelCreate((const char*)buffer, set, channel);
	TRACE_EXIT_CRITICAL_SECTION();

	return result;
#else
	(void)set;
	(void)name;
	(void)length;
	return TRC_SUCCESS;
#endif
}

TraceIntervalInstanceHandle_t trc_rs_interval_start(TraceIntervalChannelHandle_t channel, uint32_t value)
{
	TraceIntervalInstanceHandle_t instance = 0;
#if (TRC_USE_TRACEALYZER_RECORDER == 1)
	TRACE_ALLOC_CRITICAL_SECTION();

	/* Upstream reads the timestamp outside its critical section. */
	TRACE_ENTER_CRITICAL_SECTION();
	(void)xTraceIntervalStart(channel, (TraceUnsignedBaseType_t)value, &instance);
	TRACE_EXIT_CRITICAL_SECTION();
#else
	(void)channel;
	(void)value;
#endif
	return instance;
}

void trc_rs_interval_stop(TraceIntervalChannelHandle_t channel, TraceIntervalInstanceHandle_t instance)
{
#if (TRC_USE_TRACEALYZER_RECORDER == 1)
	TRACE_ALLOC_CRITICAL_SECTION();

	TRACE_ENTER_CRITICAL_SECTION();
	(void)xTraceIntervalStop(channel, instance);
	TRACE_EXIT_CRITICAL_SECTION();
#else
	(void)channel;
	(void)instance;
#endif
}

traceResult trc_rs_interval_get_state(TraceIntervalChannelHandle_t channel, TraceUnsignedBaseType_t* state)
{
	*state = 0;
	return xTraceIntervalGetState(channel, state);
}

traceResult trc_rs_state_machine_create(const char* name, size_t length, TraceStateMachineHandle_t* machine)
{
	*machine = 0;
#if (TRC_USE_TRACEALYZER_RECORDER == 1)
	TraceUnsignedBaseType_t buffer[TRC_RS_STRING_WORDS(TRC_RS_NAME_MAX_LENGTH)];
	traceResult result;
	TRACE_ALLOC_CRITICAL_SECTION();

	_copy_string(buffer, sizeof(buffer), name, length);

	TRACE_ENTER_CRITICAL_SECTION();
	result = xTraceStateMachineCreate((const char*)buffer, machine);
	TRACE_EXIT_CRITICAL_SECTION();

	return result;
#else
	(void)name;
	(void)length;
	return TRC_SUCCESS;
#endif
}

traceResult trc_rs_state_machine_state_create(TraceStateMachineHandle_t machine, const char* name, size_t length, TraceStateMachineStateHandle_t* state)
{
	*state = 0;
#if (TRC_USE_TRACEALYZER_RECORDER == 1)
	TraceUnsignedBaseType_t buffer[TRC_RS_STRING_WORDS(TRC_RS_NAME_MAX_LENGTH)];
	traceResult result;
	TRACE_ALLOC_CRITICAL_SECTION();

	_copy_string(buffer, sizeof(buffer), name, length);

	TRACE_ENTER_CRITICAL_SECTION();
	result = xTraceStateMachineStateCreate(machine, (const char*)buffer, state);
	TRACE_EXIT_CRITICAL_SECTION();

	return result;
#else
	(void)machine;
	(void)name;
	(void)length;
	return TRC_SUCCESS;
#endif
}

void trc_rs_state_machine_set_state(TraceStateMachineHandle_t machine, TraceStateMachineStateHandle_t state)
{
#if (TRC_USE_TRACEALYZER_RECORDER == 1)
	TRACE_ALLOC_CRITICAL_SECTION();

	/* Upstream sets the state outside its critical section. */
	TRACE_ENTER_CRITICAL_SECTION();
	(void)xTraceStateMachineSetState(machine, state);
	TRACE_EXIT_CRITICAL_SECTION();
#else
	(void)machine;
	(void)state;
#endif
}

#if (TRC_USE_TRACEALYZER_RECORDER == 1)

/* Upstream's current task when there is none. */
#define TRC_RS_NO_TASK ((void*)2)

/* Upstream keeps a task's priority in this state. */
#define TRC_RS_TASK_PRIORITY_STATE 0u

#endif

traceResult trc_rs_task_register(void* id, const char* name, size_t length, uint32_t priority, TraceTaskHandle_t* task)
{
	*task = 0;
#if (TRC_USE_TRACEALYZER_RECORDER == 1)
	TraceUnsignedBaseType_t buffer[TRC_RS_STRING_WORDS(TRC_RS_NAME_MAX_LENGTH)];
	TraceEntryHandle_t existing;
	traceResult result;
	TRACE_ALLOC_CRITICAL_SECTION();

	_copy_string(buffer, sizeof(buffer), name, length);

	TRACE_ENTER_CRITICAL_SECTION();
	/* Upstream doesn't check whether the ID is in use. */
	if ((id == 0) || (id == TRC_RS_NO_TASK) || (xTraceEntryFind(id, &existing) == TRC_SUCCESS))
	{
		result = TRC_RS_ID_UNAVAILABLE;
	}
	else
	{
		result = xTraceTaskRegister(id, (const char*)buffer, (TraceUnsignedBaseType_t)priority, task);
	}
	TRACE_EXIT_CRITICAL_SECTION();

	return result;
#else
	(void)id;
	(void)name;
	(void)length;
	(void)priority;
	return TRC_SUCCESS;
#endif
}

void trc_rs_task_unregister(TraceTaskHandle_t task)
{
#if (TRC_USE_TRACEALYZER_RECORDER == 1)
	void* id = 0;
	void* current = 0;
	uint32_t core;
	TraceUnsignedBaseType_t priority = 0;
	TRACE_ALLOC_CRITICAL_SECTION();

	TRACE_ENTER_CRITICAL_SECTION();
	(void)xTraceEntryGetAddress((TraceEntryHandle_t)task, &id);
	(void)xTraceEntryGetState((TraceEntryHandle_t)task, TRC_RS_TASK_PRIORITY_STATE, &priority);
	/* Upstream keeps the ID as the current task, so a new task with the same
	 * ID wouldn't be switched to. */
	for (core = 0u; core < (uint32_t)(TRC_CFG_CORE_COUNT); core++)
	{
		(void)xTraceTaskGetCurrentOnCore(core, &current);
		if (current == id)
		{
			(void)xTraceTaskSetCurrentOnCore(core, TRC_RS_NO_TASK);
		}
	}
	(void)xTraceTaskUnregister(task, priority);
	TRACE_EXIT_CRITICAL_SECTION();
#else
	(void)task;
#endif
}

void trc_rs_task_ready(TraceTaskHandle_t task)
{
#if (TRC_USE_TRACEALYZER_RECORDER == 1)
	void* id = 0;
	TRACE_ALLOC_CRITICAL_SECTION();

	TRACE_ENTER_CRITICAL_SECTION();
	(void)xTraceEntryGetAddress((TraceEntryHandle_t)task, &id);
	(void)xTraceTaskReady(id);
	TRACE_EXIT_CRITICAL_SECTION();
#else
	(void)task;
#endif
}

void trc_rs_task_switch(TraceTaskHandle_t task)
{
#if (TRC_USE_TRACEALYZER_RECORDER == 1)
	void* id = 0;
	TraceUnsignedBaseType_t priority = 0;
	TRACE_ALLOC_CRITICAL_SECTION();

	/* Upstream marks the task switch outside its critical section. */
	TRACE_ENTER_CRITICAL_SECTION();
	(void)xTraceEntryGetAddress((TraceEntryHandle_t)task, &id);
	(void)xTraceEntryGetState((TraceEntryHandle_t)task, TRC_RS_TASK_PRIORITY_STATE, &priority);
	(void)xTraceTaskSwitch(id, priority);
	TRACE_EXIT_CRITICAL_SECTION();
#else
	(void)task;
#endif
}

traceResult trc_rs_task_create(const char* name, size_t length, uint32_t priority, TraceTaskHandle_t* task)
{
	*task = 0;
#if (TRC_USE_TRACEALYZER_RECORDER == 1)
	TraceUnsignedBaseType_t buffer[TRC_RS_STRING_WORDS(TRC_RS_NAME_MAX_LENGTH)];

	_copy_string(buffer, sizeof(buffer), name, length);

	/* Without an ID, upstream uses the entry's address. xTraceTaskRegister
	 * rejects that. */
	return xTraceObjectRegister(PSF_EVENT_TASK_CREATE, 0, (const char*)buffer, (TraceUnsignedBaseType_t)priority, (TraceObjectHandle_t*)task);
#else
	(void)name;
	(void)length;
	(void)priority;
	return TRC_SUCCESS;
#endif
}

void trc_rs_task_set_name(TraceTaskHandle_t task, const char* name, size_t length)
{
#if (TRC_USE_TRACEALYZER_RECORDER == 1)
	TraceUnsignedBaseType_t buffer[TRC_RS_STRING_WORDS(TRC_RS_NAME_MAX_LENGTH)];
	TRACE_ALLOC_CRITICAL_SECTION();

	_copy_string(buffer, sizeof(buffer), name, length);

	TRACE_ENTER_CRITICAL_SECTION();
	(void)xTraceTaskSetName(task, (const char*)buffer);
	TRACE_EXIT_CRITICAL_SECTION();
#else
	(void)task;
	(void)name;
	(void)length;
#endif
}

void trc_rs_task_set_priority(TraceTaskHandle_t task, uint32_t priority)
{
#if (TRC_USE_TRACEALYZER_RECORDER == 1)
	TRACE_ALLOC_CRITICAL_SECTION();

	TRACE_ENTER_CRITICAL_SECTION();
	(void)xTraceTaskSetPriority(task, (TraceUnsignedBaseType_t)priority);
	TRACE_EXIT_CRITICAL_SECTION();
#else
	(void)task;
	(void)priority;
#endif
}

void trc_rs_task_instance_finished(TraceTaskHandle_t task)
{
#if (TRC_USE_TRACEALYZER_RECORDER == 1)
	void* id = 0;
	void* current = 0;
	TRACE_ALLOC_CRITICAL_SECTION();

	TRACE_ENTER_CRITICAL_SECTION();
	(void)xTraceEntryGetAddress((TraceEntryHandle_t)task, &id);
	(void)xTraceTaskGetCurrent(&current);
	/* Upstream always finishes the instance of what runs, even inside an ISR. */
	if ((current == id) && (xTraceISRGetCurrentNestingReturned() < 0))
	{
		(void)xTraceTaskInstanceFinishedNow();
	}
	TRACE_EXIT_CRITICAL_SECTION();
#else
	(void)task;
#endif
}

traceResult trc_rs_idle_register(const char* name, size_t length)
{
#if (TRC_USE_TRACEALYZER_RECORDER == 1)
	TraceUnsignedBaseType_t buffer[TRC_RS_STRING_WORDS(TRC_ENTRY_TABLE_SLOT_SYMBOL_SIZE)];
	TraceEntryHandle_t entry;
	traceResult result;
	TRACE_ALLOC_CRITICAL_SECTION();

	_copy_string(buffer, sizeof(buffer), name, length);

	/* Marks tasks with this name as idle, as the FreeRTOS port does. */
	TRACE_ENTER_CRITICAL_SECTION();
	result = xTraceEntryCreate(&entry);
	if (result == TRC_SUCCESS)
	{
		(void)xTraceEntrySetSymbol(entry, (const char*)buffer, (uint32_t)strlen((const char*)buffer));
		(void)xTraceEntrySetOptions(entry, TRC_ENTRY_OPTION_IDLE_NAME);
	}
	TRACE_EXIT_CRITICAL_SECTION();

	return result;
#else
	(void)name;
	(void)length;
	return TRC_SUCCESS;
#endif
}

traceResult trc_rs_task_set_current(void* task)
{
	return xTraceTaskSetCurrent(task);
}

traceResult trc_rs_task_get_current(void** task)
{
	*task = 0;
	return xTraceTaskGetCurrent(task);
}

void* trc_rs_task_get_current_return(void)
{
	return xTraceTaskGetCurrentReturn();
}

traceResult trc_rs_task_set_current_on_core(uint32_t core, void* task)
{
	return xTraceTaskSetCurrentOnCore(core, task);
}

traceResult trc_rs_task_get_current_on_core(uint32_t core, void** task)
{
	*task = 0;
	return xTraceTaskGetCurrentOnCore(core, task);
}

void* trc_rs_task_get_current_on_core_return(uint32_t core)
{
	return xTraceTaskGetCurrentOnCoreReturn(core);
}

traceResult trc_rs_task_find(void* address, TraceTaskHandle_t* task)
{
	*task = 0;
	return xTraceTaskFind(address, task);
}

traceResult trc_rs_task_get_address(TraceTaskHandle_t task, void** address)
{
	*address = 0;
	return xTraceTaskGetAddress(task, address);
}

void* trc_rs_task_get_address_return(TraceTaskHandle_t task)
{
	return pvTraceTaskGetAddressReturn(task);
}

traceResult trc_rs_task_get_name(TraceTaskHandle_t task, const char** name)
{
	*name = 0;
#if (TRC_USE_TRACEALYZER_RECORDER == 1)
	return xTraceTaskGetName(task, name);
#else
	(void)task;
	return TRC_SUCCESS;
#endif
}

traceResult trc_rs_task_register_without_handle(void* address, const char* name, TraceUnsignedBaseType_t priority)
{
	return xTraceTaskRegisterWithoutHandle(address, name, priority);
}

traceResult trc_rs_task_unregister_without_handle(void* address, TraceUnsignedBaseType_t priority)
{
	return xTraceTaskUnregisterWithoutHandle(address, priority);
}

traceResult trc_rs_task_set_name_without_handle(void* address, const char* name)
{
	return xTraceTaskSetNameWithoutHandle(address, name);
}

traceResult trc_rs_task_instance_finished_now(void)
{
	return xTraceTaskInstanceFinishedNow();
}

traceResult trc_rs_task_instance_finished_next(void)
{
	return xTraceTaskInstanceFinishedNext();
}

traceResult trc_rs_thread_register(const char* name, TraceUnsignedBaseType_t priority, TraceUnsignedBaseType_t process, TraceThreadHandle_t* thread)
{
	*thread = 0;
#if (TRC_USE_TRACEALYZER_RECORDER == 1)
	return xTraceThreadRegister(name, priority, process, thread);
#else
	/* Upstream's disabled variant doesn't compile. */
	(void)name;
	(void)priority;
	(void)process;
	return TRC_SUCCESS;
#endif
}

traceResult trc_rs_thread_register_without_handle(void* address, const char* name, TraceUnsignedBaseType_t priority, TraceUnsignedBaseType_t process)
{
	return xTraceThreadRegisterWithoutHandle(address, name, priority, process);
}

traceResult trc_rs_thread_unregister(TraceThreadHandle_t thread, TraceUnsignedBaseType_t priority)
{
	return xTraceThreadUnregister(thread, priority);
}

traceResult trc_rs_thread_unregister_without_handle(void* address, TraceUnsignedBaseType_t priority)
{
	return xTraceThreadUnregisterWithoutHandle(address, priority);
}

traceResult trc_rs_thread_set_priority(TraceThreadHandle_t thread, TraceUnsignedBaseType_t priority)
{
	return xTraceThreadSetPriority(thread, priority);
}

traceResult trc_rs_thread_set_priority_without_handle(void* address, TraceUnsignedBaseType_t priority)
{
	return xTraceThreadSetPriorityWithoutHandle(address, priority);
}

traceResult trc_rs_thread_switch(void* thread, TraceUnsignedBaseType_t priority)
{
	return xTraceThreadSwitch(thread, priority);
}

traceResult trc_rs_thread_ready(void* thread)
{
	return xTraceThreadReady(thread);
}

traceResult trc_rs_process_register(const char* name, TraceUnsignedBaseType_t priority, TraceProcessHandle_t* process)
{
	*process = 0;
	return xTraceProcessRegister(name, priority, process);
}

traceResult trc_rs_process_register_without_handle(void* address, const char* name, TraceUnsignedBaseType_t priority)
{
	return xTraceProcessRegisterWithoutHandle(address, name, priority);
}

traceResult trc_rs_process_unregister(TraceProcessHandle_t process, TraceUnsignedBaseType_t priority)
{
	return xTraceProcessUnregister(process, priority);
}

traceResult trc_rs_process_unregister_without_handle(void* address, TraceUnsignedBaseType_t priority)
{
	return xTraceProcessUnregisterWithoutHandle(address, priority);
}

traceResult trc_rs_runnable_register(const char* name, size_t length, TraceRunnableHandle_t* runnable)
{
	*runnable = 0;
#if (TRC_USE_TRACEALYZER_RECORDER == 1)
	TraceUnsignedBaseType_t buffer[TRC_RS_STRING_WORDS(TRC_ENTRY_TABLE_SLOT_SYMBOL_SIZE)];
	TRACE_ALLOC_CRITICAL_SECTION();

	_copy_string(buffer, sizeof(buffer), name, length);

	TRACE_ENTER_CRITICAL_SECTION();
	/* Upstream fails until tracing starts, but creates the entry anyway. */
	(void)xTraceRunnableRegister((const char*)buffer, TRC_RUNNABLE_REGISTER_METHOD_USE_ENTRY_TABLE, runnable);
	TRACE_EXIT_CRITICAL_SECTION();

	return (*runnable != 0) ? TRC_SUCCESS : TRC_FAIL;
#else
	(void)name;
	(void)length;
	return TRC_SUCCESS;
#endif
}

traceResult trc_rs_runnable_start(TraceRunnableHandle_t runnable)
{
#if (TRC_USE_TRACEALYZER_RECORDER == 1)
	traceResult result;
	TRACE_ALLOC_CRITICAL_SECTION();

	TRACE_ENTER_CRITICAL_SECTION();
	result = xTraceRunnableStart(runnable);
	TRACE_EXIT_CRITICAL_SECTION();

	return result;
#else
	(void)runnable;
	return TRC_FAIL;
#endif
}

void trc_rs_runnable_stop(void)
{
#if (TRC_USE_TRACEALYZER_RECORDER == 1)
	TRACE_ALLOC_CRITICAL_SECTION();

	TRACE_ENTER_CRITICAL_SECTION();
	(void)xTraceRunnableStop();
	TRACE_EXIT_CRITICAL_SECTION();
#endif
}

traceResult trc_rs_runnable_register_static_set(const char* name, uint8_t major, uint8_t minor, uint16_t patch, uint32_t count, TraceRunnableStaticSetHandle_t* set)
{
	*set = 0;
	return xTraceRunnableRegisterStaticSet(name, major, minor, patch, count, set);
}

traceResult trc_rs_runnable_start_static(TraceRunnableStaticSetHandle_t set, uint32_t id)
{
	return xTraceRunnableStartStatic(set, id);
}

traceResult trc_rs_runnable_stop_static(void)
{
	return xTraceRunnableStopStatic();
}

traceResult trc_rs_heap_create(const char* name, size_t length, TraceHeapHandle_t* heap)
{
	*heap = 0;
#if (TRC_USE_TRACEALYZER_RECORDER == 1) && (TRC_USE_HEAPS == 1)
	TraceUnsignedBaseType_t buffer[TRC_RS_STRING_WORDS(TRC_RS_NAME_MAX_LENGTH)];
	traceResult result;
	TRACE_ALLOC_CRITICAL_SECTION();

	_copy_string(buffer, sizeof(buffer), name, length);

	TRACE_ENTER_CRITICAL_SECTION();
	result = xTraceHeapCreate((const char*)buffer, 0u, 0u, 0u, heap);
	TRACE_EXIT_CRITICAL_SECTION();

	return result;
#else
	(void)name;
	(void)length;
	return TRC_SUCCESS;
#endif
}

void trc_rs_heap_alloc(TraceHeapHandle_t heap, void* address, TraceUnsignedBaseType_t size)
{
#if (TRC_USE_TRACEALYZER_RECORDER == 1) && (TRC_USE_HEAPS == 1)
	TRACE_ALLOC_CRITICAL_SECTION();

	TRACE_ENTER_CRITICAL_SECTION();
	(void)xTraceHeapAlloc(heap, address, size);
	TRACE_EXIT_CRITICAL_SECTION();
#else
	(void)heap;
	(void)address;
	(void)size;
#endif
}

void trc_rs_heap_free(TraceHeapHandle_t heap, void* address, TraceUnsignedBaseType_t size)
{
#if (TRC_USE_TRACEALYZER_RECORDER == 1) && (TRC_USE_HEAPS == 1)
	TRACE_ALLOC_CRITICAL_SECTION();

	TRACE_ENTER_CRITICAL_SECTION();
	(void)xTraceHeapFree(heap, address, size);
	TRACE_EXIT_CRITICAL_SECTION();
#else
	(void)heap;
	(void)address;
	(void)size;
#endif
}

traceResult trc_rs_heap_set_current(TraceHeapHandle_t heap, TraceUnsignedBaseType_t current)
{
#if (TRC_USE_TRACEALYZER_RECORDER == 1) && (TRC_USE_HEAPS == 1)
	return xTraceHeapSetCurrent(heap, current);
#else
	(void)heap;
	(void)current;
	return TRC_SUCCESS;
#endif
}

traceResult trc_rs_heap_get_current(TraceHeapHandle_t heap, TraceUnsignedBaseType_t* current)
{
	*current = 0;
	return xTraceHeapGetCurrent(heap, current);
}

traceResult trc_rs_heap_set_high_water_mark(TraceHeapHandle_t heap, TraceUnsignedBaseType_t high_water_mark)
{
#if (TRC_USE_TRACEALYZER_RECORDER == 1) && (TRC_USE_HEAPS == 1)
	return xTraceHeapSetHighWaterMark(heap, high_water_mark);
#else
	(void)heap;
	(void)high_water_mark;
	return TRC_SUCCESS;
#endif
}

traceResult trc_rs_heap_get_high_water_mark(TraceHeapHandle_t heap, TraceUnsignedBaseType_t* high_water_mark)
{
	*high_water_mark = 0;
	return xTraceHeapGetHighWaterMark(heap, high_water_mark);
}

traceResult trc_rs_heap_set_max(TraceHeapHandle_t heap, TraceUnsignedBaseType_t max)
{
#if (TRC_USE_TRACEALYZER_RECORDER == 1) && (TRC_USE_HEAPS == 1)
	return xTraceHeapSetMax(heap, max);
#else
	(void)heap;
	(void)max;
	return TRC_SUCCESS;
#endif
}

traceResult trc_rs_heap_get_max(TraceHeapHandle_t heap, TraceUnsignedBaseType_t* max)
{
	*max = 0;
	return xTraceHeapGetMax(heap, max);
}

traceResult trc_rs_extension_create(const char* name, size_t length, uint8_t major, uint8_t minor, uint16_t patch, uint32_t count, uint32_t* base)
{
	*base = 0u;
#if (TRC_USE_TRACEALYZER_RECORDER == 1)
	TraceUnsignedBaseType_t buffer[TRC_RS_STRING_WORDS(TRC_ENTRY_TABLE_SLOT_SYMBOL_SIZE)];
	TraceExtensionHandle_t extension;
	TraceUnsignedBaseType_t next;
	traceResult result = TRC_RS_EVENT_CODES_EXHAUSTED;
	TRACE_ALLOC_CRITICAL_SECTION();

	_copy_string(buffer, sizeof(buffer), name, length);

	TRACE_ENTER_CRITICAL_SECTION();
	/* Upstream assigns codes beyond the event header's 12 bits, and keeps the
	 * extension even if it can't be used, so the codes are checked first. */
	next = pxTraceRecorderData->xExtensionBuffer.uxNextFreeExtensionEventId;
	if ((next <= (TraceUnsignedBaseType_t)TRC_RS_EVENT_CODE_LIMIT) &&
		((TraceUnsignedBaseType_t)count <= (TraceUnsignedBaseType_t)TRC_RS_EVENT_CODE_LIMIT - next))
	{
		result = xTraceExtensionCreate((const char*)buffer, major, minor, patch, count, &extension);
		if (result == TRC_SUCCESS)
		{
			*base = (uint32_t)next;
		}
	}
	TRACE_EXIT_CRITICAL_SECTION();

	return result;
#else
	(void)name;
	(void)length;
	(void)major;
	(void)minor;
	(void)patch;
	(void)count;
	return TRC_SUCCESS;
#endif
}

void trc_rs_extension_record(uint32_t code, size_t count, const TraceUnsignedBaseType_t* words)
{
#if (TRC_USE_TRACEALYZER_RECORDER == 1)
	TRACE_ALLOC_CRITICAL_SECTION();

	TRACE_ENTER_CRITICAL_SECTION();
	switch (count)
	{
	case 0u:
		(void)xTraceEventCreate0(code);
		break;
	case 1u:
		(void)xTraceEventCreate1(code, words[0]);
		break;
	case 2u:
		(void)xTraceEventCreate2(code, words[0], words[1]);
		break;
	case 3u:
		(void)xTraceEventCreate3(code, words[0], words[1], words[2]);
		break;
	case 4u:
		(void)xTraceEventCreate4(code, words[0], words[1], words[2], words[3]);
		break;
	case 5u:
		(void)xTraceEventCreate5(code, words[0], words[1], words[2], words[3], words[4]);
		break;
	case 6u:
		(void)xTraceEventCreate6(code, words[0], words[1], words[2], words[3], words[4], words[5]);
		break;
	default:
		break;
	}
	TRACE_EXIT_CRITICAL_SECTION();
#else
	(void)code;
	(void)count;
	(void)words;
#endif
}

uint32_t trc_rs_extension_get_event_id(TraceExtensionHandle_t extension, uint32_t id)
{
	return xTraceExtensionGetEventId(extension, id);
}
