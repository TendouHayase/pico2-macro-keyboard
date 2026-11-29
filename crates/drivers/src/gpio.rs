mod ctrl;
mod function;
mod id;
mod pads;
mod pins;
mod sio;

pub(crate) use sio::*;

pub use function::*;
pub use id::*;
pub use pins::*;
pub use sio::Level;

use core::marker::PhantomData;

use pads::{clear_ie, clear_iso, clear_od, set_ie, set_od};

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
        if G::PAD_OD {
            set_od(I::PIN);
        } else {
            clear_od(I::PIN);
        }
        if G::PAD_IE {
            set_ie(I::PIN);
        } else {
            clear_ie(I::PIN);
        }
        unsafe { ctrl::write_func_sel(I::PIN, G::FUNCSEL.into()) };
        clear_iso(I::PIN);
        Pin::new()
    }

    pub fn id(&self) -> Pins {
        I::PIN
    }
}
