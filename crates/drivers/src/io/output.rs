use crate::gpio::{Level, Pin, PinId, Pins, Sio, read, set_high, set_low, set_oe, toggle};

pub struct Output {
    pin: Pins,
    level: Level,
}

impl Output {
    pub(crate) fn new(pin: Pins, level: Level) -> Self {
        match level {
            Level::High => set_high(pin),
            Level::Low => set_low(pin),
        }
        set_oe(pin);
        Self { pin, level }
    }

    pub fn set_high(&mut self) {
        set_high(self.pin);
        self.level = Level::High;
    }

    pub fn set_low(&mut self) {
        set_low(self.pin);
        self.level = Level::Low;
    }

    pub fn set_level(&mut self, level: Level) {
        match level {
            Level::High => self.set_high(),
            Level::Low => self.set_low(),
        }
    }

    pub fn toggle(&mut self) {
        match self.level {
            Level::High => self.level = Level::Low,
            Level::Low => self.level = Level::High,
        }
        toggle(self.pin);
    }

    pub fn is_high(&self) -> bool {
        read(self.pin)
    }

    pub fn is_low(&self) -> bool {
        !self.is_high()
    }

    pub fn level(&self) -> Level {
        self.level
    }
}

impl<I: PinId> Pin<I, Sio> {
    pub fn into_output(self, level: Level) -> Output {
        Output::new(I::PIN, level)
    }
}
