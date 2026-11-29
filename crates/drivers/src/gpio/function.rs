use super::PinId;
use super::sealed::Sealed;

pub trait FuncSelect: Sealed {
    const FUNCSEL: u8;
    const PAD_IE: bool;
    const PAD_OD: bool;
}

pub trait AllowsFunction<F: FuncSelect>: PinId {}

macro_rules! functions {
    ($($name:ident => $funcsel:literal;)*) => {
        $(
            pub struct $name;
            impl Sealed for $name {}
            impl FuncSelect for $name {
                const FUNCSEL: u8 = $funcsel;
                const PAD_IE: bool = true;
                const PAD_OD: bool = false;
            }
        )+
    };
}

functions! {
    Hstx    => 0;
    Spi     => 1;
    Uart    => 2;
    I2c     => 3;
    Pwm     => 4;
    Sio     => 5;
    Pio0    => 6;
    Pio1    => 7;
    Pio2    => 8;
    QmiCs1=> 9;
    Trace => 9;
    Clock   => 9;
    Usb     => 10;
    UartAux => 11;
}

pub struct Null;
impl Sealed for Null {}
impl FuncSelect for Null {
    const FUNCSEL: u8 = 0x1f;
    const PAD_IE: bool = false;
    const PAD_OD: bool = true;
}

macro_rules! supported_by_all {
    ($($f:ident),* $(,)?) => {
       $(impl<I: PinId> AllowsFunction<$f> for I {})*
    };
}

supported_by_all!(Spi, Uart, I2c, Pwm, Sio, Pio0, Pio1, Pio2, Null);

macro_rules! supported_by {
    ($f:ident: $($id:ident),* $(,)?) => {
        $(impl AllowsFunction<$f> for super::$id {})*
    };
}

supported_by!(Hstx: Gpio12, Gpio13, Gpio14, Gpio15, Gpio16, Gpio17, Gpio18, Gpio19);
supported_by!(QmiCs1: Gpio0, Gpio8, Gpio19);
supported_by!(Trace: Gpio2, Gpio3, Gpio4, Gpio5);
supported_by!(Clock: Gpio12, Gpio13, Gpio14, Gpio15, Gpio20, Gpio21, Gpio22, Gpio23, Gpio24, Gpio25);
