use crate::atmosphere::Sky;
use crate::constants::*;
use crate::engine::RenderSnapshot;
use crate::level::{is_solid, LevelData, T_PLAT};
use crate::rng::FastRng;
use crate::sprites::{icon_glyph, SpriteBank, SpriteId, WeaponOrient};
use crate::types::{
    BossState, Bullet, BulletKind, Enemy, EnemyAnimState, EntityKind, GfxSettings,
    ParticleShape, Pickup, Portal,
};

use super::super::FrameBuffer;
use super::tiles_cache::SceneFxState;

pub fn draw_checkpoints(fb: &mut FrameBuffer, s: &RenderSnapshot<'_>, level: &LevelData, ox: i32, oy: i32) {
    for cp in &level.checkpoints {
        let x = cp.x.round() as i32 + ox;
        let base_y = cp.y.round() as i32 + oy;
        let active = std::iter::once(s.player)
            .chain(s.extra_players.iter())
            .any(|p| p.has_cp && (p.spawn_x - cp.x).abs() < 4.0);
        fb.fill_rect(x - 1, base_y - 42, 2, 42, 0xFF20242F);
        fb.fill_rect(x - 3, base_y - 2, 6, 2, 0xFF3A4052);
        let wave = ((s.time * 4.0 + cp.x).sin() * 1.5).round() as i32;
        let flag_col = if active { 0xFF7CFF9B } else { 0xFF8A93A8 };
        let flag_hi = if active { 0xFFFFFFFF } else { 0xFFC8D0E2 };
        fb.fill_rect(x + 1, base_y - 42, 12, 9, flag_col);
        fb.fill_rect(x + 1 + if wave < 0 { -1 } else { 0 }, base_y - 40 + if wave > 0 { 1 } else { 0 }, 10, 3, flag_col);
        fb.fill_rect(x + 3, base_y - 39, 4, 3, flag_hi);
        fb.fill_rect(x + 1, base_y - 34, 9, 2, flag_col);
    }
}

pub fn draw_portal(fb: &mut FrameBuffer, p: &Portal, time: f32, ox: i32, oy: i32) {
    let cx = (p.x + p.w / 2.0).round() as i32 + ox;
    let cy = (p.y + p.h / 2.0).round() as i32 + oy;
    if !p.active {
        fb.fill_rect_alpha(cx - 9, cy - 14, 18, 28, 0xFF8A93A8, 0.35);
        fb.fill_rect_alpha(cx - 5, cy - 10, 10, 20, 0xFF2A2F3E, 0.35);
        return;
    }
    let pulse = 0.6 + (time * 6.0).sin() * 0.25;
    fb.fill_circle_alpha(cx, cy, 20, 0xFF4DE2FF, 0.25 * pulse);
    for i in 0..14 {
        let a = time * 2.4 + (i as f32 / 14.0) * std::f32::consts::TAU;
        let px = (cx as f32 + a.cos() * 11.0 * (0.7 + 0.3 * (time * 3.0 + i as f32).sin())).round() as i32;
        let py = (cy as f32 + a.sin() * 15.0).round() as i32;
        let col = if i % 2 == 0 { 0xFF4DE2FF } else { 0xFFB6F4FF };
        fb.fill_rect(px, py, 2, 2, col);
    }
    fb.fill_ellipse_alpha(cx, cy, 9.0, 13.0, 0xFF123A4A, 1.0);
    fb.fill_ellipse_alpha(cx, cy, 7.0, 11.0, 0xFF1D6A80, 1.0);
    for i in 0..5 {
        let t = (time * 0.8 + i as f32 / 5.0) % 1.0;
        let rr = 2.0 + t * 5.0;
        fb.fill_ellipse_alpha(cx, cy, rr, rr * 1.5, 0xFFE8FDFF, 1.0 - t);
    }
}

pub fn draw_pickup(fb: &mut FrameBuffer, p: &Pickup, time: f32, ox: i32, oy: i32) {
    let info = p.kind.info();
    let bob = ((time * 4.5 + p.x * 0.05).sin() * 2.0).round() as i32;
    let x = p.x.round() as i32 + ox;
    let y = p.y.round() as i32 + oy + bob;
    let blink_hide = p.life < 0.9 && ((p.t * 16.0) as i32 & 1 == 0);
    let pulse = 0.28 + 0.14 * (time * 6.0).sin().abs();
    fb.fill_circle_alpha(x + 6, y + 6, 9, info.color, if blink_hide { pulse * 0.4 } else { pulse });
    if !blink_hide {
        fb.fill_rect(x - 1, y - 1, 14, 14, 0xFF0E0B16);
        fb.fill_rect(x, y, 12, 12, info.color);
        fb.fill_rect(x + 1, y + 1, 10, 10, 0xFF0E0B16);
        fb.fill_rect(x + 2, y + 2, 8, 8, info.color);
        fb.draw_bitmap_icon(icon_glyph(info.icon), x + 3, y + 3, 1, 0xFF0E0B16);
    }
    // Crisp 3-second lifetime countdown indicator right underneath pickup
    let frac = (p.life / p.max_life.max(0.01)).clamp(0.0, 1.0);
    let bw = (12.0 * frac).round().max(1.0) as i32;
    fb.fill_rect(x, y + 14, 12, 2, 0xFF0E0B16);
    fb.fill_rect(x, y + 14, bw, 1, info.color);
}

#[allow(clippy::too_many_arguments)]
pub fn draw_shadow(fb: &mut FrameBuffer, bx: f32, by: f32, bw: f32, bh: f32, dead: bool, level: &LevelData, ox: i32, oy: i32, sky: &Sky, gfx: &GfxSettings) {
    if dead {
        return;
    }
    let col = ((bx + bw / 2.0) / TILE_F).floor() as i32;
    let r0 = ((by + bh - 1.0) / TILE_F).floor().max(0.0) as i32;
    for row in r0..17 {
        let t = level.tile_at(col, row);
        if !is_solid(t) && t != T_PLAT {
            continue;
        }
        let height = row as f32 * TILE_F - (by + bh);
        if height < -2.0 {
            continue;
        }
        let w = (bw - height / 10.0).max(4.0).round() as i32;
        let alpha = (0.42 - height / 380.0).max(0.14);
        let cx = (bx + (bw - w as f32) / 2.0).round() as i32 + ox;
        let sy = row * TILE + oy;
        fb.fill_rect_alpha(cx, sy, w, 2, 0xFF06040E, alpha);
        if gfx.shadows {
            let sun_skew = ((0.5 - sky.sun_x) * 7.0).round() as i32;
            fb.fill_rect_alpha(cx + sun_skew, sy, (w - 2).max(2), 1, 0xFF06040E, alpha * 0.55);
        }
        return;
    }
}

#[inline]
fn enemy_sprite_id(e: &Enemy) -> SpriteId {
    match e.kind {
        EntityKind::Boss(bk) => match bk {
            BossKind::IronColossus => SpriteId::BossColossus,
            BossKind::GorgonMaw => SpriteId::BossGorgon,
            BossKind::VoidArchitect => SpriteId::BossArchitect,
            BossKind::CrimsonCommander => {
                if e.state == BossState::AttackA {
                    SpriteId::BossCommanderDash
                } else {
                    SpriteId::BossCommander
                }
            }
        },
        EntityKind::Enemy(k) => match k {
            EnemyKind::Trooper => match e.anim_state {
                EnemyAnimState::Windup | EnemyAnimState::Attack => SpriteId::TrooperCrouch,
                EnemyAnimState::Idle => SpriteId::TrooperIdle,
                _ if e.vx.abs() > 4.0 => {
                    if ((e.t * 8.0) as usize) & 1 == 0 {
                        SpriteId::TrooperWalkA
                    } else {
                        SpriteId::TrooperWalkB
                    }
                }
                _ => SpriteId::TrooperIdle,
            },
            EnemyKind::Assassin => match e.anim_state {
                EnemyAnimState::Attack | EnemyAnimState::Special => SpriteId::AssassinLunge,
                EnemyAnimState::Windup => SpriteId::AssassinIdle,
                _ if e.vx.abs() > 6.0 || !e.on_ground => {
                    if ((e.t * 14.0) as usize) & 1 == 0 {
                        SpriteId::AssassinRunA
                    } else {
                        SpriteId::AssassinRunB
                    }
                }
                _ => SpriteId::AssassinIdle,
            },
            EnemyKind::Pyro => match e.anim_state {
                EnemyAnimState::Windup | EnemyAnimState::Attack => SpriteId::PyroFire,
                _ if e.vx.abs() > 3.0 => {
                    if ((e.t * 6.0) as usize) & 1 == 0 {
                        SpriteId::PyroWalkA
                    } else {
                        SpriteId::PyroWalkB
                    }
                }
                _ => SpriteId::PyroWalkA,
            },
            EnemyKind::Crawler => match e.anim_state {
                EnemyAnimState::Attack => SpriteId::CrawlerLunge,
                EnemyAnimState::Windup => SpriteId::CrawlerB,
                _ => {
                    if ((e.t * 13.0) as usize) & 1 == 0 {
                        SpriteId::CrawlerA
                    } else {
                        SpriteId::CrawlerB
                    }
                }
            },
            EnemyKind::Stalker => match e.anim_state {
                EnemyAnimState::Attack => SpriteId::StalkerLeap,
                EnemyAnimState::Windup => SpriteId::StalkerIdle,
                _ if !e.on_ground => SpriteId::StalkerLeap,
                _ if e.vx.abs() > 4.0 => {
                    if ((e.t * 9.0) as usize) & 1 == 0 {
                        SpriteId::StalkerRunA
                    } else {
                        SpriteId::StalkerRunB
                    }
                }
                _ => SpriteId::StalkerIdle,
            },
            EnemyKind::Skitter => {
                if ((e.t * 15.0) as usize) & 1 == 0 {
                    SpriteId::SkitterA
                } else {
                    SpriteId::SkitterB
                }
            }
            EnemyKind::PsyEye => {
                if matches!(e.anim_state, EnemyAnimState::Windup | EnemyAnimState::Special) {
                    SpriteId::PsyEyeBlink
                } else {
                    SpriteId::PsyEyeIdle
                }
            }
            EnemyKind::Sentry => {
                if e.shielded {
                    SpriteId::SentryShield
                } else if matches!(e.anim_state, EnemyAnimState::Windup | EnemyAnimState::Attack) {
                    SpriteId::SentryAim
                } else {
                    SpriteId::SentryIdle
                }
            }
            EnemyKind::Drone => {
                if ((e.t * 12.0) as usize) & 1 == 0 {
                    SpriteId::DroneA
                } else {
                    SpriteId::DroneB
                }
            }
            EnemyKind::SporeHulk => match e.anim_state {
                EnemyAnimState::Windup | EnemyAnimState::Attack => SpriteId::SporeHulkSlam,
                _ if e.vx.abs() > 3.0 => {
                    if ((e.t * 5.0) as usize) & 1 == 0 {
                        SpriteId::SporeHulkWalkA
                    } else {
                        SpriteId::SporeHulkWalkB
                    }
                }
                _ => SpriteId::SporeHulkWalkA,
            },
            EnemyKind::Vespoid => match e.anim_state {
                EnemyAnimState::Attack => SpriteId::VespoidDive,
                _ => {
                    if ((e.t * 18.0) as usize) & 1 == 0 {
                        SpriteId::VespoidFlyA
                    } else {
                        SpriteId::VespoidFlyB
                    }
                }
            },
            EnemyKind::Pod => SpriteId::Pod,
        },
    }
}

pub fn draw_enemy(fb: &mut FrameBuffer, sprites: &SpriteBank, e: &Enemy, time: f32, ox: i32, oy: i32, rng: &mut FastRng) {
    let id = enemy_sprite_id(e);
    let spr = sprites.get(id);
    let sw = spr.w as f32;
    let sh = spr.h as f32;
    let flip = e.dir < 0;
    let x = (e.x + (e.w - sw) / 2.0).round() as i32 + ox;
    let y = (e.y + e.h - sh).round() as i32 + oy;

    if e.dead {
        if e.dead_t < 0.45 && !matches!(e.kind, EntityKind::Boss(_)) {
            let k = (e.dead_t / 0.45).clamp(0.0, 1.0);
            let squash = (k * (sh * 0.72)).round() as i32;
            let blink = if ((time * 36.0) as i32) & 1 == 0 { 1.0 } else { 0.45 };
            let col = match e.kind {
                EntityKind::Enemy(ek) => ek.info().color,
                _ => 0xFFFFFFFF,
            };
            fb.blit_sprite_tinted(spr, x, y, flip, e.dead_t < 0.08, squash, (1.0 - k) * blink, col, 0.55);
        }
        return;
    }

    if let EntityKind::Boss(bk) = e.kind {
        let jitter = if e.state == BossState::Dying {
            ((rng.f32() - 0.5) * 3.0).round() as i32
        } else {
            0
        };
        let alpha = if e.state == BossState::Dying {
            0.5 + 0.5 * (time * 40.0).sin()
        } else {
            1.0
        };
        let bx = x + jitter;
        let cx = (e.x + e.w * 0.5).round() as i32 + ox;
        let cy = (e.y + e.h * 0.5).round() as i32 + oy;

        if e.state != BossState::Dying {
            match bk {
                BossKind::IronColossus => {
                    if e.telegraph_active {
                        if e.state == BossState::Special {
                            let tx = e.telegraph_x.round() as i32 + ox;
                            let ty = e.telegraph_y.round() as i32 + oy;
                            fb.fill_rect_alpha(tx - 24, ty - 3, 48, 4, 0xFFFF3B5C, 0.55);
                            fb.draw_line_alpha(cx, cy, tx, ty, 0xFFFF3B5C, 0.40);
                        } else {
                            let tx = e.telegraph_x.round() as i32 + ox;
                            let ty = e.telegraph_y.round() as i32 + oy;
                            fb.draw_line_alpha(cx, cy, tx, ty, 0xFFFF3B5C, 0.65);
                        }
                    }
                    let fl = 3 + ((time * 30.0).sin() * 2.0).round() as i32;
                    fb.fill_rect_alpha(bx + 16, y + 44, 5, fl, 0xFF4DE2FF, 0.85);
                    fb.fill_rect_alpha(bx + 31, y + 44, 5, fl, 0xFF4DE2FF, 0.85);
                }
                BossKind::GorgonMaw => {
                    if e.telegraph_active {
                        let tx = e.telegraph_x.round() as i32 + ox;
                        let ty = e.telegraph_y.round() as i32 + oy;
                        let x0 = cx.min(tx);
                        let x1 = cx.max(tx);
                        fb.fill_rect_alpha(x0, ty - 4, (x1 - x0).max(1), 8, 0xFFF43F5E, 0.35);
                    }
                    for ti in 0..4 {
                        let side = if ti < 2 { -1.0 } else { 1.0 };
                        let root_x = cx as f32 + side * 20.0;
                        let root_y = cy as f32 + (ti % 2) as f32 * 8.0 - 4.0;
                        let wave = (time * 5.2 + ti as f32 * 1.4).sin();
                        let mid_x = root_x + side * (10.0 + wave * 4.0);
                        let mid_y = root_y - 6.0 + wave * 5.0;
                        let tip_x = mid_x + side * 9.0;
                        let tip_y = mid_y + (time * 7.0 + ti as f32).cos() * 7.0;
                        fb.draw_line_alpha(root_x.round() as i32, root_y.round() as i32, mid_x.round() as i32, mid_y.round() as i32, 0xFF881337, 0.9);
                        fb.draw_line_alpha(mid_x.round() as i32, mid_y.round() as i32, tip_x.round() as i32, tip_y.round() as i32, 0xFF84CC16, 0.9);
                    }
                }
                BossKind::VoidArchitect => {
                    if e.telegraph_active {
                        let base_tx = e.telegraph_x.round() as i32 + ox;
                        for off in [-76, 0, 76] {
                            fb.fill_rect_alpha(base_tx + off - 4, oy, 8, VIEW_H as i32, 0xFF22D3EE, 0.28);
                            fb.fill_rect_alpha(base_tx + off - 1, oy, 2, VIEW_H as i32, 0xFFFFFFFF, 0.50);
                        }
                    }
                    for ci in 0..4 {
                        let a = time * 2.4 + ci as f32 * std::f32::consts::FRAC_PI_2;
                        let ox_c = cx + (a.cos() * 31.0).round() as i32;
                        let oy_c = cy + (a.sin() * 26.0).round() as i32;
                        fb.fill_diamond_alpha(ox_c, oy_c, 3, 0xFF22D3EE, 0.85);
                    }
                    if e.shielded {
                        fb.draw_circle_ring_alpha(cx, cy, 29, 27, 0xFF4DE2FF, 0.72);
                    }
                }
                BossKind::CrimsonCommander => {
                    if e.telegraph_active {
                        let tx = e.telegraph_x.round() as i32 + ox;
                        let ty = e.telegraph_y.round() as i32 + oy;
                        fb.draw_line_alpha(cx, cy, tx, ty, 0xFFFF4FA3, 0.78);
                        fb.fill_diamond_alpha(tx, ty, 4, 0xFFFF4FA3, 0.65);
                    }
                    if e.state == BossState::AttackA {
                        for ghost in 1..=2 {
                            let gx = bx - (e.vx * 0.028 * ghost as f32).round() as i32;
                            let gy = y - (e.vy * 0.028 * ghost as f32).round() as i32;
                            fb.blit_sprite_tinted(spr, gx, gy, flip, false, 0, 0.35 / ghost as f32, 0xFF4DE2FF, 0.6);
                        }
                    }
                }
            }
        }

        let (tint_col, tint_amt) = if e.vulnerable > 0.0 {
            (0xFFFFE45C, 0.25 + 0.15 * (time * 18.0).sin())
        } else if e.enraged {
            (0xFFFF3B5C, 0.20)
        } else {
            (0, 0.0)
        };
        fb.blit_sprite_tinted(spr, bx, y, flip && bk == BossKind::CrimsonCommander, e.hit_flash > 0.0, 0, alpha, tint_col, tint_amt);
        if e.state != BossState::Dying {
            let pulse = 3 + ((time * 8.0).sin() * 1.5).round() as i32;
            fb.fill_circle_alpha(cx, cy, pulse + 4, bk.core_color(), if e.vulnerable > 0.0 { 0.55 } else { 0.28 });
        }
        return;
    }

    let cx = (e.x + e.w * 0.5).round() as i32 + ox;
    let cy = (e.y + e.h * 0.5).round() as i32 + oy;

    if e.telegraph_active {
        let tx = e.telegraph_x.round() as i32 + ox;
        let ty = e.telegraph_y.round() as i32 + oy;
        match e.kind {
            EntityKind::Enemy(EnemyKind::Sentry | EnemyKind::PsyEye | EnemyKind::Vespoid) => {
                fb.draw_line_alpha(cx, cy, tx, ty, 0xFFFF3B5C, 0.62);
                fb.fill_rect_alpha(tx - 1, ty - 1, 3, 3, 0xFFFFE45C, 0.75);
            }
            EntityKind::Enemy(EnemyKind::Assassin | EnemyKind::Crawler | EnemyKind::Stalker) => {
                fb.draw_line_alpha(cx, cy, tx, ty, 0xFFFF4FA3, 0.48);
            }
            EntityKind::Enemy(EnemyKind::SporeHulk | EnemyKind::Pyro) => {
                let r = 9 + ((time * 24.0).sin() * 2.0).round() as i32;
                fb.fill_circle_alpha(cx, cy, r, if e.kind == EntityKind::Enemy(EnemyKind::Pyro) { 0xFFFF9A3C } else { 0xFF84CC16 }, 0.35);
            }
            _ => {}
        }
    }

    if e.kind == EntityKind::Enemy(EnemyKind::PsyEye) {
        for ti in -1..=1i32 {
            let sway = ((time * 6.0 + ti as f32 * 1.3 + e.x * 0.05).sin() * 3.0).round() as i32;
            fb.draw_line_alpha(cx + ti * 3, y + 12, cx + ti * 4 + sway, y + 19, 0xFFC084FC, 0.85);
        }
    }

    if e.kind == EntityKind::Enemy(EnemyKind::Assassin) && matches!(e.anim_state, EnemyAnimState::Attack | EnemyAnimState::Special) {
        let gx = x - (e.vx * 0.035).round() as i32;
        fb.blit_sprite_tinted(spr, gx, y, flip, false, 0, 0.38, 0xFFFF4FA3, 0.6);
    }

    let (tint_col, tint_amt) = if e.enraged {
        (0xFFFF3B5C, 0.32)
    } else if e.anim_state == EnemyAnimState::Windup {
        (0xFFFFE45C, 0.25)
    } else {
        (0, 0.0)
    };
    let squash = if e.anim_state == EnemyAnimState::Hurt {
        2
    } else if e.anim_state == EnemyAnimState::Windup {
        1
    } else {
        0
    };
    fb.blit_sprite_tinted(spr, x, y, flip, e.hit_flash > 0.0, squash, 1.0, tint_col, tint_amt);

    if e.shielded {
        let sx = cx + e.dir * 8;
        fb.fill_rect_alpha(sx, y + 1, 2, (e.h as i32 - 2).max(4), 0xFF4DE2FF, 0.85);
    }

    if e.max_hp > 1.0 && e.hp < e.max_hp && e.kind != EntityKind::Enemy(EnemyKind::Pod) {
        let bw = (e.w + 4.0).min(20.0).round() as i32;
        let bx = (e.x + e.w / 2.0 - bw as f32 / 2.0).round() as i32 + ox;
        let by = e.y.round() as i32 + oy - 6;
        fb.fill_rect(bx - 1, by - 1, bw + 2, 4, 0xFF0E0B16);
        let fill = ((bw as f32 * e.hp) / e.max_hp).round().max(0.0) as i32;
        fb.fill_rect(bx, by, fill, 2, 0xFFFF4D6A);
    }
    if e.kind == EntityKind::Enemy(EnemyKind::Pod) {
        let bob = ((time * 5.0 + e.x * 0.05).sin() * 2.0).round() as i32;
        fb.fill_circle_alpha(x + 8, y + 6 + bob, 9, 0xFFFFE45C, 0.35);
    }
}

pub fn draw_player(fb: &mut FrameBuffer, sprites: &SpriteBank, fx: &mut SceneFxState, s: &RenderSnapshot<'_>, ox: i32, oy: i32) {
    draw_single_player(fb, sprites, Some(fx), s, s.player, ox, oy);
    for mate in s.extra_players {
        draw_single_player(fb, sprites, None, s, mate, ox, oy);
    }
}

fn draw_single_player(
    fb: &mut FrameBuffer,
    sprites: &SpriteBank,
    mut fx: Option<&mut SceneFxState>,
    s: &RenderSnapshot<'_>,
    p: &crate::types::PlayerState,
    ox: i32,
    oy: i32,
) {
    if p.eliminated {
        return;
    }
    if p.dead {
        let spr = sprites.get_hero_avatar(SpriteId::HeroJump, p.avatar);
        let step = (p.dead_t * 10.0).floor() as i32 % 4;
        let cx = p.x.round() as i32 + ox + p.w as i32 / 2;
        let cy = p.y.round() as i32 + oy + p.h as i32 / 2;
        let sw = spr.w as i32;
        let sh = spr.h as i32;
        for sy in 0..sh {
            for sx in 0..sw {
                let idx = (sy as usize * spr.w + sx as usize) * 4;
                if spr.rgba[idx + 3] == 0 {
                    continue;
                }
                let rx = sx - sw / 2;
                let ry = sy - sh / 2;
                let (dx, dy) = match step {
                    1 => (-ry, rx),
                    2 => (-rx, -ry),
                    3 => (ry, -rx),
                    _ => (rx, ry),
                };
                fb.put_px(cx + dx, cy + dy, [spr.rgba[idx], spr.rgba[idx + 1], spr.rgba[idx + 2], 255]);
            }
        }
        return;
    }
    if p.invuln > 0.0 && !p.shield && (p.invuln * 30.0).floor() as i32 % 2 == 0 {
        return;
    }
    const HERO_RUN: [SpriteId; 4] = [SpriteId::HeroRunA, SpriteId::HeroRunB, SpriteId::HeroRunC, SpriteId::HeroRunD];
    let id = if !p.on_ground {
        SpriteId::HeroJump
    } else if p.vx.abs() > 8.0 {
        HERO_RUN[((p.anim_t * 13.0) as usize) & 3]
    } else if (s.time * 1.8).floor() as i32 % 2 == 1 {
        SpriteId::HeroBreathe
    } else {
        SpriteId::HeroIdle
    };

    let squash = if let Some(ref mut fx_state) = fx {
        if p.on_ground && fx_state.hero_air {
            fx_state.land_t = s.time;
        }
        fx_state.hero_air = !p.on_ground;
        if p.on_ground && s.time - fx_state.land_t < 0.09 { 2 } else { 0 }
    } else {
        0
    };
    let px = p.x.round() as i32 + ox;
    let py = p.y.round() as i32 + oy;
    let flip = p.facing < 0;
    let spr = sprites.get_hero_avatar(id, p.avatar);

    if p.rapid && p.vx.abs() > 8.0 {
        for i in (1..=2).rev() {
            fb.blit_sprite(spr, px - p.facing * i * 6, py, flip, false, 0, 0.3 / i as f32);
        }
    }
    fb.blit_sprite(spr, px, py, flip, false, squash, 1.0);

    if s.is_coop {
        let name_cx = px + p.w as i32 / 2;
        let tag_y = (py - 11).max(27);
        let tw = p.name.len() as i32 * 6 + 6;
        fb.fill_rect_alpha(name_cx - tw / 2, tag_y - 1, tw, 9, 0xFF06040E, 0.72);
        fb.fill_rect(name_cx - tw / 2 + 1, tag_y + 1, 2, 5, p.avatar.accent_color());
        let text_col = if p.slot == s.local_slot { 0xFFFFFFFF } else { p.avatar.trim_color() };
        fb.draw_text(&p.name, name_cx - tw / 2 + 5, tag_y, 1, text_col);
    }

    let ax = p.aim_x as f32;
    let ay = p.aim_y as f32;
    let alen = (ax * ax + ay * ay).sqrt().max(1.0);
    let dx = ax / alen;
    let dy = ay / alen;
    let has_equipped_weapon = p.weapon != WeaponKind::Pulse || p.rapid;

    if has_equipped_weapon {
        let orient = if p.aim_y < 0 && p.aim_x == 0 {
            WeaponOrient::Up
        } else if p.aim_y < 0 {
            WeaponOrient::DiagUp
        } else if p.aim_y > 0 && p.aim_x == 0 {
            WeaponOrient::Down
        } else if p.aim_y > 0 {
            WeaponOrient::DiagDown
        } else {
            WeaponOrient::Horiz
        };

        let bob = if !p.on_ground {
            -1
        } else if p.vx.abs() > 8.0 {
            if ((p.anim_t * 13.0) as usize) & 1 == 1 { 1 } else { 0 }
        } else if (s.time * 1.8).floor() as i32 % 2 == 1 {
            1
        } else {
            0
        };
        let recoil = if p.muzzle > 0.0 {
            (p.muzzle * 20.0).clamp(0.0, 2.0)
        } else {
            0.0
        };
        let rec_x = (-dx * recoil).round() as i32;
        let rec_y = (-dy * recoil).round() as i32;

        let ws = sprites.get_weapon(p.weapon, orient);
        let base_wx = match orient {
            WeaponOrient::Horiz | WeaponOrient::DiagUp | WeaponOrient::DiagDown => {
                if p.facing > 0 { px + 5 } else { px + 7 - ws.w as i32 }
            }
            WeaponOrient::Up | WeaponOrient::Down => px + 4 + if p.facing > 0 { 1 } else { -1 },
        };
        let base_wy = match orient {
            WeaponOrient::Horiz | WeaponOrient::DiagDown => py + 7 + bob,
            WeaponOrient::Up | WeaponOrient::DiagUp => py + 9 - ws.h as i32 + bob,
            WeaponOrient::Down => py + 8 + bob,
        };
        let wx = base_wx + rec_x;
        let wy = base_wy + rec_y + (squash / 2);
        let wflip = p.facing < 0 && !matches!(orient, WeaponOrient::Up | WeaponOrient::Down);
        fb.blit_sprite(ws, wx, wy, wflip, p.weapon_fx_t > 0.30, 0, 1.0);

        if p.rapid {
            let pulse = 0.55 + 0.4 * (s.time * 14.0).sin().abs();
            let ox_mod = wx + ws.w as i32 / 2 - 1;
            let oy_mod = wy + ws.h as i32 / 2 - 1;
            fb.fill_rect_alpha(ox_mod, oy_mod, 2, 2, 0xFFFF8AD8, pulse);
            fb.fill_rect_alpha(ox_mod + p.facing, oy_mod - 1, 1, 1, 0xFFFFFFFF, pulse * 0.8);
        }

        if p.weapon_fx_t > 0.0 {
            let t_norm = (p.weapon_fx_t / 0.45).clamp(0.0, 1.0);
            let col = p.weapon.info().color;
            let cx_fx = px + p.w as i32 / 2;
            let cy_fx = py + p.h as i32 / 2;
            let r_fx = ((1.0 - t_norm) * 14.0 + 4.0).round() as i32;
            fb.draw_circle_ring_alpha(cx_fx, cy_fx, r_fx, 10, col, t_norm * 0.85);
            fb.fill_diamond_alpha(wx + ws.w as i32 / 2, wy + ws.h as i32 / 2, 4, 0xFFFFFFFF, t_norm * 0.75);
        }
    }

    let barrel_cx = p.x + p.w * 0.5 + ox as f32;
    let barrel_cy = p.y + 8.5 + oy as f32;
    let reach = match p.weapon {
        WeaponKind::Pulse => 10.5,
        WeaponKind::Spread => 11.5,
        WeaponKind::Laser => 13.5,
    };

    if p.aim_y != 0 && has_equipped_weapon {
        let tip_x = (barrel_cx + dx * (reach + 3.5)).round() as i32;
        let tip_y = (barrel_cy + dy * (reach + 3.5)).round() as i32;
        fb.fill_rect_alpha(tip_x - 1, tip_y - 1, 2, 2, p.weapon.info().color, 0.72);
    }

    if p.muzzle > 0.0 {
        let mx = (barrel_cx + dx * reach).round() as i32;
        let my = (barrel_cy + dy * reach).round() as i32;
        let col = p.weapon.info().color;
        let a = (p.muzzle * 20.0).min(1.0);
        match p.weapon {
            WeaponKind::Laser => {
                fb.draw_line_alpha(mx, my, (mx as f32 + dx * 6.0).round() as i32, (my as f32 + dy * 6.0).round() as i32, 0xFFFFFFFF, a);
                fb.fill_circle_alpha(mx, my, 3, col, a * 0.85);
            }
            WeaponKind::Spread => {
                fb.fill_rect_alpha(mx - 2, my - 2, 4, 4, col, a);
                fb.fill_diamond_alpha((mx as f32 + dx * 3.0).round() as i32, (my as f32 + dy * 3.0).round() as i32, 3, 0xFFFFE45C, a * 0.9);
            }
            WeaponKind::Pulse => {
                fb.fill_rect_alpha(mx - 1, my - 1, 3, 3, col, a);
                fb.fill_rect_alpha((mx as f32 + dx * 3.0).round() as i32, (my as f32 + dy * 3.0).round() as i32, 2, 2, col, a);
            }
        }
    }

    if p.shield {
        let cx = p.x + p.w / 2.0 + ox as f32;
        let cy = p.y + p.h / 2.0 + oy as f32;
        for i in 0..16 {
            let a = (i as f32 / 16.0) * std::f32::consts::TAU + s.time * 1.6;
            fb.fill_rect_alpha((cx + a.cos() * 13.0).round() as i32, (cy + a.sin() * 15.0).round() as i32, 2, 2, 0xFF7CFF9B, 0.5);
        }
    }

    if p.invuln > 0.0 && !p.shield {
        let cx = p.x + p.w / 2.0 + ox as f32;
        let cy = p.y + p.h / 2.0 + oy as f32;
        for i in 0..4 {
            let a = s.time * 9.0 + (i as f32 / 4.0) * std::f32::consts::TAU;
            fb.fill_rect((cx + a.cos() * 12.0).round() as i32, (cy + a.sin() * 13.0).round() as i32, 1, 1, 0xFFFFFFFF);
        }
    }
}

pub fn draw_bullet(fb: &mut FrameBuffer, b: &Bullet, ox: i32, oy: i32) {
    let cx = b.x + b.w / 2.0 + ox as f32;
    let cy = b.y + b.h / 2.0 + oy as f32;
    let icx = cx.round() as i32;
    let icy = cy.round() as i32;
    let spd = (b.vx * b.vx + b.vy * b.vy).sqrt().max(1.0);
    let ux = b.vx / spd;
    let uy = b.vy / spd;

    match b.kind {
        BulletKind::Laser => {
            for k in -9..=9 {
                let px = (cx + ux * k as f32).round() as i32;
                let py = (cy + uy * k as f32).round() as i32;
                fb.fill_rect(px - 1, py - 1, 3, 3, b.color);
                fb.fill_rect(px, py, 2, 2, b.core);
            }
            for k in 10..=16 {
                let px = (cx - ux * k as f32).round() as i32;
                let py = (cy - uy * k as f32).round() as i32;
                fb.fill_rect_alpha(px, py, 2, 2, b.color, 0.35);
            }
        }
        BulletKind::Pulse | BulletKind::Spread => {
            let half = if b.kind == BulletKind::Spread { 2 } else { 4 };
            for k in -half..=half {
                let px = (cx + ux * k as f32).round() as i32;
                let py = (cy + uy * k as f32).round() as i32;
                fb.fill_rect(px - 1, py - 1, 3, 3, b.color);
                fb.fill_rect(px, py, 2, 2, b.core);
            }
            for k in (half + 2)..=(half + 7) {
                let px = (cx - ux * k as f32).round() as i32;
                let py = (cy - uy * k as f32).round() as i32;
                fb.fill_rect_alpha(px, py, 2, 2, b.color, 0.32);
            }
        }
        BulletKind::Orb => {
            fb.fill_circle_alpha(icx, icy, 8, 0xFFFF9A3C, 0.35);
            fb.fill_circle_alpha(icx, icy, 5, 0xFFFF6B3A, 1.0);
            fb.fill_circle_alpha(icx, icy, 2, 0xFFFFE45C, 1.0);
        }
        BulletKind::Acid => {
            fb.fill_circle_alpha(icx, icy, 5, b.color, 0.40);
            fb.fill_circle_alpha(icx, icy, 3, b.color, 1.0);
            fb.fill_rect(icx - 1, icy - 1, 2, 2, b.core);
        }
        BulletKind::Missile => {
            fb.fill_circle_alpha(icx, icy, 5, 0xFFFF9A3C, 0.35);
            fb.fill_rect(icx - 2, icy - 2, 5, 5, b.color);
            fb.fill_rect(icx - 1, icy - 1, 2, 2, b.core);
            let tx = (cx - ux * 5.0).round() as i32;
            let ty = (cy - uy * 5.0).round() as i32;
            fb.fill_rect_alpha(tx - 1, ty - 1, 3, 3, 0xFFCBD5E1, 0.5);
        }
        BulletKind::Beam => {
            for k in -6..=6 {
                let px = (cx + ux * k as f32).round() as i32;
                let py = (cy + uy * k as f32).round() as i32;
                fb.fill_rect(px - 1, py - 1, 3, 3, b.color);
                fb.fill_rect(px, py, 1, 1, b.core);
            }
        }
        BulletKind::Chakram => {
            let r = 4;
            fb.draw_circle_ring_alpha(icx, icy, r + 1, r - 1, b.color, 0.95);
            fb.fill_diamond_alpha(icx, icy, 2, b.core, 1.0);
        }
        BulletKind::Shockwave => {
            fb.fill_rect_alpha(icx - 5, icy - 6, 10, 12, b.color, 0.72);
            fb.fill_rect(icx - 2, icy - 4, 4, 8, b.core);
        }
        BulletKind::Mine => {
            let blink = ((b.t * 14.0) as i32) & 1 == 0;
            fb.fill_circle_alpha(icx, icy, 5, b.color, 0.35);
            fb.fill_diamond_alpha(icx, icy, 3, if blink { 0xFFFF3B5C } else { b.color }, 1.0);
        }
        BulletKind::Boss | BulletKind::Enemy => {
            let r = if b.kind == BulletKind::Boss { 4 } else { 3 };
            fb.fill_circle_alpha(icx, icy, r + 2, b.color, 0.3);
            fb.fill_circle_alpha(icx, icy, r, b.color, 1.0);
            fb.fill_circle_alpha(icx, icy, (r - 2).max(1), b.core, 1.0);
        }
    }
}

pub fn draw_sim_particles(fb: &mut FrameBuffer, s: &RenderSnapshot<'_>, ox: i32, oy: i32) {
    for p in s.particles {
        let k = (p.life / p.max).clamp(0.0, 1.0);
        let x = p.x.round() as i32 + ox;
        let y = p.y.round() as i32 + oy;
        let sz = (p.size as f32 * if p.shape == ParticleShape::Ring { 1.0 + (1.0 - k) * 2.0 } else { k + 0.35 })
            .round()
            .max(1.0) as i32;
        let a = if p.shape == ParticleShape::Ring { k * 0.8 } else { (k * 1.6).min(1.0) };
        match p.shape {
            ParticleShape::Ring => {
                fb.fill_rect_alpha(x - sz, y - sz, sz * 2, 1, p.color, a);
                fb.fill_rect_alpha(x - sz, y + sz, sz * 2, 1, p.color, a);
                fb.fill_rect_alpha(x - sz, y - sz, 1, sz * 2, p.color, a);
                fb.fill_rect_alpha(x + sz, y - sz, 1, sz * 2, p.color, a);
            }
            ParticleShape::Plus => {
                fb.fill_rect_alpha(x - sz, y, sz * 2 + 1, 1, p.color, a);
                fb.fill_rect_alpha(x, y - sz, 1, sz * 2 + 1, p.color, a);
            }
            _ => {
                fb.fill_rect_alpha(x, y, sz, sz, p.color, a);
            }
        }
    }
}
