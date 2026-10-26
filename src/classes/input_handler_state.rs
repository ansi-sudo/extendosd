use std::io::{self, Write};
use std::time::{Duration, Instant};
use crate::classes::hardware_button::{Button, HidAction};
use crate::classes::input_event::Event;

pub const EV_KEY: u16 = 1;
pub const EV_REL: u16 = 2;
pub const REL_HWHEEL: u16 = 6;

const LONG_PRESS: Duration = Duration::from_millis(500);
const REPEAT_EVERY: Duration = Duration::from_millis(100);

// Fast-spin detection (UNVERIFIED thresholds, tune with the dial on the device):
// a spin is "fast" if one event carries >= FAST_SPIN_STEPS detents, or the gap
// since the previous dial event is under FAST_SPIN_GAP.
const FAST_SPIN_STEPS: u32 = 2;
const FAST_SPIN_GAP: Duration = Duration::from_millis(60);

pub struct Pressed {
    pub button: Button,
    pub since: Instant,
    pub long_sent: bool,
    pub next_repeat: Instant,
}

pub struct Handler {
    media: Box<dyn Write>,    // /dev/hidg0
    keyboard: Box<dyn Write>, // /dev/hidg1
    pressed: Vec<Pressed>,
    last_spin: Option<Instant>,
}

impl Handler {
    pub fn new(media: impl Write + 'static, keyboard: impl Write + 'static) -> Handler {
        Handler { media: Box::new(media), keyboard: Box::new(keyboard), pressed: Vec::new(), last_spin: None }
    }

    /// Press and release a HID key/media bit on the host once.
    pub fn tap(&mut self, action: HidAction) -> io::Result<()> {
        self.send_hid(action, true)?;
        self.send_hid(action, false)
    }

    /// Send a press (down = true) or release (down = false) to the host.
    fn send_hid(&mut self, action: HidAction, down: bool) -> io::Result<()> {
        match action {
            HidAction::Media(bit) => self.media.write_all(&[if down { bit } else { 0 }]),
            HidAction::Key { modifier, usage } => {
                let (m, k) = if down { (modifier, usage) } else { (0, 0) };
                self.keyboard.write_all(&[m, 0, k, 0, 0, 0, 0, 0])
            }
        }
    }

    /// Dial event. `value` is +1 / -1 per click. Emits DialSpin or DialFastSpin;
    /// what they do is decided by the bindings, not here.
    pub fn on_rotary(&mut self, typ: u16, code: u16, value: i32, now: Instant) -> io::Result<Vec<Event>> {
        if typ != EV_REL || code != REL_HWHEEL || value == 0 {
            return Ok(Vec::new());
        }

        let clockwise = value > 0;
        let steps = value.unsigned_abs();
        let quick = self.last_spin.is_some_and(|t| now.duration_since(t) < FAST_SPIN_GAP);

        self.last_spin = Some(now);

        Ok(vec![if steps >= FAST_SPIN_STEPS || quick {
            Event::DialFastSpin { clockwise, steps }
        } else {
            Event::DialSpin { clockwise, steps }
        }])
    }

    /// Button event. value: 1 = pressed, 0 = released.
    pub fn on_buttons(&mut self, typ: u16, code: u16, value: i32, now: Instant) -> io::Result<Vec<Event>> {
        let mut events = Vec::new();

        if typ != EV_KEY {
            return Ok(events);
        }

        let Some(button) = Button::from_code(code) else { return Ok(events) };
        let known = self.pressed.iter().position(|p| p.button == button);

        match (value, known) {
            // Pressed
            (1, None) => {
                self.pressed.push(Pressed {
                    button,
                    since: now,
                    long_sent: false,
                    next_repeat: now + LONG_PRESS + REPEAT_EVERY,
                });
                events.push(Event::ButtonDown(button));
            }
            // Released
            (0, Some(i)) => {
                let p = self.pressed.remove(i);
                events.push(Event::ButtonUp { button, held_for: now - p.since });
                if !p.long_sent {
                    events.push(Event::Click(button));
                }
            }
            _ => {}
        }
        Ok(events)
    }

    /// call whenver the clock may have advanced
    pub fn tick(&mut self, now: Instant) -> Vec<Event> {
        let mut events = Vec::new();

        for p in self.pressed.iter_mut() {
            if !p.long_sent {
                if now >= p.since + LONG_PRESS {
                    p.long_sent = true;
                    p.next_repeat = now + REPEAT_EVERY;
                    events.push(Event::LongPress(p.button));
                }
            } else if now >= p.next_repeat {
                p.next_repeat = now + REPEAT_EVERY;
                events.push(Event::Held { button: p.button, held_for: now - p.since });
            }
        }
        events
    }

    /// how long poll() may sleep before tick() has work
    pub fn next_timeout(&self, now: Instant) -> Option<Duration> {
        self.pressed
            .iter()
            .map(|p| {
                let deadline = if p.long_sent { p.next_repeat } else { p.since + LONG_PRESS };
                deadline.saturating_duration_since(now)
            })
            .min()
    }
}
