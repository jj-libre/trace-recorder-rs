//! Drives the `rtos-trace` hooks and checks the recorded tasks, ISRs, and
//! idle. Needs the recorder enabled, as in the default
//! configuration.

mod psf;

use std::collections::HashMap;
use std::sync::Mutex;

use rtos_trace::TaskInfo;
use rtos_trace::trace;
use trace_recorder::rtos_trace::Adapter;
use trace_recorder::stream_port::StreamPort;
use trace_recorder::timestamp::TimestampSource;
use trace_recorder::{Start, sys};

struct ZeroClock;

// SAFETY: `now` and `frequency_hz` don't panic, block, or call into the recorder.
unsafe impl TimestampSource for ZeroClock {
    fn now(&self) -> u32 {
        0
    }

    fn frequency_hz(&self) -> u32 {
        1
    }
}

trace_recorder::timestamp_source!(ZeroClock);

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

rtos_trace::global_trace! { Adapter }

#[test]
fn test_rtos_trace() {
    trace::task_new(1);
    let mut recorder = trace_recorder::init().unwrap();
    recorder.enable(Start::Now).unwrap();

    trace::task_new(0);
    let info = TaskInfo {
        name: "app",
        priority: 1,
        stack_base: 0,
        stack_size: 0,
    };
    trace::task_send_info(0, info);
    trace::task_new_stackless(2, "worker", 2);
    trace::task_ready_begin(2);
    trace::task_exec_begin(0);
    trace::task_exec_end();
    trace::task_exec_begin(2);
    trace::isr_exit();
    trace::isr_enter();
    trace::isr_enter();
    trace::isr_exit();
    trace::isr_exit_to_scheduler();
    trace::task_exec_begin(2);
    trace::system_idle();
    trace::task_exec_begin(1);
    trace::task_terminate(2);

    recorder.stop();
    assert_eq!(trace_recorder::rtos_trace::take_error(), None);

    let stream = STREAM.lock().unwrap().clone();
    let trace = psf::decode(&stream);
    let mut names: HashMap<u64, String> = trace
        .entries
        .iter()
        .map(|entry| (entry.address, entry.symbol.clone()))
        .collect();
    assert!(trace.entries.iter().any(
        |entry| entry.symbol == "IDLE" && entry.options & sys::TRC_ENTRY_OPTION_IDLE_NAME != 0
    ));
    assert!(trace.entries.iter().any(|entry| entry.symbol == "ISR"));

    let mut activations = Vec::new();
    let mut isr_codes = Vec::new();
    let mut deleted = Vec::new();
    for event in &trace.events {
        match u32::from(event.code) {
            sys::PSF_EVENT_OBJ_NAME => {
                names.insert(event.word(0), event.string(1).to_owned());
            }
            sys::PSF_EVENT_TASK_ACTIVATE => activations.push(names[&event.word(0)].clone()),
            sys::PSF_EVENT_TASK_DELETE => deleted.push(names[&event.word(0)].clone()),
            code @ (sys::PSF_EVENT_ISR_BEGIN | sys::PSF_EVENT_ISR_RESUME) => isr_codes.push(code),
            _ => {}
        }
    }
    assert_eq!(
        activations,
        [
            "app",
            "scheduler",
            "worker",
            "scheduler",
            "worker",
            "IDLE",
            "task 0x00000001"
        ]
    );
    assert_eq!(
        isr_codes,
        [
            sys::PSF_EVENT_ISR_BEGIN,
            sys::PSF_EVENT_ISR_BEGIN,
            sys::PSF_EVENT_ISR_RESUME
        ]
    );
    assert_eq!(deleted, ["worker"]);
}
