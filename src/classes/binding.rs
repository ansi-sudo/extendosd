use std::collections::HashMap;

use crate::classes::hardware_button::{Button, HidAction};
use crate::classes::hardware_button::{MUTE, NEXT, PLAY_PAUSE, PREVIOUS, STOP, VOLUME_DOWN, VOLUME_UP};
use crate::classes::input_event::Event;
use crate::classes::input_handler_state::Handler;

const INVERT_DIAL: bool = false;
const MAX_SPIN_TAPS: u32 = 5;
const FAST_SPIN_TAPS: u32 = 8;

/// *When* a binding fires for a button.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Trigger {
    Down,
    Up,
    Click,
    LongPress,
    Held,
    Clockwise,
    CounterClockwise,
}

pub type Action = Box<dyn FnMut(&mut Handler, &Event)>;

/// Wrap a closure as an Action.
pub fn call(f: impl FnMut(&mut Handler, &Event) + 'static) -> Action {
    Box::new(f)
}

pub fn hid(action: HidAction) -> Action {
    hid_repeat(action, |_| 1)
}

pub fn hid_repeat(action: HidAction, taps: impl Fn(&Event) -> u32 + 'static) -> Action {
    Box::new(move |h, e| {
        for _ in 0..taps(e) {
            if let Err(err) = h.tap(action) {
                eprintln!("input: hid error: {err}");
                break;
            }
        }
    })
}

pub struct Bindings {
    map: HashMap<(Button, Trigger), Action>,
}

impl Bindings {
    pub fn empty() -> Self {
        Self { map: HashMap::new() }
    }

    /// Bind (or replace) the action for a button + trigger.
    pub fn bind(&mut self, button: Button, trigger: Trigger, action: Action) -> &mut Self {
        self.map.insert((button, trigger), action);
        self
    }

    #[allow(dead_code)]
    pub fn unbind(&mut self, button: Button, trigger: Trigger) -> &mut Self {
        self.map.remove(&(button, trigger));
        self
    }

    pub fn dispatch(&mut self, handler: &mut Handler, event: &Event) -> bool {
        match self.map.get_mut(&event.key()) {
            Some(action) => {
                action(handler, event);
                true
            }
            None => false,
        }
    }

    #[allow(dead_code)]
    pub fn with_defaults() -> Self {
        let mut b = Self::empty();

        b.bind(Button::Preset1, Trigger::Click, hid(HidAction::Media(PREVIOUS)));
        b.bind(Button::Preset2, Trigger::Click, hid(HidAction::Media(PLAY_PAUSE)));
        b.bind(Button::Preset3, Trigger::Click, hid(HidAction::Media(NEXT)));
        b.bind(Button::Preset4, Trigger::Click, hid(HidAction::Media(MUTE)));
        b.bind(Button::DialPress, Trigger::Click, hid(HidAction::Media(PLAY_PAUSE)));
        b.bind(Button::TopRight, Trigger::Click, hid(HidAction::Media(STOP)));
        b.bind(Button::UnderDial, Trigger::Click, hid(HidAction::Key { modifier: 0, usage: 0x0E })); // 'k'

        let (cw, ccw) = if INVERT_DIAL { (VOLUME_DOWN, VOLUME_UP) } else { (VOLUME_UP, VOLUME_DOWN) };

        b.bind(Button::DialSpin, Trigger::Clockwise,
            hid_repeat(HidAction::Media(cw), |e| spin_steps(e).min(MAX_SPIN_TAPS)));
        b.bind(Button::DialSpin, Trigger::CounterClockwise,
            hid_repeat(HidAction::Media(ccw), |e| spin_steps(e).min(MAX_SPIN_TAPS)));
        b.bind(Button::DialFastSpin, Trigger::Clockwise,
            hid_repeat(HidAction::Media(cw), |_| FAST_SPIN_TAPS));
        b.bind(Button::DialFastSpin, Trigger::CounterClockwise,
            hid_repeat(HidAction::Media(ccw), |_| FAST_SPIN_TAPS));

        b
    }
}

fn spin_steps(e: &Event) -> u32 {
    match *e {
        Event::DialSpin { steps, .. } | Event::DialFastSpin { steps, .. } => steps,
        _ => 1,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;
    use std::fs::OpenOptions;
    use std::rc::Rc;
    use std::time::{Duration, Instant};

    const KEY_1: u16 = 2;
    const EV_KEY: u16 = 1;
    const EV_REL: u16 = 2;
    const REL_HWHEEL: u16 = 6;

    fn handler() -> Handler {
        let f = || OpenOptions::new().write(true).open("/dev/null").unwrap();
        Handler::new(f(), f())
    }

    fn run(h: &mut Handler, b: &mut Bindings, evs: Vec<Event>) {
        for e in evs {
            b.dispatch(h, &e);
        }
    }

    fn press(h: &mut Handler, b: &mut Bindings, value: i32, now: Instant) {
        let evs = h.on_buttons(EV_KEY, KEY_1, value, now).unwrap();
        run(h, b, evs);
    }

    fn tick(h: &mut Handler, b: &mut Bindings, now: Instant) {
        let evs = h.tick(now);
        run(h, b, evs);
    }

    #[test]
    fn hold_and_click_are_distinct() {
        let log: Rc<RefCell<Vec<&str>>> = Rc::default();
        let mut b = Bindings::empty();
        let l = log.clone();

        b.bind(Button::Preset1, Trigger::Click, call(move |_, _| l.borrow_mut().push("click")));

        let l = log.clone();

        b.bind(Button::Preset1, Trigger::LongPress, call(move |_, _| l.borrow_mut().push("long")));

        let mut h = handler();
        let t0 = Instant::now();

        press(&mut h, &mut b, 1, t0);
        press(&mut h, &mut b, 0, t0 + Duration::from_millis(80));

        let t1 = t0 + Duration::from_secs(1);
        press(&mut h, &mut b, 1, t1);
        tick(&mut h, &mut b, t1 + Duration::from_millis(600));
        press(&mut h, &mut b, 0, t1 + Duration::from_millis(700));

        assert_eq!(*log.borrow(), vec!["click", "long"]);
    }

    #[test]
    fn spin_vs_fast_spin() {
        let mut h = handler();
        let t0 = Instant::now();
        let ms = |n| t0 + Duration::from_millis(n);

        let slow = h.on_rotary(EV_REL, REL_HWHEEL, 1, ms(0)).unwrap();
        let slow2 = h.on_rotary(EV_REL, REL_HWHEEL, -1, ms(300)).unwrap();
        let fast = h.on_rotary(EV_REL, REL_HWHEEL, 1, ms(330)).unwrap();
        let batch = h.on_rotary(EV_REL, REL_HWHEEL, 3, ms(900)).unwrap();

        assert_eq!(slow, vec![Event::DialSpin { clockwise: true, steps: 1 }]);
        assert_eq!(slow2, vec![Event::DialSpin { clockwise: false, steps: 1 }]);
        assert_eq!(fast, vec![Event::DialFastSpin { clockwise: true, steps: 1 }]);
        assert_eq!(batch, vec![Event::DialFastSpin { clockwise: true, steps: 3 }]);

        // defaults bind both, in both directions
        let mut b = Bindings::with_defaults();
        for e in [slow[0], slow2[0], fast[0], batch[0]] {
            assert!(b.dispatch(&mut h, &e));
        }
    }
}
