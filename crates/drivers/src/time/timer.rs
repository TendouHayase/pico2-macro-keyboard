use core::ptr::{read_volatile, write_volatile};

use crate::register::{
    atomic_clear, atomic_set,
    resets::{Register, clear_reset, wait_reset_done},
};

const TICKS_BASE_ADDR: usize = 0x4010_8000;

const TIMER0_CTRL_ADDR_OFFSET: usize = 0x018;
const TIMER0_CTRL_ADDR: usize = TICKS_BASE_ADDR + TIMER0_CTRL_ADDR_OFFSET;

const TIMER0_CYCLES_ADDR_OFFSET: usize = 0x01c;
const TIMER0_CYCLES_ADDR: usize = TICKS_BASE_ADDR + TIMER0_CYCLES_ADDR_OFFSET;

const TIMER0_NEXT_TICK_DURATION: u32 = 12;

pub(crate) fn init() {
    clear_reset(Register::Timer0);
    wait_reset_done(Register::Timer0);
    unsafe { atomic_clear(TIMER0_CTRL_ADDR as *mut u32, 1 << 0) };
    unsafe {
        write_volatile(TIMER0_CYCLES_ADDR as *mut u32, TIMER0_NEXT_TICK_DURATION);
    }
    unsafe {
        atomic_set(TIMER0_CTRL_ADDR as *mut u32, 1 << 0);
    }
}

const TIMER0_BASE_ADDR: usize = 0x400b_0000;

const TIMERAWH_ADDR_OFFSET: usize = 0x024;
const TIMERAWH_ADDR: usize = TIMER0_BASE_ADDR + TIMERAWH_ADDR_OFFSET;

const TIMERAWL_ADDR_OFFSET: usize = 0x028;
const TIMERAWL_ADDR: usize = TIMER0_BASE_ADDR + TIMERAWL_ADDR_OFFSET;

pub(super) fn read_global_tick() -> u64 {
    let mut hi = unsafe { read_volatile(TIMERAWH_ADDR as *const u32) };
    let mut lo = unsafe { read_volatile(TIMERAWL_ADDR as *const u32) };

    let mut hi_next = unsafe { read_volatile(TIMERAWH_ADDR as *const u32) };

    while hi != hi_next {
        hi = hi_next;
        lo = unsafe { read_volatile(TIMERAWL_ADDR as *const u32) };
        hi_next = unsafe { read_volatile(TIMERAWH_ADDR as *const u32) };
    }

    (hi as u64) << 32 | (lo as u64)
}
