use core::ptr::write_volatile;

use crate::{gpio::pins::Pins, register::io::IO_BANK0_BASE_ADDR};

const GPIO_CTRL_BASE_ADDR: usize = IO_BANK0_BASE_ADDR + 0x04;
const GPIO_CTRL_ADDR_OFFSET: usize = 0x08;

/// Writes `bit` to the FUNCSEL field of `gpio`'s GPIOx_CTRL register.
///
/// # Safety
///
/// - `bit` must select a function that is available on `gpio` (RP2350 datasheet 9.4, Table 677), or NULL (0x1f).
///   Reserved values and functions with an empty cell for `gpio` have unspecified hardware behavior.
pub(crate) unsafe fn write_func_sel(gpio: Pins, bit: u32) {
    unsafe {
        write_volatile(
            (GPIO_CTRL_BASE_ADDR + gpio as usize * GPIO_CTRL_ADDR_OFFSET) as *mut u32,
            bit & 0x1f,
        )
    };
}
