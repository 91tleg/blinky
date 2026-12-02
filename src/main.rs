#![no_std]
#![no_main]

use defmt_rtt as _;  // The logging transport
use defmt::info;
use embassy_executor::Spawner;  // Handle for starting async tasks
use embassy_stm32::gpio::{Output, Level, Speed};
use embassy_time::{Duration, Timer};
use panic_probe as _;  // Logs the panic message and halts

#[embassy_executor::task]
async fn ld1(mut led: Output<'static>) {
    loop {
        led.set_high();
        Timer::after(Duration::from_millis(200)).await;
        led.set_low();
        Timer::after(Duration::from_millis(200)).await;
        info!("world");
    }
}

#[embassy_executor::task]
async fn ld2(mut led: Output<'static>) {
    loop {
        led.set_high();
        Timer::after(Duration::from_millis(100)).await;
        led.set_low();
        Timer::after(Duration::from_millis(100)).await;
        info!("hello");
    }
}

#[embassy_executor::main]
async fn main(spawner: Spawner) {
    let p = embassy_stm32::init(Default::default());
    let led1 = Output::new(p.PB0, Level::Low, Speed::Low);
    let led2 = Output::new(p.PE1, Level::Low, Speed::Low);

    spawner.spawn(ld1(led1).unwrap());
    spawner.spawn(ld2(led2).unwrap());
}
