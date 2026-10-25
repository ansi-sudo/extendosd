use std::time::Duration;
use crate::classes::hardware_button::Button;
use crate::classes::trigger::{ButtonInput, ButtonTrigger, DialInput, DialTrigger};

/// events for the app
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Event {
    ButtonDown(Button),
    ButtonUp { button: Button, held_for: Duration },
    Click(Button),
    LongPress(Button),
    Held { button: Button, held_for: Duration },
    DialSpin { clockwise: bool, steps: u32 }, // One dial detent burst at normal speed.
    DialFastSpin { clockwise: bool, steps: u32 }, // Dial turned fast (see FAST_SPIN_* in input_handler_state.rs).
}

impl Event {
    pub fn button_input(&self) -> Option<ButtonInput> {
        let (button, trigger, held_for) = match *self {
            Event::ButtonDown(b) => (b, ButtonTrigger::Down, None),
            Event::ButtonUp { button, held_for } => (button, ButtonTrigger::Up, Some(held_for)),
            Event::Click(b) => (b, ButtonTrigger::Click, None),
            Event::LongPress(b) => (b, ButtonTrigger::LongPress, None),
            Event::Held { button, held_for } => (button, ButtonTrigger::Held, Some(held_for)),
            _ => return None,
        };

        Some(ButtonInput { button, trigger, held_for })
    }

    pub fn dial_input(&self) -> Option<DialInput> {
        match *self {
            Event::DialSpin { clockwise, steps } => {
                Some(DialInput { trigger: DialTrigger::Spin, clockwise, steps })
            }
            Event::DialFastSpin { clockwise, steps } => {
                Some(DialInput { trigger: DialTrigger::FastSpin, clockwise, steps })
            }
            _ => None,
        }
    }
}
