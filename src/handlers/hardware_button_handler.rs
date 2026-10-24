use crate::classes::hardware_button::Button;
use crate::classes::{call, Bindings, Event, Handler, Trigger};

const BUTTONS: [Button; 7] = [
    Button::Preset1, Button::Preset2, Button::Preset3, Button::Preset4,
    Button::DialPress, Button::TopRight, Button::UnderDial,
];

const BUTTON_TRIGGERS: [Trigger; 5] = [Trigger::Down, Trigger::Up, Trigger::Click, Trigger::LongPress, Trigger::Held];
const DIAL: [Button; 2] = [Button::DialSpin, Button::DialFastSpin];
const DIAL_TRIGGERS: [Trigger; 2] = [Trigger::Clockwise, Trigger::CounterClockwise];

/// DEBUG: no real actions, every (button, trigger) just prints itself.
pub fn build_bindings() -> Bindings {
    let mut b = Bindings::empty();

    for (buttons, triggers) in [(&BUTTONS[..], &BUTTON_TRIGGERS[..]), (&DIAL[..], &DIAL_TRIGGERS[..])] {
        for &button in buttons {
            for &trigger in triggers {
                b.bind(button, trigger, call(move |_, e| println!("{button:?} -> {trigger:?}   {e:?}")));
            }
        }
    }

    b
}

pub fn handle_hardware_event(bindings: &mut Bindings, handler: &mut Handler, event: &Event) {
    bindings.dispatch(handler, event);
}
