mod ctrl;
mod function;
mod id;
mod pads;
mod pins;
mod sio;

pub use function::*;
pub use id::*;
pub use pins::*;

use core::{
    marker::PhantomData,
    sync::atomic::{AtomicBool, Ordering::AcqRel},
};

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
