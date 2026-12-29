use crate::atmosphere::Sky;
use crate::constants::{GROUND_ROW, GROUND_Y, PLAT_ROWS, TILE, TILE_F, VIEW_H, VIEW_H_F, VIEW_W, VIEW_W_F};
use crate::engine::RenderSnapshot;
use crate::level::{is_solid, LevelData, T_GROUND, T_PLAT};
use crate::rng::hash2;
use crate::types::GfxSettings;

use super::themes::{lerp_rgb, unpack, Theme, THEMES};
use super::FrameBuffer;

#[derive(Clone, Copy)]
struct Span {
    y: u16,
    x0: u16,
    x1: u16,
}

#[derive(Clone, Copy)]
struct RimPixel {
    x: u16,
    y: u16,
}

struct ParallaxStrip {
    strip_w: i32,
    color: u32,
    rim_color: u32,
    spans: Vec<Span>,
    rims: Vec<RimPixel>,
}

impl ParallaxStrip {
    fn from_mask(strip_w: i32, mask: &[bool], color: u32, rim_color: u32) -> Self {
        let sw = strip_w as usize;
        let mut spans = Vec::with_capacity(256);
        let mut rims = Vec::with_capacity(512);
        for y in 0..VIEW_H {
            let row = &mask[y * sw..(y + 1) * sw];
            let mut x = 0;
            while x < sw {
                if !row[x] {
                    x += 1;
                    continue;
                }
                let start = x;
                while x < sw && row[x] {
                    x += 1;
                }
                spans.push(Span {
                    y: y as u16,
                    x0: start as u16,
                    x1: x as u16,
                });
            }
            if y > 0 {
                let prev_row = &mask[(y - 1) * sw..y * sw];
                for xx in 0..sw {
                    if row[xx] && !prev_row[xx] {
                        rims.push(RimPixel { x: xx as u16, y: y as u16 });
                    }
                }
            }
        }
        Self {
            strip_w,
            color,
            rim_color,
            spans,
            rims,
        }
    }

    fn draw(&self, fb: &mut FrameBuffer, offset: f32) {
        let rgba = unpack(self.color);
        let rim = unpack(self.rim_color);
        let sw_f = self.strip_w as f32;
        let ox = -(((offset % sw_f + sw_f) % sw_f).round() as i32);
        let shift1 = ox;
        let shift2 = ox + self.strip_w;

        for &sp in &self.spans {
            let row = sp.y as usize * VIEW_W;
            let sx0 = sp.x0 as i32;
            let sx1 = sp.x1 as i32;

            for shift in [shift1, shift2] {
                let x0 = (sx0 + shift).max(0);
                let x1 = (sx1 + shift).min(VIEW_W as i32);
                if x0 < x1 {
                    let slice = &mut fb.pixels[(row + x0 as usize) * 4..(row + x1 as usize) * 4];
                    for px in slice.chunks_exact_mut(4) {
                        px.copy_from_slice(&rgba);
                    }
                }
            }
        }

        // Crisp 1px atmospheric crest highlight along ridge/hill tops
        for &rp in &self.rims {
            let row = rp.y as usize * VIEW_W;
            let rx = rp.x as i32;
            for shift in [shift1, shift2] {
                let px = rx + shift;
                if px >= 0 && px < VIEW_W as i32 {
                    let i = (row + px as usize) * 4;
                    fb.pixels[i..i + 4].copy_from_slice(&rim);
                }
            }
        }
    }
}

#[inline]
fn mix_u32_rgb(c0: u32, c1: u32, t: f32) -> u32 {
    let px = lerp_rgb(c0, c1, t);
    0xFF00_0000 | ((px[0] as u32) << 16) | ((px[1] as u32) << 8) | (px[2] as u32)
}

fn mark_rect_wrapped(mask: &mut [bool], strip_w: i32, x: i32, y: i32, w: i32, h: i32) {
    if w <= 0 || h <= 0 {
        return;
    }
    let sw = strip_w as usize;
    let y0 = y.max(0) as usize;
    let y1 = (y + h).min(VIEW_H as i32).max(0) as usize;
    for yy in y0..y1 {
        let row = yy * sw;
        for dx in 0..w {
            let xx = (x + dx).rem_euclid(strip_w) as usize;
            mask[row + xx] = true;
        }
    }
}

fn build_ridge_strip(base_y: i32, color: u32, rim_color: u32, height: f32, span: f32, seed: i32) -> ParallaxStrip {
    let count = ((VIEW_W_F + span) / span).ceil() as i32 + 1;
    let strip_w = count * span as i32;
    let mut mask = vec![false; strip_w as usize * VIEW_H];

    for i in 0..count {
        let x = i as f32 * span;
        let peak = height + hash2(i, seed) * height * 0.6;
        let w = span * 0.7;
        for st in 0..14 {
            let t0 = st as f32 / 14.0;
            let t1 = (st + 1) as f32 / 14.0;
            let tm = (t0 + t1) * 0.5;
            let row_w = ((w * (1.0 - tm) * 0.5).round() * 2.0).max(2.0) as i32;
            let y_top = (base_y as f32 - peak * t1).round() as i32;
            let y_bot = (base_y as f32 - peak * t0).round() as i32;
            let rx = (x + w * 0.5 - row_w as f32 * 0.5).round() as i32;
            mark_rect_wrapped(&mut mask, strip_w, rx, y_top, row_w, y_bot - y_top + 1);
        }
    }

    ParallaxStrip::from_mask(strip_w, &mask, color, rim_color)
}

fn build_hill_strip(color: u32, rim_color: u32, base_h: f32, span: f32, pass_idx: i32) -> ParallaxStrip {
    let count = ((VIEW_W_F + span) / span).ceil() as i32 + 1;
    let strip_w = count * span as i32;
    let mut mask = vec![false; strip_w as usize * VIEW_H];

    for i in 0..count {
        let x = i as f32 * span;
        let h = base_h + hash2(i + pass_idx * 13, 71) * 30.0 + if pass_idx == 0 { 12.0 } else { 0.0 };
        let w = span * if pass_idx == 0 { 1.15 } else { 0.92 };
        let base_y = 250.0f32;
        for st in 0..12 {
            let t0 = st as f32 / 12.0;
            let t1 = (st + 1) as f32 / 12.0;
            let tm = (t0 + t1) * 0.5;
            let row_w = ((w * (1.0 - tm * tm).max(0.0).sqrt() * 0.5).round() * 2.0).max(2.0) as i32;
            let y_top = (base_y - h * t1).round() as i32;
            let y_bot = (base_y - h * t0).round() as i32;
            let rx = (x + w * 0.5 - row_w as f32 * 0.5).round() as i32;
            mark_rect_wrapped(&mut mask, strip_w, rx, y_top, row_w, y_bot - y_top + 1);
        }
    }

    ParallaxStrip::from_mask(strip_w, &mask, color, rim_color)
}

/// Pre-baked static sky gradient rows & rim-lit RLE parallax ridge/hill strips for the active theme.
pub struct BackdropCache {
    cached_theme: Option<usize>,
    cached_tint: [u8; 3],
    sky_base_rows: Vec<[f32; 3]>,
    sky_frame: Vec<u8>,
    far1: Option<ParallaxStrip>,
    far2: Option<ParallaxStrip>,
    near1: Option<ParallaxStrip>,
    near2: Option<ParallaxStrip>,
}

impl BackdropCache {
    pub fn new() -> Self {
        Self {
            cached_theme: None,
            cached_tint: [0, 0, 0],
            sky_base_rows: vec![[0.0; 3]; VIEW_H],
            sky_frame: vec![0u8; VIEW_W * VIEW_H * 4],
            far1: None,
            far2: None,
            near1: None,
            near2: None,
        }
    }

    fn ensure_theme_and_sky(&mut self, theme: &Theme, theme_idx: usize, sky: &Sky) {
        let q_tint = [
            (sky.tint[0].clamp(0.0, 2.0) * 127.0).round() as u8,
            (sky.tint[1].clamp(0.0, 2.0) * 127.0).round() as u8,
            (sky.tint[2].clamp(0.0, 2.0) * 127.0).round() as u8,
        ];
        let theme_changed = self.cached_theme != Some(theme_idx);
        if theme_changed {
            for y in 0..VIEW_H {
                let fy = (y as f32 / VIEW_H_F).clamp(0.0, 1.0);
                let base = if fy < 0.55 {
                    lerp_rgb(theme.sky[0], theme.sky[1], fy / 0.55)
                } else {
                    lerp_rgb(theme.sky[1], theme.sky[2], (fy - 0.55) / 0.45)
                };
                let haze = if y > VIEW_H - 90 {
                    (1.0 - ((y - (VIEW_H - 90)) as f32 / 90.0) * 0.35).max(0.65)
                } else {
                    1.0
                };
                self.sky_base_rows[y] = [
                    base[0] as f32 * haze,
                    base[1] as f32 * haze,
                    base[2] as f32 * haze,
                ];
            }
            let rim_far = mix_u32_rgb(theme.far, theme.sun, 0.25);
            let rim_far2 = mix_u32_rgb(theme.far2, theme.sun_glow, 0.22);
            let rim_near = mix_u32_rgb(theme.near, theme.tile_top_hi, 0.26);
            let rim_near2 = mix_u32_rgb(theme.near2, theme.tile_top, 0.22);
            self.far1 = Some(build_ridge_strip(198, theme.far, rim_far, 74.0, 150.0, 31));
            self.far2 = Some(build_ridge_strip(212, theme.far2, rim_far2, 58.0, 112.0, 57));
            self.near1 = Some(build_hill_strip(theme.near, rim_near, 58.0, 190.0, 0));
            self.near2 = Some(build_hill_strip(theme.near2, rim_near2, 46.0, 190.0, 1));
        }

        if theme_changed || self.cached_tint != q_tint {
            self.cached_theme = Some(theme_idx);
            self.cached_tint = q_tint;
            let row_bytes = VIEW_W * 4;
            for y in 0..VIEW_H {
                let b = self.sky_base_rows[y];
                let px = [
                    (b[0] * sky.tint[0]).clamp(0.0, 255.0) as u8,
                    (b[1] * sky.tint[1]).clamp(0.0, 255.0) as u8,
                    (b[2] * sky.tint[2]).clamp(0.0, 255.0) as u8,
                    255,
                ];
                let dst_row = &mut self.sky_frame[y * row_bytes..(y + 1) * row_bytes];
                for chunk in dst_row.chunks_exact_mut(4) {
                    chunk.copy_from_slice(&px);
                }
            }
        }
    }

    pub fn draw_background(
        &mut self,
        fb: &mut FrameBuffer,
        s: &RenderSnapshot<'_>,
        theme: &Theme,
        theme_idx: usize,
        sky: &Sky,
        shake_y: i32,
        gfx: &GfxSettings,
    ) {
        self.ensure_theme_and_sky(theme, theme_idx, sky);

        let sky_off = (shake_y as f32 * 0.3).round() as i32;
        if sky_off == 0 {
            fb.pixels.copy_from_slice(&self.sky_frame);
        } else {
            let row_bytes = VIEW_W * 4;
            for y in 0..VIEW_H {
                let sy = (y as i32 - sky_off).clamp(0, VIEW_H as i32 - 1) as usize;
                fb.pixels[y * row_bytes..(y + 1) * row_bytes]
                    .copy_from_slice(&self.sky_frame[sy * row_bytes..(sy + 1) * row_bytes]);
            }
        }

        // Dynamic Sun / Moon orbital position + layered corona + volumetric rays
        let sx = (72.0 + sky.sun_x * (VIEW_W_F - 144.0)).round() as i32;
        let sy = (138.0 - sky.elev * 96.0).round() as i32 + sky_off;
        fb.fill_circle_alpha(sx, sy, 60, theme.sun_glow, 0.08);
        fb.fill_circle_alpha(sx, sy, 46, theme.sun_glow, 0.16);
        fb.fill_circle_alpha(sx, sy, 32, theme.sun_glow, 0.28);
        fb.fill_circle_alpha(sx, sy, 20, theme.sun, 1.0);
        fb.fill_circle_alpha(sx - 4, sy - 4, 8, 0xFFFFFFFF, 0.26);

        // Crepuscular rays radiating subtly when fog/bloom is active
        if gfx.fog || gfx.bloom {
            for ray_i in 0..5 {
                let rx = sx + (ray_i - 2) * 32;
                let rw = 14 + ray_i * 4;
                fb.fill_rect_alpha(rx - rw / 2, sy + 12, rw, 130, theme.sun_glow, 0.045);
            }
        }

        // Stars & subtle night aurora ribbon
        if theme.stars || sky.night > 0.35 {
            let aurora_col = if theme_idx == 1 { 0xFF9333EA } else { 0xFF2DD4BF };
            for i in 0..14 {
                let ax = (i * 42 - ((s.cam_x * 0.08) as i32 % 42)) - 12;
                let ay = 44 + ((s.time * 0.7 + i as f32 * 0.5).sin() * 10.0) as i32;
                fb.fill_rect_alpha(ax, ay, 36, 12, aurora_col, 0.08);
            }
            let span = VIEW_W_F * 1.6;
            let tw_phase = ((s.time * 2.5).floor() as i32) % 4;
            let star_scroll = (s.cam_x * 0.06) % span;
            for i in 0..84 {
                let mut px = hash2(i, 11) * span - star_scroll;
                if px < 0.0 {
                    px += span;
                }
                if px >= VIEW_W_F {
                    continue;
                }
                let py = (hash2(i, 23) * 155.0).floor() as i32;
                let tw = hash2(i, tw_phase);
                if tw < 0.22 {
                    continue;
                }
                let col = if tw > 0.8 { 0xFFFFFFFF } else { 0xFFB9C8FF };
                let w = if tw > 0.9 { 2 } else { 1 };
                fb.fill_rect_alpha(px as i32, py, w, 1, col, 0.5 + tw * 0.5);
            }
        }

        // Shaded 3-tone pixel clouds
        let cloud_span = 760.0;
        let cloud_scroll = ((s.cam_x * 0.16 + s.time * 3.0) % cloud_span + cloud_span) % cloud_span;
        for i in 0..7 {
            let base_cx = hash2(i, 3) * cloud_span;
            let cy = (24.0 + hash2(i, 7) * 78.0) as i32;
            let scale = 1 + (hash2(i, 5) * 2.0) as i32;
            let col = if i % 2 == 0 { theme.cloud } else { theme.cloud2 };
            for pass in 0..2 {
                let cx = (base_cx - cloud_scroll + pass as f32 * cloud_span - 30.0).round() as i32;
                if cx > -100 && cx < VIEW_W as i32 + 20 {
                    let u = 4 * scale;
                    fb.fill_rect_alpha(cx, cy + u, u * 10, u * 2, col, 0.92);
                    fb.fill_rect_alpha(cx + u * 2, cy, u * 5, u * 2, col, 0.92);
                    fb.fill_rect_alpha(cx + u, cy + u / 2, u * 8, u * 2, col, 0.92);
                    fb.fill_rect_alpha(cx + u * 2, cy, u * 4, (u / 2).max(1), 0xFFFFFFFF, 0.35);
                    fb.fill_rect_alpha(cx + u * 2, cy + u * 2, u * 7, u, theme.cloud2, 0.78);
                }
            }
        }

        // Pre-baked rim-lit mountain ridges with inter-layer atmospheric depth mist
        if let Some(ref f1) = self.far1 {
            f1.draw(fb, s.cam_x * 0.24);
        }
        if gfx.fog {
            fb.fill_rect_alpha(0, 125, VIEW_W as i32, 95, theme.cloud2, 0.14);
        }
        if let Some(ref f2) = self.far2 {
            f2.draw(fb, s.cam_x * 0.36 + 60.0);
        }
        if gfx.fog {
            fb.fill_rect_alpha(0, 145, VIEW_W as i32, 85, theme.cloud2, 0.12);
        }
        if let Some(ref n1) = self.near1 {
            n1.draw(fb, s.cam_x * 0.47);
        }
        if let Some(ref n2) = self.near2 {
            n2.draw(fb, s.cam_x * 0.55 + 46.0);
        }

        if gfx.fog && sky.fog > 0.05 {
            fb.fill_rect_alpha(0, 130, VIEW_W as i32, VIEW_H as i32 - 130, theme.cloud2, (sky.fog * 0.24).min(0.30));
        }
    }
}

#[inline]
fn wrap(v: f32, m: f32) -> f32 {
    ((v % m) + m) % m
}

pub fn draw_scenery(fb: &mut FrameBuffer, s: &RenderSnapshot<'_>, sky: &Sky, gfx: &GfxSettings) {
    let theme_idx = s.theme % 5;
    let city = theme_idx == 1;
    let gap = if city { 74.0 } else { 310.0 };
    let scroll = s.cam_x * 0.6;
    let first_i = (scroll / gap).floor() as i32 - 1;
    let body = THEMES[theme_idx].building;

    let mut i = first_i;
    while (i as f32) * gap - scroll < VIEW_W_F + gap {
        let k = (i * 7 + 3).abs();
        let w = if city { 34 + (k % 4) * 6 } else { 46 };
        let h = if city { 70 + (k % 6) * 18 } else { 30 };
        let bx = ((i as f32) * gap - scroll).round() as i32;
        let by = GROUND_Y as i32 - h;
        fb.fill_rect(bx, by, w, h, body);
        // Subtle sunlit rooftop lip & neon beacon on city skyscrapers
        fb.fill_rect_alpha(bx, by, w, 2, THEMES[theme_idx].accent, if city { 0.42 } else { 0.16 });
        if city {
            fb.fill_rect(bx + w / 2, by - 10, 1, 10, body);
            if ((s.time * 2.4 + i as f32) as i32 % 2) == 0 {
                fb.fill_rect(bx + w / 2 - 1, by - 12, 3, 2, 0xFFFF4FA3);
            }
        } else {
            for r in 0..8 {
                fb.fill_rect(bx - 4 + r * 3, by - r * 2, w + 8 - r * 6, 2, body);
            }
            fb.fill_rect(bx + 33, by - 20, 6, 16, body);
            for sm in 0..6 {
                let t = (s.time * 0.35 + sm as f32 / 6.0) % 1.0;
                let sz = 3 + (t * 7.0).round() as i32;
                let sx = (bx as f32 + 36.0 + t * sky.wind * 0.5 - sz as f32 / 2.0).round() as i32;
                let sy = (by as f32 - 22.0 - t * 34.0).round() as i32;
                fb.fill_rect_alpha(sx, sy, sz, sz, 0xFFB9BCCB, (1.0 - t) * 0.35);
            }
        }
        let mut row = 0;
        let mut y = by + 7;
        while y < by + h - 10 {
            let mut col = 0;
            let mut x = bx + 5;
            while x < bx + w - 7 {
                fb.fill_rect_alpha(x, y, 4, 5, 0xFFA0BEE6, 0.22);
                if sky.night >= 0.15 && ((k * 31 + row * 17 + col * 13) % 7 < 4) {
                    let flicker = (k + x + y) % 23 == 0 && (s.time * 7.0).floor() as i32 % 5 == 0;
                    let alpha = sky.night.min(0.62) * if flicker { 0.3 } else { 1.0 };
                    let col_lit = if (x + y + k) % 5 == 0 { 0xFF9FD8FF } else { 0xFFFFCF7A };
                    fb.fill_rect_alpha(x, y, 4, 5, col_lit, alpha);
                }
                x += 9;
                col += 1;
            }
            y += 11;
            row += 1;
        }
        i += 1;
    }

    if theme_idx == 0 || theme_idx == 3 {
        let tree_col = if theme_idx == 0 { 0xFF174A33 } else { 0xFF2C587A };
        let hi_col = if theme_idx == 0 { 0xFF2D7A4E } else { 0xFF5FA8D3 };
        for ti in 0..9 {
            let x = wrap((ti * 71 + (ti % 3) * 23) as f32 - s.cam_x * 0.7, VIEW_W_F + 60.0).round() as i32 - 30;
            let h = 34 + ((ti * 13) % 22);
            let sway = (s.time * 1.4 + ti as f32).sin() * (sky.wind / -40.0);
            fb.fill_rect(x - 1, 240 - 14, 3, 14, tree_col);
            for row in 0..5 {
                let w = 5 + row * 4;
                let off = (sway * (1.0 - row as f32 / 5.0)).round() as i32;
                let rh = ((h - 12) as f32 / 5.0) as i32 + 1;
                let ry = 240 - h + (row * (h - 12)) / 5;
                fb.fill_rect(x - w / 2 + off, ry, w, rh, tree_col);
                fb.fill_rect(x - w / 2 + off, ry, (w / 2).max(2), 1, hi_col);
            }
        }
    }

    const MOTES: [(u32, f32, f32); 5] = [
        (0xFFD8E86A, 1.0, 20.0),
        (0xFF7FDCFF, 0.3, -6.0),
        (0xFFFFE0A8, 3.0, 6.0),
        (0xFFFFFFFF, 0.3, 10.0),
        (0xFFFFB347, -0.2, -30.0),
    ];
    let (mcol, vx, vy) = MOTES[theme_idx];
    let count = (36.0 * gfx.particles).round() as i32;
    for mi in 0..count {
        let x = wrap(mi as f32 * 97.3 + s.time * sky.wind * vx - s.cam_x * 0.8, VIEW_W_F).round() as i32;
        let y = wrap(mi as f32 * 53.9 + s.time * vy * (1.0 + (mi % 3) as f32 * 0.4) + (s.time + mi as f32).sin() * 6.0, 240.0).round() as i32;
        fb.fill_rect_alpha(x, y, 2, if mi % 2 != 0 { 1 } else { 2 }, mcol, 0.65);
    }
}

#[inline]
pub fn for_each_lamp_column(level: &LevelData, cam_i: i32, mut f: impl FnMut(i32)) {
    let first = ((cam_i - 80) / TILE / 17).max(0);
    let mut k = first;
    while k * 17 * TILE < cam_i + VIEW_W as i32 + 80 {
        let col = k * 17 + 6;
        if col < level.cols as i32 && level.tile_at(col, GROUND_ROW) == T_GROUND && !is_solid(level.tile_at(col, GROUND_ROW - 1)) {
            f(col * TILE + 8);
        }
        k += 1;
    }
}

#[inline]
pub fn for_each_vent_column(level: &LevelData, cam_x: f32, mut f: impl FnMut(i32)) {
    let min_col = (((cam_x - 20.0) / TILE_F).floor() as i32).max(19);
    let offset = (min_col - 19).max(0);
    let k_start = (offset + 28) / 29;
    let mut col = 19 + k_start * 29;
    let max_x = cam_x + VIEW_W_F + 20.0;
    while col < level.cols as i32 {
        let x = col * TILE + 8;
        if (x as f32) >= max_x {
            break;
        }
        if (x as f32) > cam_x - 20.0 && level.tile_at(col, GROUND_ROW) == T_GROUND && level.tile_at(col, GROUND_ROW - 1) == 0 {
            f(x);
        }
        col += 29;
    }
}

pub fn draw_decor(fb: &mut FrameBuffer, s: &RenderSnapshot<'_>, level: &LevelData, cam_i: i32, sky: &Sky, ox: i32, oy: i32) {
    let gy = GROUND_Y as i32 + oy;

    // Steel truss support struts beneath suspended Contra platforms
    let c0 = ((cam_i / TILE) - 1).max(0);
    let c1 = ((cam_i + VIEW_W as i32) / TILE + 1).min(level.cols as i32 - 1);
    for col in c0..=c1 {
        if col % 4 == 0 {
            for &r in &PLAT_ROWS {
                if level.tile_at(col, r) == T_PLAT {
                    let top_y = r * TILE + 8 + oy;
                    let bot_y = if level.tile_at(col, GROUND_ROW) == T_GROUND { gy } else { VIEW_H as i32 + oy };
                    let h = (bot_y - top_y).max(0);
                    let px = col * TILE + 7 + ox;
                    fb.fill_rect_alpha(px, top_y, 2, h, 0xFF1F2438, 0.52);
                    fb.fill_rect_alpha(px + 1, top_y, 1, h, 0xFF64748B, 0.25);
                }
            }
        }
    }

    for_each_lamp_column(level, cam_i, |wx| {
        let x = wx + ox;
        fb.fill_rect(x - 1, gy - 46, 2, 46, 0xFF2A2F3E);
        fb.fill_rect(x - 3, gy - 2, 6, 2, 0xFF2A2F3E);
        fb.fill_rect(x - 1, gy - 46, 9, 2, 0xFF2A2F3E);
        fb.fill_rect(x + 4, gy - 44, 7, 2, 0xFF2A2F3E);
    });
    for_each_vent_column(level, s.cam_x, |wx| {
        let x = wx + ox;
        fb.fill_rect(x - 6, gy - 2, 12, 2, 0xFF1D212C);
        fb.fill_rect(x - 4, gy - 3, 2, 1, 0xFF1D212C);
        fb.fill_rect(x + 2, gy - 3, 2, 1, 0xFF1D212C);
    });
    if s.theme % 5 != 0 {
        return;
    }
    for col in c0..=c1 {
        if level.tile_at(col, GROUND_ROW) != T_GROUND || level.tile_at(col, GROUND_ROW - 1) != 0 {
            continue;
        }
        for i in 0..3 {
            let wx = col * TILE + 2 + i * 5 + ((col * 7 + i) % 3);
            let h = 3 + ((col * 13 + i * 5) % 4);
            let bend = ((s.time * 2.2 + wx as f32 * 0.05).sin() * 1.2 + sky.wind / 70.0).round() as i32;
            let half_h = (h + 1) / 2;
            fb.fill_rect(wx + ox, gy - half_h, 1, half_h, 0xFF5FBF45);
            fb.fill_rect(wx + ox + bend, gy - h, 1, h / 2 + 1, 0xFF5FBF45);
        }
    }
}

pub fn draw_lamp_glows(fb: &mut FrameBuffer, level: &LevelData, cam_i: i32, sky: &Sky, ox: i32, oy: i32) {
    if sky.night < 0.15 {
        return;
    }
    let alpha = (sky.night * 1.5).min(1.0);
    for_each_lamp_column(level, cam_i, |wx| {
        fb.fill_rect_alpha(wx + ox + 5, GROUND_Y as i32 + oy - 42, 5, 3, 0xFFFFD98A, alpha);
    });
}
