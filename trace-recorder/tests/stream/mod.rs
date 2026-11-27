//! A stream port that keeps the current trace in memory and passes host
//! commands to the recorder.

#![allow(dead_code, reason = "each test uses only some of it")]

use std::sync::Mutex;

use trace_recorder::Recorder;
use trace_recorder::stream_port::StreamPort;

use crate::psf;

static STREAM: Mutex<Vec<u8>> = Mutex::new(Vec::new());
static PENDING: Mutex<Vec<u8>> = Mutex::new(Vec::new());

struct VecStreamPort;

// SAFETY: The test thread locks `STREAM` and `PENDING` only outside recorder
// calls, so the locks never block while the recorder holds its critical section.
// Allocating is fine on the host, whose critical section is a mutex.
unsafe impl StreamPort for VecStreamPort {
    fn write(&self, data: &[u8]) -> bool {
        STREAM.lock().unwrap().extend_from_slice(data);
        true
    }

    fn read(&self, buf: &mut [u8]) -> usize {
        let mut pending = PENDING.lock().unwrap();
        let len = pending.len().min(buf.len());
        buf[..len].copy_from_slice(&pending[..len]);
        pending.drain(..len);
        len
    }

    fn begin(&self) {
        STREAM.lock().unwrap().clear();
    }
}

trace_recorder::stream_port!(VecStreamPort);

pub fn send_from_host(bytes: &[u8]) {
    PENDING.lock().unwrap().extend_from_slice(bytes);
}

pub fn restart(recorder: &mut Recorder) {
    recorder.stop();
    send_from_host(&crate::common::START);
    recorder.poll();
}

pub fn written() -> usize {
    STREAM.lock().unwrap().len()
}

pub fn trace() -> psf::Trace {
    psf::decode(&STREAM.lock().unwrap())
}
