use crate::classes::touch::Contact;
use crate::ui::canvas::{rgb, Canvas};

const BACKGROUND: u32 = rgb(14, 18, 28);
const GRID: u32 = rgb(28, 34, 50);
const TEXT: u32 = rgb(200, 210, 230);
const LINK: u32 = rgb(90, 100, 130);
const RADIUS: i32 = 42;

const COLORS: [u32; 10] = [
    rgb(255, 82, 82),
    rgb(64, 196, 255),
    rgb(105, 240, 174),
    rgb(255, 215, 64),
    rgb(224, 64, 251),
    rgb(255, 145, 0),
    rgb(29, 233, 182),
    rgb(255, 64, 129),
    rgb(178, 255, 89),
    rgb(140, 158, 255),
];

pub fn draw_touches(c: &mut Canvas, contacts: &[Contact]) {
    c.clear(BACKGROUND);

    for x in (0..c.w as i32).step_by(80) {
        c.vline(x, GRID);
    }

    for y in (0..c.h as i32).step_by(80) {
        c.hline(y, GRID);
    }

    let (w, h) = ((c.w - 1) as f32, (c.h - 1) as f32);
    let points: Vec<(i32, i32, usize)> = contacts
        .iter()
        .map(|t| ((t.x * w).round() as i32, (t.y * h).round() as i32, t.slot))
        .collect();

    for &(x, y, slot) in &points {
        c.hline(y, COLORS[slot % COLORS.len()]);
        c.vline(x, COLORS[slot % COLORS.len()]);
    }

    if points.len() > 1 {
        for (i, a) in points.iter().enumerate() {
            for b in &points[i + 1..] {
                c.line(a.0, a.1, b.0, b.1, 3, LINK);
            }
        }

        let n = points.len() as i32;
        let cx = points.iter().map(|p| p.0).sum::<i32>() / n;
        let cy = points.iter().map(|p| p.1).sum::<i32>() / n;

        c.ring(cx, cy, 12, 8, TEXT);
    }

    for &(x, y, slot) in &points {
        let color = COLORS[slot % COLORS.len()];

        c.ring(x, y, RADIUS + 8, RADIUS + 3, color);
        c.circle(x, y, RADIUS, color);
        c.number(x - Canvas::number_width(slot + 1, 6) / 2, y - 15, slot + 1, 6, BACKGROUND);
    }

    c.number(16, 16, contacts.len(), 8, TEXT);
}
