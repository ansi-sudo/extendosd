use crate::classes::hardware_button::Button;
use crate::classes::{Bindings, ButtonTrigger, DialTrigger, Event, Handler, Print};

const BUTTONS: [Button; 7] = [
    Button::Preset1, Button::Preset2, Button::Preset3, Button::Preset4,
    Button::DialPress, Button::TopRight, Button::UnderDial,
];

const BUTTON_TRIGGERS: [ButtonTrigger; 5] = [
    ButtonTrigger::Down, ButtonTrigger::Up, ButtonTrigger::Click,
    ButtonTrigger::LongPress, ButtonTrigger::Held,
];

const DIAL_TRIGGERS: [DialTrigger; 2] = [DialTrigger::Spin, DialTrigger::FastSpin];

pub fn build_bindings() -> Bindings {
    let mut b = Bindings::empty();

    for button in BUTTONS {
        for trigger in BUTTON_TRIGGERS {
            b.bind_button(button, trigger, Print);
        }
    }

    for trigger in DIAL_TRIGGERS {
        b.bind_dial(trigger, Print);
    }

    b
}

pub fn handle_hardware_event(bindings: &mut Bindings, handler: &mut Handler, event: &Event) {
    bindings.dispatch(handler, event);
}
