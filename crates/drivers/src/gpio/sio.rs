use super::{Pin, PinId, Pins, Sio};
use core::ptr;

pub(crate) const SIO_BASE_ADDR: usize = 0xd000_0000;
pub(crate) const SIO_NONSEC_BASE_ADDR: usize = 0xd002_0000;

const GPIO_IN_ADDR_OFFSET: usize = 0x004;
const GPIO_IN_ADDR: usize = SIO_BASE_ADDR + GPIO_IN_ADDR_OFFSET;

const GPIO_OUT_OFFSET: usize = 0x010;
const GPIO_OUT_ADDR: usize = SIO_BASE_ADDR + GPIO_OUT_OFFSET;

const GPIO_OUT_SET_ADDR_OFFSET: usize = 0x018;
const GPIO_OUT_SET_ADDR: usize = SIO_BASE_ADDR + GPIO_OUT_SET_ADDR_OFFSET;

const GPIO_OUT_CLEAR_ADDR_OFFSET: usize = 0x020;
const GPIO_OUT_CLEAR_ADDR: usize = SIO_BASE_ADDR + GPIO_OUT_CLEAR_ADDR_OFFSET;

const GPIO_OUT_XOR_ADDR_OFFSET: usize = 0x028;
const GPIO_OUT_XOR_ADDR: usize = SIO_BASE_ADDR + GPIO_OUT_XOR_ADDR_OFFSET;

fn read(gpio: Pins) -> bool {
    unsafe { (ptr::read_volatile(GPIO_IN_ADDR as *const u32) & (1 << gpio as usize)) != 0 }
}

fn set_high(gpio: Pins) {
    unsafe {
        ptr::write_volatile(GPIO_OUT_SET_ADDR as *mut u32, 1 << gpio as usize);
    }
}

fn set_low(gpio: Pins) {
    unsafe {
        ptr::write_volatile(GPIO_OUT_CLEAR_ADDR as *mut u32, 1 << gpio as usize);
    }
}

fn toggle(gpio: Pins) {
    unsafe {
        ptr::write_volatile(GPIO_OUT_XOR_ADDR as *mut u32, 1 << gpio as usize);
    }
}

pub enum Level {
    High,
    Low,
}

impl<I: PinId> Pin<I, Sio> {
    pub fn set_high(&mut self) {
        set_high(I::PIN);
    }

    pub fn set_low(&mut self) {
        set_low(I::PIN);
    }

    pub fn toggle(&mut self) {
        toggle(I::PIN);
    }

    pub fn is_high(&self) -> bool {
        read(I::PIN)
    }

    pub fn is_low(&self) -> bool {
        !self.is_high()
    }

    pub fn level(&self) -> Level {
        if self.is_high() {
            Level::High
        } else {
            Level::Low
        }
    }
}
