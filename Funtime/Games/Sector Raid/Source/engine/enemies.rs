use crate::constants::*;
use crate::level::is_solid;
use crate::types::*;

use super::physics::{approach, clamp, ground_ahead, move_body_raw};
use super::Game;

struct PendingBullet {
    x: f32,
    y: f32,
    vx: f32,
    vy: f32,
    w: f32,
    h: f32,
    kind: BulletKind,
    color: u32,
    core: u32,
    grav: f32,
    life: f32,
}

impl Game {
    pub(super) fn make_enemy(&mut self, kind: EntityKind, cx: f32, top_y: f32, row: i32) -> Enemy {
        let prof = self.difficulty.profile();
        let (w, h, base_hp, score, flying, heavy) = match kind {
            EntityKind::Boss(bk) => {
                let (bw, bh) = bk.size();
                (bw, bh, 0.0, 0, false, true)
            }
            EntityKind::Enemy(k) => {
                let info = k.info();
                (info.w, info.h, info.hp, info.score, k.is_flying(), k.is_heavy())
            }
        };
        let is_boss = matches!(kind, EntityKind::Boss(_));
        let is_pod = matches!(kind, EntityKind::Enemy(EnemyKind::Pod));
        let x = cx - w / 2.0;
        let y = if flying { top_y } else { row as f32 * TILE_F - h };
        let hp_scale = if is_boss { 0.0 } else { ((self.stage - 1).max(0) / 3) as f32 };
        let hp = match kind {
            EntityKind::Boss(bk) => {
                let mult = match bk {
                    BossKind::IronColossus => 28.0 + self.stage as f32 * 5.0,
                    BossKind::GorgonMaw => 34.0 + self.stage as f32 * 5.5,
                    BossKind::VoidArchitect => 30.0 + self.stage as f32 * 5.0,
                    BossKind::CrimsonCommander => 28.0 + self.stage as f32 * 5.0,
                };
                (mult * prof.boss_hp_mul).round().max(18.0)
            }
            EntityKind::Enemy(_) if is_pod => base_hp,
            EntityKind::Enemy(_) => {
                let raw = base_hp + if heavy { hp_scale } else { 0.0 };
                (raw * prof.enemy_hp_mul).round().max(1.0)
            }
        };
        let range = if matches!(kind, EntityKind::Enemy(EnemyKind::Sentry)) || flying || is_boss {
            0.0
        } else if row == GROUND_ROW {
            52.0
        } else {
            24.0
        };
        let id = self.next_id;
        self.next_id += 1;

        Enemy {
            id,
            kind,
            x,
            y,
            w,
            h,
            vx: 0.0,
            vy: 0.0,
            hp,
            max_hp: hp,
            t: self.rng.f32() * 3.0,
            dir: -1,
            base_y: y,
            home_x: cx,
            range,
            on_ground: false,
            hit_flash: 0.0,
            dead: false,
            dead_t: 0.0,
            score,
            shoot_t: (0.85 + self.rng.f32() * 1.15) * prof.fire_cooldown_mul,
            burst: 0.0,
            anim: 0,
            anim_state: EnemyAnimState::Idle,
            state_t: 0.0,
            ai_cd: (0.55 + self.rng.f32() * 0.9) / prof.special_aggression.max(0.3),
            shielded: matches!(kind, EntityKind::Enemy(EnemyKind::Sentry)),
            enraged: false,
            telegraph_active: false,
            telegraph_x: cx,
            telegraph_y: y,
            active: false,
            hop_t: 0.5 + self.rng.f32() * 0.7,
            hunter: false,
            phase: 1,
            state: if is_boss { BossState::Enter } else { BossState::Move },
            timer: 0.0,
            vulnerable: 0.0,
            slam_x: 0.0,
            slam_y: 0.0,
            shots: 0,
        }
    }

    pub(super) fn update_spawner(&mut self, dt: f32) {
        if self.player.dead {
            return;
        }
        let prof = self.difficulty.profile();
        if prof.breather_active {
            return;
        }
        let limit = if self.level.has_boss {
            self.arena_x - VIEW_W_F / 2.0
        } else {
            self.level.width - 240.0
        };
        if self.arena_locked || self.player.x > limit {
            return;
        }
        self.spawn_t -= dt;
        if self.spawn_t > 0.0 {
            return;
        }

        let hunters_alive = self.enemies.iter().filter(|e| e.hunter && !e.dead).count();
        let active_nearby = self
            .enemies
            .iter()
            .filter(|e| !e.dead && e.active && e.kind != EntityKind::Enemy(EnemyKind::Pod))
            .count();
        let hunter_cap = ((spawn_cap(self.stage) as f32) * prof.spawn_cap_mul)
            .round()
            .clamp(1.0, 10.0) as usize;
        let screen_cap = active_screen_cap(self.stage, &prof);
        if hunters_alive >= hunter_cap || active_nearby >= screen_cap {
            self.spawn_t = 0.65;
            return;
        }
        self.spawn_t = spawn_interval(self.stage) * prof.spawn_interval_mul;

        // Progressive directional pacing: Beginner / Easy / Stage 1 early encounters come from ahead
        // rather than surrounding the player from every direction at once.
        const PATTERN: [&str; 6] = ["front", "back", "air", "ambush", "front", "flank"];
        let i = self.spawn_index;
        self.spawn_index += 1;
        let mut side = PATTERN[i % PATTERN.len()];

        let beginner_or_stage1_easy =
            !prof.allow_rear_ambush || (self.stage == 1 && prof.tier <= DifficultyTier::Easy);
        if beginner_or_stage1_easy {
            side = if i % 4 == 2 { "air" } else { "front" };
        } else if matches!(side, "back" | "flank" | "ambush") && self.rng.f32() > prof.flank_chance {
            side = "front";
        }

        match side {
            "air" => {
                let from_left = !beginner_or_stage1_easy
                    && (i / PATTERN.len()) % 2 == 0
                    && self.cam_x > 20.0
                    && self.rng.f32() < prof.flank_chance;
                let x = if from_left { self.cam_x - 16.0 } else { self.cam_x + VIEW_W_F + 16.0 };
                let kind = if self.stage >= 3 && i % 2 == 0 {
                    EnemyKind::Vespoid
                } else if self.stage >= 2 && i % 3 == 0 {
                    EnemyKind::PsyEye
                } else {
                    EnemyKind::Drone
                };
                self.add_hunter(kind, x, Some(88.0 + (i % 3) as f32 * 24.0));
            }
            "ambush" => {
                let off = 112.0 + self.rng.f32() * 55.0;
                let x = if self.clear_ground(self.player.x + off) {
                    Some(self.player.x + off)
                } else if !beginner_or_stage1_easy && self.clear_ground(self.player.x - off) {
                    Some(self.player.x - off)
                } else {
                    None
                };
                if let Some(x) = x {
                    let kind = match self.stage {
                        1 => EnemyKind::Crawler,
                        2 => EnemyKind::Assassin,
                        _ => if i % 2 == 0 { EnemyKind::Stalker } else { EnemyKind::Skitter },
                    };
                    self.add_hunter(kind, x, Some(-16.0));
                }
            }
            "flank" => {
                if let Some(x) = self.edge_x(true).or_else(|| self.edge_x(false)) {
                    if (x - self.player.x).abs() >= 108.0 {
                        let kind = match self.stage {
                            1 => EnemyKind::Crawler,
                            2 => EnemyKind::Assassin,
                            3 => EnemyKind::Crawler,
                            _ => if i % 2 == 0 { EnemyKind::Assassin } else { EnemyKind::Stalker },
                        };
                        self.add_hunter(kind, x, None);
                    }
                }
            }
            _ => {
                let back = side == "back" && !beginner_or_stage1_easy;
                if let Some(x) = self.edge_x(back).or_else(|| self.edge_x(false)) {
                    if (x - self.player.x).abs() >= 108.0 {
                        let kind = match (self.stage, i % 3) {
                            (1, 0) => EnemyKind::Trooper,
                            (1, 1) => EnemyKind::Crawler,
                            (1, _) => EnemyKind::Skitter,
                            (2, 0) => EnemyKind::Trooper,
                            (2, 1) => EnemyKind::Assassin,
                            (2, _) => EnemyKind::Crawler,
                            (_, 0) => EnemyKind::Pyro,
                            (_, 1) => EnemyKind::Assassin,
                            (_, _) => EnemyKind::Crawler,
                        };
                        self.add_hunter(kind, x, None);
                    }
                }
            }
        }
    }

    fn clear_ground(&self, x: f32) -> bool {
        if x < 16.0 || x > self.level.width - 80.0 {
            return false;
        }
        let c = (x / TILE_F).floor() as i32;
        is_solid(self.level.tile_at(c, GROUND_ROW)) && self.level.tile_at(c, GROUND_ROW - 1) == 0
    }

    fn edge_x(&self, back: bool) -> Option<f32> {
        let d = if back { -1.0 } else { 1.0 };
        let start = if back { self.cam_x - 16.0 } else { self.cam_x + VIEW_W_F + 16.0 };
        for i in 0..8 {
            let x = start + d * i as f32 * TILE_F;
            if self.clear_ground(x) {
                return Some(x);
            }
        }
        None
    }

    pub(super) fn add_hunter(&mut self, kind: EnemyKind, x: f32, top_y: Option<f32>) {
        let mut e = self.make_enemy(EntityKind::Enemy(kind), x, top_y.unwrap_or(0.0), GROUND_ROW);
        if let Some(ty) = top_y {
            e.y = ty;
            e.base_y = ty;
        }
        e.hunter = true;
        e.active = true;
        e.dir = if self.player.x > x { 1 } else { -1 };
        self.enemies.push(e);
    }

    pub(super) fn update_enemies(&mut self, dt: f32) {
        let prof = self.difficulty.profile();
        let mut pending_bullets: Vec<PendingBullet> = Vec::with_capacity(16);
        let mut pending_puffs: Vec<(f32, f32, u32, usize)> = Vec::with_capacity(12);
        let mut pending_audio: Vec<AudioEvent> = Vec::with_capacity(8);
        let mut death_bursts: Vec<(f32, f32, f32, f32)> = Vec::new();

        let px = self.player.x;
        let py = self.player.y;
        let pw = self.player.w;
        let ph = self.player.h;
        let p_cx = px + pw * 0.5;
        let p_cy = py + ph * 0.5;
        let p_vx = self.player.vx;
        let p_vy = self.player.vy;
        let p_dead = self.player.dead;

        // Pre-count enemies already winding up or attacking to prevent simultaneous multi-directional overwhelm
        let current_attackers = self
            .enemies
            .iter()
            .filter(|e| !e.dead && e.active && matches!(e.anim_state, EnemyAnimState::Windup | EnemyAnimState::Attack))
            .count();
        let mut attacker_budget = prof.max_simultaneous_attackers.saturating_sub(current_attackers);

        // Pre-collect active friendly bullet positions near enemies so agile enemies (Assassin/PsyEye) can react!
        let mut incoming_threat: [Option<(f32, f32)>; 4] = [None; 4];
        let mut threat_count = 0usize;
        if prof.special_aggression >= 0.45 {
            for b in &self.bullets {
                if b.friendly && threat_count < 4 {
                    incoming_threat[threat_count] = Some((b.x + b.w * 0.5, b.y + b.h * 0.5));
                    threat_count += 1;
                }
            }
        }

        for e in &mut self.enemies {
            if e.dead {
                e.dead_t += dt;
                e.anim_state = EnemyAnimState::Dead;
                e.telegraph_active = false;
                continue;
            }
            if !e.active {
                if e.x > self.cam_x - 60.0 && e.x < self.cam_x + VIEW_W_F + 70.0 {
                    e.active = true;
                } else {
                    continue;
                }
            }
            let margin = if e.hunter { 150.0 } else { 260.0 };
            if e.x < self.cam_x - margin || e.x > self.cam_x + VIEW_W_F + margin {
                if e.hunter {
                    e.dead = true;
                    e.dead_t = 1.0;
                }
                e.active = false;
                continue;
            }

            e.t += dt;
            e.state_t += dt;
            e.hit_flash = (e.hit_flash - dt).max(0.0);
            // Adaptive cooldown pacing: higher fire_cooldown_mul gives struggling/Beginner players more breathing room.
            e.shoot_t -= dt / prof.fire_cooldown_mul.max(0.5);
            e.ai_cd = (e.ai_cd - dt * prof.special_aggression).max(0.0);

            let prev_state = e.anim_state;
            let EntityKind::Enemy(kind) = e.kind else {
                continue;
            };

            let ex = e.x + e.w * 0.5;
            let ey = e.y + e.h * 0.5;
            let dx = p_cx - ex;
            let dy = p_cy - ey;
            let dist = dx.hypot(dy);
            let abs_dx = dx.abs();
            let offscreen_hunter = e.hunter && (e.x + e.w < self.cam_x || e.x > self.cam_x + VIEW_W_F);

            // Prevent sudden close-range ambush shots immediately after respawn/restart breather
            if prof.breather_active && dist < 145.0 && e.shoot_t <= 0.15 {
                e.shoot_t = 0.65;
            }
            // Hold back extra regular enemies from attacking all at once beyond attacker_budget
            if attacker_budget == 0
                && !matches!(prev_state, EnemyAnimState::Windup | EnemyAnimState::Attack)
            {
                if e.shoot_t <= 0.05 {
                    e.shoot_t = 0.25;
                }
                if e.ai_cd <= 0.05 {
                    e.ai_cd = 0.30;
                }
            }

            if e.hunter && kind.is_flying() {
                e.home_x = approach(e.home_x, p_cx, 58.0 * dt);
            }

            // Brief hurt stagger reaction for non-heavy grounded enemies
            if e.hit_flash > 0.04 && !kind.is_heavy() && !kind.is_flying() && e.anim_state != EnemyAnimState::Special {
                e.anim_state = EnemyAnimState::Hurt;
            }

            match kind {
                EnemyKind::Trooper => {
                    // Humanoid soldier: patrols, braces into crouch before 2-round burst, retreats if player crowds
                    if !p_dead && abs_dx > 14.0 && abs_dx < 260.0 {
                        e.dir = if dx > 0.0 { 1 } else { -1 };
                    }
                    let mut move_v = 0.0;
                    if offscreen_hunter {
                        e.dir = if dx > 0.0 { 1 } else { -1 };
                        move_v = e.dir as f32 * 140.0;
                        e.anim_state = EnemyAnimState::FastMove;
                    } else if e.burst > 0.0 {
                        // Bracing crouch while firing adaptive volley (leads moving player at higher difficulty)
                        e.anim_state = EnemyAnimState::Attack;
                        e.timer -= dt;
                        if e.timer <= 0.0 && !p_dead {
                            e.timer = 0.17;
                            e.burst -= 1.0;
                            let sp = 145.0 + (self.stage as f32 * 7.0).min(55.0);
                            let bx = ex + e.dir as f32 * 7.0;
                            let by = e.y + 8.0;
                            let (tx, ty) = prof.lead_target(bx, by, p_cx, p_cy, p_vx, p_vy, sp);
                            let tdx = tx - ex;
                            let tdy = ty - by;
                            let tdist = tdx.hypot(tdy).max(1.0);
                            let aim_y = clamp(tdy / tdist, -0.35, 0.35);
                            let norm = (1.0f32).hypot(aim_y);
                            pending_bullets.push(PendingBullet {
                                x: bx, y: by,
                                vx: (e.dir as f32 / norm) * sp,
                                vy: (aim_y / norm) * sp,
                                w: 6.0, h: 4.0, kind: BulletKind::Enemy,
                                color: 0xFF60A5FA, core: 0xFFFFFFFF, grav: 0.0, life: 2.6,
                            });
                            pending_puffs.push((bx, by, 0xFF60A5FA, 2));
                            pending_audio.push(AudioEvent::EnemyShoot);
                        }
                    } else if !p_dead && abs_dx < 58.0 && dy.abs() < 42.0 {
                        // Tactical backstep if player crowds
                        move_v = -e.dir as f32 * prof.effective_speed(44.0);
                        e.anim_state = EnemyAnimState::Move;
                    } else if !p_dead && abs_dx < 230.0 && dy.abs() < 110.0 {
                        if e.shoot_t <= 0.25 && e.shoot_t > 0.0 {
                            e.anim_state = EnemyAnimState::Windup;
                        } else if e.shoot_t <= 0.0 {
                            e.shoot_t = (1.65 - self.stage as f32 * 0.06).max(0.85) + self.rng.f32() * 0.35;
                            e.burst = prof.volley_count(2, 1, 3) as f32;
                            e.timer = 0.05;
                            e.anim_state = EnemyAnimState::Attack;
                        } else {
                            move_v = e.dir as f32 * prof.effective_speed(34.0 + self.stage as f32 * 2.5);
                            e.anim_state = EnemyAnimState::Move;
                        }
                    } else {
                        move_v = e.dir as f32 * prof.effective_speed(30.0);
                        e.anim_state = EnemyAnimState::Move;
                    }

                    e.vy = (e.vy + GRAVITY * dt).min(MAX_FALL);
                    e.vx = approach(e.vx, move_v, 700.0 * dt);
                    let r = move_body_raw(&self.level, &mut e.x, &mut e.y, e.w, e.h, &mut e.vx, &mut e.vy, &mut e.on_ground, dt, true, false);
                    if (r.hit_wall || (e.on_ground && !ground_ahead(&self.level, e, if e.vx >= 0.0 { 1 } else { -1 }))) && !offscreen_hunter {
                        e.vx = 0.0;
                        if abs_dx > 230.0 {
                            e.dir *= -1;
                        }
                    }
                    e.anim = (e.t * 8.0) as usize % 2;
                }

                EnemyKind::Assassin => {
                    // Ultra-agile humanoid: sprints, leaps onto catwalks, backflips when shot at, dash-lunges with blade!
                    let threatened = !p_dead
                        && e.on_ground
                        && e.ai_cd <= 0.0
                        && incoming_threat.iter().flatten().any(|&(bx, by)| (bx - ex).abs() < 56.0 && (by - ey).abs() < 22.0);
                    if threatened {
                        // Dodge vault backward!
                        e.dir = if dx >= 0.0 { 1 } else { -1 };
                        e.vx = -e.dir as f32 * 145.0;
                        e.vy = -310.0;
                        e.on_ground = false;
                        e.ai_cd = 1.6;
                        e.anim_state = EnemyAnimState::Special;
                        e.state_t = 0.0;
                        pending_puffs.push((ex, e.y + e.h, 0xFFFF4FA3, 4));
                        pending_audio.push(AudioEvent::Dash);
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
                            pending_audio.push(AudioEvent::Dash);
                            pending_puffs.push((ex, ey, 0xFF4DE2FF, 4));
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
                        let spd = if offscreen_hunter { 185.0 } else { prof.effective_speed(108.0 + (self.stage as f32 * 4.0).min(24.0)) };
                        if e.on_ground {
                            if !p_dead && abs_dx < 76.0 && dy.abs() < 26.0 && e.ai_cd <= 0.0 {
                                e.anim_state = EnemyAnimState::Windup;
                                e.state_t = 0.0;
                                e.dir = if dx > 0.0 { 1 } else { -1 };
                            } else {
                                e.vx = approach(e.vx, e.dir as f32 * spd, 900.0 * dt);
                                e.anim_state = EnemyAnimState::FastMove;
                                // Jump upward onto catwalks or across pits!
                                let ahead_c = ((ex + e.dir as f32 * (e.w * 0.5 + 8.0)) / TILE_F).floor() as i32;
                                let wall = is_solid(self.level.tile_at(ahead_c, (ey / TILE_F).floor() as i32));
                                if wall || !ground_ahead(&self.level, e, e.dir) || (!p_dead && dy < -32.0 && abs_dx < 95.0 && e.hop_t <= 0.0) {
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
                    let r = move_body_raw(&self.level, &mut e.x, &mut e.y, e.w, e.h, &mut e.vx, &mut e.vy, &mut e.on_ground, dt, true, false);
                    if r.hit_wall && e.anim_state == EnemyAnimState::Attack {
                        e.anim_state = EnemyAnimState::Idle;
                    }
                    e.anim = (e.t * 14.0) as usize % 2;
                }

                EnemyKind::Pyro => {
                    // Heavy slow incinerator: advances steadily, telegraphs orange fuel jet, lobs gravity plasma grenades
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
                            e.shoot_t = (1.9 - self.stage as f32 * 0.06).max(1.0);
                            if !p_dead {
                                let (tx, ty) = prof.lead_target(ex, e.y + 6.0, p_cx, p_cy, p_vx, p_vy, 130.0);
                                let ldx = tx - ex;
                                let ldy = ty - (e.y + 6.0);
                                let vx = clamp(ldx * 1.15, -170.0, 170.0);
                                let vx = if vx.abs() < 65.0 { e.dir as f32 * 85.0 } else { vx };
                                pending_bullets.push(PendingBullet {
                                    x: ex + e.dir as f32 * 8.0,
                                    y: e.y + 6.0,
                                    vx,
                                    vy: -215.0 + clamp(ldy * 0.6, -70.0, 30.0),
                                    w: 7.0, h: 7.0, kind: BulletKind::Acid,
                                    color: 0xFFFF9A3C, core: 0xFFFFE45C, grav: 480.0, life: 2.5,
                                });
                                pending_puffs.push((ex + e.dir as f32 * 9.0, e.y + 6.0, 0xFFFF9A3C, 4));
                                pending_audio.push(AudioEvent::EnemyShoot);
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
                            pending_audio.push(AudioEvent::Charge);
                        } else {
                            let move_spd = if offscreen_hunter { 120.0 } else if abs_dx > 85.0 { 24.0 } else { 0.0 };
                            e.vx = approach(e.vx, e.dir as f32 * move_spd, 400.0 * dt);
                            e.anim_state = if move_spd > 0.0 { EnemyAnimState::Move } else { EnemyAnimState::Idle };
                        }
                    }
                    e.vy = (e.vy + GRAVITY * dt).min(MAX_FALL);
                    let r = move_body_raw(&self.level, &mut e.x, &mut e.y, e.w, e.h, &mut e.vx, &mut e.vy, &mut e.on_ground, dt, true, false);
                    if (r.hit_wall || (e.on_ground && !ground_ahead(&self.level, e, e.dir))) && !offscreen_hunter {
                        e.vx = 0.0;
                    }
                    e.anim = (e.t * 6.0) as usize % 2;
                }

                EnemyKind::Crawler => {
                    // Low monster: scurries along floors, telegraphs crouch, then charges at high speed!
                    if e.anim_state == EnemyAnimState::Windup {
                        e.vx = approach(e.vx, 0.0, 800.0 * dt);
                        e.telegraph_active = true;
                        e.telegraph_x = ex + e.dir as f32 * 56.0;
                        e.telegraph_y = ey;
                        if e.state_t >= 0.34 {
                            e.telegraph_active = false;
                            e.anim_state = EnemyAnimState::Attack;
                            e.state_t = 0.0;
                            e.vx = e.dir as f32 * (175.0 + self.stage as f32 * 5.0);
                            e.vy = -120.0;
                            e.on_ground = false;
                            e.ai_cd = 1.4;
                            pending_audio.push(AudioEvent::Dash);
                            pending_puffs.push((ex, e.y + e.h, 0xFFFB7185, 4));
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
                            let speed = if offscreen_hunter { 150.0 } else { prof.effective_speed(62.0 + self.stage as f32 * 3.5) };
                            e.vx = approach(e.vx, e.dir as f32 * speed, 650.0 * dt);
                            e.anim_state = EnemyAnimState::Move;
                        }
                    }
                    e.vy = (e.vy + GRAVITY * dt).min(MAX_FALL);
                    let r = move_body_raw(&self.level, &mut e.x, &mut e.y, e.w, e.h, &mut e.vx, &mut e.vy, &mut e.on_ground, dt, true, false);
                    if (r.hit_wall || (e.on_ground && !ground_ahead(&self.level, e, e.dir))) && !offscreen_hunter {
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
                    // Tall terrifying predator: stalks, pounces across gaps/catwalks, slams shockwave, enrages below 50% HP
                    if !e.enraged && e.hp <= e.max_hp * 0.5 {
                        e.enraged = true;
                        pending_puffs.push((ex, ey, 0xFFF43F5E, 6));
                        pending_audio.push(AudioEvent::BossRoar);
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
                            pending_audio.push(AudioEvent::Dash);
                        }
                    } else {
                        if !p_dead && abs_dx > 12.0 && e.on_ground {
                            e.dir = if dx > 0.0 { 1 } else { -1 };
                        }
                        if !p_dead && e.on_ground && e.ai_cd <= 0.0 && abs_dx < 145.0 && dy.abs() < 110.0 {
                            e.anim_state = EnemyAnimState::Windup;
                            e.state_t = 0.0;
                        } else if e.on_ground {
                            let speed = if offscreen_hunter { 150.0 } else if e.enraged { prof.effective_speed(82.0) } else { prof.effective_speed(50.0 + self.stage as f32 * 2.5) };
                            e.vx = approach(e.vx, e.dir as f32 * speed, 550.0 * dt);
                            e.anim_state = if e.enraged { EnemyAnimState::FastMove } else { EnemyAnimState::Move };
                            if !ground_ahead(&self.level, e, e.dir) && !p_dead {
                                // Leap across pits instead of turning around!
                                e.vy = -410.0;
                                e.on_ground = false;
                            }
                        }
                    }

                    e.vy = (e.vy + GRAVITY * dt).min(MAX_FALL);
                    let r = move_body_raw(&self.level, &mut e.x, &mut e.y, e.w, e.h, &mut e.vx, &mut e.vy, &mut e.on_ground, dt, true, false);
                    if r.landed && e.anim_state == EnemyAnimState::Attack {
                        // Heavy claw-slam releases two short ground shock sparks!
                        pending_puffs.push((ex, e.y + e.h, 0xFFF43F5E, 6));
                        for sdir in [-1.0f32, 1.0] {
                            pending_bullets.push(PendingBullet {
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
                    // Erratic alien parasite: scurries & hops in unpredictable arcs toward player, pops acid on death!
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
                            e.vx = e.dir as f32 * (95.0 + self.stage as f32 * 4.0);
                            e.on_ground = false;
                            e.hop_t = 0.45 + self.rng.f32() * 0.45;
                            e.anim_state = EnemyAnimState::FastMove;
                        }
                    }
                    let r = move_body_raw(&self.level, &mut e.x, &mut e.y, e.w, e.h, &mut e.vx, &mut e.vy, &mut e.on_ground, dt, true, false);
                    if r.hit_wall {
                        e.dir *= -1;
                        e.vx = -e.vx;
                    }
                    e.anim = (e.t * 15.0) as usize % 2;
                }

                EnemyKind::PsyEye => {
                    // Floating psychic alien: hovers smoothly, blinks/teleports away when threatened, fires aimed psychic bolts
                    let threatened = !p_dead
                        && e.ai_cd <= 0.0
                        && incoming_threat.iter().flatten().any(|&(bx, by)| (bx - ex).abs() < 46.0 && (by - ey).abs() < 28.0);
                    if threatened {
                        // Phase teleport laterally/vertically with ring burst!
                        pending_puffs.push((ex, ey, 0xFFC084FC, 6));
                        let shift_x = if ex > p_cx { 52.0 } else { -52.0 };
                        let nx = clamp(e.x + shift_x, self.cam_x + 18.0, self.cam_x + VIEW_W_F - 34.0);
                        let ny = clamp(e.base_y + if self.rng.f32() < 0.5 { -26.0 } else { 22.0 }, 36.0, 165.0);
                        e.x = nx;
                        e.y = ny;
                        e.home_x = nx + e.w * 0.5;
                        e.ai_cd = 2.4;
                        e.anim_state = EnemyAnimState::Special;
                        e.state_t = 0.0;
                        pending_puffs.push((e.x + e.w * 0.5, e.y + e.h * 0.5, 0xFF4DE2FF, 6));
                        pending_audio.push(AudioEvent::Dash);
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
                                e.shoot_t = (2.1 - self.stage as f32 * 0.07).max(1.1) + self.rng.f32() * 0.4;
                                e.anim_state = EnemyAnimState::Attack;
                                e.state_t = 0.0;
                                let sp = 135.0 + (self.stage as f32 * 5.0).min(45.0);
                                let (tx, ty) = prof.lead_target(ex, ey, p_cx, p_cy, p_vx, p_vy, sp);
                                let ldx = tx - ex;
                                let ldy = ty - ey;
                                let len = ldx.hypot(ldy).max(1.0);
                                pending_bullets.push(PendingBullet {
                                    x: e.x + e.w * 0.5,
                                    y: e.y + e.h * 0.5,
                                    vx: (ldx / len) * sp,
                                    vy: (ldy / len) * sp,
                                    w: 7.0, h: 7.0, kind: BulletKind::Boss,
                                    color: 0xFFC084FC, core: 0xFF4DE2FF, grav: 0.0, life: 3.0,
                                });
                                pending_audio.push(AudioEvent::EnemyShoot);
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
                    // Armored Rail Turret: cycles front shield, locks red laser sight telegraph, then fires high-speed 3-burst
                    e.vy = (e.vy + GRAVITY * dt).min(MAX_FALL);
                    e.vx = 0.0;
                    move_body_raw(&self.level, &mut e.x, &mut e.y, e.w, e.h, &mut e.vx, &mut e.vy, &mut e.on_ground, dt, true, false);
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
                                let sp = 175.0 + (self.stage as f32 * 7.0).min(60.0);
                                let (tx, ty) = prof.lead_target(ex, e.y + 6.0, p_cx, p_cy, p_vx, p_vy, sp);
                                let ldx = tx - ex;
                                let ldy = ty - (e.y + 6.0);
                                let len = ldx.hypot(ldy).max(1.0);
                                pending_bullets.push(PendingBullet {
                                    x: ex + e.dir as f32 * 6.0,
                                    y: e.y + 6.0,
                                    vx: (ldx / len) * sp,
                                    vy: (ldy / len) * sp,
                                    w: 8.0, h: 4.0, kind: BulletKind::Beam,
                                    color: 0xFFFFB347, core: 0xFFFFFFFF, grav: 0.0, life: 2.8,
                                });
                                pending_audio.push(AudioEvent::EnemyShoot);
                            }
                        } else if e.shoot_t <= 0.55 && e.shoot_t > 0.0 {
                            // Opens armor hatch & projects laser sight warning before firing!
                            e.shielded = false;
                            e.anim_state = EnemyAnimState::Windup;
                            e.telegraph_active = true;
                            e.telegraph_x = p_cx;
                            e.telegraph_y = p_cy;
                        } else if e.shoot_t <= 0.0 {
                            e.shoot_t = (2.1 - self.stage as f32 * 0.07).max(1.15);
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
                    // Tactical Hunter Drone: swoops overhead & behind player, drops gravity plasma bombs when aligned
                    let flank_offset = -self.player.facing as f32 * 44.0;
                    let target_x = clamp(p_cx - e.w * 0.5 + flank_offset, e.home_x - 90.0, e.home_x + 90.0);
                    let dspd = prof.effective_speed(56.0);
                    e.x += clamp(target_x - e.x, -dspd * dt, dspd * dt);
                    e.y = e.base_y + (e.t * 3.1 + e.home_x * 0.02).sin() * 12.0;
                    e.dir = if dx > 0.0 { 1 } else { -1 };
                    e.anim = (e.t * 11.0) as usize % 2;
                    e.anim_state = EnemyAnimState::Move;

                    if !p_dead && e.shoot_t <= 0.0 && abs_dx < 235.0 && (e.y - py).abs() < 200.0 {
                        e.shoot_t = (1.85 - self.stage as f32 * 0.07).max(0.95) + self.rng.f32() * 0.35;
                        e.anim_state = EnemyAnimState::Attack;
                        if abs_dx < 44.0 && e.y < py - 24.0 {
                            // Drop gravity plasma mine right above player!
                            pending_bullets.push(PendingBullet {
                                x: ex, y: e.y + e.h,
                                vx: (dx * 0.5).clamp(-35.0, 35.0),
                                vy: 35.0,
                                w: 7.0, h: 7.0, kind: BulletKind::Mine,
                                color: 0xFF4DE2FF, core: 0xFFFFFFFF, grav: 260.0, life: 2.2,
                            });
                        } else {
                            let sp = 128.0 + (self.stage as f32 * 5.0).min(45.0);
                            let (tx, ty) = prof.lead_target(ex, e.y + e.h - 2.0, p_cx, p_cy, p_vx, p_vy, sp);
                            let ldx = tx - ex;
                            let ldy = ty - (e.y + e.h - 2.0);
                            let len = ldx.hypot(ldy).max(1.0);
                            pending_bullets.push(PendingBullet {
                                x: ex, y: e.y + e.h - 2.0,
                                vx: (ldx / len) * sp,
                                vy: (ldy / len) * sp,
                                w: 6.0, h: 6.0, kind: BulletKind::Enemy,
                                color: 0xFF67E8F9, core: 0xFFFFFFFF, grav: 0.0, life: 2.8,
                            });
                        }
                        pending_audio.push(AudioEvent::EnemyShoot);
                    }
                }

                EnemyKind::SporeHulk => {
                    // Slow heavy mutant: stomps forward, telegraphs swell, slams ground launching 3 arcing acid spore globs!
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
                            e.shoot_t = (2.2 - self.stage as f32 * 0.06).max(1.2);
                            pending_puffs.push((ex, e.y + e.h, 0xFF84CC16, 6));
                            pending_audio.push(AudioEvent::Explode { big: false });
                            let volley = prof.volley_count(3, 1, 3);
                            let spreads: &[f32] = match volley {
                                1 => &[0.0],
                                2 => &[-55.0, 55.0],
                                _ => &[-95.0, 0.0, 95.0],
                            };
                            for &spread_vx in spreads {
                                pending_bullets.push(PendingBullet {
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
                        pending_audio.push(AudioEvent::Charge);
                    } else {
                        let speed = if offscreen_hunter { 100.0 } else if abs_dx > 50.0 { 22.0 } else { 0.0 };
                        e.vx = approach(e.vx, e.dir as f32 * speed, 300.0 * dt);
                        e.anim_state = if speed > 0.0 { EnemyAnimState::Move } else { EnemyAnimState::Idle };
                    }
                    e.vy = (e.vy + GRAVITY * dt).min(MAX_FALL);
                    let r = move_body_raw(&self.level, &mut e.x, &mut e.y, e.w, e.h, &mut e.vx, &mut e.vy, &mut e.on_ground, dt, true, false);
                    if (r.hit_wall || (e.on_ground && !ground_ahead(&self.level, e, e.dir))) && !offscreen_hunter {
                        e.vx = 0.0;
                    }
                    e.anim = (e.t * 5.0) as usize % 2;
                }

                EnemyKind::Vespoid => {
                    // Winged mutant chimera: swoop-dives toward player with warning line, pulls up firing 2-way acid!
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
                            pending_audio.push(AudioEvent::Dash);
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
                                    pending_bullets.push(PendingBullet {
                                        x: ex, y: ey,
                                        vx: a.cos() * 140.0,
                                        vy: a.sin() * 140.0,
                                        w: 6.0, h: 6.0, kind: BulletKind::Acid,
                                        color: 0xFFA3E635, core: 0xFFFFFFFF, grav: 120.0, life: 2.5,
                                    });
                                }
                                pending_audio.push(AudioEvent::EnemyShoot);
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

            if e.y > VIEW_H_F + 40.0 {
                e.dead = true;
                e.dead_t = 1.0;
            }
            if !matches!(prev_state, EnemyAnimState::Windup | EnemyAnimState::Attack)
                && matches!(e.anim_state, EnemyAnimState::Windup | EnemyAnimState::Attack)
            {
                attacker_budget = attacker_budget.saturating_sub(1);
            }
            if e.dead && kind == EnemyKind::Skitter && e.dead_t < 0.05 {
                death_bursts.push((ex, ey, 0.0, 0.0));
            }
        }

        let spd_mul = prof.projectile_speed_mul;
        for pb in pending_bullets {
            let (vx, vy) = if pb.grav == 0.0 {
                (pb.vx * spd_mul, pb.vy * spd_mul)
            } else {
                (pb.vx * spd_mul.clamp(0.82, 1.12), pb.vy)
            };
            self.add_bullet(pb.x, pb.y, vx, vy, pb.w, pb.h, 1.0, pb.kind, pb.color, pb.core, 0, pb.grav, pb.life);
        }
        for (x, y, col, count) in pending_puffs {
            self.puff(x, y, col, count);
        }
        for (x, y, _, _) in death_bursts {
            for vx in [-70.0f32, 70.0] {
                self.add_bullet(x, y, vx, -140.0, 5.0, 5.0, 1.0, BulletKind::Acid, 0xFF38BDF8, 0xFFFFFFFF, 0, 380.0, 1.4);
            }
        }
        for ev in pending_audio {
            self.audio_events.push(ev);
        }
    }

    pub(super) fn damage_enemy_by_idx(&mut self, idx: usize, dmg: f32, bullet_vx: f32, piercing: bool) {
        if self.enemies[idx].dead {
            return;
        }
        // Check directional armor shield (Sentry turret blocks frontal non-piercing shots when shielded)
        let e = &self.enemies[idx];
        let hit_from_front = (bullet_vx > 0.0 && e.dir < 0) || (bullet_vx < 0.0 && e.dir > 0);
        if e.shielded && hit_from_front && !piercing {
            let fx = e.x + e.w * 0.5 + e.dir as f32 * 7.0;
            let fy = e.y + e.h * 0.5;
            self.audio_events.push(AudioEvent::ShieldBlock);
            self.burst(fx, fy, 0xFF4DE2FF, 5, 110.0, ParticleShape::Sq);
            return;
        }

        self.enemies[idx].hp -= dmg;
        self.enemies[idx].hit_flash = 0.1;

        // Subtle physical knockback on non-heavy enemies
        let is_heavy = match self.enemies[idx].kind {
            EntityKind::Enemy(k) => k.is_heavy() || k == EnemyKind::Pod,
            EntityKind::Boss(_) => true,
        };
        if !is_heavy && bullet_vx.abs() > 1.0 {
            self.enemies[idx].vx += bullet_vx.signum() * 34.0;
        }

        if self.enemies[idx].hp <= 0.0 {
            self.kill_enemy_idx(idx);
        } else {
            let cx = self.enemies[idx].x + self.enemies[idx].w / 2.0;
            let cy = self.enemies[idx].y + self.enemies[idx].h / 2.0;
            let hit_col = match self.enemies[idx].kind {
                EntityKind::Enemy(k) => k.category().blood_color(),
                EntityKind::Boss(_) => 0xFFFFFFFF,
            };
            self.audio_events.push(AudioEvent::Hit);
            self.burst(cx, cy, hit_col, 4, 95.0, ParticleShape::Sq);
        }
    }

    fn kill_enemy_idx(&mut self, idx: usize) {
        if self.enemies[idx].dead {
            return;
        }
        self.enemies[idx].dead = true;
        self.enemies[idx].dead_t = 0.0;
        self.enemies[idx].anim_state = EnemyAnimState::Dead;
        self.enemies[idx].telegraph_active = false;
        let cx = self.enemies[idx].x + self.enemies[idx].w / 2.0;
        let cy = self.enemies[idx].y + self.enemies[idx].h / 2.0;
        let score = self.enemies[idx].score;
        let kind = self.enemies[idx].kind;
        let (col, blood_col) = match kind {
            EntityKind::Enemy(k) => (k.info().color, k.category().blood_color()),
            EntityKind::Boss(bk) => (bk.core_color(), bk.category().blood_color()),
        };
        self.burst(cx, cy, col, 12, 185.0, ParticleShape::Shard);
        self.burst(cx, cy, blood_col, 7, 135.0, ParticleShape::Sq);
        self.particles.push(Particle {
            x: cx,
            y: cy,
            vx: 0.0,
            vy: 0.0,
            life: 0.28,
            max: 0.28,
            size: 8,
            color: col,
            grav: 0.0,
            shape: ParticleShape::Ring,
        });
        self.shake = self.shake.max(3.5);
        self.audio_events.push(AudioEvent::Explode { big: false });
        self.add_score(score, cx, cy);
        self.difficulty.record_enemy_defeated();

        // Skitter explodes into two tiny arcing acid droplets when destroyed!
        if kind == EntityKind::Enemy(EnemyKind::Skitter) {
            for vx in [-68.0f32, 68.0] {
                self.add_bullet(cx, cy, vx, -140.0, 5.0, 5.0, 1.0, BulletKind::Acid, 0xFF38BDF8, 0xFFFFFFFF, 0, 380.0, 1.3);
            }
        }
        if kind == EntityKind::Enemy(EnemyKind::Pod) {
            self.kills_since_drop = 0;
            self.spawn_pickup(cx, cy, None);
            self.audio_events.push(AudioEvent::PodBreak);
        } else if let EntityKind::Enemy(k) = kind {
            self.kills_since_drop += 1;
            let prof = self.difficulty.profile();
            let base_chance = if k.is_heavy() { 0.40 } else { 0.18 };
            let stage1_bonus = if self.stage == 1 { 0.10 } else { 0.0 };
            let drop_chance = (base_chance + stage1_bonus + prof.drop_bonus).clamp(0.15, 0.85);
            let pity_limit = if prof.tier <= DifficultyTier::Easy { 3 } else { 4 };
            if self.kills_since_drop >= pity_limit || self.rng.f32() < drop_chance {
                self.kills_since_drop = 0;
                self.spawn_pickup(cx, cy, None);
            }
        }
    }

    pub(super) fn add_score(&mut self, n: i32, x: f32, y: f32) {
        self.score += n;
        self.add_floater(x, y, &format!("+{}", n), 0xFFFFE45C);
        while self.score >= self.next_life_at {
            self.next_life_at += 6000;
            if self.lives < MAX_LIVES {
                self.lives += 1;
                self.hud_vfx.update(0.0, self.player.hp, self.lives);
                self.audio_events.push(AudioEvent::OneUp);
                self.add_floater(self.player.x + self.player.w / 2.0, self.player.y - 14.0, "1 UP", 0xFF9BE564);
            }
        }
        if self.score > self.hi {
            self.hi = self.score;
        }
    }
}
