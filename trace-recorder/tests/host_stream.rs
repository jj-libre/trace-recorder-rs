//! Records a short trace on the host and checks the emitted stream.
//! Needs user events, which the default configuration includes.

mod psf;

use std::num::NonZeroUsize;
use std::ops::Bound;
use std::ptr::NonNull;
use std::sync::{Mutex, OnceLock};
use std::time::Instant;

use trace_recorder::isr::Isr;
use trace_recorder::stream_port::StreamPort;
use trace_recorder::sys;
use trace_recorder::timestamp::TimestampSource;
use trace_recorder::{Error, Start};

struct HostClock;

// SAFETY: `now` and `frequency_hz` don't panic, block, or call into the recorder.
unsafe impl TimestampSource for HostClock {
    fn now(&self) -> u32 {
        static START: OnceLock<Instant> = OnceLock::new();
        START.get_or_init(Instant::now).elapsed().as_micros() as u32
    }

    fn frequency_hz(&self) -> u32 {
        1_000_000
    }
}

trace_recorder::timestamp_source!(HostClock);

static STREAM: Mutex<Vec<u8>> = Mutex::new(Vec::new());

struct VecStreamPort;

// SAFETY: `STREAM` is only locked here and after the last event, so the lock
// never blocks while the recorder holds its critical section.
unsafe impl StreamPort for VecStreamPort {
    fn write(&self, _core: u32, data: &[u8]) -> bool {
        STREAM.lock().unwrap().extend_from_slice(data);
        true
    }

    fn read(&self, _buf: &mut [u8]) -> usize {
        0
    }
}

trace_recorder::stream_port!(VecStreamPort);

static TIMER: Isr = Isr::new("timer", 2);
static UART: Isr = Isr::new("uart", 5);
static UNREGISTERED: Isr = Isr::new("unregistered", 7);

const LONG_NAME: &str = "counter with a forty character long name";

static SENSOR: u8 = 0;
static LOGGER: u8 = 0;

fn id(task: &'static u8) -> NonZeroUsize {
    NonNull::from(task).addr()
}

#[test]
fn test_records_events() {
    let mut recorder = trace_recorder::init().unwrap();
    let early = recorder.user_event_channel("early").unwrap();
    let limits = (Bound::Excluded(-11), Bound::Excluded(11));
    let level = recorder.counter("level", -5, limits).unwrap();
    recorder.counter("unlimited", 0, ..).unwrap();
    assert_eq!(
        recorder.counter("invalid", 11, -10..=10).unwrap_err(),
        Error::InvalidLimits
    );
    recorder.register_isr(&TIMER).unwrap();
    let io = recorder.interval_channel_set("io").unwrap();
    let spi = recorder.interval_channel(&io, "spi").unwrap();
    let sensor = recorder.register_task(id(&SENSOR), "sensor", 3).unwrap();
    recorder.counter(LONG_NAME, 0, ..).unwrap();
    recorder.enable(Start::Now).unwrap();
    let late = recorder.user_event_channel("late").unwrap();
    early.print("hello");
    late.print("world");
    level.set(-7);
    level.set(i32::MAX);
    level.add(1);
    assert_eq!(level.get(), i32::MIN);
    recorder.register_isr(&TIMER).unwrap();
    recorder.register_isr(&UART).unwrap();
    drop(UNREGISTERED.enter());
    {
        let _timer = TIMER.enter();
        let _uart = UART.enter();
    }
    let first = spi.start(1);
    // Instances are told apart by their start timestamp.
    let started = HostClock.now();
    while HostClock.now() == started {}
    let second = spi.start(2);
    second.stop();
    first.stop();
    let logger = recorder.register_task(id(&LOGGER), "logger", 4).unwrap();
    assert_eq!(
        recorder.register_task(id(&SENSOR), "again", 1).unwrap_err(),
        Error::Failed
    );
    let no_task = NonZeroUsize::new(2).unwrap();
    assert_eq!(
        recorder.register_task(no_task, "none", 1).unwrap_err(),
        Error::Failed
    );
    sensor.ready();
    sensor.switch_in();
    logger.switch_in();
    logger.unregister();
    let logger = recorder.register_task(id(&LOGGER), "logger", 4).unwrap();
    logger.switch_in();
    recorder.counter(LONG_NAME, 0, ..).unwrap();
    recorder.poll().unwrap();

    let stream = STREAM.lock().unwrap().clone();
    std::fs::write(
        std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("host_stream.psf"),
        &stream,
    )
    .unwrap();

    let trace = psf::decode(&stream);

    assert_eq!(u32::from(trace.header.platform), sys::TRACE_KERNEL_VERSION);
    let platform_cfg = core::ffi::CStr::from_bytes_with_nul(sys::TRC_PLATFORM_CFG).unwrap();
    assert_eq!(
        trace.header.platform_cfg.as_bytes(),
        platform_cfg.to_bytes()
    );
    assert_eq!(trace.header.word_size, size_of::<usize>());
    assert_eq!(trace.timestamp.kind, sys::TRC_FREE_RUNNING_32BIT_INCR);
    assert_eq!(trace.timestamp.frequency, 1_000_000);

    let main = trace.entries.iter().find(|entry| entry.symbol == "main");
    let main = main.expect("no entry for the startup task").address;
    let early = trace.entries.iter().find(|entry| entry.symbol == "early");
    let early = early.expect("no entry for the early channel").address;
    let level = trace.entries.iter().find(|entry| entry.symbol == "level");
    let level = level.expect("no entry for the counter");
    let word = |value: i32| match trace.header.word_size {
        8 => value as i64 as u64,
        _ => u64::from(value as u32),
    };
    assert_eq!(level.states, [word(-5), word(-10), word(10)]);
    assert_ne!(level.options & sys::TRC_ENTRY_OPTION_COUNTER, 0);
    let timer = trace.entries.iter().find(|entry| entry.symbol == "timer");
    let timer = timer.expect("no entry for the timer ISR");
    assert_eq!(timer.states[0], 2);
    let unlimited = trace
        .entries
        .iter()
        .find(|entry| entry.symbol == "unlimited");
    let unlimited = unlimited.expect("no entry for the unlimited counter");
    assert_eq!(unlimited.states, [word(0), word(i32::MIN), word(i32::MAX)]);
    let io = trace.entries.iter().find(|entry| entry.symbol == "io");
    let io = io.expect("no entry for the interval channel set");
    assert_ne!(io.options & sys::TRC_ENTRY_OPTION_INTERVAL_CHANNEL_SET, 0);
    let spi = trace.entries.iter().find(|entry| entry.symbol == "spi");
    let spi = spi.expect("no entry for the interval channel");
    assert_eq!(spi.states[0], io.address);
    assert_ne!(spi.options & sys::TRC_ENTRY_OPTION_INTERVAL_CHANNEL, 0);
    let sensor = trace.entries.iter().find(|entry| entry.symbol == "sensor");
    let sensor = sensor.expect("no entry for the task registered before enabling");
    assert_eq!(sensor.address, id(&SENSOR).get() as u64);
    assert_eq!(sensor.states[0], 3);
    assert!(!trace.entries.iter().any(|entry| entry.symbol == "logger"));
    let symbol_length = sys::TRC_CFG_ENTRY_SYMBOL_MAX_LENGTH as usize;
    let truncated = &LONG_NAME[..symbol_length];
    assert!(trace.entries.iter().any(|entry| entry.symbol == truncated));

    for pair in trace.events.windows(2) {
        assert_eq!(
            pair[1].count,
            pair[0].count.wrapping_add(1),
            "lost an event"
        );
        assert!(
            pair[1].timestamp >= pair[0].timestamp,
            "time went backwards"
        );
    }

    let codes: Vec<u32> = trace.events.iter().map(|event| event.code.into()).collect();
    assert_eq!(
        codes,
        [
            sys::PSF_EVENT_TRACE_START,
            sys::PSF_EVENT_OBJ_NAME,
            sys::PSF_EVENT_USER_EVENT + 1,
            sys::PSF_EVENT_USER_EVENT + 1,
            sys::PSF_EVENT_COUNTER_CHANGE,
            sys::PSF_EVENT_COUNTER_CHANGE,
            sys::PSF_EVENT_COUNTER_LIMIT_EXCEEDED,
            sys::PSF_EVENT_COUNTER_CHANGE,
            sys::PSF_EVENT_COUNTER_LIMIT_EXCEEDED,
            sys::PSF_EVENT_DEFINE_ISR,
            sys::PSF_EVENT_ISR_BEGIN,
            sys::PSF_EVENT_ISR_BEGIN,
            sys::PSF_EVENT_ISR_RESUME,
            sys::PSF_EVENT_TASK_ACTIVATE,
            sys::PSF_EVENT_INTERVAL_START,
            sys::PSF_EVENT_INTERVAL_START,
            sys::PSF_EVENT_INTERVAL_STOP,
            sys::PSF_EVENT_INTERVAL_STOP,
            sys::PSF_EVENT_OBJ_NAME,
            sys::PSF_EVENT_TASK_CREATE,
            sys::PSF_EVENT_TASK_READY,
            sys::PSF_EVENT_TASK_ACTIVATE,
            sys::PSF_EVENT_TASK_ACTIVATE,
            sys::PSF_EVENT_TASK_DELETE,
            sys::PSF_EVENT_OBJ_NAME,
            sys::PSF_EVENT_TASK_CREATE,
            sys::PSF_EVENT_TASK_ACTIVATE,
            sys::PSF_EVENT_OBJ_NAME,
            sys::PSF_EVENT_COUNTER_CREATE,
            sys::PSF_EVENT_OBJ_NAME,
            sys::PSF_EVENT_USER_EVENT + 1,
        ]
    );
    let (events, rest) = trace.events.split_at(9);
    let (isr_events, rest) = rest.split_at(5);
    let (interval_events, rest) = rest.split_at(4);
    let (task_events, name_events) = rest.split_at(9);

    let [
        start,
        name,
        hello,
        world,
        low,
        max,
        max_exceeded,
        min,
        min_exceeded,
    ] = events
    else {
        unreachable!()
    };
    assert_eq!(start.word(0), main);
    assert_eq!(name.string(1), "late");
    assert_eq!(hello.word(0), early);
    assert_eq!(hello.string(1), "hello");
    assert_eq!(world.word(0), name.word(0));
    assert_eq!(world.string(1), "world");
    for change in [low, max, min] {
        assert_eq!(change.word(0), level.address);
    }
    assert_eq!(low.word(1), word(-7));
    assert_eq!(max.word(1), word(i32::MAX));
    assert_eq!(min.word(1), word(i32::MIN));
    assert_eq!(max_exceeded.word(0), level.address);
    assert_eq!(min_exceeded.word(0), level.address);

    let [uart, begin_timer, begin_uart, resume, activate] = isr_events else {
        unreachable!()
    };
    assert_eq!(uart.word(1), 5);
    assert_eq!(uart.string(2), "uart");
    assert_eq!(begin_timer.word(0), timer.address);
    assert_eq!(begin_uart.word(0), uart.word(0));
    assert_eq!(resume.word(0), timer.address);
    assert_eq!(activate.word(0), main);

    let [start_first, start_second, stop_second, stop_first] = interval_events else {
        unreachable!()
    };
    for event in interval_events {
        assert_eq!(event.word(0), spi.address);
    }
    assert!(start_first.word(1) <= u64::from(start_first.timestamp));
    assert_eq!(start_first.word(2), 1);
    assert_eq!(start_second.word(2), 2);
    assert_ne!(start_second.word(1), start_first.word(1));
    assert_eq!(stop_second.word(1), start_second.word(1));
    assert_eq!(stop_first.word(1), start_first.word(1));

    let [
        name,
        create,
        ready,
        switch_sensor,
        switch_logger,
        delete,
        name_again,
        create_again,
        switch_again,
    ] = task_events
    else {
        unreachable!()
    };
    let logger = id(&LOGGER).get() as u64;
    for event in [name, create, delete, name_again, create_again] {
        assert_eq!(event.word(0), logger);
    }
    assert_eq!(name.string(1), "logger");
    assert_eq!(create.word(1), 4);
    assert_eq!(ready.word(0), sensor.address);
    assert_eq!(switch_sensor.word(0), sensor.address);
    assert_eq!(switch_sensor.word(1), 3);
    assert_eq!(switch_logger.word(0), logger);
    assert_eq!(switch_logger.word(1), 4);
    assert_eq!(delete.word(1), 4);
    assert_eq!(switch_again.word(0), logger);

    let [long_name, create, warnings, warning] = name_events else {
        unreachable!()
    };
    assert_eq!(long_name.string(1), LONG_NAME);
    assert_eq!(create.word(0), long_name.word(0));
    assert_eq!(warnings.string(1), "#WFR");
    assert_eq!(warning.word(0), warnings.word(0));
    assert_eq!(
        warning.string(1),
        "Exceeded TRC_CFG_ENTRY_SYMBOL_MAX_LENGTH"
    );
}
