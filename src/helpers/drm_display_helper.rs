use drm::buffer::{Buffer, DrmFourcc};
use drm::control::dumbbuffer::DumbBuffer;
use drm::control::{framebuffer, Device as ControlDevice};
use std::fs::OpenOptions;
use crate::helpers::drm_card::Card;

pub struct Display {
    card: Card,
    db: DumbBuffer,
    fb: framebuffer::Handle,
    panel_w: usize,
    panel_h: usize,
    rotate: bool,
}

impl Display {
    pub fn width(&self) -> usize {
        if self.rotate { self.panel_h } else { self.panel_w }
    }

    pub fn height(&self) -> usize {
        if self.rotate { self.panel_w } else { self.panel_h }
    }

    pub fn rotated(&self) -> bool {
        self.rotate
    }

    pub fn present(&mut self, frame: &[u32]) -> std::io::Result<()> {
        let (pw, ph, w) = (self.panel_w, self.panel_h, self.width());
        let pitch = self.db.pitch() as usize;
        let mut map = self.card.map_dumb_buffer(&mut self.db)?;
        let buf: &mut [u8] = map.as_mut();

        for y in 0..ph {
            let row = &mut buf[y * pitch..y * pitch + pw * 4];

            for (x, px) in row.chunks_exact_mut(4).enumerate() {
                let color = if self.rotate { frame[(pw - 1 - x) * w + y] } else { frame[y * pw + x] };

                px.copy_from_slice(&color.to_le_bytes());
            }
        }

        drop(map);

        let _ = self.card.dirty_framebuffer(self.fb, &[]);

        Ok(())
    }
}

/// initializes the DRM display device, creates a dumb buffer,
/// adds framebuffer
pub fn init_display(path: &str) -> Result<Display, Box<dyn std::error::Error>> {
    let card = Card::new(OpenOptions::new().read(true).write(true).open(path)?);

    let res = card.resource_handles()?;
    let conn = res
        .connectors()
        .iter()
        .filter_map(|h| card.get_connector(*h, true).ok())
        .find(|c| !c.modes().is_empty())
        .ok_or("no connector with modes")?;

    let mode = conn.modes()[0];
    let (w, h) = mode.size();

    println!("extendosd: {} -> {}x{}", path, w, h);

    let crtc = conn
        .current_encoder()
        .and_then(|e| card.get_encoder(e).ok())
        .and_then(|e| e.crtc())
        .or_else(|| res.crtcs().first().copied())
        .ok_or("no crtc")?;

    let db = card.create_dumb_buffer((w as u32, h as u32), DrmFourcc::Xrgb8888, 32)?;
    let fb = card.add_framebuffer(&db, 24, 32)?;

    card.set_crtc(crtc, Some(fb), (0, 0), &[conn.handle()], Some(mode))?;
    println!("extendosd: modeset ok");

    Ok(Display { card, db, fb, panel_w: w as usize, panel_h: h as usize, rotate: h > w })
}
