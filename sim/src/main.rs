#[path = "../../src/classes/mod.rs"]
#[allow(dead_code)]
mod classes;

#[path = "../../src/handlers/mod.rs"]
mod handlers;

#[path = "../../src/ui/mod.rs"]
mod ui;

use std::io::{self, Write};
use std::time::Instant;

use minifb::{Key, KeyRepeat, MouseButton, MouseMode, ScaleMode, Window, WindowOptions};

use classes::hardware_button::{KEY_1, KEY_2, KEY_3, KEY_4, KEY_ENTER, KEY_ESC, KEY_M};
use classes::input_handler_state::{EV_KEY, EV_REL, REL_HWHEEL};
use classes::touch::{
    TouchState, ABS_MT_POSITION_X, ABS_MT_POSITION_Y, ABS_MT_SLOT, ABS_MT_TRACKING_ID, EV_ABS, EV_SYN, SYN_REPORT,
};
use classes::{Event, Handler};

const W: usize = 800;
const H: usize = 480;

struct HidLog(&'static str);


impl Write for HidLog {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        println!("[hid:{}] {:02x?}", self.0, buf);
        Ok(buf.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

const SLOTS: usize = 10;
const PIN_RADIUS: i32 = 50;

struct SimTouch {
    fingers: [Option<(i32, i32)>; SLOTS],
    sent: [Option<(i32, i32)>; SLOTS],
    next_id: i32,
    dragging: Option<usize>,
    right_was_down: bool,
}

impl SimTouch {
    fn new() -> Self {
        Self { fingers: [None; SLOTS], sent: [None; SLOTS], next_id: 0, dragging: None, right_was_down: false }
    }

    fn pin_near(&self, x: i32, y: i32) -> Option<usize> {
        (1..SLOTS).find(|&s| match self.fingers[s] {
            Some((px, py)) => (px - x).pow(2) + (py - y).pow(2) < PIN_RADIUS * PIN_RADIUS,
            None => false,
        })
    }

    fn update(&mut self, mouse: Option<(i32, i32)>, left: bool, right: bool) {
        if let Some((x, y)) = mouse {
            if right && !self.right_was_down {
                match self.pin_near(x, y) {
                    Some(s) => self.fingers[s] = None,
                    None => {
                        if let Some(s) = (1..SLOTS).find(|&s| self.fingers[s].is_none()) {
                            self.fingers[s] = Some((x, y));
                        }
                    }
                }
            }

            if left {
                let slot = self.dragging.unwrap_or_else(|| self.pin_near(x, y).unwrap_or(0));
                self.dragging = Some(slot);
                self.fingers[slot] = Some((x, y));
            }
        }

        if !left {
            if self.dragging == Some(0) {
                self.fingers[0] = None;
            }
            self.dragging = None;
        }
        self.right_was_down = right;
    }

    fn clear_pins(&mut self) {
        for s in 1..SLOTS {
            if self.dragging != Some(s) {
                self.fingers[s] = None;
            }
        }
    }

    fn events(&mut self) -> Vec<(u16, u16, i32)> {
        let mut evs = Vec::new();

        for s in 0..SLOTS {
            if self.fingers[s] == self.sent[s] {
                continue;
            }
            evs.push((EV_ABS, ABS_MT_SLOT, s as i32));
            match (self.sent[s], self.fingers[s]) {
                (_, None) => evs.push((EV_ABS, ABS_MT_TRACKING_ID, -1)),
                (prev, Some((x, y))) => {
                    if prev.is_none() {
                        evs.push((EV_ABS, ABS_MT_TRACKING_ID, self.next_id));
                        self.next_id += 1;
                    }
                    evs.push((EV_ABS, ABS_MT_POSITION_X, x));
                    evs.push((EV_ABS, ABS_MT_POSITION_Y, y));
                }
            }
            self.sent[s] = self.fingers[s];
        }

        if !evs.is_empty() {
            evs.push((EV_SYN, SYN_REPORT, 0));
        }
        evs
    }
}

fn mouse_to_buffer(window: &Window) -> Option<(i32, i32)> {
    let (mx, my) = window.get_mouse_pos(MouseMode::Discard)?;
    let (ww, wh) = window.get_size();
    let scale = (ww as f32 / W as f32).min(wh as f32 / H as f32);
    let ox = (ww as f32 - W as f32 * scale) / 2.0;
    let oy = (wh as f32 - H as f32 * scale) / 2.0;
    let x = ((mx - ox) / scale).round() as i32;
    let y = ((my - oy) / scale).round() as i32;

    (x >= 0 && y >= 0 && x < W as i32 && y < H as i32).then_some((x, y))
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let options = WindowOptions {
        resize: true,
        scale_mode: ScaleMode::AspectRatioStretch,
        ..WindowOptions::default()
    };
    let mut window = Window::new("ExtendOS sim", W, H, options)?;
    window.set_target_fps(60);

    let mut buf = vec![0u32; W * H];
    ui::draw_touches(&mut ui::Canvas::new(&mut buf, W, H), &[]);

    let mut sim_touch = SimTouch::new();
    let mut touch = TouchState::new((0, W as i32 - 1), (0, H as i32 - 1), false);

    let mut handler = Handler::new(HidLog("media"), HidLog("keyboard"));
    let mut bindings = handlers::build_bindings();

    let keymap = [
        (Key::Key1, KEY_1),
        (Key::Key2, KEY_2),
        (Key::Key3, KEY_3),
        (Key::Key4, KEY_4),
        (Key::Enter, KEY_ENTER),
        (Key::Backspace, KEY_ESC),
        (Key::Key5, KEY_M),
    ];

    let mut down = [false; 7];
    let mut scroll_acc = 0.0f32;

    println!("extendosd-sim: 1-4 presets, Enter dial press, Backspace under dial, 5 top right,");
    println!("               Left/Right arrows or scroll = dial (hold an arrow for fast spin)");
    println!("               touch: left mouse = finger (drag pins too), right click = pin/unpin a finger, C = clear pins");

    while window.is_open() {
        let now = Instant::now();
        let mut events: Vec<Event> = Vec::new();

        for (i, (key, code)) in keymap.iter().enumerate() {
            let is_down = window.is_key_down(*key);

            if is_down != down[i] {
                down[i] = is_down;
                events.extend(handler.on_buttons(EV_KEY, *code, is_down as i32, now)?);
            }
        }

        if window.is_key_pressed(Key::Right, KeyRepeat::Yes) {
            events.extend(handler.on_rotary(EV_REL, REL_HWHEEL, 1, now)?);
        }else if window.is_key_pressed(Key::Left, KeyRepeat::Yes) {
            events.extend(handler.on_rotary(EV_REL, REL_HWHEEL, -1, now)?);
        }

        if let Some((_, dy)) = window.get_scroll_wheel() {
            scroll_acc += dy;

            while scroll_acc >= 1.0 {
                scroll_acc -= 1.0;
                events.extend(handler.on_rotary(EV_REL, REL_HWHEEL, 1, now)?);
            }
            while scroll_acc <= -1.0 {
                scroll_acc += 1.0;
                events.extend(handler.on_rotary(EV_REL, REL_HWHEEL, -1, now)?);
            }
        }

        events.extend(handler.tick(now));

        if window.is_key_pressed(Key::C, KeyRepeat::No) {
            sim_touch.clear_pins();
        }
        sim_touch.update(
            mouse_to_buffer(&window),
            window.get_mouse_down(MouseButton::Left),
            window.get_mouse_down(MouseButton::Right),
        );

        let mut touch_changed = false;
        for (t, c, v) in sim_touch.events() {
            touch_changed |= touch.on_event(t, c, v);
        }
        if touch_changed {
            ui::draw_touches(&mut ui::Canvas::new(&mut buf, W, H), touch.contacts());
        }

        for event in &events {
            handlers::handle_hardware_event(&mut bindings, &mut handler, event);
            window.set_title(&format!("ExtendOS sim - {event:?}"));
        }

        window.update_with_buffer(&buf, W, H)?;
    }

    Ok(())
}
