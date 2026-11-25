use core::ptr::write_volatile;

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

/// Writes `bit` to the atomic XOR alias of the register at `addr`.
/// Every bit that is 1 in `bit` is toggled; the other bits are left unchanged.
///
/// # Safety
/// - `addr` must be the normal-access address of a memory-mapped peripheral
///   register whose block supports atomic register access
///   (RP2350 datasheet 2.1.3). In particular, it must not be an SIO register,
///   a Cortex-M33 private peripheral bus (PPB) register, a register in the
///   CoreSight window, or an OTP SBPI register. Otherwise `addr + XOR_ALIAS`
///   may point to unrelated memory, including RAM owned by other Rust code.
/// - `addr` must be 4-byte aligned.
/// - Changing these bits must not break an invariant that other code relies on,
///   such as a register owned by another driver or the pad isolation order.
///
/// Concurrent calls on the same register are allowed: the alias makes the
/// update atomic in hardware.
unsafe fn atomic_xor(addr: *mut u32, bit: u32) {
    unsafe { write_volatile((addr as usize + XOR_ALIAS) as *mut u32, bit) };
}

/// Writes `bit` to the atomic set alias of the register at `addr`.
/// Every bit that is 1 in `bit` is set; the other bits are left unchanged.
///
/// # Safety
/// Same requirements as [`atomic_xor`].
unsafe fn atomic_set(addr: *mut u32, bit: u32) {
    unsafe { write_volatile((addr as usize + SET_ALIAS) as *mut u32, bit) };
}

/// Writes `bit` to the atomic clear alias of the register at `addr`.
/// Every bit that is 1 in `bit` is cleared; the other bits are left unchanged.
///
/// # Safety
/// Same requirements as [`atomic_xor`].
unsafe fn atomic_clear(addr: *mut u32, bit: u32) {
    unsafe { write_volatile((addr as usize + CLEAR_ALIAS) as *mut u32, bit) };
}
