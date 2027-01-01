pub mod backdrop;
pub mod lighting;
pub mod ui;
pub mod world;

pub use crate::assets::themes;
use crate::atmosphere::Atmosphere;
use crate::constants::{VIEW_H, VIEW_W};
use crate::engine::RenderSnapshot;
use crate::rng::FastRng;
use crate::sprites::SpriteBank;
use crate::types::{GfxSettings, HudState, Mode, StageSummary};
pub use funtime_utilities::FrameBuffer;

use backdrop::BackdropCache;
use funtime_utilities::BloomBuffer;
use lighting::LightSpec;
use themes::THEMES;
pub use ui::{HitButton, UiAction};
use world::{SceneFxState, WorldCache};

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

    pub fn render(
        &mut self,
        s: &RenderSnapshot<'_>,
        hud: &HudState,
        gfx: &GfxSettings,
        summary: Option<&StageSummary>,
    ) {
        self.buttons.clear();
        let theme_idx = s.theme % THEMES.len();
        let theme = THEMES[theme_idx];
        let sky = self.atmosphere.update(s.time, theme_idx, gfx);
        self.fx.update(s, &sky, gfx, &mut self.rng);
        self.world_cache.ensure(s.level, &theme, theme_idx);

        let shake_x = if s.shake > 0.2 {
            ((self.rng.f32() - 0.5) * s.shake * 2.0).round() as i32
        } else {
            0
        };
        let shake_y = if s.shake > 0.2 {
            ((self.rng.f32() - 0.5) * s.shake).round() as i32
        } else {
            0
        };
        let cam_i = s.cam_x.round() as i32;
        let world_ox = -cam_i + shake_x;
        let world_oy = shake_y;

        // 1. Pre-cached sky, clouds, ridges, hills + dynamic scenery
        self.backdrop
            .draw_background(&mut self.fb, s, &theme, theme_idx, &sky, shake_y, gfx);
        backdrop::draw_scenery(&mut self.fb, s, &sky, gfx);

        // 2. World props & baked level tiles + tile ambient occlusion + snow cover
        backdrop::draw_decor(&mut self.fb, s, s.level, cam_i, &sky, world_ox, world_oy);
        self.world_cache
            .blit_tiles(&mut self.fb, cam_i, shake_x, world_oy);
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
            world::draw_shadow(
                &mut self.fb,
                e.x,
                e.y,
                e.w,
                e.h,
                e.dead,
                s.level,
                world_ox,
                world_oy,
                &sky,
                gfx,
            );
        }
        for p in std::iter::once(s.player).chain(s.extra_players.iter()) {
            if !p.dead && !p.eliminated {
                world::draw_shadow(
                    &mut self.fb,
                    p.x,
                    p.y,
                    p.w,
                    p.h,
                    false,
                    s.level,
                    world_ox,
                    world_oy,
                    &sky,
                    gfx,
                );
            }
        }
        for e in s.enemies {
            world::draw_enemy(
                &mut self.fb,
                &self.sprites,
                e,
                s.time,
                world_ox,
                world_oy,
                &mut self.rng,
            );
        }
        if let Some(boss) = s.boss {
            world::draw_enemy(
                &mut self.fb,
                &self.sprites,
                boss,
                s.time,
                world_ox,
                world_oy,
                &mut self.rng,
            );
        }
        world::draw_player(&mut self.fb, &self.sprites, &mut self.fx, s, world_ox, world_oy);
        self.fx.draw(&mut self.fb, world_ox, world_oy);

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
            world::draw_water_reflections(
                &mut self.fb,
                s.level,
                s.time,
                cam_i,
                world_ox,
                world_oy,
                gfx,
            );
        }
        if gfx.reflections && sky.wet > 0.08 {
            world::draw_wet_rain_sheen(
                &mut self.fb,
                s.level,
                s.time,
                &sky,
                cam_i,
                world_ox,
                world_oy,
            );
        }

        // 5. Dynamic lights, precipitation, GI bounce, emissive bloom & fused post-FX
        lighting::apply_lighting_and_weather(
            &mut self.fb,
            &mut self.lights_scratch,
            &mut self.bloom_scratch,
            s,
            &sky,
            cam_i,
            shake_y,
            gfx,
        );

        // 6. World floaters, stage banners, screen flash
        for f in s.floaters {
            let k = (f.life / 0.9).clamp(0.0, 1.0);
            let x = f.x.round() as i32 + world_ox;
            let y = (f.y - (1.0 - k) * 14.0).round() as i32 + world_oy;
            self.fb
                .draw_text_centered_outlined(&f.text, x, y, 1, f.color, 0xFF0E0B16);
        }
        if s.mode == Mode::Playing && s.intro_t < 2.1 && s.boss_intro <= 0.0 {
            ui::draw_stage_intro(&mut self.fb, s, &theme);
        }
        if s.boss_intro > 0.0 {
            ui::draw_warning(&mut self.fb, s.time, s.stage);
        }
        if s.stage_clear_t > 0.0 {
            ui::draw_stage_banner(&mut self.fb, s.stage_clear_t);
        }
        if s.flash > 0.0 {
            self.fb.fill_rect_alpha(
                0,
                0,
                VIEW_W as i32,
                VIEW_H as i32,
                0xFFFFFFFF,
                s.flash.min(1.0),
            );
        }

        // 7. HUD, Overlays, Graphics Menu
        ui::draw_hud(&mut self.fb, &mut self.buttons, s, hud);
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
                Mode::GameOver => ui::draw_gameover_overlay(&mut self.fb, &mut self.buttons, s, hud),
                Mode::Playing => {}
            }
        }
    }

    pub fn cycle_gfx_row(gfx: &mut GfxSettings, row: usize) {
        ui::cycle_gfx_row(gfx, row);
    }
}
