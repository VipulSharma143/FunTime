use crate::constants::*;
use crate::level::is_solid;
use crate::types::*;

use super::physics::{approach, clamp, ground_ahead, move_body_raw};
use super::Game;

impl Game {
    pub(super) fn make_enemy(&mut self, kind: EntityKind, cx: f32, top_y: f32, row: i32) -> Enemy {
        let is_boss = kind == EntityKind::Boss;
        let (w, h, base_hp, score, flying, is_heavy) = match kind {
            EntityKind::Boss => (BOSS_W, BOSS_H, 0.0, 0, false, false),
            EntityKind::Enemy(k) => {
                let info = k.info();
                (info.w, info.h, info.hp, info.score, k.is_flying(), matches!(k, EnemyKind::Sentry | EnemyKind::Gunner))
            }
        };
        let x = cx - w / 2.0;
        let y = if flying { top_y } else { row as f32 * TILE_F - h };
        let hp_scale = if is_boss { 0.0 } else { ((self.stage - 1).max(0) / 3) as f32 };
        let hp = if is_boss {
            26.0 + self.stage as f32 * 6.0
        } else {
            base_hp + if is_heavy { hp_scale } else { 0.0 }
        };
        let range = if matches!(kind, EntityKind::Enemy(EnemyKind::Sentry)) || flying || is_boss {
            0.0
        } else if row == GROUND_ROW {
            46.0
        } else {
            22.0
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
            shoot_t: 1.0 + self.rng.f32() * 1.2,
            burst: 0.0,
            anim: 0,
            active: false,
            hop_t: 0.6 + self.rng.f32(),
            hunter: false,
            phase: 1,
            state: if is_boss { BossState::Enter } else { BossState::Hover },
            timer: 0.0,
            vulnerable: 0.0,
            slam_x: 0.0,
            shots: 0,
        }
    }

    pub(super) fn update_spawner(&mut self, dt: f32) {
        if self.player.dead {
            return;
        }
        let limit = if self.level.has_boss { self.arena_x - VIEW_W_F / 2.0 } else { self.level.width - 240.0 };
        if self.arena_locked || self.player.x > limit {
            return;
        }
        self.spawn_t -= dt;
        if self.spawn_t > 0.0 {
            return;
        }
        let alive = self.enemies.iter().filter(|e| e.hunter && !e.dead).count();
        let cap = spawn_cap(self.stage);
        if alive >= cap {
            return;
        }
        self.spawn_t = spawn_interval(self.stage);

        const PATTERN: [&str; 6] = ["front", "back", "front", "drop", "back", "air"];
        let i = self.spawn_index;
        self.spawn_index += 1;
        let side = PATTERN[i % PATTERN.len()];

        match side {
            "air" => {
                let from_left = (i / PATTERN.len()) % 2 == 0 && self.cam_x > 0.0;
                let x = if from_left { self.cam_x - 16.0 } else { self.cam_x + VIEW_W_F + 16.0 };
                self.add_hunter(EnemyKind::Drone, x, Some(130.0));
            }
            "drop" => {
                let off = 70.0 + self.rng.f32() * 60.0;
                let first = if self.rng.f32() < 0.5 { -1.0 } else { 1.0 };
                let x = [first, -first].iter().map(|d| self.player.x + d * off).find(|&v| self.clear_ground(v));
                if let Some(x) = x {
                    let kind = if self.stage > 1 { EnemyKind::Hopper } else { EnemyKind::Runner };
                    self.add_hunter(kind, x, Some(-20.0));
                }
            }
            _ => {
                let x = self.edge_x(side == "back").or_else(|| self.edge_x(false));
                if let Some(x) = x {
                    let kind = if i % 2 == 1 { EnemyKind::Runner } else { EnemyKind::Grunt };
                    self.add_hunter(kind, x, None);
                    let second = x + if x < self.player.x { -22.0 } else { 22.0 };
                    if alive + 1 < cap && self.clear_ground(second) {
                        self.add_hunter(EnemyKind::Runner, second, None);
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

    fn add_hunter(&mut self, kind: EnemyKind, x: f32, top_y: Option<f32>) {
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
        let mut pending_bullets: Vec<(f32, f32, f32, f32, u32)> = Vec::new();
        let mut pending_puffs: Vec<(f32, f32, u32, usize)> = Vec::new();
        let mut pending_shoot_sfx = false;

        let px = self.player.x;
        let py = self.player.y;
        let pw = self.player.w;
        let ph = self.player.h;
        let p_dead = self.player.dead;

        for e in &mut self.enemies {
            if e.dead {
                e.dead_t += dt;
                continue;
            }
            if !e.active {
                if e.x > self.cam_x - 60.0 && e.x < self.cam_x + VIEW_W_F + 70.0 {
                    e.active = true;
                } else {
                    continue;
                }
            }
            let margin = if e.hunter { 140.0 } else { 260.0 };
            if e.x < self.cam_x - margin || e.x > self.cam_x + VIEW_W_F + margin {
                if e.hunter {
                    e.dead = true;
                    e.dead_t = 1.0;
                }
                e.active = false;
                continue;
            }
            e.t += dt;
            e.hit_flash = (e.hit_flash - dt).max(0.0);
            e.shoot_t -= dt;

            let EntityKind::Enemy(kind) = e.kind else {
                continue;
            };

            if e.hunter && matches!(kind, EnemyKind::Grunt | EnemyKind::Runner) {
                let speed = if e.x + e.w < self.cam_x {
                    180.0
                } else if kind == EnemyKind::Runner {
                    100.0 + self.stage as f32 * 4.0
                } else {
                    70.0 + self.stage as f32 * 3.0
                };
                let dx = px + pw / 2.0 - (e.x + e.w / 2.0);
                if e.on_ground && !p_dead && dx.abs() > 28.0 {
                    e.dir = if dx > 0.0 { 1 } else { -1 };
                }
                let ahead_c = ((e.x + e.w / 2.0 + e.dir as f32 * (e.w / 2.0 + 6.0)) / TILE_F).floor() as i32;
                let wall = is_solid(self.level.tile_at(ahead_c, ((e.y + e.h / 2.0) / TILE_F).floor() as i32));
                if e.on_ground && (wall || !ground_ahead(&self.level, e, e.dir)) {
                    e.vy = -430.0;
                    e.on_ground = false;
                }
                e.vy = (e.vy + GRAVITY * dt).min(MAX_FALL);
                e.vx = e.dir as f32 * if e.on_ground { speed } else { speed.max(120.0) };
                move_body_raw(&self.level, &mut e.x, &mut e.y, e.w, e.h, &mut e.vx, &mut e.vy, &mut e.on_ground, dt, true, false);
                e.anim = if e.on_ground { (e.t * 11.0) as usize % 2 } else { 0 };
                if e.y > VIEW_H_F + 40.0 {
                    e.dead = true;
                    e.dead_t = 1.0;
                }
                continue;
            }

            if e.hunter {
                e.home_x = if kind == EnemyKind::Drone { approach(e.home_x, px, 55.0 * dt) } else { e.x + e.w / 2.0 };
            }

            match kind {
                EnemyKind::Grunt | EnemyKind::Runner => {
                    let speed = if kind == EnemyKind::Grunt { 28.0 + self.stage as f32 * 3.0 } else { 64.0 + self.stage as f32 * 4.0 };
                    e.vy = (e.vy + GRAVITY * dt).min(MAX_FALL);
                    e.vx = e.dir as f32 * speed;
                    let r = move_body_raw(&self.level, &mut e.x, &mut e.y, e.w, e.h, &mut e.vx, &mut e.vy, &mut e.on_ground, dt, true, false);
                    if r.hit_wall || (e.on_ground && !ground_ahead(&self.level, e, e.dir)) {
                        e.dir *= -1;
                    }
                    let cx = e.x + e.w / 2.0;
                    if cx < e.home_x - e.range {
                        e.dir = 1;
                    }
                    if cx > e.home_x + e.range {
                        e.dir = -1;
                    }
                    e.anim = if e.on_ground { (e.t * if speed > 45.0 { 11.0 } else { 7.0 }) as usize % 2 } else { 0 };
                }
                EnemyKind::Hopper => {
                    e.vy = (e.vy + GRAVITY * dt).min(MAX_FALL);
                    if e.on_ground {
                        e.vx = approach(e.vx, 0.0, 600.0 * dt);
                        e.hop_t -= dt;
                        if e.hop_t <= 0.0 && !p_dead {
                            e.dir = if px + pw / 2.0 > e.x + e.w / 2.0 { 1 } else { -1 };
                            e.vy = -430.0;
                            e.vx = e.dir as f32 * (46.0 + self.stage as f32 * 3.0);
                            e.on_ground = false;
                            e.hop_t = (1.15 - self.stage as f32 * 0.05).max(0.62);
                        }
                    }
                    let r = move_body_raw(&self.level, &mut e.x, &mut e.y, e.w, e.h, &mut e.vx, &mut e.vy, &mut e.on_ground, dt, true, false);
                    if r.hit_wall {
                        e.vx = -e.vx;
                    }
                    if r.landed {
                        pending_puffs.push((e.x + e.w / 2.0, e.y + e.h, 0xFFC9A7FF, 3));
                    }
                    let cx = e.x + e.w / 2.0;
                    if cx < e.home_x - 96.0 {
                        e.x = e.home_x - 96.0;
                        e.vx = e.vx.abs();
                    }
                    if cx > e.home_x + 96.0 {
                        e.x = e.home_x + 96.0 - e.w;
                        e.vx = -e.vx.abs();
                    }
                }
                EnemyKind::Gunner => {
                    let speed = 30.0 + self.stage as f32 * 2.0;
                    let dx = px + pw / 2.0 - (e.x + e.w / 2.0);
                    let dy = py + ph / 2.0 - (e.y + e.h / 2.0);
                    let dist = dx.abs();
                    if !p_dead && dist > 20.0 {
                        e.dir = if dx > 0.0 { 1 } else { -1 };
                    }
                    let moving = !p_dead && dist >= 90.0 && dist > 230.0;
                    e.vy = (e.vy + GRAVITY * dt).min(MAX_FALL);
                    e.vx = if moving { e.dir as f32 * speed } else { 0.0 };
                    let r = move_body_raw(&self.level, &mut e.x, &mut e.y, e.w, e.h, &mut e.vx, &mut e.vy, &mut e.on_ground, dt, true, false);
                    if r.hit_wall {
                        e.dir *= -1;
                    }
                    if e.on_ground && moving && !ground_ahead(&self.level, e, e.dir) {
                        e.vx = 0.0;
                        e.dir *= -1;
                    }
                    if !p_dead && e.shoot_t <= 0.0 && dist < 250.0 && dy.abs() < 120.0 && e.y < py + 80.0 {
                        e.shoot_t = (1.7 - self.stage as f32 * 0.07).max(0.85) + self.rng.f32() * 0.3;
                        e.burst = 0.25;
                        let sp = 105.0 + (self.stage as f32 * 6.0).min(60.0);
                        let len = dx.hypot(dy).max(1.0);
                        let bx = e.x + e.w / 2.0 + e.dir as f32 * 6.0;
                        let by = e.y + 7.0;
                        pending_bullets.push((bx, by, (dx / len) * sp, (dy / len) * sp, 0xFFFF4D6A));
                        pending_puffs.push((e.x + e.w / 2.0 + e.dir as f32 * 8.0, by, 0xFFFF4D6A, 2));
                        pending_shoot_sfx = true;
                    }
                    e.anim = 0;
                }
                EnemyKind::Sentry => {
                    e.vy = (e.vy + GRAVITY * dt).min(MAX_FALL);
                    e.vx = 0.0;
                    move_body_raw(&self.level, &mut e.x, &mut e.y, e.w, e.h, &mut e.vx, &mut e.vy, &mut e.on_ground, dt, true, false);
                    let dx = px + pw / 2.0 - (e.x + e.w / 2.0);
                    let dy = py + ph / 2.0 - (e.y + e.h / 2.0);
                    let dist = dx.hypot(dy);
                    if !p_dead && e.shoot_t <= 0.0 && dist < 270.0 {
                        e.shoot_t = (1.75 - self.stage as f32 * 0.08).max(0.95);
                        e.burst = 3.0;
                        e.anim = 1;
                    }
                    if e.burst > 0.0 {
                        e.anim = 1;
                        e.timer -= dt;
                        if e.timer <= 0.0 {
                            e.timer = 0.16;
                            e.burst -= 1.0;
                            let sp = 110.0 + (self.stage as f32 * 7.0).min(70.0);
                            let len = dist.max(1.0);
                            pending_bullets.push((e.x + e.w / 2.0, e.y + 6.0, (dx / len) * sp, (dy / len) * sp, 0xFFFFB347));
                            pending_shoot_sfx = true;
                        }
                    } else {
                        e.anim = 0;
                    }
                }
                EnemyKind::Drone => {
                    e.y = e.base_y + (e.t * 2.2 + e.home_x * 0.01).sin() * 9.0;
                    let dx = px + pw / 2.0 - (e.x + e.w / 2.0);
                    let target = clamp(px + pw / 2.0 - e.w / 2.0, e.home_x - 70.0, e.home_x + 70.0);
                    e.x += clamp(target - e.x, -26.0 * dt, 26.0 * dt);
                    e.dir = if dx > 0.0 { 1 } else { -1 };
                    e.anim = (e.t * 9.0) as usize % 2;
                    if !p_dead && e.shoot_t <= 0.0 && dx.abs() < 240.0 && (e.y - py).abs() < 200.0 {
                        e.shoot_t = (2.1 - self.stage as f32 * 0.08).max(1.2) + self.rng.f32() * 0.4;
                        let dy = py + ph / 2.0 - (e.y + e.h / 2.0);
                        let len = dx.hypot(dy).max(1.0);
                        let sp = 120.0 + (self.stage as f32 * 5.0).min(50.0);
                        pending_bullets.push((e.x + e.w / 2.0, e.y + e.h - 2.0, (dx / len) * sp, (dy / len) * sp, 0xFFFF4D6A));
                        pending_shoot_sfx = true;
                    }
                }
                EnemyKind::Pod => {
                    e.y = e.base_y + (e.t * 2.4).sin() * 5.0;
                    e.anim = 0;
                }
            }

            if e.y > VIEW_H_F + 40.0 {
                e.dead = true;
                e.dead_t = 1.0;
            }
        }

        for (bx, by, vx, vy, col) in pending_bullets {
            self.add_bullet(bx, by, vx, vy, 6.0, 6.0, 1.0, BulletKind::Enemy, col, 0xFFFFFFFF, 0, 0.0, 3.2);
        }
        for (x, y, col, count) in pending_puffs {
            self.puff(x, y, col, count);
        }
        if pending_shoot_sfx {
            self.audio_events.push(AudioEvent::EnemyShoot);
        }
    }

    pub(super) fn damage_enemy_by_idx(&mut self, idx: usize, dmg: f32) {
        if self.enemies[idx].dead {
            return;
        }
        self.enemies[idx].hp -= dmg;
        self.enemies[idx].hit_flash = 0.1;
        if self.enemies[idx].hp <= 0.0 {
            self.kill_enemy_idx(idx);
        } else {
            let cx = self.enemies[idx].x + self.enemies[idx].w / 2.0;
            let cy = self.enemies[idx].y + self.enemies[idx].h / 2.0;
            self.audio_events.push(AudioEvent::Hit);
            self.burst(cx, cy, 0xFFFFFFFF, 4, 90.0, ParticleShape::Sq);
        }
    }

    fn kill_enemy_idx(&mut self, idx: usize) {
        if self.enemies[idx].dead {
            return;
        }
        self.enemies[idx].dead = true;
        self.enemies[idx].dead_t = 0.0;
        let cx = self.enemies[idx].x + self.enemies[idx].w / 2.0;
        let cy = self.enemies[idx].y + self.enemies[idx].h / 2.0;
        let score = self.enemies[idx].score;
        let kind = self.enemies[idx].kind;
        let col = match kind {
            EntityKind::Enemy(k) => k.info().color,
            EntityKind::Boss => 0xFFFFFFFF,
        };
        self.burst(cx, cy, col, 12, 180.0, ParticleShape::Shard);
        self.burst(cx, cy, 0xFFFFFFFF, 5, 120.0, ParticleShape::Sq);
        self.particles.push(Particle {
            x: cx,
            y: cy,
            vx: 0.0,
            vy: 0.0,
            life: 0.24,
            max: 0.24,
            size: 7,
            color: 0xFFFFE45C,
            grav: 0.0,
            shape: ParticleShape::Ring,
        });
        self.shake = self.shake.max(3.0);
        self.audio_events.push(AudioEvent::Explode { big: false });
        self.add_score(score, cx, cy);
        if kind == EntityKind::Enemy(EnemyKind::Pod) {
            self.spawn_pickup(cx, cy, None);
            self.audio_events.push(AudioEvent::PodBreak);
        }
    }

    pub(super) fn add_score(&mut self, n: i32, x: f32, y: f32) {
        self.score += n;
        self.add_floater(x, y, &format!("+{}", n), 0xFFFFE45C);
        while self.score >= self.next_life_at {
            self.next_life_at += 6000;
            self.lives += 1;
            self.audio_events.push(AudioEvent::OneUp);
            self.add_floater(self.player.x + self.player.w / 2.0, self.player.y - 14.0, "1 UP", 0xFF9BE564);
        }
        if self.score > self.hi {
            self.hi = self.score;
        }
    }
}
