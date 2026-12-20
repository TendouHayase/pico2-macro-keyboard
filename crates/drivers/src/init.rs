use core::sync::atomic::{AtomicBool, Ordering::AcqRel};

use crate::{
    gpio::Gpios,
    peripherals::Peripherals,
    register::resets::{Register, clear_reset, wait_reset_done},
};

static TAKEN: AtomicBool = AtomicBool::new(false);

pub fn init() -> Option<Peripherals> {
    if TAKEN.swap(true, AcqRel) {
        None
    } else {
        clear_reset(Register::PadsBank0);
        wait_reset_done(Register::PadsBank0);
        clear_reset(Register::IoBank0);
        wait_reset_done(Register::IoBank0);

        crate::time::timer::init();

        Some(Peripherals {
            gpios: Gpios::new(),
        })
    }
}
