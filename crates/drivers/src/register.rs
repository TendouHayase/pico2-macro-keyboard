use core::ptr::write;

pub(crate) mod gpio;
pub(crate) mod io;
pub(crate) mod ipsr;
pub(crate) mod pads;
pub(crate) mod primask;
pub(crate) mod resets;
pub(crate) mod sio;

const XOR_ALIAS: usize = 0x1000;
const SET_ALIAS: usize = 0x2000;
const CLEAR_ALIAS: usize = 0x3000;

fn atomic_xor<T>(addr: *mut T, bit: T) {
    unsafe { write((addr as usize + XOR_ALIAS) as *mut T, bit) };
}

fn atomic_set<T>(addr: *mut T, bit: T) {
    unsafe { write((addr as usize + SET_ALIAS) as *mut T, bit) };
}

fn atomic_clear<T>(addr: *mut T, bit: T) {
    unsafe { write((addr as usize + CLEAR_ALIAS) as *mut T, bit) };
}
