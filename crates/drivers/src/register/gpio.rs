mod ctrl;
mod function;
mod id;
mod pads;
mod pins;

pub use function::*;
pub use id::*;
pub use pins::*;

use core::{
    marker::PhantomData,
    ptr,
    sync::atomic::{AtomicBool, Ordering::AcqRel},
};

use crate::register::{gpio::pins::Pins, sio::SIO_BASE_ADDR};

const GPIO_OUT_OFFSET: usize = 0x010;
const GPIO_OUT_ADDR: usize = SIO_BASE_ADDR + GPIO_OUT_OFFSET;
const GPIO_HI_OUT_OFFSET: usize = 0x014;
const GPIO_HI_OUT_ADDR: usize = SIO_BASE_ADDR + GPIO_HI_OUT_OFFSET;

pub(crate) fn read(gpio: Pins) -> bool {
    return unsafe { (ptr::read(GPIO_OUT_ADDR as *const u32) & (1 << gpio as usize)) != 0 };
}

mod sealed {
    pub trait Sealed {}
}

pub struct Pin<I, F> {
    _marker: PhantomData<(I, F)>,
}

impl<I: id::PinId, F: function::FuncSelect> Pin<I, F> {
    const fn new() -> Self {
        Self {
            _marker: PhantomData,
        }
    }

    pub fn into_function<G>(self) -> Pin<I, G>
    where
        G: function::FuncSelect,
        I: function::AllowsFunction<G>,
    {
        // SAFETY:
        unsafe { ctrl::write_func_sel(I::PIN, G::FUNCSEL.into()) };
        Pin::new()
    }

    pub fn id(&self) -> Pins {
        I::PIN
    }
}

static TAKEN: AtomicBool = AtomicBool::new(false);

impl Gpios {
    pub fn take() -> Option<Self> {
        if TAKEN.swap(true, AcqRel) {
            None
        } else {
            Some(Self::new())
        }
    }
}
