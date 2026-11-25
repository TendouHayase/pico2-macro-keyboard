use core::ptr;

use crate::register::atomic_clear;

const RESETS_ADDR: usize = 0x000;
const RESET_BASE_ADDR: usize = 0x4002_0000;

#[repr(usize)]
pub(crate) enum Register {
    Adc,
    BusCtrl,
    Dma,
    Hstx,
    I2C0,
    I2C1,
    IoBank0,
    IoQspi,
    Jtag,
    PadsBank0,
    PadsQspi,
    Pio0,
    Pio1,
    Pio2,
    PllSys,
    PllUsb,
    Pwm,
    Sha256,
    Spi0,
    Spi1,
    SysCfg,
    SysInfo,
    Tbman,
    Timer0,
    Timer1,
    Trng,
    Uart0,
    Uart1,
    UsbCtrl,
}

pub(crate) fn clear_reset(reg: Register) {
    atomic_clear(RESETS_ADDR as *mut u32, 1 << reg as usize);
}
