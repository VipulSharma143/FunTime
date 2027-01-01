use crate::atmosphere::Sky;
use crate::constants::*;
use crate::engine::RenderSnapshot;
use crate::level::{is_solid, LevelData, T_BLOCK, T_BRICK, T_EMPTY, T_GROUND, T_METAL, T_PLAT, T_SPIKE};
use crate::rng::{hash2, FastRng};
use crate::types::{EntityKind, GfxSettings, Mode};

use super::super::backdrop::for_each_vent_column;
use super::super::themes::{unpack, Theme};
use super::super::FrameBuffer;

/// Baked level tilemap + row RLE opaque spans to avoid scanning empty sky rows.
pub struct WorldCache {
    baked_stage: i32,
    baked_theme: usize,
    baked_cols: usize,
    baked_w: usize,
    baked_h: usize,
    baked_tiles: Vec<u8>,
    row_spans: Vec<Vec<(u16, u16)>>,
}

impl WorldCache {
    pub fn new() -> Self {
        Self {
            baked_stage: -1,
            baked_theme: 99,
            baked_cols: 0,
            baked_w: 0,
            baked_h: 0,
            baked_tiles: Vec::new(),
            row_spans: Vec::new(),
        }
    }

    pub fn ensure(&mut self, level: &LevelData, theme: &Theme, theme_idx: usize) {
        if self.baked_stage == level.stage && self.baked_theme == theme_idx && self.baked_cols == level.cols {
            return;
        }
        self.baked_stage = level.stage;
        self.baked_theme = theme_idx;
        self.baked_cols = level.cols;
        let w = level.cols * TILE as usize;
        let h = ROWS * TILE as usize;
        self.baked_w = w;
        self.baked_h = h;
        let mut tiles = vec![0u8; w * h * 4];

        #[inline]
        fn set_px(tiles: &mut [u8], w: usize, h: usize, px: i32, py: i32, rgba: [u8; 4]) {
            if px < 0 || py < 0 || px >= w as i32 || py >= h as i32 {
                return;
            }
            let i = (py as usize * w + px as usize) * 4;
            tiles[i..i + 4].copy_from_slice(&rgba);
        }
        fn rect(tiles: &mut [u8], w: usize, h: usize, x: i32, y: i32, rw: i32, rh: i32, col: u32) {
            let rgba = unpack(col);
            for yy in y..(y + rh) {
                for xx in x..(x + rw) {
                    set_px(tiles, w, h, xx, yy, rgba);
                }
            }
        }
        fn blend_rect(tiles: &mut [u8], w: usize, h: usize, x: i32, y: i32, rw: i32, rh: i32, r: u8, g: u8, b: u8, alpha: f32) {
            let a = (alpha.min(1.0) * 256.0) as u32;
            let inv = 256 - a;
            let ra = r as u32 * a;
            let ga = g as u32 * a;
            let ba = b as u32 * a;
            for yy in y..(y + rh) {
                if yy < 0 || yy >= h as i32 {
                    continue;
                }
                for xx in x..(x + rw) {
                    if xx < 0 || xx >= w as i32 {
                        continue;
                    }
                    let i = (yy as usize * w + xx as usize) * 4;
                    if tiles[i + 3] == 0 {
                        continue;
                    }
                    tiles[i] = ((tiles[i] as u32 * inv + ra) >> 8) as u8;
                    tiles[i + 1] = ((tiles[i + 1] as u32 * inv + ga) >> 8) as u8;
                    tiles[i + 2] = ((tiles[i + 2] as u32 * inv + ba) >> 8) as u8;
                }
            }
        }

        for col in 0..level.cols as i32 {
            let px = col * TILE;
            for row in 0..ROWS as i32 {
                let t = level.tile_at(col, row);
                if t == 0 {
                    continue;
                }
                let py = row * TILE;
                match t {
                    T_GROUND => {
                        let above = level.tile_at(col, row - 1);
                        let top = !is_solid(above);
                        rect(&mut tiles, w, h, px, py, TILE, TILE, theme.tile_body);
                        rect(&mut tiles, w, h, px, py + TILE - 5, TILE, 5, theme.tile_body_dark);
                        if hash2(col, row) > 0.4 {
                            let sx = (hash2(col, row + 3) * 12.0).floor() as i32;
                            let sy = 8 + (hash2(col + 5, row) * 4.0).floor() as i32;
                            rect(&mut tiles, w, h, px + sx, py + sy, 2, 2, theme.tile_speck);
                        }
                        if hash2(col + 17, row + 9) > 0.62 {
                            rect(&mut tiles, w, h, px + 10, py + 6, 3, 2, theme.tile_speck);
                        }
                        if top {
                            rect(&mut tiles, w, h, px, py, TILE, 5, theme.tile_top);
                            rect(&mut tiles, w, h, px, py, TILE, 2, theme.tile_top_hi);
                            let lip = hash2(col, 99);
                            if lip > 0.5 {
                                rect(&mut tiles, w, h, px + (lip * 10.0).floor() as i32, py + 5, 3, 1, theme.tile_top_hi);
                            }
                        } else {
                            blend_rect(&mut tiles, w, h, px, py, TILE, 2, 0, 0, 0, 0.16);
                        }
                    }
                    T_PLAT => {
                        rect(&mut tiles, w, h, px, py + 5, TILE, 3, theme.plat_dark);
                        rect(&mut tiles, w, h, px, py, TILE, 5, theme.plat);
                        rect(&mut tiles, w, h, px, py, TILE, 2, theme.plat_hi);
                        rect(&mut tiles, w, h, px + 3, py + 2, 2, 2, theme.plat_dark);
                        rect(&mut tiles, w, h, px + 11, py + 2, 2, 2, theme.plat_dark);
                        if level.tile_at(col - 1, row) != T_PLAT {
                            rect(&mut tiles, w, h, px, py - 1, 2, 3, theme.plat_dark);
                        }
                        if level.tile_at(col + 1, row) != T_PLAT {
                            rect(&mut tiles, w, h, px + TILE - 2, py - 1, 2, 3, theme.plat_dark);
                        }
                    }
                    T_SPIKE => {
                        rect(&mut tiles, w, h, px, py + TILE - 4, TILE, 4, 0xFF2A2F3E);
                        for i in 0..4 {
                            let sx = px + i * 4;
                            let sh = 8 + ((i + col) % 2) * 4;
                            rect(&mut tiles, w, h, sx + 1, py + TILE - 4 - sh, 2, sh, 0xFFC8D0E2);
                            rect(&mut tiles, w, h, sx + 2, py + TILE - 4 - sh + 2, 2, sh - 2, 0xFF6E7688);
                            rect(&mut tiles, w, h, sx + 1, py + TILE - 4 - sh, 1, 3, 0xFFFFFFFF);
                        }
                    }
                    T_METAL => {
                        rect(&mut tiles, w, h, px, py, TILE, TILE, 0xFF8A93A8);
                        rect(&mut tiles, w, h, px, py, TILE, 2, 0xFFCCD4E6);
                        rect(&mut tiles, w, h, px, py, 2, TILE, 0xFFCCD4E6);
                        rect(&mut tiles, w, h, px, py + TILE - 3, TILE, 3, 0xFF454C60);
                        rect(&mut tiles, w, h, px + TILE - 3, py, 3, TILE, 0xFF454C60);
                        rect(&mut tiles, w, h, px + 4, py + 4, 8, 8, 0xFF454C60);
                        rect(&mut tiles, w, h, px + 5, py + 5, 6, 1, 0xFFCCD4E6);
                        rect(&mut tiles, w, h, px + 5, py + 5, 1, 6, 0xFFCCD4E6);
                        rect(&mut tiles, w, h, px + 6, py + 10, 4, 2, theme.accent);
                    }
                    T_BRICK | T_BLOCK => {
                        let (base, hi, dark) = if t == T_BRICK {
                            (0xFFB5652F, 0xFFE0A05C, 0xFF6E3517)
                        } else {
                            (0xFF8A93A8, 0xFFCCD4E6, 0xFF454C60)
                        };
                        rect(&mut tiles, w, h, px, py, TILE, TILE, base);
                        rect(&mut tiles, w, h, px, py, TILE, 2, hi);
                        rect(&mut tiles, w, h, px, py, 2, TILE, hi);
                        rect(&mut tiles, w, h, px, py + TILE - 2, TILE, 2, dark);
                        rect(&mut tiles, w, h, px + TILE - 2, py, 2, TILE, dark);
                        rect(&mut tiles, w, h, px + 2, py + 7, 12, 1, dark);
                        rect(&mut tiles, w, h, px + 2, py + 12, 12, 1, dark);
                        rect(&mut tiles, w, h, px + if row % 2 == 0 { 7 } else { 4 }, py + 2, 1, 5, dark);
                        rect(&mut tiles, w, h, px + if row % 2 == 0 { 4 } else { 9 }, py + 8, 1, 4, dark);
                    }
                    _ => {}
                }

                if t != T_SPIKE {
                    let thick = if t == T_PLAT { 8 } else { TILE };
                    for k in 0..5 {
                        let gx = (hash2(col * 7 + k, row * 3) * (TILE - 3) as f32).floor() as i32;
                        let gy = (hash2(col + k * 11, row * 13) * (thick - 2) as f32).floor() as i32;
                        let a = 0.12 + hash2(k, col + row) * 0.18;
                        blend_rect(&mut tiles, w, h, px + gx, py + gy, if k != 0 { 1 } else { 3 }, if k != 0 { 1 } else { 2 }, 20, 12, 6, a);
                    }
                    if hash2(col + 31, row + 57) < 0.16 {
                        let mut cx = 3 + (hash2(col, row + 71) * 10.0).floor() as i32;
                        for cy in 1..(thick - 2) {
                            cx = (cx + (hash2(col * 5 + cy, row) * 3.0).floor() as i32 - 1).clamp(1, TILE - 2);
                            blend_rect(&mut tiles, w, h, px + cx, py + cy, 1, 1, 8, 5, 10, 0.55);
                            blend_rect(&mut tiles, w, h, px + cx + 1, py + cy, 1, 1, 255, 255, 255, 0.14);
                        }
                    }
                }
            }
        }

        // Precompute contiguous opaque horizontal spans per row for fast slice blitting
        let mut row_spans = Vec::with_capacity(h);
        for y in 0..h {
            let mut spans = Vec::new();
            let row_off = y * w;
            let mut x = 0;
            while x < w {
                if tiles[(row_off + x) * 4 + 3] == 0 {
                    x += 1;
                    continue;
                }
                let start = x;
                while x < w && tiles[(row_off + x) * 4 + 3] != 0 {
                    x += 1;
                }
                spans.push((start as u16, x as u16));
            }
            row_spans.push(spans);
        }

        self.baked_tiles = tiles;
        self.row_spans = row_spans;
    }

    pub fn blit_tiles(&self, fb: &mut FrameBuffer, cam_i: i32, shake_x: i32, world_oy: i32) {
        let max_y = self.baked_h.min(VIEW_H);
        let sx_base = cam_i - shake_x;
        let view_right = sx_base + VIEW_W as i32;

        for sy in 0..max_y {
            let src_y = sy as i32 - world_oy;
            if src_y < 0 || src_y >= self.baked_h as i32 {
                continue;
            }
            let src_row = src_y as usize * self.baked_w;
            let dst_row = sy * VIEW_W;
            for &(s0, s1) in &self.row_spans[src_y as usize] {
                let ss0 = s0 as i32;
                if ss0 >= view_right {
                    break;
                }
                let x0 = ss0.max(sx_base);
                let x1 = (s1 as i32).min(view_right);
                if x0 < x1 {
                    let dst_x = (x0 - sx_base) as usize;
                    let src_x = x0 as usize;
                    let len = (x1 - x0) as usize * 4;
                    let si = (src_row + src_x) * 4;
                    let di = (dst_row + dst_x) * 4;
                    fb.pixels[di..di + len].copy_from_slice(&self.baked_tiles[si..si + len]);
                }
            }
        }
    }
}

#[derive(Clone, Copy)]
struct Dust {
    x: f32,
    y: f32,
    vx: f32,
    vy: f32,
    life: f32,
}

#[derive(Clone, Copy)]
struct Puff {
    debris: bool,
    x: f32,
    y: f32,
    vx: f32,
    vy: f32,
    life: f32,
    color: u32,
}

pub struct SceneFxState {
    pub hero_air: bool,
    pub land_t: f32,
    dust: [Dust; 64],
    dust_next: usize,
    puffs: [Puff; 96],
    puff_next: usize,
    wrecked_ids: Vec<u32>,
    was_air: bool,
    step_t: f32,
    vent_t: f32,
    last_time: f32,
}

impl SceneFxState {
    pub fn new() -> Self {
        Self {
            hero_air: false,
            land_t: -10.0,
            dust: [Dust { x: 0.0, y: 0.0, vx: 0.0, vy: 0.0, life: 0.0 }; 64],
            dust_next: 0,
            puffs: [Puff { debris: false, x: 0.0, y: 0.0, vx: 0.0, vy: 0.0, life: 0.0, color: 0 }; 96],
            puff_next: 0,
            wrecked_ids: Vec::with_capacity(64),
            was_air: false,
            step_t: 0.0,
            vent_t: 0.0,
            last_time: 0.0,
        }
    }

    pub fn update(&mut self, s: &RenderSnapshot<'_>, sky: &Sky, gfx: &GfxSettings, rng: &mut FastRng) {
        let dt = (s.time - self.last_time).clamp(0.0, 0.05);
        self.last_time = s.time;

        for d in &mut self.dust {
            if d.life <= 0.0 {
                continue;
            }
            d.life -= dt;
            d.vy += 120.0 * dt;
            d.x += (d.vx + sky.wind * 0.15) * dt;
            d.y = (d.y + d.vy * dt).min(d.y + 2.0);
        }

        for q in &mut self.puffs {
            if q.life <= 0.0 {
                continue;
            }
            q.life -= dt;
            if q.debris {
                q.vy += 600.0 * dt;
                let ny = q.y + q.vy * dt;
                if q.vy > 0.0 && is_solid(s.level.tile_at((q.x / TILE_F).floor() as i32, (ny / TILE_F).floor() as i32)) {
                    q.vy *= -0.4;
                    q.vx *= 0.6;
                } else {
                    q.y = ny;
                }
                q.x += q.vx * dt;
            } else {
                q.x += (q.vx + sky.wind * 0.3) * dt;
                q.y += q.vy * dt;
            }
        }

        if s.mode != Mode::Playing {
            if s.intro_t < 0.05 {
                self.wrecked_ids.clear();
            }
            return;
        }

        if !s.player.dead {
            let feet = s.player.y + s.player.h;
            self.step_t -= dt;
            if s.player.on_ground && self.was_air {
                self.kick_dust(s.player.x + s.player.w / 2.0, feet, 8, gfx, rng);
            } else if s.player.on_ground && s.player.vx.abs() > 60.0 && self.step_t <= 0.0 {
                self.kick_dust(s.player.x + s.player.w / 2.0 - s.player.facing as f32 * 5.0, feet, 2, gfx, rng);
                self.step_t = 0.14;
            }
            self.was_air = !s.player.on_ground;
        }

        for e in s.enemies.iter().chain(s.boss.into_iter()) {
            if !e.dead || e.dead_t >= 0.9 || self.wrecked_ids.contains(&e.id) {
                continue;
            }
            self.wrecked_ids.push(e.id);
            if self.wrecked_ids.len() > 200 {
                self.wrecked_ids.drain(0..100);
            }
            let x = e.x + e.w / 2.0;
            let y = e.y + e.h / 2.0;
            let col = match e.kind {
                EntityKind::Enemy(k) => k.info().chunk_color,
                EntityKind::Boss(bk) => bk.core_color(),
            };
            let deb_n = ((if matches!(e.kind, EntityKind::Boss(_)) { 30.0 } else { 7.0 }) * gfx.particles).round() as usize;
            for _ in 0..deb_n {
                let vx = (rng.f32() - 0.5) * 170.0;
                let vy = -80.0 - rng.f32() * 150.0;
                let life = 0.8 + rng.f32() * 0.5;
                self.emit_puff(true, x, y, vx, vy, life, col);
            }
            let sm_n = (5.0 * gfx.particles).round() as usize;
            for _ in 0..sm_n {
                let px = x + (rng.f32() - 0.5) * 8.0;
                let vx = (rng.f32() - 0.5) * 12.0;
                let vy = -14.0 - rng.f32() * 14.0;
                let life = 0.7 + rng.f32() * 0.6;
                self.emit_puff(false, px, y, vx, vy, life, 0xFF4A4652);
            }
        }

        self.vent_t -= dt;
        if self.vent_t <= 0.0 {
            self.vent_t = 0.12 / gfx.particles.max(0.25);
            if s.time % 4.0 < 2.2 {
                let mut emit = |vx: i32| {
                    let px = vx as f32 + (rng.f32() - 0.5) * 5.0;
                    let vy = -30.0 - rng.f32() * 20.0;
                    self.emit_puff(false, px, GROUND_Y - 3.0, 0.0, vy, 0.9, 0xFFE8EEF8);
                };
                for_each_vent_column(s.level, s.cam_x, |vx| emit(vx));
            }
        }
    }

    fn kick_dust(&mut self, x: f32, y: f32, n: usize, gfx: &GfxSettings, rng: &mut FastRng) {
        let count = (n as f32 * gfx.particles).round() as usize;
        for _ in 0..count {
            let idx = self.dust_next % self.dust.len();
            self.dust_next += 1;
            self.dust[idx] = Dust {
                x: x + (rng.f32() - 0.5) * 8.0,
                y: y - 1.0,
                vx: (rng.f32() - 0.5) * 50.0,
                vy: -15.0 - rng.f32() * 30.0,
                life: 0.25 + rng.f32() * 0.25,
            };
        }
    }

    fn emit_puff(&mut self, debris: bool, x: f32, y: f32, vx: f32, vy: f32, life: f32, color: u32) {
        let idx = self.puff_next % self.puffs.len();
        self.puff_next += 1;
        self.puffs[idx] = Puff { debris, x, y, vx, vy, life, color };
    }

    pub fn draw(&self, fb: &mut FrameBuffer, ox: i32, oy: i32) {
        for q in &self.puffs {
            if q.life <= 0.0 {
                continue;
            }
            let size = if q.debris {
                2
            } else {
                2 + ((1.0 - q.life.min(1.0)) * 5.0).round() as i32
            };
            let alpha = if q.debris {
                (q.life * 3.0).min(1.0)
            } else {
                (q.life * 0.5).min(0.4)
            };
            fb.fill_rect_alpha(q.x.round() as i32 + ox - size / 2, q.y.round() as i32 + oy - size / 2, size, size, q.color, alpha);
        }
        for d in &self.dust {
            if d.life <= 0.0 {
                continue;
            }
            fb.fill_rect_alpha(d.x.round() as i32 + ox, d.y.round() as i32 + oy, 2, 2, 0xFFD9C7A8, (d.life * 2.0).min(0.7));
        }
    }
}

pub fn draw_tile_ao(fb: &mut FrameBuffer, level: &LevelData, cam_i: i32, ox: i32, oy: i32) {
    let c0 = (cam_i / TILE - 1).max(0);
    let c1 = ((cam_i + VIEW_W as i32) / TILE + 1).min(level.cols as i32 - 1);
    for col in c0..=c1 {
        let px = col * TILE + ox;
        for &r in &PLAT_ROWS {
            if level.tile_at(col, r) == T_PLAT {
                fb.fill_rect_alpha(px, r * TILE + 8 + oy, TILE, 3, 0xFF06040E, 0.24);
            }
        }
        for r in 1..(ROWS as i32 - 2) {
            let t = level.tile_at(col, r);
            if matches!(t, T_BLOCK | T_BRICK | T_METAL) && level.tile_at(col, r + 1) == T_EMPTY {
                fb.fill_rect_alpha(px, (r + 1) * TILE + oy, TILE, 4, 0xFF06040E, 0.28);
            }
            if t == T_EMPTY && is_solid(level.tile_at(col, r + 1)) && is_solid(level.tile_at(col - 1, r)) {
                fb.fill_rect_alpha(px, (r + 1) * TILE - 3 + oy, 3, 3, 0xFF06040E, 0.22);
            }
        }
    }
}

pub fn draw_snow_cover(fb: &mut FrameBuffer, level: &LevelData, sky: &Sky, cam_i: i32, ox: i32, oy: i32) {
    let c0 = (cam_i / TILE - 1).max(0);
    let c1 = ((cam_i + VIEW_W as i32) / TILE + 1).min(level.cols as i32 - 1);
    let a = (sky.cover * 0.85).min(0.9);
    for col in c0..=c1 {
        let t = level.tile_at(col, GROUND_ROW);
        if t == T_GROUND && !is_solid(level.tile_at(col, GROUND_ROW - 1)) {
            fb.fill_rect_alpha(col * TILE + ox, GROUND_ROW * TILE + oy, TILE, 2, 0xFFEBF7FF, a);
        }
        for &r in &PLAT_ROWS {
            if level.tile_at(col, r) == T_PLAT {
                fb.fill_rect_alpha(col * TILE + ox, r * TILE + oy, TILE, 2, 0xFFEBF7FF, a);
            }
        }
    }
}

/// Real-time rippled screen-space water reflections mirroring world, actors & lights above the water line.
pub fn draw_water_reflections(fb: &mut FrameBuffer, level: &LevelData, time: f32, cam_i: i32, ox: i32, oy: i32, gfx: &GfxSettings) {
    let c0 = (cam_i / TILE - 1).max(0);
    let c1 = ((cam_i + VIEW_W as i32) / TILE + 1).min(level.cols as i32 - 1);
    for col in c0..=c1 {
        if level.tile_at(col, GROUND_ROW) != 0 || level.tile_at(col, GROUND_ROW + 1) != 0 {
            continue;
        }
        let px_start = (col * TILE + ox).max(0);
        let px_end = (col * TILE + TILE + ox).min(VIEW_W as i32);
        if px_start >= px_end {
            continue;
        }
        let surf_y = GROUND_ROW * TILE + 6 + oy + ((col as f32 * 0.4 + time * 2.6).sin() * 1.1).round() as i32;

        if !gfx.reflections {
            for y in surf_y.max(0)..VIEW_H as i32 {
                let d = y - surf_y;
                fb.fill_rect_alpha(px_start, y, px_end - px_start, 1, 0xFF1A5A80, 0.58);
                if d < 2 {
                    fb.fill_rect_alpha(px_start, y, px_end - px_start, 1, 0xFF8EE8FF, 0.35);
                }
            }
            continue;
        }

        for y in surf_y.max(0)..VIEW_H as i32 {
            let d = y - surf_y;
            let src_y = (surf_y - 1 - d * 2).clamp(0, (VIEW_H as i32) - 1) as usize;
            let wave_dx = ((d as f32 * 0.65 + time * 4.8 + col as f32 * 1.1).sin() * 2.2).round() as i32;
            let ref_w = (150 - d * 3).clamp(48, 150) as u32;
            let base_w = 256 - ref_w;
            let caustic = d <= 1 || (((d as f32 * 0.9 - time * 5.2 + col as f32 * 0.8).sin()) > 0.90);

            let dst_row = y as usize * VIEW_W;
            let src_row = src_y * VIEW_W;
            for x in px_start..px_end {
                let sx = (x + wave_dx).clamp(0, VIEW_W as i32 - 1) as usize;
                let si = (src_row + sx) * 4;
                let di = (dst_row + x as usize) * 4;
                let sr = fb.pixels[si] as u32;
                let sg = fb.pixels[si + 1] as u32;
                let sb = fb.pixels[si + 2] as u32;

                let wr = ((sr * ref_w + 16 * base_w) >> 8).min(255);
                let wg = ((sg * ref_w + 68 * base_w) >> 8).min(255);
                let wb = ((sb * ref_w + 110 * base_w) >> 8).min(255);
                if caustic {
                    fb.pixels[di] = (wr + 42).min(255) as u8;
                    fb.pixels[di + 1] = (wg + 64).min(255) as u8;
                    fb.pixels[di + 2] = (wb + 76).min(255) as u8;
                } else {
                    fb.pixels[di] = wr as u8;
                    fb.pixels[di + 1] = wg as u8;
                    fb.pixels[di + 2] = wb as u8;
                }
                fb.pixels[di + 3] = 255;
            }
        }
    }
}

/// Subtle wet pavement reflections & raindrop splash glints along ground tops during rain.
pub fn draw_wet_rain_sheen(fb: &mut FrameBuffer, level: &LevelData, time: f32, sky: &Sky, cam_i: i32, ox: i32, oy: i32) {
    let sheen_a = (sky.wet * 0.24).min(0.24);
    let c0 = (cam_i / TILE - 1).max(0);
    let c1 = ((cam_i + VIEW_W as i32) / TILE + 1).min(level.cols as i32 - 1);
    let gy = GROUND_ROW * TILE + oy;
    for col in c0..=c1 {
        if level.tile_at(col, GROUND_ROW) != T_GROUND || is_solid(level.tile_at(col, GROUND_ROW - 1)) {
            continue;
        }
        let px = col * TILE + ox;
        fb.fill_rect_alpha(px, gy, TILE, 2, 0xFF7DD3FC, sheen_a);
        if ((col * 17 + (time * 9.0) as i32) % 19) == 0 {
            let rx = px + ((col * 7) % 12) + 2;
            fb.fill_rect_alpha(rx, gy - 1, 3, 1, 0xFFE0F2FE, (sky.wet * 0.65).min(0.65));
        }
    }
}
