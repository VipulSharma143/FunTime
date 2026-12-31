use crate::assets::sprites::SpaceSpriteId;
use crate::assets::*;
use crate::config::*;
use crate::types::*;
use funtime_common::{icon_glyph, HitButton, Mode, UiAction, VIPER_SHIP_ICON};
use funtime_utilities::{FrameBuffer, VIEW_H, VIEW_H_F, VIEW_W};

use super::game::AstroViperCartridge;

fn enemy_sprite(e: &SpaceEnemy) -> SpaceSpriteId {
    let f = ((e.t * 10.0) as usize) & 1;
    match e.kind {
        SpaceEnemyKind::XenoScout => if f == 0 { SpaceSpriteId::XenoScoutA } else { SpaceSpriteId::XenoScoutB },
        SpaceEnemyKind::VoidWeaver => {
            if matches!(e.anim_state, SpaceAnimState::Special | SpaceAnimState::Attack) {
                SpaceSpriteId::VoidWeaverBlink
            } else {
                SpaceSpriteId::VoidWeaverIdle
            }
        }
        SpaceEnemyKind::NebulaJelly => if (e.t * 6.0) as usize & 1 == 0 { SpaceSpriteId::NebulaJellyA } else { SpaceSpriteId::NebulaJellyB },
        SpaceEnemyKind::StarLeech => {
            if matches!(e.anim_state, SpaceAnimState::Attack | SpaceAnimState::Windup) {
                SpaceSpriteId::StarLeechLunge
            } else {
                SpaceSpriteId::StarLeechSwim
            }
        }
        SpaceEnemyKind::GorgonEye => {
            if matches!(e.anim_state, SpaceAnimState::Windup | SpaceAnimState::Attack) {
                SpaceSpriteId::GorgonEyeCharge
            } else {
                SpaceSpriteId::GorgonEyeIdle
            }
        }
        SpaceEnemyKind::BlightPod => if (e.t * 5.0) as usize & 1 == 0 { SpaceSpriteId::BlightPodA } else { SpaceSpriteId::BlightPodB },
        SpaceEnemyKind::BioMite => if (e.t * 16.0) as usize & 1 == 0 { SpaceSpriteId::BioMiteA } else { SpaceSpriteId::BioMiteB },
        SpaceEnemyKind::CorsairAce => {
            if e.anim_state == SpaceAnimState::Special || e.vx.abs() > 45.0 {
                SpaceSpriteId::CorsairAceBank
            } else {
                SpaceSpriteId::CorsairAceCenter
            }
        }
        SpaceEnemyKind::AegisDrone => {
            if e.shielded {
                SpaceSpriteId::AegisDroneShield
            } else {
                SpaceSpriteId::AegisDroneOpen
            }
        }
        SpaceEnemyKind::RailTurret => {
            if matches!(e.anim_state, SpaceAnimState::Windup | SpaceAnimState::Attack) {
                SpaceSpriteId::RailTurretAim
            } else {
                SpaceSpriteId::RailTurretIdle
            }
        }
    }
}

impl AstroViperCartridge {
    pub(super) fn render_scene(&mut self, fb: &mut FrameBuffer, buttons: &mut Vec<HitButton>) {
        let sx_off = if self.shake > 0.2 {
            ((self.rng.f32() - 0.5) * self.shake * 2.0).round() as i32
        } else {
            0
        };
        let sy_off = if self.shake > 0.2 {
            ((self.rng.f32() - 0.5) * self.shake).round() as i32
        } else {
            0
        };

        fb.fill_rect(0, 0, VIEW_W as i32, VIEW_H as i32, BG_SPACE);

        let neb_drift = (self.time * 6.0) % VIEW_H_F;
        fb.fill_circle_alpha(110, (70.0 + neb_drift * 0.3) as i32, 72, NEBULA_PURPLE, 0.22);
        fb.fill_circle_alpha(360, (130.0 + neb_drift * 0.2) as i32, 86, NEBULA_CYAN, 0.18);
        fb.fill_circle_alpha(396, 62, 22, PLANET_BASE, 0.65);
        fb.fill_circle_alpha(392, 58, 17, PLANET_GLOW, 0.22);
        fb.fill_rect_alpha(364, 62, 64, 2, PLANET_RING, 0.42);

        for st in &self.stars {
            fb.fill_rect(
                st.x as i32,
                st.y as i32,
                if st.speed > 70.0 { 2 } else { 1 },
                2,
                st.color,
            );
        }

        // Render Pickups (clear beacon + blink warning + 3s expiration bar)
        for p in &self.pickups {
            let bob = ((self.time * 6.0 + p.t * 4.0).sin() * 2.0).round() as i32;
            let px = p.x.round() as i32 + sx_off;
            let py = p.y.round() as i32 + bob + sy_off;
            let col = p.kind.color();
            let blink_hide = p.life < 0.9 && ((p.t * 16.0) as i32 & 1 == 0);
            fb.fill_circle_alpha(px, py, 8, col, if blink_hide { 0.14 } else { 0.34 });
            if !blink_hide {
                fb.fill_rect(px - 5, py - 5, 10, 10, 0xFF0B0816);
                fb.draw_rect_border(px - 5, py - 5, 10, 10, col);
                fb.draw_bitmap_icon(icon_glyph(p.kind.icon()), px - 2, py - 2, 1, col);
            }
            let frac = (p.life / p.max_life.max(0.01)).clamp(0.0, 1.0);
            let bw = (10.0 * frac).round().max(1.0) as i32;
            fb.fill_rect(px - 5, py + 7, 10, 2, 0xFF0B0816);
            fb.fill_rect(px - 5, py + 7, bw, 1, col);
        }

        // Render Enemies + Telegraphs + Death animations
        for e in &self.enemies {
            let spr = self.sprites.get(enemy_sprite(e));
            let sw = spr.w as i32;
            let sh = spr.h as i32;
            let x = e.x.round() as i32 - sw / 2 + sx_off;
            let y = e.y.round() as i32 - sh / 2 + sy_off;
            let ex = e.x.round() as i32 + sx_off;
            let ey = e.y.round() as i32 + sy_off;

            if e.dead {
                if e.dead_t < 0.38 {
                    let k = (e.dead_t / 0.38).clamp(0.0, 1.0);
                    let squash = (k * sh as f32 * 0.72).round() as i32;
                    let col = e.kind.spec().color;
                    fb.blit_sprite_tinted(spr, x, y, false, e.dead_t < 0.08, squash, 1.0 - k, col, 0.6);
                }
                continue;
            }

            if e.telegraph_active {
                let tx = e.telegraph_x.round() as i32 + sx_off;
                let ty = e.telegraph_y.round() as i32 + sy_off;
                let line_col = if e.kind == SpaceEnemyKind::RailTurret { 0xFFFFB347 } else { 0xFFFF3B5C };
                fb.draw_line_alpha(ex, ey + 4, tx, ty, line_col, 0.65);
            }

            if e.kind == SpaceEnemyKind::NebulaJelly {
                // Procedural swaying cosmic tendrils
                for ti in -1..=1i32 {
                    let sway = ((self.time * 5.0 + ti as f32 * 1.3 + e.x * 0.05).sin() * 3.0).round() as i32;
                    fb.draw_line_alpha(ex + ti * 3, ey + 6, ex + ti * 4 + sway, ey + 14, 0xFF38BDF8, 0.85);
                }
            }

            if e.kind == SpaceEnemyKind::CorsairAce && e.anim_state == SpaceAnimState::Special {
                let gx = x - (e.vx * 0.03).round() as i32;
                fb.blit_sprite_tinted(spr, gx, y, e.vx < 0.0, false, 0, 0.4, 0xFFFF4FA3, 0.6);
            }

            let flip = e.kind == SpaceEnemyKind::CorsairAce && e.vx < -10.0;
            let (tint, tint_amt) = if e.anim_state == SpaceAnimState::Windup {
                (0xFFFFE45C, 0.30)
            } else {
                (0, 0.0)
            };
            fb.blit_sprite_tinted(spr, x, y, flip, e.hit_flash > 0.0, 0, 1.0, tint, tint_amt);

            if e.shielded {
                fb.fill_rect_alpha(ex - 9, ey + 7, 18, 2, 0xFF4DE2FF, 0.90);
                fb.draw_circle_ring_alpha(ex, ey, 11, 10, 0xFF4DE2FF, 0.45);
            }

            if e.max_hp > 1 && e.hp < e.max_hp {
                let bw = 14i32;
                let bx = ex - bw / 2;
                let by = y - 4;
                fb.fill_rect(bx, by, bw, 2, 0xFF0B0816);
                let fill = ((bw * e.hp) / e.max_hp).max(1);
                fb.fill_rect(bx, by, fill, 2, 0xFFFF4D6A);
            }
        }

        // Render Active Space Boss
        if let Some(b) = &self.boss {
            if !b.dead {
                let spr_id = match b.kind {
                    SpaceBossKind::Dreadnought => SpaceSpriteId::BossDreadnought,
                    SpaceBossKind::LeviathanHydra => SpaceSpriteId::BossLeviathan,
                    SpaceBossKind::AstralOvermind => SpaceSpriteId::BossOvermind,
                    SpaceBossKind::ValkyriePrime => {
                        if b.state == SpaceBossState::AttackA {
                            SpaceSpriteId::BossValkyrieDash
                        } else {
                            SpaceSpriteId::BossValkyrie
                        }
                    }
                };
                let spr = self.sprites.get(spr_id);
                let bx = b.x.round() as i32 + sx_off;
                let by = b.y.round() as i32 + sy_off;
                let bcx = bx + b.w as i32 / 2;
                let bcy = by + b.h as i32 / 2;

                if b.state != SpaceBossState::Dying {
                    if b.telegraph_active {
                        let tx = b.telegraph_x.round() as i32 + sx_off;
                        let ty = b.telegraph_y.round() as i32 + sy_off;
                        match b.kind {
                            SpaceBossKind::Dreadnought => {
                                fb.fill_rect_alpha(tx - 16, bcy, 32, VIEW_H as i32 - bcy, 0xFF4DE2FF, 0.22);
                                fb.draw_line_alpha(bcx, bcy, tx, ty, 0xFFFF3B5C, 0.8);
                            }
                            SpaceBossKind::LeviathanHydra => {
                                fb.fill_rect_alpha(tx - 24, bcy, 48, VIEW_H as i32 - bcy, 0xFFF43F5E, 0.24);
                            }
                            SpaceBossKind::AstralOvermind => {
                                for off in [-80, 0, 80] {
                                    let lx = (tx + off).clamp(24, VIEW_W as i32 - 24);
                                    fb.fill_rect_alpha(lx - 4, 24, 8, VIEW_H as i32 - 24, 0xFF22D3EE, 0.28);
                                }
                            }
                            SpaceBossKind::ValkyriePrime => {
                                fb.draw_line_alpha(bcx, bcy, tx, ty, 0xFFFF4FA3, 0.78);
                                fb.fill_diamond_alpha(tx, ty, 5, 0xFFFF4FA3, 0.7);
                            }
                        }
                    }

                    if b.kind == SpaceBossKind::LeviathanHydra {
                        for ti in 0..6 {
                            let side = if ti < 3 { -1.0 } else { 1.0 };
                            let rx = bcx as f32 + side * (16.0 + (ti % 3) as f32 * 7.0);
                            let ry = by as f32 + b.h - 4.0;
                            let wave = (self.time * 5.0 + ti as f32 * 1.1).sin();
                            let mx = rx + side * 6.0 + wave * 5.0;
                            let my = ry + 11.0;
                            let tx = mx + (self.time * 7.0 + ti as f32).cos() * 6.0;
                            let ty = my + 10.0;
                            fb.draw_line_alpha(rx.round() as i32, ry.round() as i32, mx.round() as i32, my.round() as i32, 0xFF881337, 0.9);
                            fb.draw_line_alpha(mx.round() as i32, my.round() as i32, tx.round() as i32, ty.round() as i32, 0xFF84CC16, 0.9);
                        }
                    }
                    if b.kind == SpaceBossKind::AstralOvermind {
                        for ci in 0..4 {
                            let a = self.time * 2.5 + ci as f32 * std::f32::consts::FRAC_PI_2;
                            fb.fill_diamond_alpha(bcx + (a.cos() * 34.0).round() as i32, bcy + (a.sin() * 28.0).round() as i32, 3, 0xFF22D3EE, 0.9);
                        }
                    }
                    if b.kind == SpaceBossKind::ValkyriePrime && b.state == SpaceBossState::AttackA {
                        for g in 1..=2 {
                            fb.blit_sprite_tinted(spr, bx - (b.vx * 0.03 * g as f32).round() as i32, by - (b.vy * 0.03 * g as f32).round() as i32, false, false, 0, 0.35 / g as f32, 0xFF4DE2FF, 0.6);
                        }
                    }
                }

                let alpha = if b.state == SpaceBossState::Dying {
                    0.45 + 0.5 * (self.time * 38.0).sin()
                } else {
                    1.0
                };
                let (tint, tint_amt) = if b.vulnerable > 0.0 {
                    (0xFFFFE45C, 0.24)
                } else if b.phase >= 2 {
                    (b.kind.color(), 0.16)
                } else {
                    (0, 0.0)
                };
                fb.blit_sprite_tinted(spr, bx, by, false, b.hit_flash > 0.0, 0, alpha, tint, tint_amt);
                if b.shielded {
                    fb.fill_rect_alpha(bx - 2, by + b.h as i32 + 1, b.w as i32 + 4, 3, 0xFF4DE2FF, 0.85);
                }
            }
        }

        // Render Player Viper Ship
        if self.mode == Mode::Playing || self.mode == Mode::Paused {
            let blink = self.invuln > 0.0 && ((self.time * 24.0) as i32 % 2 == 0);
            if !blink {
                let ship_id = if self.bank_dir < 0 {
                    SpaceSpriteId::ShipLeft
                } else if self.bank_dir > 0 {
                    SpaceSpriteId::ShipRight
                } else {
                    SpaceSpriteId::ShipCenter
                };
                let spr = self.sprites.get(ship_id);
                let px = self.px.round() as i32 - spr.w as i32 / 2 + sx_off;
                let py = self.py.round() as i32 - spr.h as i32 / 2 + sy_off;
                if self.overdrive_t > 0.0 {
                    fb.fill_circle_alpha(self.px as i32 + sx_off, self.py as i32 + sy_off, 13, 0xFFFFE45C, 0.28);
                    // Overdrive side thruster flares
                    let flame_od = 3 + ((self.time * 32.0) as i32 % 3);
                    fb.fill_rect_alpha(self.px as i32 - 7 + sx_off, self.py as i32 + 5 + sy_off, 2, flame_od, 0xFFFFE45C, 0.9);
                    fb.fill_rect_alpha(self.px as i32 + 5 + sx_off, self.py as i32 + 5 + sy_off, 2, flame_od, 0xFFFFE45C, 0.9);
                }
                fb.blit_sprite(spr, px, py, false, self.weapon_fx_t > 0.30, 0, 1.0);

                let has_equipped_pod = self.weapon != SpaceWeapon::Pulse || self.overdrive_t > 0.0;
                if has_equipped_pod {
                    let recoil = if self.muzzle_t > 0.0 { (self.muzzle_t * 16.0).round() as i32 } else { 0 };
                    let mount_id = match self.weapon {
                        SpaceWeapon::Pulse => SpaceSpriteId::MountPulse,
                        SpaceWeapon::Twin => SpaceSpriteId::MountTwin,
                        SpaceWeapon::Spread => SpaceSpriteId::MountSpread,
                    };
                    let mount = self.sprites.get(mount_id);
                    let mx = self.px.round() as i32 - mount.w as i32 / 2 + sx_off;
                    let my = self.py.round() as i32 - 8 + recoil + sy_off;
                    fb.blit_sprite(mount, mx, my, false, self.weapon_fx_t > 0.30, 0, 1.0);
                }

                if self.weapon_fx_t > 0.0 {
                    let norm = (self.weapon_fx_t / 0.45).clamp(0.0, 1.0);
                    let wcol = match self.weapon {
                        SpaceWeapon::Twin => BOLT_TWIN,
                        SpaceWeapon::Spread => BOLT_SPREAD,
                        SpaceWeapon::Pulse => BOLT_NORMAL,
                    };
                    fb.draw_circle_ring_alpha(self.px as i32 + sx_off, self.py as i32 + sy_off, ((1.0 - norm) * 14.0 + 4.0) as i32, 10, wcol, norm * 0.85);
                }

                if self.muzzle_t > 0.0 {
                    let ma = (self.muzzle_t * 16.0).clamp(0.0, 1.0);
                    match self.weapon {
                        SpaceWeapon::Pulse => {
                            fb.fill_circle_alpha(self.px as i32 + sx_off, self.py as i32 - 10 + sy_off, 3, BOLT_NORMAL, ma);
                        }
                        SpaceWeapon::Twin => {
                            fb.fill_circle_alpha(self.px as i32 - 6 + sx_off, self.py as i32 - 9 + sy_off, 3, BOLT_TWIN, ma);
                            fb.fill_circle_alpha(self.px as i32 + 6 + sx_off, self.py as i32 - 9 + sy_off, 3, BOLT_TWIN, ma);
                        }
                        SpaceWeapon::Spread => {
                            for ox in [-7, 0, 7] {
                                fb.fill_circle_alpha(self.px as i32 + ox + sx_off, self.py as i32 - 8 + sy_off, 3, BOLT_SPREAD, ma);
                            }
                        }
                    }
                }

                let flame_h = 3 + ((self.time * 28.0) as i32 % 3);
                fb.fill_rect_alpha(self.px as i32 - 2 + sx_off, self.py as i32 + 6 + sy_off, 4, flame_h, 0xFFFF9A3C, 0.9);
            }
            if self.shield_t > 0.0 {
                fb.fill_circle_alpha(self.px as i32 + sx_off, self.py as i32 + sy_off, 13, SHIP_SHIELD, 0.25);
                fb.draw_circle_ring_alpha(self.px as i32 + sx_off, self.py as i32 + sy_off, 13, 12, SHIP_SHIELD, 0.72);
            }
        }

        // Render Bolts
        for b in &self.bolts {
            let bx = b.x.round() as i32 + sx_off;
            let by = b.y.round() as i32 + sy_off;
            match b.kind {
                BoltKind::EnemyBeam => {
                    fb.fill_circle_alpha(bx, by, 6, b.color, 0.35);
                    fb.fill_rect(bx - 2, by - 7, 4, 14, b.color);
                    fb.fill_rect(bx - 1, by - 5, 2, 10, 0xFFFFFFFF);
                }
                BoltKind::EnemyAcid => {
                    fb.fill_circle_alpha(bx, by, 4, b.color, 0.45);
                    fb.fill_circle_alpha(bx, by, 2, 0xFFFFFFFF, 1.0);
                }
                BoltKind::EnemyMine => {
                    let blink = ((b.t * 14.0) as i32) & 1 == 0;
                    fb.fill_circle_alpha(bx, by, 6, b.color, 0.30);
                    fb.fill_diamond_alpha(bx, by, 3, if blink { 0xFFFF3B5C } else { b.color }, 1.0);
                }
                _ => {
                    fb.fill_circle_alpha(bx, by, 5, b.color, 0.25);
                    fb.fill_rect(bx - 1, by - 4, 2, 8, b.color);
                    fb.fill_rect(bx, by - 3, 1, 5, 0xFFFFFFFF);
                }
            }
        }

        // Sparks & Score Floaters
        for sp in &self.sparks {
            let a = (sp.life / sp.max.max(0.01)).clamp(0.0, 1.0);
            fb.fill_rect_alpha(sp.x as i32 + sx_off, sp.y as i32 + sy_off, 2, 2, sp.color, a);
        }
        for fl in &self.floaters {
            let dy = ((1.0 - fl.life.clamp(0.0, 1.0)) * 12.0).round() as i32;
            fb.draw_text_centered_outlined(&fl.text, fl.x.round() as i32, fl.y.round() as i32 - dy, 1, fl.color, 0xFF06040E);
        }

        // HUD Bar: Score, Hi, Wave, 3 Animated Hearts, Separate Lives Badge (2..4), Clickable Weapon Tag
        fb.fill_rect_alpha(0, 0, VIEW_W as i32, 22, HUD_BAR_BG, 0.84);
        fb.draw_text(&format!("SCORE {:06}", self.score), 8, 7, 1, 0xFFFFFFFF);
        fb.draw_text(&format!("HI {:06}", self.hi), 90, 7, 1, 0xFFFDE047);
        fb.draw_text(&format!("W{:02}", self.wave), 166, 7, 1, 0xFF67E8F9);
        self.hud_vfx.draw_hearts(fb, 192, 7, 10, self.hp, BOLT_ENEMY, 0xFF334155);
        self.hud_vfx.draw_lives_badge(fb, 226, 7, VIPER_SHIP_ICON, 0xFF4DE2FF, self.lives, true);

        // Active Weapon / Overdrive tag (clickable to switch among unlocked weapons)
        let w_label = match self.weapon {
            SpaceWeapon::Twin => ("TWIN", BOLT_TWIN),
            SpaceWeapon::Spread => ("SPREAD", BOLT_SPREAD),
            SpaceWeapon::Pulse => ("PULSE", BOLT_NORMAL),
        };
        fb.fill_rect(291, 5, 39, 11, 0xFF141830);
        fb.draw_rect_border(291, 5, 39, 11, w_label.1);
        fb.draw_text_centered(w_label.0, 310, 7, 1, w_label.1);
        buttons.push(HitButton { x: 291, y: 5, w: 39, h: 11, action: UiAction::CycleWeapon });
        if self.overdrive_t > 0.0 {
            fb.draw_text("OD!", 336, 7, 1, 0xFFFFE45C);
        }

        // Boss Health Bar
        if let Some(b) = &self.boss {
            if !b.dead {
                let bx = 130;
                let bw = 220;
                let by = 32;
                fb.draw_text_outlined(b.kind.name(), bx, by - 9, 1, b.kind.color(), 0xFF06040E);
                fb.draw_text_outlined(b.kind.category().label(), bx + bw - 48, by - 9, 1, 0xFFFEF08A, 0xFF06040E);
                fb.fill_rect(bx, by, bw, 7, 0xFF08060F);
                let pct = (b.hp as f32 / b.max_hp.max(1) as f32).clamp(0.0, 1.0);
                let fw = ((bw - 4) as f32 * pct).round() as i32;
                fb.fill_rect(bx + 2, by + 2, fw, 3, b.kind.color());
            }
        }

        // Sector Wave Intro Banner
        if self.mode == Mode::Playing && self.wave_banner_t > 0.0 {
            let a = (self.wave_banner_t * 1.5).clamp(0.0, 0.85);
            let y = 104;
            fb.fill_rect_alpha(0, y, VIEW_W as i32, 34, 0xFF08060F, a);
            if SpaceBossKind::for_wave(self.wave).is_some() {
                fb.draw_text_centered_outlined("WARNING: BOSS INTERCEPT", VIEW_W as i32 / 2, y + 6, 1, 0xFFFF3B5C, 0xFF06040E);
            } else {
                fb.draw_text_centered_outlined(&format!("WAVE {:02}", self.wave), VIEW_W as i32 / 2, y + 6, 1, 0xFFFFE45C, 0xFF06040E);
            }
            fb.draw_text_centered(sector_title_for_wave(self.wave), VIEW_W as i32 / 2, y + 19, 1, 0xFF67E8F9);
        }

        let add_btn = |fb: &mut FrameBuffer,
                       btns: &mut Vec<HitButton>,
                       x: i32,
                       y: i32,
                       w: i32,
                       h: i32,
                       label: &str,
                       act: UiAction| {
            fb.fill_rect(x, y, w, h, BTN_BG);
            fb.draw_rect_border(x, y, w, h, BTN_BORDER);
            fb.draw_text_centered(label, x + w / 2, y + 4, 1, BTN_TEXT);
            btns.push(HitButton { x, y, w, h, action: act });
        };
        add_btn(fb, buttons, VIEW_W as i32 - 88, 4, 48, 14, "CD DECK", UiAction::EjectDisc);
        add_btn(fb, buttons, VIEW_W as i32 - 36, 4, 14, 14, "=", UiAction::TogglePause);
        add_btn(
            fb,
            buttons,
            VIEW_W as i32 - 19,
            4,
            14,
            14,
            if self.muted { "X" } else { "M" },
            UiAction::ToggleMute,
        );

        match self.mode {
            Mode::Title => {
                fb.fill_rect_alpha(0, 22, VIEW_W as i32, VIEW_H as i32 - 22, OVERLAY_DARK, 0.78);
                fb.draw_text_centered_outlined("ASTRO VIPER", VIEW_W as i32 / 2, 54, 3, BOLT_TWIN, 0xFF1D3A8A);
                fb.draw_text_centered("10 UNIQUE FOES · 4 GALACTIC BOSSES · UPGRADE PODS", VIEW_W as i32 / 2, 90, 1, DISC.trim_color);
                add_btn(fb, buttons, VIEW_W as i32 / 2 - 58, 124, 116, 20, "▶ LAUNCH SHIP", UiAction::StartGame);
                add_btn(fb, buttons, VIEW_W as i32 / 2 - 58, 152, 116, 18, "⏏ CD PLAYER", UiAction::EjectDisc);
                fb.draw_text_centered("WASD/ARROWS: FLY   SPACE/J/Z: FIRE   TAB: CD DECK", VIEW_W as i32 / 2, 198, 1, 0xFF94A3B8);
            }
            Mode::Paused => {
                fb.fill_rect_alpha(0, 22, VIEW_W as i32, VIEW_H as i32 - 22, OVERLAY_DARK, 0.80);
                fb.draw_text_centered_outlined("PAUSED", VIEW_W as i32 / 2, 54, 3, BOLT_NORMAL, 0xFFD13A2A);
                add_btn(fb, buttons, VIEW_W as i32 / 2 - 62, 98, 124, 18, "▶ RESUME", UiAction::Resume);
                add_btn(fb, buttons, VIEW_W as i32 / 2 - 62, 122, 124, 18, "⚙ CONTROLS", UiAction::OpenControls);
                add_btn(fb, buttons, VIEW_W as i32 / 2 - 62, 146, 124, 18, "RESTART", UiAction::RestartStage);
                add_btn(fb, buttons, VIEW_W as i32 / 2 - 62, 170, 124, 18, "⏏ EJECT DISC", UiAction::EjectDisc);
            }
            Mode::GameOver => {
                fb.fill_rect_alpha(0, 22, VIEW_W as i32, VIEW_H as i32 - 22, OVERLAY_DARK, 0.82);
                fb.draw_text_centered_outlined("SHIP DESTROYED", VIEW_W as i32 / 2, 66, 2, BOLT_ENEMY, 0xFF450A0A);
                fb.draw_text_centered(&format!("FINAL SCORE {:06}  ·  WAVE {:02}", self.score, self.wave), VIEW_W as i32 / 2, 102, 1, 0xFFFEF08A);
                add_btn(fb, buttons, VIEW_W as i32 / 2 - 58, 130, 116, 18, "↻ RETRY", UiAction::RestartStage);
                add_btn(fb, buttons, VIEW_W as i32 / 2 - 58, 154, 116, 18, "⏏ CD PLAYER", UiAction::EjectDisc);
            }
            _ => {}
        }
    }
}
