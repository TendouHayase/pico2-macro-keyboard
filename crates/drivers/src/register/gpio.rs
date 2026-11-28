use core::ptr;
mod pads;
mod pins;

pub use pins::*;


use crate::register::{gpio::pins::Pins, sio::SIO_BASE_ADDR};

const GPIO_OUT_OFFSET: usize = 0x010;
const GPIO_OUT_ADDR: usize = SIO_BASE_ADDR + GPIO_OUT_OFFSET;
const GPIO_HI_OUT_OFFSET: usize = 0x014;
const GPIO_HI_OUT_ADDR: usize = SIO_BASE_ADDR + GPIO_HI_OUT_OFFSET;

pub(crate) fn read(gpio: Pins) -> bool {
    return unsafe { (ptr::read(GPIO_OUT_ADDR as *const u32) & (1 << gpio as usize)) != 0 };
}
