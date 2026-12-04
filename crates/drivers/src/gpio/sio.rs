use super::Pins;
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

const GPIO_OE_SET_ADDR_OFFSET: usize = 0x038;
const GPIO_OE_SET_ADDR: usize = SIO_BASE_ADDR + GPIO_OE_SET_ADDR_OFFSET;

const GPIO_OE_CLEAR_ADDR_OFFSET: usize = 0x040;
const GPIO_OE_CLEAR_ADDR: usize = SIO_BASE_ADDR + GPIO_OE_CLEAR_ADDR_OFFSET;

pub(crate) fn read(gpio: Pins) -> bool {
    unsafe { (ptr::read_volatile(GPIO_IN_ADDR as *const u32) & (1 << gpio as usize)) != 0 }
}

pub(crate) fn set_high(gpio: Pins) {
    unsafe {
        ptr::write_volatile(GPIO_OUT_SET_ADDR as *mut u32, 1 << gpio as usize);
    }
}

pub(crate) fn set_low(gpio: Pins) {
    unsafe {
        ptr::write_volatile(GPIO_OUT_CLEAR_ADDR as *mut u32, 1 << gpio as usize);
    }
}

pub(crate) fn toggle(gpio: Pins) {
    unsafe {
        ptr::write_volatile(GPIO_OUT_XOR_ADDR as *mut u32, 1 << gpio as usize);
    }
}

pub(crate) fn set_oe(gpio: Pins) {
    unsafe {
        ptr::write_volatile(GPIO_OE_SET_ADDR as *mut u32, 1 << gpio as usize);
    }
}

pub(crate) fn clear_oe(gpio: Pins) {
    unsafe {
        ptr::write_volatile(GPIO_OE_CLEAR_ADDR as *mut u32, 1 << gpio as usize);
    }
}

pub(crate) fn get_input(gpio: Pins) -> Level {
    let value = unsafe { ptr::read_volatile(GPIO_IN_ADDR as *mut u32) & 1 << gpio as usize != 0 };

    if value { Level::High } else { Level::Low }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Level {
    High,
    Low,
}
