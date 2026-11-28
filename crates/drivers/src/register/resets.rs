use core::ptr::read_volatile;

use crate::register::atomic_clear;

const RESETS_BASE_ADDR: usize = 0x4002_0000;
const RESET_ADDR_OFFSET: usize = 0x000;
const RESET_ADDR: usize = RESETS_BASE_ADDR + RESET_ADDR_OFFSET;
const RESET_DONE_ADDR_OFFSET: usize = 0x008;
const RESET_DONE_ADDR: usize = RESETS_BASE_ADDR + RESET_DONE_ADDR_OFFSET;

#[repr(usize)]
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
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
    unsafe { atomic_clear(RESET_ADDR as *mut u32, 1 << reg as usize) };
}

pub(crate) fn wait_reset_done(reg: Register) {
    while unsafe { read_volatile(RESET_DONE_ADDR as *mut u32) } & (1 << reg as usize) == 0 {}
}
