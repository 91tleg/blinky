#![no_std]
#![no_main]

use core::sync::atomic::{AtomicU32, Ordering};
use defmt::info;
use defmt_rtt as _; // The logging transport
use embassy_executor::Spawner; // Handle for starting async tasks
use embassy_stm32::exti::{self, ExtiInput};
use embassy_stm32::gpio::{Level, Output, Pull, Speed};
use embassy_stm32::mode::Async;
use embassy_stm32::wdg::IndependentWatchdog;
use embassy_stm32::{bind_interrupts, peripherals};
use embassy_sync::blocking_mutex::raw::CriticalSectionRawMutex;
use embassy_sync::signal::Signal;
use embassy_time::{Duration, Timer};
use panic_probe as _; // Logs the panic message and halts

static PRESSED: Signal<CriticalSectionRawMutex, ()> = Signal::new();
static ALIVE: AtomicU32 = AtomicU32::new(0);
const LD1_MASK: u32 = 1 << 0;
const LD2_MASK: u32 = 1 << 1;
bind_interrupts!(struct Irqs {
    EXTI15_10 => exti::InterruptHandler<embassy_stm32::interrupt::typelevel::EXTI15_10>;
});

#[embassy_executor::task]
async fn ld1(mut led: Output<'static>) {
    loop {
        led.set_high();
        Timer::after(Duration::from_millis(200)).await;
        led.set_low();
        Timer::after(Duration::from_millis(200)).await;
        ALIVE.fetch_or(LD1_MASK, Ordering::Relaxed);
    }
}

#[embassy_executor::task]
async fn ld2(mut led: Output<'static>) {
    loop {
        led.set_high();
        Timer::after(Duration::from_millis(100)).await;
        led.set_low();
        Timer::after(Duration::from_millis(100)).await;
        ALIVE.fetch_or(LD2_MASK, Ordering::Relaxed);
    }
}

#[embassy_executor::task]
async fn ld3(mut led: Output<'static>) {
    loop {
        PRESSED.wait().await;
        led.set_high();
        Timer::after_millis(500).await;
        led.set_low();
    }
}

#[embassy_executor::task]
async fn button(mut btn: ExtiInput<'static, Async>) {
    loop {
        btn.wait_for_rising_edge().await;
        info!("pressed");
        PRESSED.signal(());
    }
}

#[embassy_executor::task]
async fn watchdog(mut wdt: IndependentWatchdog<'static, peripherals::IWDG1>) {
    loop {
        let seen = ALIVE.swap(0, Ordering::Relaxed);
        if seen == LD1_MASK | LD2_MASK {
            wdt.pet();
        }
        Timer::after_millis(1000).await;
    }
}

#[embassy_executor::main]
async fn main(spawner: Spawner) {
    info!("boot");
    let p = embassy_stm32::init(Default::default());
    let mut wdt = IndependentWatchdog::new(p.IWDG1, 2_000_000); // Timeout in us
    wdt.unleash();
    let led1 = Output::new(p.PB0, Level::Low, Speed::Low);
    let led2 = Output::new(p.PE1, Level::Low, Speed::Low);
    let led3 = Output::new(p.PB14, Level::Low, Speed::Low);
    let btn = ExtiInput::new(p.PC13, p.EXTI13, Pull::Down, Irqs);

    spawner.spawn(watchdog(wdt).unwrap());
    spawner.spawn(ld1(led1).unwrap());
    spawner.spawn(ld2(led2).unwrap());
    spawner.spawn(ld3(led3).unwrap());
    spawner.spawn(button(btn).unwrap());
}
