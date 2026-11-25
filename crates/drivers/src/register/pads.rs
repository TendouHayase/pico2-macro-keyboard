const PADS_BANK0_BASE: usize = 0x40038000;
mod gpio {
    use crate::{
        pins::Pins,
        register::{atomic_clear, atomic_set, pads::PADS_BANK0_BASE},
    };

    const GPIO_BASE_OFFSET: usize = 0x04;

    const ISO_BIT: u32 = 1 << 8;
    const OD_BIT: u32 = 1 << 7;
    const IE_BIT: u32 = 1 << 6;
    const DRIVE_OFFSET: usize = 4;
    const DRIVE_MASK: u32 = 0b11 << DRIVE_OFFSET;
    const PUE_BIT: u32 = 1 << 3;
    const PDE_BIT: u32 = 1 << 2;
    const SCHMITT_BIT: u32 = 1 << 1;
    const SLEWFAST_BIT: u32 = 1 << 0;

    /// `gpio` 핀의 PADS_BANK0 GPIOx 레지스터 주소
    fn pad_register(gpio: Pins) -> *mut u32 {
        (PADS_BANK0_BASE + GPIO_BASE_OFFSET + gpio as usize * size_of::<u32>()) as *mut u32
    }

    pub(crate) fn set_iso(gpio: Pins) {
        unsafe { atomic_set(pad_register(gpio), ISO_BIT) };
    }

    pub(crate) fn clear_iso(gpio: Pins) {
        unsafe { atomic_clear(pad_register(gpio), ISO_BIT) };
    }

    pub(crate) fn set_od(gpio: Pins) {
        unsafe { atomic_set(pad_register(gpio), OD_BIT) };
    }

    pub(crate) fn clear_od(gpio: Pins) {
        unsafe { atomic_clear(pad_register(gpio), OD_BIT) };
    }

    pub(crate) fn set_ie(gpio: Pins) {
        unsafe { atomic_set(pad_register(gpio), IE_BIT) };
    }

    pub(crate) fn clear_ie(gpio: Pins) {
        unsafe { atomic_clear(pad_register(gpio), IE_BIT) };
    }

    #[repr(u32)]
    pub(crate) enum DriveMilliAmps {
        Two = 0,
        Four = 1,
        Eight = 2,
        Twelve = 3,
    }

    pub(crate) fn set_drive(gpio: Pins, voltalge: DriveMilliAmps) {
        unsafe { atomic_set(pad_register(gpio), (voltalge as u32) << DRIVE_OFFSET) }
    }

    /// DRIVE 필드(2비트) 전체를 0으로 지웁니다.
    pub(crate) fn clear_drive(gpio: Pins) {
        unsafe { atomic_clear(pad_register(gpio), DRIVE_MASK) };
    }

    pub(crate) fn set_pue(gpio: Pins) {
        unsafe { atomic_set(pad_register(gpio), PUE_BIT) };
    }

    pub(crate) fn clear_pue(gpio: Pins) {
        unsafe { atomic_clear(pad_register(gpio), PUE_BIT) };
    }

    pub(crate) fn set_pde(gpio: Pins) {
        unsafe { atomic_set(pad_register(gpio), PDE_BIT) };
    }

    pub(crate) fn clear_pde(gpio: Pins) {
        unsafe { atomic_clear(pad_register(gpio), PDE_BIT) };
    }

    pub(crate) fn set_schmitt(gpio: Pins) {
        unsafe { atomic_set(pad_register(gpio), SCHMITT_BIT) };
    }

    pub(crate) fn clear_schmitt(gpio: Pins) {
        unsafe { atomic_clear(pad_register(gpio), SCHMITT_BIT) };
    }

    pub(crate) fn set_slewfast(gpio: Pins) {
        unsafe { atomic_set(pad_register(gpio), SLEWFAST_BIT) };
    }

    pub(crate) fn clear_slewfast(gpio: Pins) {
        unsafe { atomic_clear(pad_register(gpio), SLEWFAST_BIT) };
    }
}
