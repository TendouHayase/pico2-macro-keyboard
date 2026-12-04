use crate::gpio::{Level, Pin, PinId, Pins, Sio, clear_oe, get_input};

pub struct Input {
    pin: Pins,
}

impl Input {
    pub fn is_high(&self) -> bool {
        self.get_level() == Level::High
    }

    pub fn is_low(&self) -> bool {
        self.get_level() == Level::Low
    }

    pub fn get_level(&self) -> Level {
        get_input(self.pin)
    }
}

impl<I: PinId> Pin<I, Sio> {
    pub fn into_input(self) -> Input {
        let pin = self.id();

        clear_oe(pin);

        Input { pin }
    }
}
