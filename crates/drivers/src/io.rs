mod input;
mod output;
pub use input::*;
pub use output::*;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ButtonState {
    Pressed,
    Released,
}
