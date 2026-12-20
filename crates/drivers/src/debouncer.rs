use crate::io::ButtonState;

pub struct Debouncer {
    count: u16,
    state: ButtonState,
}

impl Debouncer {
    const MAX_COUNT: u16 = 300;

    pub fn new(initial_state: ButtonState) -> Self {
        Self {
            count: 1,
            state: initial_state,
        }
    }

    pub fn update(&mut self, state: ButtonState) -> Option<ButtonState> {
        if self.state == state {
            self.count += 1;
        } else {
            self.count -= 1;
        }

        if self.count == Self::MAX_COUNT {
            self.count = 0;
            self.state = state;
            Some(state)
        } else {
            None
        }
    }
}
