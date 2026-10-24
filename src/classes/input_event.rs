use std::time::Duration;
use crate::classes::binding::Trigger;
use crate::classes::hardware_button::Button;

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
    pub fn key(&self) -> (Button, Trigger) {
        let spin = |b, cw| (b, if cw { Trigger::Clockwise } else { Trigger::CounterClockwise });

        match *self {
            Event::ButtonDown(b) => (b, Trigger::Down),
            Event::ButtonUp { button, .. } => (button, Trigger::Up),
            Event::Click(b) => (b, Trigger::Click),
            Event::LongPress(b) => (b, Trigger::LongPress),
            Event::Held { button, .. } => (button, Trigger::Held),
            Event::DialSpin { clockwise, .. } => spin(Button::DialSpin, clockwise),
            Event::DialFastSpin { clockwise, .. } => spin(Button::DialFastSpin, clockwise),
        }
    }
}
