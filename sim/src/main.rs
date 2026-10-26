#[path = "../../src/classes/mod.rs"]
#[allow(dead_code)]
mod classes;

#[path = "../../src/handlers/mod.rs"]
mod handlers;

use std::io::{self, Write};
use std::time::Instant;

use minifb::{Key, KeyRepeat, ScaleMode, Window, WindowOptions};

use classes::hardware_button::{KEY_1, KEY_2, KEY_3, KEY_4, KEY_ENTER, KEY_ESC, KEY_M};
use classes::input_handler_state::{EV_KEY, EV_REL, REL_HWHEEL};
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

fn draw_test_pattern(buf: &mut [u32]) {
    let s = 100;

    for y in 0..H {
        for x in 0..W {
            let (r, g, b): (u32, u32, u32) = match (y < s, y >= H - s, x < s, x >= W - s) {
                (true, _, true, _) => (255, 255, 255),
                (true, _, _, true) => (255, 0, 0),
                (_, true, true, _) => (0, 255, 0),
                (_, true, _, true) => (0, 0, 255),
                _ => (20, 30, 90),
            };

            buf[y * W + x] = (r << 16) | (g << 8) | b;
        }
    }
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
    draw_test_pattern(&mut buf);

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

        for event in &events {
            handlers::handle_hardware_event(&mut bindings, &mut handler, event);
            window.set_title(&format!("ExtendOS sim - {event:?}"));
        }

        window.update_with_buffer(&buf, W, H)?;
    }

    Ok(())
}
