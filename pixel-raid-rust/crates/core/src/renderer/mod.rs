pub mod backdrop;
pub mod lighting;
pub mod themes;
pub mod ui;
pub mod world;

use crate::atmosphere::Atmosphere;
use crate::constants::{VIEW_H, VIEW_W};
use crate::engine::RenderSnapshot;
use crate::font::{glyph, text_width};
use crate::rng::FastRng;
use crate::sprites::{SpriteBank, SpritePixels};
use crate::types::{GfxSettings, HudState, Mode, StageSummary};

use backdrop::BackdropCache;
use lighting::{BloomBuffer, LightSpec};
use themes::{unpack, THEMES};
pub use ui::{HitButton, UiAction};
use world::{SceneFxState, WorldCache};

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
        let sw = spr.w as i32;
        let sh = (spr.h as i32 - squash).max(1);
        let top = y + squash;
        let pixels = if flash { &spr.flash_rgba } else { &spr.rgba };
        let opaque = alpha >= 0.99;

        for sy in 0..sh {
            let py = top + sy;
            if py < 0 || py >= VIEW_H as i32 {
                continue;
            }
            let src_y = (sy * spr.h as i32) / sh;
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
                if opaque {
                    let di = (py as usize * VIEW_W + px as usize) * 4;
                    self.pixels[di..di + 4].copy_from_slice(&pixels[idx..idx + 4]);
                } else {
                    self.blend_px(px, py, pixels[idx], pixels[idx + 1], pixels[idx + 2], alpha);
                }
            }
        }
    }
}

pub struct SoftwareRenderer {
    pub fb: FrameBuffer,
    pub sprites: SpriteBank,
    pub atmosphere: Atmosphere,
    pub backdrop: BackdropCache,
    pub world_cache: WorldCache,
    pub fx: SceneFxState,
    pub gfx_open: bool,
    pub gfx_cursor: usize,
    pub show_touch: bool,
    pub buttons: Vec<HitButton>,
    lights_scratch: Vec<LightSpec>,
    bloom_scratch: BloomBuffer,
    rng: FastRng,
}

impl SoftwareRenderer {
    pub fn new(show_touch: bool) -> Self {
        Self {
            fb: FrameBuffer::new(),
            sprites: SpriteBank::new(),
            atmosphere: Atmosphere::default(),
            backdrop: BackdropCache::new(),
            world_cache: WorldCache::new(),
            fx: SceneFxState::new(),
            gfx_open: false,
            gfx_cursor: 0,
            show_touch,
            buttons: Vec::with_capacity(32),
            lights_scratch: Vec::with_capacity(24),
            bloom_scratch: BloomBuffer::new(),
            rng: FastRng::new(0x5EED_1234_ABCD),
        }
    }

    #[inline]
    pub fn frame(&self) -> &[u8] {
        &self.fb.pixels
    }

    pub fn render(&mut self, s: &RenderSnapshot<'_>, hud: &HudState, gfx: &GfxSettings, summary: Option<&StageSummary>) {
        self.buttons.clear();
        let theme_idx = s.theme % THEMES.len();
        let theme = THEMES[theme_idx];
        let sky = self.atmosphere.update(s.time, theme_idx, gfx);
        self.fx.update(s, &sky, gfx, &mut self.rng);
        self.world_cache.ensure(s.level, &theme, theme_idx);

        let shake_x = if s.shake > 0.2 { ((self.rng.f32() - 0.5) * s.shake * 2.0).round() as i32 } else { 0 };
        let shake_y = if s.shake > 0.2 { ((self.rng.f32() - 0.5) * s.shake).round() as i32 } else { 0 };
        let cam_i = s.cam_x.round() as i32;
        let world_ox = -cam_i + shake_x;
        let world_oy = shake_y;

        // 1. Pre-cached sky, clouds, ridges, hills + dynamic scenery
        self.backdrop.draw_background(&mut self.fb, s, &theme, theme_idx, &sky, shake_y, gfx);
        backdrop::draw_scenery(&mut self.fb, s, &sky, gfx);

        // 2. World props & baked level tiles + tile ambient occlusion + snow cover
        backdrop::draw_decor(&mut self.fb, s, s.level, cam_i, &sky, world_ox, world_oy);
        self.world_cache.blit_tiles(&mut self.fb, cam_i, shake_x, world_oy);
        if gfx.ao {
            world::draw_tile_ao(&mut self.fb, s.level, cam_i, world_ox, world_oy);
        }
        if sky.cover > 0.05 {
            world::draw_snow_cover(&mut self.fb, s.level, &sky, cam_i, world_ox, world_oy);
        }

        // 3. Checkpoints, pickups, shadows, actors, FX
        world::draw_checkpoints(&mut self.fb, s, s.level, world_ox, world_oy);
        for k in s.pickups {
            world::draw_pickup(&mut self.fb, k, s.time, world_ox, world_oy);
        }
        for e in s.enemies {
            world::draw_shadow(&mut self.fb, e.x, e.y, e.w, e.h, e.dead, s.level, world_ox, world_oy, &sky, gfx);
        }
        if !s.player.dead {
            world::draw_shadow(&mut self.fb, s.player.x, s.player.y, s.player.w, s.player.h, false, s.level, world_ox, world_oy, &sky, gfx);
        }
        for e in s.enemies {
            world::draw_enemy(&mut self.fb, &self.sprites, e, s.time, world_ox, world_oy, &mut self.rng);
        }
        if let Some(boss) = s.boss {
            world::draw_enemy(&mut self.fb, &self.sprites, boss, s.time, world_ox, world_oy, &mut self.rng);
        }
        world::draw_player(&mut self.fb, &self.sprites, &mut self.fx, s, world_ox, world_oy);
        self.fx.draw(&mut self.fb, world_ox, world_oy);
        world::draw_lost(&mut self.fb, s, world_ox, world_oy);

        // 4. Emissive portal, lamp glows, bullets, simulation particles
        if let Some(portal) = s.portal {
            world::draw_portal(&mut self.fb, portal, s.time, world_ox, world_oy);
        }
        backdrop::draw_lamp_glows(&mut self.fb, s.level, cam_i, &sky, world_ox, world_oy);
        for b in s.bullets {
            world::draw_bullet(&mut self.fb, b, world_ox, world_oy);
        }
        world::draw_sim_particles(&mut self.fb, s, world_ox, world_oy);

        // 4b. Real-time mirrored water reflections & wet rain ground sheen
        if gfx.water {
            world::draw_water_reflections(&mut self.fb, s.level, s.time, cam_i, world_ox, world_oy, gfx);
        }
        if gfx.reflections && sky.wet > 0.08 {
            world::draw_wet_rain_sheen(&mut self.fb, s.level, s.time, &sky, cam_i, world_ox, world_oy);
        }

        // 5. Dynamic lights, precipitation, GI bounce, emissive bloom & fused post-FX
        lighting::apply_lighting_and_weather(&mut self.fb, &mut self.lights_scratch, &mut self.bloom_scratch, s, &sky, cam_i, shake_y, gfx);

        // 6. World floaters, stage banners, screen flash
        for f in s.floaters {
            let k = (f.life / 0.9).clamp(0.0, 1.0);
            let x = f.x.round() as i32 + world_ox;
            let y = (f.y - (1.0 - k) * 14.0).round() as i32 + world_oy;
            self.fb.draw_text_centered_outlined(&f.text, x, y, 1, f.color, 0xFF0E0B16);
        }
        if s.mode == Mode::Playing && s.intro_t < 2.1 && s.boss_intro <= 0.0 {
            ui::draw_stage_intro(&mut self.fb, s, &theme);
        }
        if s.boss_intro > 0.0 {
            ui::draw_warning(&mut self.fb, s.time);
        }
        if s.stage_clear_t > 0.0 {
            ui::draw_stage_banner(&mut self.fb, s.stage_clear_t);
        }
        if s.flash > 0.0 {
            self.fb.fill_rect_alpha(0, 0, VIEW_W as i32, VIEW_H as i32, 0xFFFFFFFF, s.flash.min(1.0));
        }

        // 7. HUD, Overlays, Graphics Menu & optional Touch controls
        ui::draw_hud(&mut self.fb, &mut self.buttons, hud);
        if self.gfx_open {
            ui::draw_gfx_menu(&mut self.fb, &mut self.buttons, self.gfx_cursor, gfx);
        } else {
            match hud.mode {
                Mode::Title => ui::draw_title_overlay(&mut self.fb, &mut self.buttons, hud),
                Mode::Paused => ui::draw_pause_overlay(&mut self.fb, &mut self.buttons, hud),
                Mode::Clear => {
                    if let Some(sum) = summary {
                        ui::draw_clear_overlay(&mut self.fb, &mut self.buttons, sum);
                    }
                }
                Mode::GameOver => ui::draw_gameover_overlay(&mut self.fb, &mut self.buttons, hud),
                Mode::Playing => {}
            }
        }
    }

    pub fn cycle_gfx_row(gfx: &mut GfxSettings, row: usize) {
        ui::cycle_gfx_row(gfx, row);
    }
}
