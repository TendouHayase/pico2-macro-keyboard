use super::sealed::Sealed;
use super::{Null, Pin};
use crate::register::gpio::pins::Pins::{self, *};

pub trait PinId: Sealed {
    const PIN: Pins;
}

macro_rules! pin_ids {
    ($($id:ident, $field:ident => $pin:ident;)*) => {
        $(
            pub struct $id;
            impl Sealed for $id {}
            impl PinId for $id {const PIN: Pins = $pin;}
        )*

        pub struct Gpios {
            $(pub $field: Pin<$id, Null>,)*
        }

        impl Gpios {
            pub(super) const fn new() -> Self {
                Self {$($field: Pin::new(),)*}
            }
        }
    };
}

pin_ids!( Gpio0,  gpio0  => GPIO0;
    Gpio1,  gpio1  => GPIO1;
    Gpio2,  gpio2  => GPIO2;
    Gpio3,  gpio3  => GPIO3;
    Gpio4,  gpio4  => GPIO4;
    Gpio5,  gpio5  => GPIO5;
    Gpio6,  gpio6  => GPIO6;
    Gpio7,  gpio7  => GPIO7;
    Gpio8,  gpio8  => GPIO8;
    Gpio9,  gpio9  => GPIO9;
    Gpio10, gpio10 => GPIO10;
    Gpio11, gpio11 => GPIO11;
    Gpio12, gpio12 => GPIO12;
    Gpio13, gpio13 => GPIO13;
    Gpio14, gpio14 => GPIO14;
    Gpio15, gpio15 => GPIO15;
    Gpio16, gpio16 => GPIO16;
    Gpio17, gpio17 => GPIO17;
    Gpio18, gpio18 => GPIO18;
    Gpio19, gpio19 => GPIO19;
    Gpio20, gpio20 => GPIO20;
    Gpio21, gpio21 => GPIO21;
    Gpio22, gpio22 => GPIO22;
    Gpio23, gpio23 => GPIO23;
    Gpio24, gpio24 => GPIO24;
    Gpio25, gpio25 => GPIO25;
    Gpio26, gpio26 => GPIO26;
    Gpio27, gpio27 => GPIO27;
    Gpio28, gpio28 => GPIO28;);
