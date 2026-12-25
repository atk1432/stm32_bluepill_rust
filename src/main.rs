#![no_std]
#![no_main]

use cortex_m_rt::entry;
use panic_halt as _;
use stm32f1xx_hal::{pac, prelude::*};

#[entry]
fn main() -> ! {
    // Lấy quyền truy cập peripheral của Cortex-M và STM32
    let cp = cortex_m::Peripherals::take().unwrap();
    let dp = pac::Peripherals::take().unwrap();

    // Lấy cấu hình Flash và RCC (clock)
    let mut flash = dp.FLASH.constrain();
    let rcc = dp.RCC.constrain();

    // Chốt cấu hình clock (mặc định HSI 8MHz)
    let clocks = rcc.cfgr.freeze(&mut flash.acr);

    // Lấy port GPIOC và cấu hình chân PC13 làm output push-pull
    let mut gpioc = dp.GPIOC.split();
    let mut led = gpioc.pc13.into_push_pull_output(&mut gpioc.crh);

    // Tạo timer delay dùng SysTick
    let mut delay = cp.SYST.delay(&clocks);

    loop {
        led.set_low(); // Sáng LED
        delay.delay_ms(500u16);
        led.set_high(); // Tắt LED
        delay.delay_ms(500u16);
    }
}
