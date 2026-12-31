use crate::font::{glyph, text_width};
use crate::{VIEW_H, VIEW_W};

#[derive(Debug, Clone)]
pub struct SpritePixels {
    pub w: usize,
    pub h: usize,
    /// Premultiplied-ready RGBA pixels (4 bytes per pixel).
    pub rgba: Vec<u8>,
    /// Solid white silhouette for hit flashes.
    pub flash_rgba: Vec<u8>,
}

#[inline]
pub fn unpack(c: u32) -> [u8; 4] {
    [((c >> 16) & 0xFF) as u8, ((c >> 8) & 0xFF) as u8, (c & 0xFF) as u8, 255]
}

#[inline]
pub fn lerp_u8(a: u8, b: u8, t: f32) -> u8 {
    (a as f32 + (b as f32 - a as f32) * t).clamp(0.0, 255.0) as u8
}

#[inline]
pub fn lerp_rgb(c0: u32, c1: u32, t: f32) -> [u8; 4] {
    let a = unpack(c0);
    let b = unpack(c1);
    [lerp_u8(a[0], b[0], t), lerp_u8(a[1], b[1], t), lerp_u8(a[2], b[2], t), 255]
}

/// Pure RGBA pixel framebuffer (`VIEW_W x VIEW_H`) with fixed-point integer raster ops.
pub struct FrameBuffer {
    pub pixels: Vec<u8>,
}

impl FrameBuffer {
    pub fn new() -> Self {
        Self { pixels: vec![0u8; VIEW_W * VIEW_H * 4] }
    }

    #[inline]
    pub fn put_px(&mut self, x: i32, y: i32, rgba: [u8; 4]) {
        if x < 0 || y < 0 || x >= VIEW_W as i32 || y >= VIEW_H as i32 {
            return;
        }
        let i = (y as usize * VIEW_W + x as usize) * 4;
        self.pixels[i..i + 4].copy_from_slice(&rgba);
    }

    #[inline]
    pub fn blend_px(&mut self, x: i32, y: i32, r: u8, g: u8, b: u8, alpha: f32) {
        if x < 0 || y < 0 || x >= VIEW_W as i32 || y >= VIEW_H as i32 || alpha <= 0.004 {
            return;
        }
        let a = (alpha.min(1.0) * 256.0) as u32;
        let inv = 256 - a;
        let i = (y as usize * VIEW_W + x as usize) * 4;
        self.pixels[i] = ((self.pixels[i] as u32 * inv + r as u32 * a) >> 8) as u8;
        self.pixels[i + 1] = ((self.pixels[i + 1] as u32 * inv + g as u32 * a) >> 8) as u8;
        self.pixels[i + 2] = ((self.pixels[i + 2] as u32 * inv + b as u32 * a) >> 8) as u8;
        self.pixels[i + 3] = 255;
    }

    #[inline]
    pub fn fill_rect(&mut self, x: i32, y: i32, w: i32, h: i32, color: u32) {
        if w <= 0 || h <= 0 {
            return;
        }
        let c = unpack(color);
        let x0 = x.max(0) as usize;
        let y0 = y.max(0) as usize;
        let x1 = (x + w).min(VIEW_W as i32).max(0) as usize;
        let y1 = (y + h).min(VIEW_H as i32).max(0) as usize;
        if x0 >= x1 || y0 >= y1 {
            return;
        }
        for yy in y0..y1 {
            let row = yy * VIEW_W;
            for xx in x0..x1 {
                let i = (row + xx) * 4;
                self.pixels[i..i + 4].copy_from_slice(&c);
            }
        }
    }

    #[inline]
    pub fn fill_rect_alpha(&mut self, x: i32, y: i32, w: i32, h: i32, color: u32, alpha: f32) {
        if w <= 0 || h <= 0 || alpha <= 0.004 {
            return;
        }
        if alpha >= 0.996 {
            self.fill_rect(x, y, w, h, color);
            return;
        }
        let c = unpack(color);
        let a = (alpha.min(1.0) * 256.0) as u32;
        let inv = 256 - a;
        let ra = c[0] as u32 * a;
        let ga = c[1] as u32 * a;
        let ba = c[2] as u32 * a;
        let x0 = x.max(0) as usize;
        let y0 = y.max(0) as usize;
        let x1 = (x + w).min(VIEW_W as i32).max(0) as usize;
        let y1 = (y + h).min(VIEW_H as i32).max(0) as usize;
        if x0 >= x1 || y0 >= y1 {
            return;
        }
        for yy in y0..y1 {
            let row = yy * VIEW_W;
            for xx in x0..x1 {
                let i = (row + xx) * 4;
                self.pixels[i] = ((self.pixels[i] as u32 * inv + ra) >> 8) as u8;
                self.pixels[i + 1] = ((self.pixels[i + 1] as u32 * inv + ga) >> 8) as u8;
                self.pixels[i + 2] = ((self.pixels[i + 2] as u32 * inv + ba) >> 8) as u8;
                self.pixels[i + 3] = 255;
            }
        }
    }

    pub fn fill_circle_alpha(&mut self, cx: i32, cy: i32, r: i32, color: u32, alpha: f32) {
        for dy in -r..=r {
            let half = ((r * r - dy * dy).max(0) as f32).sqrt().round() as i32;
            self.fill_rect_alpha(cx - half, cy + dy, half * 2 + 1, 1, color, alpha);
        }
    }

    pub fn draw_circle_ring_alpha(
        &mut self,
        cx: i32,
        cy: i32,
        r_outer: i32,
        r_inner: i32,
        color: u32,
        alpha: f32,
    ) {
        let ro2 = r_outer * r_outer;
        let ri2 = r_inner.max(0) * r_inner.max(0);
        let c = unpack(color);
        for dy in -r_outer..=r_outer {
            let dy2 = dy * dy;
            let py = cy + dy;
            let max_dx = ((ro2 - dy2).max(0) as f32).sqrt().round() as i32;
            for dx in -max_dx..=max_dx {
                let d2 = dx * dx + dy2;
                if d2 <= ro2 && d2 >= ri2 {
                    self.blend_px(cx + dx, py, c[0], c[1], c[2], alpha);
                }
            }
        }
    }

    pub fn fill_ellipse_alpha(&mut self, cx: i32, cy: i32, rx: f32, ry: f32, color: u32, alpha: f32) {
        let iry = ry.ceil() as i32;
        for dy in -iry..=iry {
            let frac = 1.0 - (dy as f32 * dy as f32) / (ry * ry).max(0.01);
            let half = (rx * frac.max(0.0).sqrt()).round() as i32;
            if half > 0 {
                self.fill_rect_alpha(cx - half, cy + dy, half * 2, 1, color, alpha);
            }
        }
    }

    pub fn draw_rect_border(&mut self, x: i32, y: i32, w: i32, h: i32, col: u32) {
        self.fill_rect(x, y, w, 1, col);
        self.fill_rect(x, y + h - 1, w, 1, col);
        self.fill_rect(x, y, 1, h, col);
        self.fill_rect(x + w - 1, y, 1, h, col);
    }

    pub fn draw_rect_border_alpha(&mut self, x: i32, y: i32, w: i32, h: i32, col: u32, alpha: f32) {
        self.fill_rect_alpha(x, y, w, 1, col, alpha);
        self.fill_rect_alpha(x, y + h - 1, w, 1, col, alpha);
        self.fill_rect_alpha(x, y, 1, h, col, alpha);
        self.fill_rect_alpha(x + w - 1, y, 1, h, col, alpha);
    }

    /// Fast integer Bresenham line rasterizer with alpha blending.
    pub fn draw_line_alpha(&mut self, x0: i32, y0: i32, x1: i32, y1: i32, color: u32, alpha: f32) {
        if alpha <= 0.004 {
            return;
        }
        let c = unpack(color);
        let mut cx = x0;
        let mut cy = y0;
        let dx = (x1 - x0).abs();
        let sx = if x0 < x1 { 1 } else { -1 };
        let dy = -(y1 - y0).abs();
        let sy = if y0 < y1 { 1 } else { -1 };
        let mut err = dx + dy;
        let opaque = alpha >= 0.996;
        loop {
            if opaque {
                self.put_px(cx, cy, c);
            } else {
                self.blend_px(cx, cy, c[0], c[1], c[2], alpha);
            }
            if cx == x1 && cy == y1 {
                break;
            }
            let e2 = 2 * err;
            if e2 >= dy {
                err += dy;
                cx += sx;
            }
            if e2 <= dx {
                err += dx;
                cy += sy;
            }
        }
    }

    /// Filled diamond marker useful for telegraphs, gems, and pickups.
    pub fn fill_diamond_alpha(&mut self, cx: i32, cy: i32, r: i32, color: u32, alpha: f32) {
        for dy in -r..=r {
            let half = r - dy.abs();
            self.fill_rect_alpha(cx - half, cy + dy, half * 2 + 1, 1, color, alpha);
        }
    }

    pub fn draw_bitmap_icon(&mut self, rows: &[&str], x: i32, y: i32, scale: i32, color: u32) {
        for (ry, row) in rows.iter().enumerate() {
            for (rx, ch) in row.chars().enumerate() {
                if ch != '.' && ch != ' ' {
                    self.fill_rect(x + rx as i32 * scale, y + ry as i32 * scale, scale, scale, color);
                }
            }
        }
    }

    pub fn draw_text(&mut self, text: &str, x: i32, y: i32, scale: i32, color: u32) {
        let mut cx = x;
        for ch in text.chars() {
            let rows = glyph(ch);
            for (ry, &bits) in rows.iter().enumerate() {
                for rx in 0..5 {
                    if (bits >> (4 - rx)) & 1 != 0 {
                        self.fill_rect(cx + rx * scale, y + ry as i32 * scale, scale, scale, color);
                    }
                }
            }
            cx += 6 * scale;
        }
    }

    pub fn draw_text_outlined(&mut self, text: &str, x: i32, y: i32, scale: i32, color: u32, outline: u32) {
        self.draw_text(text, x + 1, y, scale, outline);
        self.draw_text(text, x - 1, y, scale, outline);
        self.draw_text(text, x, y + 1, scale, outline);
        self.draw_text(text, x, y - 1, scale, outline);
        self.draw_text(text, x, y, scale, color);
    }

    pub fn draw_text_centered(&mut self, text: &str, cx: i32, y: i32, scale: i32, color: u32) {
        let w = text_width(text, scale as usize) as i32;
        self.draw_text(text, cx - w / 2, y, scale, color);
    }

    pub fn draw_text_centered_outlined(&mut self, text: &str, cx: i32, y: i32, scale: i32, color: u32, outline: u32) {
        let w = text_width(text, scale as usize) as i32;
        self.draw_text_outlined(text, cx - w / 2, y, scale, color, outline);
    }

    /// Zero-copy sprite blit directly from `SpritePixels` into `FrameBuffer`.
    pub fn blit_sprite(&mut self, spr: &SpritePixels, x: i32, y: i32, flip: bool, flash: bool, squash: i32, alpha: f32) {
        self.blit_sprite_tinted(spr, x, y, flip, flash, squash, alpha, 0, 0.0);
    }

    /// Zero-copy sprite blit with optional vertical squash and color tinting (for status/phase/damage feedback).
    #[allow(clippy::too_many_arguments)]
    pub fn blit_sprite_tinted(
        &mut self,
        spr: &SpritePixels,
        x: i32,
        y: i32,
        flip: bool,
        flash: bool,
        squash: i32,
        alpha: f32,
        tint_color: u32,
        tint_strength: f32,
    ) {
        if alpha <= 0.004 {
            return;
        }
        let sw = spr.w as i32;
        let sh = (spr.h as i32 - squash).clamp(1, spr.h as i32 * 2);
        let top = y + squash;
        let pixels = if flash { &spr.flash_rgba } else { &spr.rgba };
        let opaque = alpha >= 0.99;
        let has_tint = !flash && tint_strength > 0.01;
        let tc = unpack(tint_color);
        let ts_fp = (tint_strength.clamp(0.0, 1.0) * 256.0) as u32;
        let inv_ts = 256 - ts_fp;

        for sy in 0..sh {
            let py = top + sy;
            if py < 0 || py >= VIEW_H as i32 {
                continue;
            }
            let src_y = ((sy * spr.h as i32) / sh).clamp(0, spr.h as i32 - 1);
            let src_row = src_y as usize * spr.w;
            for sx in 0..sw {
                let px = x + sx;
                if px < 0 || px >= VIEW_W as i32 {
                    continue;
                }
                let src_x = if flip { sw - 1 - sx } else { sx };
                let idx = (src_row + src_x as usize) * 4;
                if pixels[idx + 3] == 0 {
                    continue;
                }
                let (r, g, b) = if has_tint {
                    (
                        ((pixels[idx] as u32 * inv_ts + tc[0] as u32 * ts_fp) >> 8) as u8,
                        ((pixels[idx + 1] as u32 * inv_ts + tc[1] as u32 * ts_fp) >> 8) as u8,
                        ((pixels[idx + 2] as u32 * inv_ts + tc[2] as u32 * ts_fp) >> 8) as u8,
                    )
                } else {
                    (pixels[idx], pixels[idx + 1], pixels[idx + 2])
                };
                if opaque {
                    let di = (py as usize * VIEW_W + px as usize) * 4;
                    self.pixels[di] = r;
                    self.pixels[di + 1] = g;
                    self.pixels[di + 2] = b;
                    self.pixels[di + 3] = 255;
                } else {
                    self.blend_px(px, py, r, g, b, alpha);
                }
            }
        }
    }
}

impl Default for FrameBuffer {
    fn default() -> Self {
        Self::new()
    }
}
