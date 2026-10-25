use std::collections::HashMap;

use crate::classes::action::{ButtonAction, DialAction, HidDial, HidTap};
use crate::classes::hardware_button::{Button, HidAction};
use crate::classes::hardware_button::{MUTE, NEXT, PLAY_PAUSE, PREVIOUS, STOP};
use crate::classes::input_event::Event;
use crate::classes::input_handler_state::Handler;
use crate::classes::trigger::{ButtonTrigger, DialTrigger};

const INVERT_DIAL: bool = false;

pub struct Bindings {
    buttons: HashMap<(Button, ButtonTrigger), Box<dyn ButtonAction>>,
    dials: HashMap<DialTrigger, Box<dyn DialAction>>,
}

impl Bindings {
    pub fn empty() -> Self {
        Self { buttons: HashMap::new(), dials: HashMap::new() }
    }

    pub fn bind_button(
        &mut self,
        button: Button,
        trigger: ButtonTrigger,
        action: impl ButtonAction + 'static,
    ) -> &mut Self {
        self.buttons.insert((button, trigger), Box::new(action));
        self
    }

    pub fn bind_dial(&mut self, trigger: DialTrigger, action: impl DialAction + 'static) -> &mut Self {
        self.dials.insert(trigger, Box::new(action));
        self
    }

    #[allow(dead_code)]
    pub fn unbind_button(&mut self, button: Button, trigger: ButtonTrigger) -> &mut Self {
        self.buttons.remove(&(button, trigger));
        self
    }

    #[allow(dead_code)]
    pub fn unbind_dial(&mut self, trigger: DialTrigger) -> &mut Self {
        self.dials.remove(&trigger);
        self
    }

    pub fn dispatch(&mut self, handler: &mut Handler, event: &Event) -> bool {
        if let Some(input) = event.button_input() {
            return match self.buttons.get_mut(&(input.button, input.trigger)) {
                Some(action) => {
                    action.run(handler, &input);
                    true
                }
                None => false,
            };
        }

        if let Some(input) = event.dial_input() {
            return match self.dials.get_mut(&input.trigger) {
                Some(action) => {
                    action.run(handler, &input);
                    true
                }
                None => false,
            };
        }

        false
    }

    /// Media keys fire as a tap on release (Click), so a hold can do something else.
    #[allow(dead_code)]
    pub fn with_defaults() -> Self {
        let mut b = Self::empty();
        let media = |bit| HidTap(HidAction::Media(bit));

        b.bind_button(Button::Preset1, ButtonTrigger::Click, media(PREVIOUS));
        b.bind_button(Button::Preset2, ButtonTrigger::Click, media(PLAY_PAUSE));
        b.bind_button(Button::Preset3, ButtonTrigger::Click, media(NEXT));
        b.bind_button(Button::Preset4, ButtonTrigger::Click, media(MUTE));
        b.bind_button(Button::DialPress, ButtonTrigger::Click, media(PLAY_PAUSE));
        b.bind_button(Button::TopRight, ButtonTrigger::Click, media(STOP));
        b.bind_button(Button::UnderDial, ButtonTrigger::Click, HidTap(HidAction::Key { modifier: 0, usage: 0x0E })); // 'k'

        let volume = if INVERT_DIAL { HidDial::volume().inverted() } else { HidDial::volume() };

        b.bind_dial(DialTrigger::Spin, volume);
        b.bind_dial(DialTrigger::FastSpin, volume);

        b
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::classes::action::{button_fn, dial_fn};
    use std::cell::RefCell;
    use std::fs::{File, OpenOptions};
    use std::rc::Rc;
    use std::time::{Duration, Instant};

    const KEY_1: u16 = 2;
    const EV_KEY: u16 = 1;
    const EV_REL: u16 = 2;
    const REL_HWHEEL: u16 = 6;

    fn file(path: &str) -> File {
        OpenOptions::new().write(true).create(true).truncate(true).open(path).unwrap()
    }

    fn handler() -> Handler {
        Handler::new(file("/dev/null"), file("/dev/null"))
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

        b.bind_button(Button::Preset1, ButtonTrigger::Click, button_fn(move |_, _| l.borrow_mut().push("click")));

        let l = log.clone();

        b.bind_button(Button::Preset1, ButtonTrigger::LongPress, button_fn(move |_, _| l.borrow_mut().push("long")));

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

        let mut b = Bindings::with_defaults();
        for e in [slow[0], slow2[0], fast[0], batch[0]] {
            assert!(b.dispatch(&mut h, &e));
        }
    }

    #[test]
    fn dial_actions_get_direction_and_hid_dial_counts_taps() {
        let path = "/tmp/extendosd-test-media";
        let mut h = Handler::new(file(path), file("/dev/null"));
        let mut b = Bindings::with_defaults();

        b.dispatch(&mut h, &Event::DialSpin { clockwise: true, steps: 2 }); // 2 taps: up
        b.dispatch(&mut h, &Event::DialSpin { clockwise: false, steps: 99 }); // capped at 5 taps: down
        b.dispatch(&mut h, &Event::DialFastSpin { clockwise: true, steps: 1 }); // 8 taps: up

        let bytes = std::fs::read(path).unwrap();
        let pairs: Vec<(u8, u8)> = bytes.chunks(2).map(|c| (c[0], c[1])).collect();
        let up = pairs.iter().filter(|p| p.0 == 1).count(); // VOLUME_UP = 1<<0
        let down = pairs.iter().filter(|p| p.0 == 2).count(); // VOLUME_DOWN = 1<<1

        assert_eq!((up, down), (2 + 8, 5));
    }

    #[test]
    fn button_and_dial_tables_are_separate() {
        let seen: Rc<RefCell<Vec<String>>> = Rc::default();
        let mut b = Bindings::empty();
        let s = seen.clone();

        b.bind_dial(DialTrigger::Spin, dial_fn(move |_, i| s.borrow_mut().push(format!("dial cw={}", i.clockwise))));

        let mut h = handler();

        assert!(!b.dispatch(&mut h, &Event::Click(Button::Preset1)));
        assert!(b.dispatch(&mut h, &Event::DialSpin { clockwise: false, steps: 1 }));
        assert!(!b.dispatch(&mut h, &Event::DialFastSpin { clockwise: false, steps: 1 }));
        assert_eq!(*seen.borrow(), vec!["dial cw=false".to_string()]);
    }
}
