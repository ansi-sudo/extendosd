pub const EV_SYN: u16 = 0;
pub const EV_ABS: u16 = 3;

pub const SYN_REPORT: u16 = 0;
pub const SYN_DROPPED: u16 = 3;

pub const ABS_MT_SLOT: u16 = 0x2f;
pub const ABS_MT_POSITION_X: u16 = 0x35;
pub const ABS_MT_POSITION_Y: u16 = 0x36;
pub const ABS_MT_TRACKING_ID: u16 = 0x39;

const MAX_SLOTS: usize = 10;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Contact {
    pub slot: usize,
    pub id: i32,
    pub x: f32,
    pub y: f32,
}

#[derive(Debug, Clone, Copy, Default)]
struct Slot {
    id: Option<i32>,
    x: i32,
    y: i32,
}

pub struct TouchState {
    x_range: (i32, i32),
    y_range: (i32, i32),
    rotate: bool,
    slots: [Slot; MAX_SLOTS],
    current: usize,
    dropped: bool,
    contacts: Vec<Contact>,
}

impl TouchState {
    pub fn new(x_range: (i32, i32), y_range: (i32, i32), rotate: bool) -> Self {
        Self {
            x_range,
            y_range,
            rotate,
            slots: [Slot::default(); MAX_SLOTS],
            current: 0,
            dropped: false,
            contacts: Vec::new(),
        }
    }

    pub fn contacts(&self) -> &[Contact] {
        &self.contacts
    }

    pub fn on_event(&mut self, typ: u16, code: u16, value: i32) -> bool {
        match (typ, code) {
            (EV_SYN, SYN_REPORT) => return self.sync(),
            (EV_SYN, SYN_DROPPED) => self.dropped = true,
            _ if self.dropped => {}
            (EV_ABS, ABS_MT_SLOT) => self.current = (value.max(0) as usize).min(MAX_SLOTS - 1),
            (EV_ABS, ABS_MT_TRACKING_ID) => self.slots[self.current].id = (value >= 0).then_some(value),
            (EV_ABS, ABS_MT_POSITION_X) => self.slots[self.current].x = value,
            (EV_ABS, ABS_MT_POSITION_Y) => self.slots[self.current].y = value,
            _ => {}
        }

        false
    }

    fn sync(&mut self) -> bool {
        if self.dropped {
            self.dropped = false;
            self.slots = [Slot::default(); MAX_SLOTS];
        }

        let mut contacts = Vec::new();

        for (slot, s) in self.slots.iter().enumerate() {
            let Some(id) = s.id else { continue };
            let x = scale(s.x, self.x_range);
            let y = scale(s.y, self.y_range);
            let (x, y) = if self.rotate { (y, 1.0 - x) } else { (x, y) };

            contacts.push(Contact { slot, id, x, y });
        }

        if contacts == self.contacts {
            return false;
        }

        self.contacts = contacts;
        true
    }
}

fn scale(v: i32, (min, max): (i32, i32)) -> f32 {
    if max <= min {
        return 0.0;
    }

    ((v - min) as f32 / (max - min) as f32).clamp(0.0, 1.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn feed(t: &mut TouchState, evs: &[(u16, u16, i32)]) -> bool {
        evs.iter().fold(false, |changed, &(a, b, c)| t.on_event(a, b, c) | changed)
    }

    #[test]
    fn two_fingers() {
        let mut t = TouchState::new((0, 100), (0, 200), false);

        assert!(feed(&mut t, &[
            (EV_ABS, ABS_MT_SLOT, 0),
            (EV_ABS, ABS_MT_TRACKING_ID, 10),
            (EV_ABS, ABS_MT_POSITION_X, 50),
            (EV_ABS, ABS_MT_POSITION_Y, 100),
            (EV_ABS, ABS_MT_SLOT, 1),
            (EV_ABS, ABS_MT_TRACKING_ID, 11),
            (EV_ABS, ABS_MT_POSITION_X, 100),
            (EV_ABS, ABS_MT_POSITION_Y, 0),
            (EV_SYN, SYN_REPORT, 0),
        ]));
        assert_eq!(t.contacts().len(), 2);
        assert_eq!((t.contacts()[0].x, t.contacts()[0].y), (0.5, 0.5));
        assert_eq!((t.contacts()[1].slot, t.contacts()[1].id), (1, 11));

        assert!(feed(&mut t, &[(EV_ABS, ABS_MT_SLOT, 0), (EV_ABS, ABS_MT_TRACKING_ID, -1), (EV_SYN, SYN_REPORT, 0)]));
        assert_eq!(t.contacts().len(), 1);
        assert_eq!((t.contacts()[0].x, t.contacts()[0].y), (1.0, 0.0));

        assert!(!feed(&mut t, &[(EV_SYN, SYN_REPORT, 0)]));
    }

    #[test]
    fn rotated() {
        let mut t = TouchState::new((0, 100), (0, 100), true);

        feed(&mut t, &[
            (EV_ABS, ABS_MT_TRACKING_ID, 1),
            (EV_ABS, ABS_MT_POSITION_X, 25),
            (EV_ABS, ABS_MT_POSITION_Y, 75),
            (EV_SYN, SYN_REPORT, 0),
        ]);
        assert_eq!((t.contacts()[0].x, t.contacts()[0].y), (0.75, 0.75));
    }

    #[test]
    fn dropped_resets() {
        let mut t = TouchState::new((0, 10), (0, 10), false);

        feed(&mut t, &[(EV_ABS, ABS_MT_TRACKING_ID, 1), (EV_SYN, SYN_REPORT, 0)]);
        assert_eq!(t.contacts().len(), 1);

        feed(&mut t, &[(EV_SYN, SYN_DROPPED, 0), (EV_ABS, ABS_MT_POSITION_X, 3), (EV_SYN, SYN_REPORT, 0)]);
        assert!(t.contacts().is_empty());
    }
}
