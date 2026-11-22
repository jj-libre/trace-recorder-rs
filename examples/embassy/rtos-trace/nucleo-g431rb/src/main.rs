//! Runs Embassy tasks woken by a timer and by a SysTick interrupt, which report
//! through `rtos-trace`. Tracealyzer shows the tasks, the interrupt, and idle
//! time once it starts recording.

#![no_std]
#![no_main]

use core::sync::atomic::{AtomicU32, Ordering};

use cortex_m::peripheral::syst::SystClkSource;
use cortex_m_rt::{entry, exception};
use embassy_executor::{Executor, SpawnToken, Spawner};
use embassy_sync::blocking_mutex::raw::CriticalSectionRawMutex;
use embassy_sync::signal::Signal;
use embassy_time::Timer;
use panic_halt as _;
use rtos_trace::trace;
use rtt_target::rtt_init;
use static_cell::StaticCell;
use trace_recorder::rtos_trace::RtosTraceAdapter;
use trace_recorder::stream_port::rtt::Rtt;
use trace_recorder::timestamp::dwt::Dwt;
use trace_recorder::user_event::UserEventChannel;
use trace_recorder::{Recorder, Start};

/// Core clock with Embassy's default configuration (HSI16).
const CORE_CLOCK_HZ: u32 = 16_000_000;

trace_recorder::timestamp_source!(Dwt);
trace_recorder::stream_port!(Rtt);
rtos_trace::global_trace! { RtosTraceAdapter }

static EXECUTOR: StaticCell<Executor> = StaticCell::new();

/// Signaled by every tenth SysTick.
static TICK: Signal<CriticalSectionRawMutex, ()> = Signal::new();

static TICKS: AtomicU32 = AtomicU32::new(0);

#[entry]
fn main() -> ! {
    embassy_stm32::init(Default::default());
    let mut cp = cortex_m::Peripherals::take().unwrap();
    Dwt::enable(CORE_CLOCK_HZ).unwrap();
    init_rtt();

    // Before the executor runs any task.
    let recorder = trace_recorder::init().unwrap();
    let channel = recorder.user_event_channel("app").unwrap();
    let recorder = recorder.enable(Start::FromHost);

    // Every 10 ms.
    cp.SYST.set_clock_source(SystClkSource::Core);
    cp.SYST.set_reload(CORE_CLOCK_HZ / 100 - 1);
    cp.SYST.clear_current();
    cp.SYST.enable_interrupt();
    cp.SYST.enable_counter();

    EXECUTOR.init(Executor::new()).run(|spawner| {
        spawn(spawner, host(recorder).unwrap(), "host");
        spawn(spawner, tick(channel).unwrap(), "tick");
        spawn(spawner, timer(channel).unwrap(), "timer");
    })
}

/// Spawns a task named `name`, which Embassy reports when it spawns the task.
fn spawn<S>(spawner: Spawner, task: SpawnToken<S>, name: &'static str) {
    task.metadata().set_name(name);
    spawner.spawn(task);
}

/// Handles commands from Tracealyzer.
#[embassy_executor::task]
async fn host(mut recorder: Recorder) {
    loop {
        recorder.poll();
        Timer::after_millis(10).await;
    }
}

#[embassy_executor::task]
async fn tick(channel: UserEventChannel) {
    let mut count: u32 = 0;
    loop {
        TICK.wait().await;
        count = count.wrapping_add(1);
        trace_recorder::printf!(channel, "tick %u", count);
    }
}

#[embassy_executor::task]
async fn timer(channel: UserEventChannel) {
    loop {
        Timer::after_millis(250).await;
        channel.print("timeout");
    }
}

#[exception]
fn SysTick() {
    trace::isr_enter();
    if TICKS.fetch_add(1, Ordering::Relaxed) % 10 == 9 {
        TICK.signal(());
        trace::isr_exit_to_scheduler();
    } else {
        trace::isr_exit();
    }
}

/// Sets up the RTT channels Tracealyzer streams over (up and down channel 1)
/// for [`Rtt`].
fn init_rtt() {
    let channels = rtt_init! {
        up: {
            0: { size: 256, name: "Terminal" }
            1: { size: 2048, name: "TzData" }
        }
        down: {
            0: { size: 16, name: "Terminal" }
            1: { size: 32, name: "TzCtrl" }
        }
    };
    Rtt::init(channels.up.1, channels.down.1);
}
