use std::time::Duration;
use crate::classes::hardware_button::Button;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ButtonTrigger {
    Down,
    Up,
    Click,
    LongPress,
    Held,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum DialTrigger {
    Spin,
    FastSpin,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ButtonInput {
    pub button: Button,
    pub trigger: ButtonTrigger,
    pub held_for: Option<Duration>,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DialInput {
    pub trigger: DialTrigger,
    pub clockwise: bool,
    pub steps: u32,
}
