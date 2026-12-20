use crate::gpio::{
    Level, Pin, PinId, Pins, Sio, clear_oe, clear_pde, clear_pue, get_input, set_pde, set_pue,
};

pub struct Input {
    pin: Pins,
    reversed: bool,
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

    pub fn is_pressed(&self) -> bool {
        self.reversed ^ self.is_high()
    }

    pub fn is_released(&self) -> bool {
        !self.is_pressed()
    }

    pub fn get_state(&self) -> ButtonState {
        if self.is_pressed() {
            ButtonState::Pressed
        } else {
            ButtonState::Released
        }
    }

    pub fn set_pull_up(&mut self) {
        clear_pde(self.pin);
        set_pue(self.pin);
        self.reversed = true;
    }

    pub fn set_pull_down(&mut self) {
        clear_pue(self.pin);
        set_pde(self.pin);
        self.reversed = false;
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ButtonState {
    Pressed,
    Released,
}

impl<I: PinId> Pin<I, Sio> {
    pub fn into_input(self, pullup: bool) -> Input {
        let pin = self.id();

        clear_oe(pin);

        let mut input = Input {
            pin,
            reversed: pullup,
        };

        if pullup {
            input.set_pull_up();
        }

        input
    }
}
