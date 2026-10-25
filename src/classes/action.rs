use crate::classes::hardware_button::HidAction;
use crate::classes::input_handler_state::Handler;
use crate::classes::trigger::{ButtonInput, DialInput, DialTrigger};

pub trait ButtonAction {
    fn run(&mut self, handler: &mut Handler, input: &ButtonInput);
}

pub trait DialAction {
    fn run(&mut self, handler: &mut Handler, input: &DialInput);
}

impl<F: FnMut(&mut Handler, &ButtonInput)> ButtonAction for F {
    fn run(&mut self, handler: &mut Handler, input: &ButtonInput) {
        self(handler, input)
    }
}

impl<F: FnMut(&mut Handler, &DialInput)> DialAction for F {
    fn run(&mut self, handler: &mut Handler, input: &DialInput) {
        self(handler, input)
    }
}

#[allow(dead_code)]
pub fn button_fn<F: FnMut(&mut Handler, &ButtonInput) + 'static>(f: F) -> impl ButtonAction {
    f
}

#[allow(dead_code)]
pub fn dial_fn<F: FnMut(&mut Handler, &DialInput) + 'static>(f: F) -> impl DialAction {
    f
}

pub struct HidTap(pub HidAction);

impl ButtonAction for HidTap {
    fn run(&mut self, handler: &mut Handler, _: &ButtonInput) {
        if let Err(err) = handler.tap(self.0) {
            eprintln!("input: hid error: {err}");
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct HidDial {
    pub clockwise: HidAction,
    pub counter_clockwise: HidAction,
    pub max_taps: u32,
    pub fast_taps: u32,
}

impl HidDial {
    pub fn volume() -> Self {
        use crate::classes::hardware_button::{VOLUME_DOWN, VOLUME_UP};

        Self {
            clockwise: HidAction::Media(VOLUME_UP),
            counter_clockwise: HidAction::Media(VOLUME_DOWN),
            max_taps: 5,
            fast_taps: 8,
        }
    }

    pub fn inverted(self) -> Self {
        Self { clockwise: self.counter_clockwise, counter_clockwise: self.clockwise, ..self }
    }
}

impl DialAction for HidDial {
    fn run(&mut self, handler: &mut Handler, input: &DialInput) {
        let taps = match input.trigger {
            DialTrigger::Spin => input.steps.min(self.max_taps),
            DialTrigger::FastSpin => self.fast_taps,
        };
        let action = if input.clockwise { self.clockwise } else { self.counter_clockwise };

        for _ in 0..taps {
            if let Err(err) = handler.tap(action) {
                eprintln!("input: hid error: {err}");
                break;
            }
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct Print;

impl ButtonAction for Print {
    fn run(&mut self, _: &mut Handler, i: &ButtonInput) {
        println!("{:?} -> {:?}   {:?}", i.button, i.trigger, i);
    }
}

impl DialAction for Print {
    fn run(&mut self, _: &mut Handler, i: &DialInput) {
        let dir = if i.clockwise { "clockwise" } else { "counter-clockwise" };

        println!("Dial -> {:?} {dir}   {:?}", i.trigger, i);
    }
}
