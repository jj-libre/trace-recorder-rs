//! Runs two Bern RTOS threads, a fast one that preempts a slow one, which Bern
//! reports through `rtos-trace`. Tracealyzer shows the threads, the interrupts,
//! and idle time once it starts recording.

#![no_std]
#![no_main]

use bern_kernel::exec::interrupt::{InterruptHandler, InterruptStack};
use bern_kernel::exec::process::Process;
use bern_kernel::exec::runnable::Priority;
use bern_kernel::exec::thread::Thread;
use bern_kernel::sleep;
use bern_kernel::stack::Stack;
use bern_kernel::units::frequency::ExtMilliHertz;
use cortex_m::peripheral::NVIC;
use cortex_m_rt::entry;
use panic_halt as _;
use rtt_target::rtt_init;
use stm32g4xx_hal::stm32::{Interrupt, Peripherals};
use trace_recorder::Start;
use trace_recorder::stream_port::rtt::Rtt;
use trace_recorder::timestamp::cortex_m_dwt::Dwt;
use trace_recorder::trace::rtos_trace::RtosTraceAdapter;

/// Core clock after reset (HSI16).
const CORE_CLOCK_HZ: u32 = 16_000_000;

trace_recorder::timestamp_source!(Dwt);
trace_recorder::stream_port!(Rtt);
rtos_trace::global_trace! { RtosTraceAdapter }

static APP: &Process = bern_kernel::new_process!(app, 4096);

#[entry]
fn main() -> ! {
    let p = Peripherals::take().unwrap();
    Dwt::enable(CORE_CLOCK_HZ).unwrap();
    init_rtt();

    // Before the threads are created.
    let mut recorder = trace_recorder::init().unwrap().enable(Start::FromHost);

    bern_kernel::init();
    bern_kernel::time::set_tick_frequency(1.kHz(), 16.MHz());

    // Every 10 ms.
    p.RCC.apb1enr1().modify(|_, w| w.tim6en().set_bit());
    let tim6 = p.TIM6;
    tim6.psc().write(|w| w.psc().set(15_999));
    tim6.arr().write(|w| w.arr().set(9));
    tim6.egr().write(|w| w.ug().set_bit());
    tim6.sr().write(|w| w.uif().clear_bit());
    tim6.dier().write(|w| w.uie().set_bit());
    tim6.cr1().write(|w| w.cen().set_bit());

    APP.init(move |c| {
        // Threads run unprivileged, where critical sections don't mask
        // interrupts and the DWT isn't readable, so an interrupt handles
        // Tracealyzer's commands.
        InterruptHandler::new(c)
            .stack(InterruptStack::Kernel)
            .connect_interrupt(Interrupt::TIM6_DACUNDER as u16)
            .handler(move |_| {
                tim6.sr().write(|w| w.uif().clear_bit());
                recorder.poll();
            });

        Thread::new(c)
            .name("fast")
            .priority(Priority::new(0))
            .stack(Stack::try_new_in(c, 1024).unwrap())
            .spawn(|| {
                loop {
                    sleep(10);
                }
            });

        Thread::new(c)
            .name("slow")
            .priority(Priority::new(1))
            .stack(Stack::try_new_in(c, 1024).unwrap())
            .spawn(|| {
                loop {
                    cortex_m::asm::delay(CORE_CLOCK_HZ / 100);
                    sleep(100);
                }
            });
    })
    .unwrap();

    // SAFETY: The interrupt's handler is registered.
    unsafe { NVIC::unmask(Interrupt::TIM6_DACUNDER) };

    bern_kernel::start()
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
