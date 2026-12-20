use core::cmp::min;

use crate::io::ButtonState;

pub struct Debouncer {
    count: u8,
    state: ButtonState,
}

impl Debouncer {
    const MAX_COUNT: u8 = 5;

    pub fn new(initial_state: ButtonState) -> Self {
        match initial_state {
            ButtonState::Pressed => Self {
                count: Self::MAX_COUNT,
                state: initial_state,
            },
            ButtonState::Released => Self {
                count: 0,
                state: initial_state,
            },
        }
    }

    pub fn update(&mut self, state: ButtonState) -> Option<ButtonState> {
        match state {
            ButtonState::Pressed => self.count = min(self.count + 1, Self::MAX_COUNT),
            ButtonState::Released => self.count = self.count.saturating_sub(1),
        }

        if self.state != ButtonState::Pressed && self.count == Self::MAX_COUNT {
            self.state = ButtonState::Pressed;
            Some(self.state)
        } else if self.state != ButtonState::Released && self.count == 0 {
            self.state = ButtonState::Released;
            Some(self.state)
        } else {
            None
        }
    }
}
