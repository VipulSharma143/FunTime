use crate::constants::*;
use crate::level::{is_solid, LevelData};
use crate::rng::FastRng;
use crate::types::*;

use super::super::physics::{approach, clamp, ground_ahead, move_body_raw};
use super::{EnemyScratch, PendingBullet};

pub(super) struct EnemyStepCtx<'a> {
    pub(super) dt: f32,
    pub(super) stage: i32,
    pub(super) cam_x: f32,
    pub(super) level: &'a LevelData,
    pub(super) prof: &'a DifficultyProfile,
    pub(super) incoming_threat: &'a [Option<(f32, f32)>; 4],
    pub(super) ex: f32,
    pub(super) ey: f32,
    pub(super) p_cx: f32,
    pub(super) p_cy: f32,
    pub(super) p_vx: f32,
    pub(super) p_vy: f32,
    pub(super) p_facing: i32,
    pub(super) py: f32,
    pub(super) dx: f32,
    pub(super) dy: f32,
    pub(super) dist: f32,
    pub(super) abs_dx: f32,
    pub(super) p_dead: bool,
    pub(super) offscreen_hunter: bool,
}

pub(super) fn step_enemy_behavior(
    e: &mut Enemy,
    kind: EnemyKind,
    ctx: &EnemyStepCtx<'_>,
    rng: &mut FastRng,
    scratch: &mut EnemyScratch,
) {
    let dt = ctx.dt;
    let stage = ctx.stage;
    let cam_x = ctx.cam_x;
    let level = ctx.level;
    let prof = ctx.prof;
    let incoming_threat = ctx.incoming_threat;
    let ex = ctx.ex;
    let ey = ctx.ey;
    let p_cx = ctx.p_cx;
    let p_cy = ctx.p_cy;
    let p_vx = ctx.p_vx;
    let p_vy = ctx.p_vy;
    let p_facing = ctx.p_facing;
    let py = ctx.py;
    let dx = ctx.dx;
    let dy = ctx.dy;
    let dist = ctx.dist;
    let abs_dx = ctx.abs_dx;
    let p_dead = ctx.p_dead;
    let offscreen_hunter = ctx.offscreen_hunter;

    match kind {
        EnemyKind::Trooper => {
            if !p_dead && abs_dx > 14.0 && abs_dx < 260.0 {
                e.dir = if dx > 0.0 { 1 } else { -1 };
            }
            let mut move_v = 0.0;
            if offscreen_hunter {
                e.dir = if dx > 0.0 { 1 } else { -1 };
                move_v = e.dir as f32 * 140.0;
                e.anim_state = EnemyAnimState::FastMove;
            } else if e.burst > 0.0 {
                e.anim_state = EnemyAnimState::Attack;
                e.timer -= dt;
                if e.timer <= 0.0 && !p_dead {
                    e.timer = 0.17;
                    e.burst -= 1.0;
                    let sp = 145.0 + (stage as f32 * 7.0).min(55.0);
                    let bx = ex + e.dir as f32 * 7.0;
                    let by = e.y + 8.0;
                    let (tx, ty) = prof.lead_target(bx, by, p_cx, p_cy, p_vx, p_vy, sp);
                    let tdx = tx - ex;
                    let tdy = ty - by;
                    let tdist = tdx.hypot(tdy).max(1.0);
                    let aim_y = clamp(tdy / tdist, -0.35, 0.35);
                    let norm = (1.0f32).hypot(aim_y);
                    scratch.bullets.push(PendingBullet {
                        x: bx, y: by,
                        vx: (e.dir as f32 / norm) * sp,
                        vy: (aim_y / norm) * sp,
                        w: 6.0, h: 4.0, kind: BulletKind::Enemy,
                        color: 0xFF60A5FA, core: 0xFFFFFFFF, grav: 0.0, life: 2.6,
                    });
                    scratch.puffs.push((bx, by, 0xFF60A5FA, 2));
                    scratch.audio.push(AudioEvent::EnemyShoot);
                }
            } else if !p_dead && abs_dx < 58.0 && dy.abs() < 42.0 {
                move_v = -e.dir as f32 * prof.effective_speed(44.0);
                e.anim_state = EnemyAnimState::Move;
            } else if !p_dead && abs_dx < 230.0 && dy.abs() < 110.0 {
                if e.shoot_t <= 0.25 && e.shoot_t > 0.0 {
                    e.anim_state = EnemyAnimState::Windup;
                } else if e.shoot_t <= 0.0 {
                    e.shoot_t = (1.65 - stage as f32 * 0.06).max(0.85) + rng.f32() * 0.35;
                    e.burst = prof.volley_count(2, 1, 3) as f32;
                    e.timer = 0.05;
                    e.anim_state = EnemyAnimState::Attack;
                } else {
                    move_v = e.dir as f32 * prof.effective_speed(34.0 + stage as f32 * 2.5);
                    e.anim_state = EnemyAnimState::Move;
                }
            } else {
                move_v = e.dir as f32 * prof.effective_speed(30.0);
                e.anim_state = EnemyAnimState::Move;
            }

            e.vy = (e.vy + GRAVITY * dt).min(MAX_FALL);
            e.vx = approach(e.vx, move_v, 700.0 * dt);
            let r = move_body_raw(level, &mut e.x, &mut e.y, e.w, e.h, &mut e.vx, &mut e.vy, &mut e.on_ground, dt, true, false);
            if (r.hit_wall || (e.on_ground && !ground_ahead(level, e, if e.vx >= 0.0 { 1 } else { -1 }))) && !offscreen_hunter {
                e.vx = 0.0;
                if abs_dx > 230.0 {
                    e.dir *= -1;
                }
            }
            e.anim = (e.t * 8.0) as usize % 2;
        }

        EnemyKind::Assassin => {
            let threatened = !p_dead
                && e.on_ground
                && e.ai_cd <= 0.0
                && incoming_threat.iter().flatten().any(|&(bx, by)| (bx - ex).abs() < 56.0 && (by - ey).abs() < 22.0);
            if threatened {
                e.dir = if dx >= 0.0 { 1 } else { -1 };
                e.vx = -e.dir as f32 * 145.0;
                e.vy = -310.0;
                e.on_ground = false;
                e.ai_cd = 1.6;
                e.anim_state = EnemyAnimState::Special;
                e.state_t = 0.0;
                scratch.puffs.push((ex, e.y + e.h, 0xFFFF4FA3, 4));
                scratch.audio.push(AudioEvent::Dash);
            } else if e.anim_state == EnemyAnimState::Windup {
                e.vx = approach(e.vx, 0.0, 900.0 * dt);
                e.telegraph_active = true;
                e.telegraph_x = ex + e.dir as f32 * 64.0;
                e.telegraph_y = ey;
                if e.state_t >= 0.28 {
                    e.anim_state = EnemyAnimState::Attack;
                    e.state_t = 0.0;
                    e.vx = e.dir as f32 * 230.0;
                    e.vy = -90.0;
                    e.on_ground = false;
                    e.telegraph_active = false;
                    e.ai_cd = 1.25;
                    scratch.audio.push(AudioEvent::Dash);
                    scratch.puffs.push((ex, ey, 0xFF4DE2FF, 4));
                }
            } else if e.anim_state == EnemyAnimState::Attack {
                if e.state_t >= 0.28 {
                    e.anim_state = EnemyAnimState::FastMove;
                    e.state_t = 0.0;
                }
            } else {
                if !p_dead && abs_dx > 12.0 {
                    e.dir = if dx > 0.0 { 1 } else { -1 };
                }
                let spd = if offscreen_hunter { 185.0 } else { prof.effective_speed(108.0 + (stage as f32 * 4.0).min(24.0)) };
                if e.on_ground {
                    if !p_dead && abs_dx < 76.0 && dy.abs() < 26.0 && e.ai_cd <= 0.0 {
                        e.anim_state = EnemyAnimState::Windup;
                        e.state_t = 0.0;
                        e.dir = if dx > 0.0 { 1 } else { -1 };
                    } else {
                        e.vx = approach(e.vx, e.dir as f32 * spd, 900.0 * dt);
                        e.anim_state = EnemyAnimState::FastMove;
                        let ahead_c = ((ex + e.dir as f32 * (e.w * 0.5 + 8.0)) / TILE_F).floor() as i32;
                        let wall = is_solid(level.tile_at(ahead_c, (ey / TILE_F).floor() as i32));
                        if wall || !ground_ahead(level, e, e.dir) || (!p_dead && dy < -32.0 && abs_dx < 95.0 && e.hop_t <= 0.0) {
                            e.vy = -440.0;
                            e.on_ground = false;
                            e.hop_t = 1.0;
                        }
                    }
                } else {
                    e.vx = approach(e.vx, e.dir as f32 * spd.max(115.0), 320.0 * dt);
                }
                e.hop_t = (e.hop_t - dt).max(0.0);
            }
            e.vy = (e.vy + GRAVITY * dt).min(MAX_FALL);
            let r = move_body_raw(level, &mut e.x, &mut e.y, e.w, e.h, &mut e.vx, &mut e.vy, &mut e.on_ground, dt, true, false);
            if r.hit_wall && e.anim_state == EnemyAnimState::Attack {
                e.anim_state = EnemyAnimState::Idle;
            }
            e.anim = (e.t * 14.0) as usize % 2;
        }

        EnemyKind::Pyro => {
            if !p_dead && abs_dx > 18.0 {
                e.dir = if dx > 0.0 { 1 } else { -1 };
            }
            if e.anim_state == EnemyAnimState::Windup {
                e.vx = approach(e.vx, 0.0, 600.0 * dt);
                e.telegraph_active = true;
                e.telegraph_x = ex + e.dir as f32 * 26.0;
                e.telegraph_y = e.y + 6.0;
                if e.state_t >= 0.42 {
                    e.telegraph_active = false;
                    e.anim_state = EnemyAnimState::Attack;
                    e.state_t = 0.0;
                    e.shoot_t = (1.9 - stage as f32 * 0.06).max(1.0);
                    if !p_dead {
                        let (tx, ty) = prof.lead_target(ex, e.y + 6.0, p_cx, p_cy, p_vx, p_vy, 130.0);
                        let ldx = tx - ex;
                        let ldy = ty - (e.y + 6.0);
                        let vx = clamp(ldx * 1.15, -170.0, 170.0);
                        let vx = if vx.abs() < 65.0 { e.dir as f32 * 85.0 } else { vx };
                        scratch.bullets.push(PendingBullet {
                            x: ex + e.dir as f32 * 8.0,
                            y: e.y + 6.0,
                            vx,
                            vy: -215.0 + clamp(ldy * 0.6, -70.0, 30.0),
                            w: 7.0, h: 7.0, kind: BulletKind::Acid,
                            color: 0xFFFF9A3C, core: 0xFFFFE45C, grav: 480.0, life: 2.5,
                        });
                        scratch.puffs.push((ex + e.dir as f32 * 9.0, e.y + 6.0, 0xFFFF9A3C, 4));
                        scratch.audio.push(AudioEvent::EnemyShoot);
                    }
                }
            } else if e.anim_state == EnemyAnimState::Attack {
                e.vx = approach(e.vx, 0.0, 600.0 * dt);
                if e.state_t >= 0.25 {
                    e.anim_state = EnemyAnimState::Move;
                    e.state_t = 0.0;
                }
            } else {
                let wants_fire = !p_dead && e.shoot_t <= 0.0 && abs_dx < 210.0 && dy.abs() < 120.0;
                if wants_fire {
                    e.anim_state = EnemyAnimState::Windup;
                    e.state_t = 0.0;
                    scratch.audio.push(AudioEvent::Charge);
                } else {
                    let move_spd = if offscreen_hunter { 120.0 } else if abs_dx > 85.0 { 24.0 } else { 0.0 };
                    e.vx = approach(e.vx, e.dir as f32 * move_spd, 400.0 * dt);
                    e.anim_state = if move_spd > 0.0 { EnemyAnimState::Move } else { EnemyAnimState::Idle };
                }
            }
            e.vy = (e.vy + GRAVITY * dt).min(MAX_FALL);
            let r = move_body_raw(level, &mut e.x, &mut e.y, e.w, e.h, &mut e.vx, &mut e.vy, &mut e.on_ground, dt, true, false);
            if (r.hit_wall || (e.on_ground && !ground_ahead(level, e, e.dir))) && !offscreen_hunter {
                e.vx = 0.0;
            }
            e.anim = (e.t * 6.0) as usize % 2;
        }

        EnemyKind::Crawler => {
            if e.anim_state == EnemyAnimState::Windup {
                e.vx = approach(e.vx, 0.0, 800.0 * dt);
                e.telegraph_active = true;
                e.telegraph_x = ex + e.dir as f32 * 56.0;
                e.telegraph_y = ey;
                if e.state_t >= 0.34 {
                    e.telegraph_active = false;
                    e.anim_state = EnemyAnimState::Attack;
                    e.state_t = 0.0;
                    e.vx = e.dir as f32 * (175.0 + stage as f32 * 5.0);
                    e.vy = -120.0;
                    e.on_ground = false;
                    e.ai_cd = 1.4;
                    scratch.audio.push(AudioEvent::Dash);
                    scratch.puffs.push((ex, e.y + e.h, 0xFFFB7185, 4));
                }
            } else if e.anim_state == EnemyAnimState::Attack {
                if e.state_t >= 0.42 || (e.on_ground && e.vx.abs() < 40.0) {
                    e.anim_state = EnemyAnimState::Move;
                    e.state_t = 0.0;
                }
            } else {
                if !p_dead && abs_dx > 10.0 && (e.hunter || abs_dx < 160.0) {
                    e.dir = if dx > 0.0 { 1 } else { -1 };
                }
                if !p_dead && e.on_ground && e.ai_cd <= 0.0 && abs_dx < 96.0 && dy.abs() < 24.0 {
                    e.anim_state = EnemyAnimState::Windup;
                    e.state_t = 0.0;
                } else {
                    let speed = if offscreen_hunter { 150.0 } else { prof.effective_speed(62.0 + stage as f32 * 3.5) };
                    e.vx = approach(e.vx, e.dir as f32 * speed, 650.0 * dt);
                    e.anim_state = EnemyAnimState::Move;
                }
            }
            e.vy = (e.vy + GRAVITY * dt).min(MAX_FALL);
            let r = move_body_raw(level, &mut e.x, &mut e.y, e.w, e.h, &mut e.vx, &mut e.vy, &mut e.on_ground, dt, true, false);
            if (r.hit_wall || (e.on_ground && !ground_ahead(level, e, e.dir))) && !offscreen_hunter {
                if e.anim_state == EnemyAnimState::Attack {
                    e.vx = 0.0;
                    e.anim_state = EnemyAnimState::Move;
                } else {
                    e.dir *= -1;
                }
            }
            e.anim = (e.t * 13.0) as usize % 2;
        }

        EnemyKind::Stalker => {
            if !e.enraged && e.hp <= e.max_hp * 0.5 {
                e.enraged = true;
                scratch.puffs.push((ex, ey, 0xFFF43F5E, 6));
                scratch.audio.push(AudioEvent::BossRoar);
            }
            if e.anim_state == EnemyAnimState::Windup {
                e.vx = approach(e.vx, 0.0, 700.0 * dt);
                e.telegraph_active = true;
                e.telegraph_x = p_cx;
                e.telegraph_y = p_cy;
                if e.state_t >= if e.enraged { 0.28 } else { 0.42 } {
                    e.telegraph_active = false;
                    e.anim_state = EnemyAnimState::Attack;
                    e.state_t = 0.0;
                    e.dir = if dx >= 0.0 { 1 } else { -1 };
                    let jump_x = clamp(dx * 1.4, -175.0, 175.0);
                    e.vx = if jump_x.abs() < 60.0 { e.dir as f32 * 95.0 } else { jump_x };
                    e.vy = if dy < -24.0 { -450.0 } else { -350.0 };
                    e.on_ground = false;
                    e.ai_cd = if e.enraged { 0.9 } else { 1.4 };
                    scratch.audio.push(AudioEvent::Dash);
                }
            } else {
                if !p_dead && abs_dx > 12.0 && e.on_ground {
                    e.dir = if dx > 0.0 { 1 } else { -1 };
                }
                if !p_dead && e.on_ground && e.ai_cd <= 0.0 && abs_dx < 145.0 && dy.abs() < 110.0 {
                    e.anim_state = EnemyAnimState::Windup;
                    e.state_t = 0.0;
                } else if e.on_ground {
                    let speed = if offscreen_hunter { 150.0 } else if e.enraged { prof.effective_speed(82.0) } else { prof.effective_speed(50.0 + stage as f32 * 2.5) };
                    e.vx = approach(e.vx, e.dir as f32 * speed, 550.0 * dt);
                    e.anim_state = if e.enraged { EnemyAnimState::FastMove } else { EnemyAnimState::Move };
                    if !ground_ahead(level, e, e.dir) && !p_dead {
                        e.vy = -410.0;
                        e.on_ground = false;
                    }
                }
            }

            e.vy = (e.vy + GRAVITY * dt).min(MAX_FALL);
            let r = move_body_raw(level, &mut e.x, &mut e.y, e.w, e.h, &mut e.vx, &mut e.vy, &mut e.on_ground, dt, true, false);
            if r.landed && e.anim_state == EnemyAnimState::Attack {
                scratch.puffs.push((ex, e.y + e.h, 0xFFF43F5E, 6));
                for sdir in [-1.0f32, 1.0] {
                    scratch.bullets.push(PendingBullet {
                        x: ex + sdir * 8.0,
                        y: e.y + e.h - 5.0,
                        vx: sdir * 135.0,
                        vy: 0.0,
                        w: 7.0, h: 7.0, kind: BulletKind::Shockwave,
                        color: 0xFFF43F5E, core: 0xFFFFE45C, grav: 0.0, life: 0.55,
                    });
                }
                e.anim_state = EnemyAnimState::Idle;
                e.state_t = 0.0;
            }
            if r.hit_wall && !offscreen_hunter {
                e.vx = -e.vx * 0.5;
            }
            e.anim = (e.t * if e.enraged { 12.0 } else { 8.0 }) as usize % 2;
        }

        EnemyKind::Skitter => {
            e.vy = (e.vy + GRAVITY * dt).min(MAX_FALL);
            if e.on_ground {
                e.hop_t -= dt;
                let speed = if offscreen_hunter { 150.0 } else { 78.0 + (e.t * 3.0).sin() * 24.0 };
                if !p_dead && abs_dx > 8.0 {
                    e.dir = if dx > 0.0 { 1 } else { -1 };
                }
                e.vx = approach(e.vx, e.dir as f32 * speed, 700.0 * dt);
                e.anim_state = EnemyAnimState::Move;
                if e.hop_t <= 0.0 && !p_dead {
                    e.vy = -310.0 - (e.t * 7.0).sin().abs() * 90.0;
                    e.vx = e.dir as f32 * (95.0 + stage as f32 * 4.0);
                    e.on_ground = false;
                    e.hop_t = 0.45 + rng.f32() * 0.45;
                    e.anim_state = EnemyAnimState::FastMove;
                }
            }
            let r = move_body_raw(level, &mut e.x, &mut e.y, e.w, e.h, &mut e.vx, &mut e.vy, &mut e.on_ground, dt, true, false);
            if r.hit_wall {
                e.dir *= -1;
                e.vx = -e.vx;
            }
            e.anim = (e.t * 15.0) as usize % 2;
        }

        EnemyKind::PsyEye => {
            let threatened = !p_dead
                && e.ai_cd <= 0.0
                && incoming_threat.iter().flatten().any(|&(bx, by)| (bx - ex).abs() < 46.0 && (by - ey).abs() < 28.0);
            if threatened {
                scratch.puffs.push((ex, ey, 0xFFC084FC, 6));
                let shift_x = if ex > p_cx { 52.0 } else { -52.0 };
                let nx = clamp(e.x + shift_x, cam_x + 18.0, cam_x + VIEW_W_F - 34.0);
                let ny = clamp(e.base_y + if rng.f32() < 0.5 { -26.0 } else { 22.0 }, 36.0, 165.0);
                e.x = nx;
                e.y = ny;
                e.home_x = nx + e.w * 0.5;
                e.ai_cd = 2.4;
                e.anim_state = EnemyAnimState::Special;
                e.state_t = 0.0;
                scratch.puffs.push((e.x + e.w * 0.5, e.y + e.h * 0.5, 0xFF4DE2FF, 6));
                scratch.audio.push(AudioEvent::Dash);
            } else {
                e.y = e.base_y + (e.t * 2.5 + e.home_x * 0.02).sin() * 11.0;
                let target = clamp(p_cx - e.w * 0.5 + if dx > 0.0 { -75.0 } else { 75.0 }, e.home_x - 80.0, e.home_x + 80.0);
                e.x += clamp(target - e.x, -44.0 * dt, 44.0 * dt);
                e.dir = if dx > 0.0 { 1 } else { -1 };

                if !p_dead && dist < 245.0 {
                    if e.shoot_t <= 0.35 && e.shoot_t > 0.0 {
                        e.anim_state = EnemyAnimState::Windup;
                        e.telegraph_active = true;
                        e.telegraph_x = p_cx;
                        e.telegraph_y = p_cy;
                    } else if e.shoot_t <= 0.0 {
                        e.telegraph_active = false;
                        e.shoot_t = (2.1 - stage as f32 * 0.07).max(1.1) + rng.f32() * 0.4;
                        e.anim_state = EnemyAnimState::Attack;
                        e.state_t = 0.0;
                        let sp = 135.0 + (stage as f32 * 5.0).min(45.0);
                        let (tx, ty) = prof.lead_target(ex, ey, p_cx, p_cy, p_vx, p_vy, sp);
                        let ldx = tx - ex;
                        let ldy = ty - ey;
                        let len = ldx.hypot(ldy).max(1.0);
                        scratch.bullets.push(PendingBullet {
                            x: e.x + e.w * 0.5,
                            y: e.y + e.h * 0.5,
                            vx: (ldx / len) * sp,
                            vy: (ldy / len) * sp,
                            w: 7.0, h: 7.0, kind: BulletKind::Boss,
                            color: 0xFFC084FC, core: 0xFF4DE2FF, grav: 0.0, life: 3.0,
                        });
                        scratch.audio.push(AudioEvent::EnemyShoot);
                    } else if e.state_t > 0.3 {
                        e.anim_state = EnemyAnimState::Move;
                    }
                } else {
                    e.telegraph_active = false;
                    e.anim_state = EnemyAnimState::Idle;
                }
            }
            e.anim = if e.anim_state == EnemyAnimState::Windup || e.anim_state == EnemyAnimState::Special { 1 } else { 0 };
        }

        EnemyKind::Sentry => {
            e.vy = (e.vy + GRAVITY * dt).min(MAX_FALL);
            e.vx = 0.0;
            move_body_raw(level, &mut e.x, &mut e.y, e.w, e.h, &mut e.vx, &mut e.vy, &mut e.on_ground, dt, true, false);
            if !p_dead && abs_dx > 8.0 {
                e.dir = if dx > 0.0 { 1 } else { -1 };
            }
            if !p_dead && dist < 275.0 {
                if e.burst > 0.0 {
                    e.shielded = false;
                    e.telegraph_active = false;
                    e.anim_state = EnemyAnimState::Attack;
                    e.timer -= dt;
                    if e.timer <= 0.0 {
                        e.timer = 0.14;
                        e.burst -= 1.0;
                        let sp = 175.0 + (stage as f32 * 7.0).min(60.0);
                        let (tx, ty) = prof.lead_target(ex, e.y + 6.0, p_cx, p_cy, p_vx, p_vy, sp);
                        let ldx = tx - ex;
                        let ldy = ty - (e.y + 6.0);
                        let len = ldx.hypot(ldy).max(1.0);
                        scratch.bullets.push(PendingBullet {
                            x: ex + e.dir as f32 * 6.0,
                            y: e.y + 6.0,
                            vx: (ldx / len) * sp,
                            vy: (ldy / len) * sp,
                            w: 8.0, h: 4.0, kind: BulletKind::Beam,
                            color: 0xFFFFB347, core: 0xFFFFFFFF, grav: 0.0, life: 2.8,
                        });
                        scratch.audio.push(AudioEvent::EnemyShoot);
                    }
                } else if e.shoot_t <= 0.55 && e.shoot_t > 0.0 {
                    e.shielded = false;
                    e.anim_state = EnemyAnimState::Windup;
                    e.telegraph_active = true;
                    e.telegraph_x = p_cx;
                    e.telegraph_y = p_cy;
                } else if e.shoot_t <= 0.0 {
                    e.shoot_t = (2.1 - stage as f32 * 0.07).max(1.15);
                    e.burst = prof.volley_count(3, 1, 4) as f32;
                    e.timer = 0.02;
                    e.shielded = false;
                    e.telegraph_active = false;
                    e.anim_state = EnemyAnimState::Attack;
                } else {
                    e.shielded = true;
                    e.telegraph_active = false;
                    e.anim_state = EnemyAnimState::Idle;
                }
            } else {
                e.shielded = true;
                e.telegraph_active = false;
                e.anim_state = EnemyAnimState::Idle;
            }
            e.anim = if e.shielded { 2 } else if e.anim_state == EnemyAnimState::Windup || e.anim_state == EnemyAnimState::Attack { 1 } else { 0 };
        }

        EnemyKind::Drone => {
            let flank_offset = -p_facing as f32 * 44.0;
            let target_x = clamp(p_cx - e.w * 0.5 + flank_offset, e.home_x - 90.0, e.home_x + 90.0);
            let dspd = prof.effective_speed(56.0);
            e.x += clamp(target_x - e.x, -dspd * dt, dspd * dt);
            e.y = e.base_y + (e.t * 3.1 + e.home_x * 0.02).sin() * 12.0;
            e.dir = if dx > 0.0 { 1 } else { -1 };
            e.anim = (e.t * 11.0) as usize % 2;
            e.anim_state = EnemyAnimState::Move;

            if !p_dead && e.shoot_t <= 0.0 && abs_dx < 235.0 && (e.y - py).abs() < 200.0 {
                e.shoot_t = (1.85 - stage as f32 * 0.07).max(0.95) + rng.f32() * 0.35;
                e.anim_state = EnemyAnimState::Attack;
                if abs_dx < 44.0 && e.y < py - 24.0 {
                    scratch.bullets.push(PendingBullet {
                        x: ex, y: e.y + e.h,
                        vx: (dx * 0.5).clamp(-35.0, 35.0),
                        vy: 35.0,
                        w: 7.0, h: 7.0, kind: BulletKind::Mine,
                        color: 0xFF4DE2FF, core: 0xFFFFFFFF, grav: 260.0, life: 2.2,
                    });
                } else {
                    let sp = 128.0 + (stage as f32 * 5.0).min(45.0);
                    let (tx, ty) = prof.lead_target(ex, e.y + e.h - 2.0, p_cx, p_cy, p_vx, p_vy, sp);
                    let ldx = tx - ex;
                    let ldy = ty - (e.y + e.h - 2.0);
                    let len = ldx.hypot(ldy).max(1.0);
                    scratch.bullets.push(PendingBullet {
                        x: ex, y: e.y + e.h - 2.0,
                        vx: (ldx / len) * sp,
                        vy: (ldy / len) * sp,
                        w: 6.0, h: 6.0, kind: BulletKind::Enemy,
                        color: 0xFF67E8F9, core: 0xFFFFFFFF, grav: 0.0, life: 2.8,
                    });
                }
                scratch.audio.push(AudioEvent::EnemyShoot);
            }
        }

        EnemyKind::SporeHulk => {
            if !p_dead && abs_dx > 16.0 {
                e.dir = if dx > 0.0 { 1 } else { -1 };
            }
            if e.anim_state == EnemyAnimState::Windup {
                e.vx = approach(e.vx, 0.0, 500.0 * dt);
                e.telegraph_active = true;
                e.telegraph_x = ex;
                e.telegraph_y = e.y + e.h;
                if e.state_t >= 0.48 {
                    e.telegraph_active = false;
                    e.anim_state = EnemyAnimState::Attack;
                    e.state_t = 0.0;
                    e.shoot_t = (2.2 - stage as f32 * 0.06).max(1.2);
                    scratch.puffs.push((ex, e.y + e.h, 0xFF84CC16, 6));
                    scratch.audio.push(AudioEvent::Explode { big: false });
                    let volley = prof.volley_count(3, 1, 3);
                    let spreads: &[f32] = match volley {
                        1 => &[0.0],
                        2 => &[-55.0, 55.0],
                        _ => &[-95.0, 0.0, 95.0],
                    };
                    for &spread_vx in spreads {
                        scratch.bullets.push(PendingBullet {
                            x: ex + spread_vx * 0.05,
                            y: e.y + 4.0,
                            vx: spread_vx + clamp(dx * 0.35, -55.0, 55.0),
                            vy: -245.0,
                            w: 7.0, h: 7.0, kind: BulletKind::Acid,
                            color: 0xFF84CC16, core: 0xFFBEF264, grav: 460.0, life: 2.6,
                        });
                    }
                }
            } else if e.anim_state == EnemyAnimState::Attack {
                e.vx = 0.0;
                if e.state_t >= 0.35 {
                    e.anim_state = EnemyAnimState::Move;
                    e.state_t = 0.0;
                }
            } else if !p_dead && e.on_ground && e.shoot_t <= 0.0 && abs_dx < 215.0 && dy.abs() < 120.0 {
                e.anim_state = EnemyAnimState::Windup;
                e.state_t = 0.0;
                scratch.audio.push(AudioEvent::Charge);
            } else {
                let speed = if offscreen_hunter { 100.0 } else if abs_dx > 50.0 { 22.0 } else { 0.0 };
                e.vx = approach(e.vx, e.dir as f32 * speed, 300.0 * dt);
                e.anim_state = if speed > 0.0 { EnemyAnimState::Move } else { EnemyAnimState::Idle };
            }
            e.vy = (e.vy + GRAVITY * dt).min(MAX_FALL);
            let r = move_body_raw(level, &mut e.x, &mut e.y, e.w, e.h, &mut e.vx, &mut e.vy, &mut e.on_ground, dt, true, false);
            if (r.hit_wall || (e.on_ground && !ground_ahead(level, e, e.dir))) && !offscreen_hunter {
                e.vx = 0.0;
            }
            e.anim = (e.t * 5.0) as usize % 2;
        }

        EnemyKind::Vespoid => {
            e.dir = if dx > 0.0 { 1 } else { -1 };
            if e.anim_state == EnemyAnimState::Windup {
                e.telegraph_active = true;
                e.telegraph_x = p_cx;
                e.telegraph_y = p_cy;
                if e.state_t >= 0.36 {
                    e.telegraph_active = false;
                    e.anim_state = EnemyAnimState::Attack;
                    e.state_t = 0.0;
                    let len = dist.max(1.0);
                    e.vx = (dx / len) * 165.0;
                    e.vy = (dy / len) * 145.0;
                    scratch.audio.push(AudioEvent::Dash);
                }
            } else if e.anim_state == EnemyAnimState::Attack {
                e.x += e.vx * dt;
                e.y += e.vy * dt;
                if e.state_t >= 0.42 || e.y > GROUND_Y - 24.0 {
                    e.anim_state = EnemyAnimState::Move;
                    e.state_t = 0.0;
                    e.ai_cd = 2.0;
                    if !p_dead {
                        let (tx, ty) = prof.lead_target(ex, ey, p_cx, p_cy, p_vx, p_vy, 140.0);
                        let base_a = (ty - ey).atan2(tx - ex);
                        let offsets: &[f32] = if prof.volley_count(2, 1, 2) <= 1 { &[0.0] } else { &[-0.22, 0.22] };
                        for &off in offsets {
                            let a = base_a + off;
                            scratch.bullets.push(PendingBullet {
                                x: ex, y: ey,
                                vx: a.cos() * 140.0,
                                vy: a.sin() * 140.0,
                                w: 6.0, h: 6.0, kind: BulletKind::Acid,
                                color: 0xFFA3E635, core: 0xFFFFFFFF, grav: 120.0, life: 2.5,
                            });
                        }
                        scratch.audio.push(AudioEvent::EnemyShoot);
                    }
                }
            } else {
                let tx = clamp(p_cx - e.w * 0.5 + (e.t * 2.1).cos() * 64.0, e.home_x - 95.0, e.home_x + 95.0);
                let ty = clamp(e.base_y + (e.t * 3.4).sin() * 14.0, 36.0, 150.0);
                e.x += clamp(tx - e.x, -72.0 * dt, 72.0 * dt);
                e.y += clamp(ty - e.y, -68.0 * dt, 68.0 * dt);
                e.anim_state = EnemyAnimState::FastMove;
                if !p_dead && e.ai_cd <= 0.0 && dist < 190.0 {
                    e.anim_state = EnemyAnimState::Windup;
                    e.state_t = 0.0;
                }
            }
            e.anim = (e.t * 16.0) as usize % 2;
        }

        EnemyKind::Pod => {
            e.y = e.base_y + (e.t * 2.4).sin() * 5.0;
            e.anim = 0;
            e.anim_state = EnemyAnimState::Idle;
        }
    }
}
