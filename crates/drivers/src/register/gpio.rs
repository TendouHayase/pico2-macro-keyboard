use core::ptr;

use crate::pins::Pins;

const GPIO_OUT: *const u32 = 0x010 as *const u32;
const GPIO_HI_OUT: *const u32 = 0x014 as *const u32;

pub(crate) fn read(gpio: Pins) -> bool {
    return unsafe { (ptr::read(GPIO_OUT) & (1 << gpio as usize)) != 0 };
}
