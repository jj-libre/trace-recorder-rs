//! Runs threads on esp-rtos, which reports them and its idle time through
//! `rtos-trace`, and streams over the USB serial port.

#![no_std]
#![no_main]

use core::ffi::c_void;
use core::ptr;

use esp_hal::main;
use esp_hal::time::{Duration, Instant};
use esp_hal::timer::timg::TimerGroup;
use esp_hal::usb::usb_serial_jtag::UsbSerialJtag;
use esp_radio_rtos_driver::ThreadPtr;
use esp_rtos::CurrentThreadHandle;
use panic_halt as _;
use rtos_trace::TaskInfo;
use trace_recorder::Start;
use trace_recorder::stream_port::buffer::StreamBuffer;
use trace_recorder::timestamp::TimestampSource;
use trace_recorder::trace::rtos_trace::RtosTraceAdapter;

esp_bootloader_esp_idf::esp_app_desc!();

/// Microseconds since boot, from esp-hal's system timer.
struct Microseconds;

// SAFETY: `now` only reads the system timer, for which it briefly waits for the
// hardware to latch the value; neither function panics, allocates, takes a lock,
// or calls into the recorder.
unsafe impl TimestampSource for Microseconds {
    fn now(&self) -> u32 {
        Instant::now().duration_since_epoch().as_micros() as u32
    }

    fn frequency_hz(&self) -> u32 {
        1_000_000
    }
}

static TRACE: StreamBuffer<8192> = StreamBuffer::new();

trace_recorder::timestamp_source!(Microseconds);
trace_recorder::stream_port!(TRACE);
rtos_trace::global_trace! { RtosTraceAdapter }

const STACK_SIZE: usize = 4096;

#[main]
fn main() -> ! {
    let peripherals = esp_hal::init(esp_hal::Config::default());
    esp_alloc::heap_allocator!(size: 32 * 1024);

    let mut recorder = trace_recorder::init().unwrap().enable(Start::FromHost);

    let (mut rx, mut tx) = UsbSerialJtag::new(peripherals.USB_DEVICE).split();

    let timg0 = TimerGroup::new(peripherals.TIMG0);
    esp_rtos::start(timg0.timer0, peripherals.FROM_CPU_INTR0);

    set_info(esp_radio_rtos_driver::current_task(), "host", 0);
    spawn("tick", tick, 1);
    spawn("timer", timer, 2);

    let mut chunk = [0; 256];
    loop {
        let mut received = [0; 8];
        let len = rx.drain_rx_fifo(&mut received);
        // `poll` empties the command buffer, so these bytes always fit.
        let pushed = TRACE.push_commands(&received[..len]);
        debug_assert_eq!(pushed, len);
        recorder.poll();

        let len = TRACE.drain_into(&mut chunk);
        tx.write(&chunk[..len]).unwrap();
        CurrentThreadHandle::get().delay(Duration::from_millis(5));
    }
}

/// Creates a thread. esp-rtos has no API of its own for that.
fn spawn(name: &'static str, thread: extern "C" fn(*mut c_void), priority: u32) {
    // SAFETY: The threads don't use their parameter.
    let thread = unsafe {
        esp_radio_rtos_driver::task_create(
            name,
            thread,
            ptr::null_mut(),
            priority,
            None,
            STACK_SIZE,
        )
    };
    set_info(thread, name, priority);
}

/// Names a thread; esp-rtos doesn't report names. Its `rtos-trace` ID is its
/// address.
fn set_info(thread: ThreadPtr, name: &'static str, priority: u32) {
    let info = TaskInfo {
        name,
        priority,
        stack_base: 0,
        stack_size: 0,
    };
    rtos_trace::trace::task_send_info(thread.addr().get() as u32, info);
}

extern "C" fn tick(_: *mut c_void) {
    work_and_pause(Duration::from_millis(100));
}

extern "C" fn timer(_: *mut c_void) {
    work_and_pause(Duration::from_millis(250));
}

/// Works for 2 ms, then sleeps for `pause`, over and over.
fn work_and_pause(pause: Duration) -> ! {
    loop {
        let start = Instant::now();
        while start.elapsed() < Duration::from_millis(2) {}
        CurrentThreadHandle::get().delay(pause);
    }
}
