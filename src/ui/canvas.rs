pub struct Canvas<'a> {
    pub buf: &'a mut [u32],
    pub w: usize,
    pub h: usize,
}

pub const fn rgb(r: u8, g: u8, b: u8) -> u32 {
    ((r as u32) << 16) | ((g as u32) << 8) | b as u32
}

const DIGITS: [u16; 10] = [
    0b111_101_101_101_111,
    0b010_110_010_010_111,
    0b111_001_111_100_111,
    0b111_001_111_001_111,
    0b101_101_111_001_001,
    0b111_100_111_001_111,
    0b111_100_111_101_111,
    0b111_001_010_010_010,
    0b111_101_111_101_111,
    0b111_101_111_001_111,
];

impl<'a> Canvas<'a> {
    pub fn new(buf: &'a mut [u32], w: usize, h: usize) -> Self {
        assert!(buf.len() >= w * h);

        Self { buf, w, h }
    }

    pub fn clear(&mut self, color: u32) {
        self.buf[..self.w * self.h].fill(color);
    }

    pub fn put(&mut self, x: i32, y: i32, color: u32) {
        if x >= 0 && y >= 0 && (x as usize) < self.w && (y as usize) < self.h {
            self.buf[y as usize * self.w + x as usize] = color;
        }
    }

    pub fn rect(&mut self, x: i32, y: i32, w: i32, h: i32, color: u32) {
        let x0 = x.clamp(0, self.w as i32) as usize;
        let x1 = (x + w).clamp(0, self.w as i32) as usize;
        let y0 = y.clamp(0, self.h as i32) as usize;
        let y1 = (y + h).clamp(0, self.h as i32) as usize;

        for row in y0..y1 {
            self.buf[row * self.w + x0..row * self.w + x1].fill(color);
        }
    }

    pub fn hline(&mut self, y: i32, color: u32) {
        self.rect(0, y, self.w as i32, 1, color);
    }

    pub fn vline(&mut self, x: i32, color: u32) {
        self.rect(x, 0, 1, self.h as i32, color);
    }

    pub fn circle(&mut self, cx: i32, cy: i32, r: i32, color: u32) {
        self.ring(cx, cy, r, 0, color);
    }

    pub fn ring(&mut self, cx: i32, cy: i32, outer: i32, inner: i32, color: u32) {
        for dy in -outer..=outer {
            for dx in -outer..=outer {
                let d = dx * dx + dy * dy;

                if d <= outer * outer && d >= inner * inner {
                    self.put(cx + dx, cy + dy, color);
                }
            }
        }
    }

    pub fn line(&mut self, x0: i32, y0: i32, x1: i32, y1: i32, width: i32, color: u32) {
        let steps = (x1 - x0).abs().max((y1 - y0).abs()).max(1);

        for i in 0..=steps {
            let x = x0 + (x1 - x0) * i / steps;
            let y = y0 + (y1 - y0) * i / steps;

            self.rect(x - width / 2, y - width / 2, width, width, color);
        }
    }

    pub fn number(&mut self, x: i32, y: i32, n: usize, scale: i32, color: u32) {
        for (i, ch) in n.to_string().bytes().enumerate() {
            let glyph = DIGITS[(ch - b'0') as usize];
            let gx = x + i as i32 * 4 * scale;

            for row in 0..5 {
                for col in 0..3 {
                    if glyph >> (14 - (row * 3 + col)) & 1 == 1 {
                        self.rect(gx + col * scale, y + row * scale, scale, scale, color);
                    }
                }
            }
        }
    }

    pub fn number_width(n: usize, scale: i32) -> i32 {
        (n.to_string().len() as i32 * 4 - 1) * scale
    }
}
