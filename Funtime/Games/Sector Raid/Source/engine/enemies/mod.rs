mod behaviors;

use crate::constants::*;
use crate::level::is_solid;
use crate::types::*;

use super::physics::approach;
use super::Game;
use behaviors::{step_enemy_behavior, EnemyStepCtx};

pub(super) struct PendingBullet {
    pub(super) x: f32,
    pub(super) y: f32,
    pub(super) vx: f32,
    pub(super) vy: f32,
    pub(super) w: f32,
    pub(super) h: f32,
    pub(super) kind: BulletKind,
    pub(super) color: u32,
    pub(super) core: u32,
    pub(super) grav: f32,
    pub(super) life: f32,
}

/// Reusable per-frame scratch buffers for `update_enemies` to eliminate steady-state heap allocations.
pub(super) struct EnemyScratch {
    pub(super) bullets: Vec<PendingBullet>,
    pub(super) puffs: Vec<(f32, f32, u32, usize)>,
    pub(super) audio: Vec<AudioEvent>,
    pub(super) deaths: Vec<(f32, f32, f32, f32)>,
}

impl EnemyScratch {
    pub(super) fn empty() -> Self {
        Self {
            bullets: Vec::new(),
            puffs: Vec::new(),
            audio: Vec::new(),
            deaths: Vec::new(),
        }
    }

    pub(super) fn with_capacity() -> Self {
        Self {
            bullets: Vec::with_capacity(16),
            puffs: Vec::with_capacity(16),
            audio: Vec::with_capacity(12),
            deaths: Vec::with_capacity(4),
        }
    }

    pub(super) fn clear(&mut self) {
        self.bullets.clear();
        self.puffs.clear();
        self.audio.clear();
        self.deaths.clear();
    }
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
        let (_, lead_x, all_dead) = self.team_span_x();
        if all_dead {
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
        if self.arena_locked || lead_x > limit {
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
                let x = if self.clear_ground(lead_x + off) {
                    Some(lead_x + off)
                } else if !beginner_or_stage1_easy && self.clear_ground(lead_x - off) {
                    Some(lead_x - off)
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
                    if (x - lead_x).abs() >= 108.0 {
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
                    if (x - lead_x).abs() >= 108.0 {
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
        let (tx, _, _, _, _, _) = self.nearest_living_player(x, e.y);
        e.dir = if tx > x { 1 } else { -1 };
        self.enemies.push(e);
    }

    pub(super) fn update_enemies(&mut self, dt: f32) {
        let prof = self.difficulty.profile();
        let mut scratch = std::mem::replace(&mut self.scratch_enemies, EnemyScratch::empty());
        scratch.clear();

        let mut targets: [(f32, f32, f32, f32, i32); 4] = [(self.player.x, self.player.y, 0.0, 0.0, 1); 4];
        let mut target_count = 0usize;
        for idx in 0..self.player_count().min(4) {
            let p = self.player_ref(idx);
            if p.is_alive_on_field() {
                targets[target_count] = (
                    p.x + p.w * 0.5,
                    p.y + p.h * 0.5,
                    p.vx,
                    p.vy,
                    p.facing,
                );
                target_count += 1;
            }
        }
        let p_dead = target_count == 0;
        let fallback_target = (
            self.player.x + self.player.w * 0.5,
            self.player.y + self.player.h * 0.5,
            self.player.vx,
            self.player.vy,
            self.player.facing,
        );

        let current_attackers = self
            .enemies
            .iter()
            .filter(|e| !e.dead && e.active && matches!(e.anim_state, EnemyAnimState::Windup | EnemyAnimState::Attack))
            .count();
        let mut attacker_budget = prof.max_simultaneous_attackers.saturating_sub(current_attackers);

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

        let stage = self.stage;
        let cam_x = self.cam_x;
        let level = &self.level;
        let rng = &mut self.rng;

        for e in &mut self.enemies {
            if e.dead {
                e.dead_t += dt;
                e.anim_state = EnemyAnimState::Dead;
                e.telegraph_active = false;
                continue;
            }
            if !e.active {
                if e.x > cam_x - 60.0 && e.x < cam_x + VIEW_W_F + 70.0 {
                    e.active = true;
                } else {
                    continue;
                }
            }
            let margin = if e.hunter { 150.0 } else { 260.0 };
            if e.x < cam_x - margin || e.x > cam_x + VIEW_W_F + margin {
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
            e.shoot_t -= dt / prof.fire_cooldown_mul.max(0.5);
            e.ai_cd = (e.ai_cd - dt * prof.special_aggression).max(0.0);

            let prev_state = e.anim_state;
            let EntityKind::Enemy(kind) = e.kind else {
                continue;
            };

            let ex = e.x + e.w * 0.5;
            let ey = e.y + e.h * 0.5;
            let (p_cx, p_cy, p_vx, p_vy, p_facing) = if target_count > 0 {
                let mut best = targets[0];
                let mut best_d2 = (best.0 - ex).powi(2) + (best.1 - ey).powi(2);
                for &cand in &targets[1..target_count] {
                    let d2 = (cand.0 - ex).powi(2) + (cand.1 - ey).powi(2);
                    if d2 < best_d2 {
                        best_d2 = d2;
                        best = cand;
                    }
                }
                best
            } else {
                fallback_target
            };
            let py = p_cy - PLAYER_H * 0.5;
            let dx = p_cx - ex;
            let dy = p_cy - ey;
            let dist = dx.hypot(dy);
            let abs_dx = dx.abs();
            let offscreen_hunter = e.hunter && (e.x + e.w < cam_x || e.x > cam_x + VIEW_W_F);

            if prof.breather_active && dist < 145.0 && e.shoot_t <= 0.15 {
                e.shoot_t = 0.65;
            }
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

            if e.hit_flash > 0.04 && !kind.is_heavy() && !kind.is_flying() && e.anim_state != EnemyAnimState::Special {
                e.anim_state = EnemyAnimState::Hurt;
            }

            let ctx = EnemyStepCtx {
                dt,
                stage,
                cam_x,
                level,
                prof: &prof,
                incoming_threat: &incoming_threat,
                ex,
                ey,
                p_cx,
                p_cy,
                p_vx,
                p_vy,
                p_facing,
                py,
                dx,
                dy,
                dist,
                abs_dx,
                p_dead,
                offscreen_hunter,
            };
            step_enemy_behavior(e, kind, &ctx, rng, &mut scratch);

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
                scratch.deaths.push((ex, ey, 0.0, 0.0));
            }
        }

        let spd_mul = prof.projectile_speed_mul;
        for pb in scratch.bullets.drain(..) {
            let (vx, vy) = if pb.grav == 0.0 {
                (pb.vx * spd_mul, pb.vy * spd_mul)
            } else {
                (pb.vx * spd_mul.clamp(0.82, 1.12), pb.vy)
            };
            self.add_bullet(pb.x, pb.y, vx, vy, pb.w, pb.h, 1.0, pb.kind, pb.color, pb.core, 0, pb.grav, pb.life);
        }
        for (x, y, col, count) in scratch.puffs.drain(..) {
            self.puff(x, y, col, count);
        }
        for (x, y, _, _) in scratch.deaths.drain(..) {
            for vx in [-70.0f32, 70.0] {
                self.add_bullet(x, y, vx, -140.0, 5.0, 5.0, 1.0, BulletKind::Acid, 0xFF38BDF8, 0xFFFFFFFF, 0, 380.0, 1.4);
            }
        }
        for ev in scratch.audio.drain(..) {
            self.audio_events.push(ev);
        }
        self.scratch_enemies = scratch;
    }

    #[cfg(test)]
    pub(super) fn damage_enemy_by_idx(&mut self, idx: usize, dmg: f32, bullet_vx: f32, piercing: bool) {
        self.damage_enemy_by_idx_owned(idx, dmg, bullet_vx, piercing, None);
    }

    pub(super) fn damage_enemy_by_idx_owned(
        &mut self,
        idx: usize,
        dmg: f32,
        bullet_vx: f32,
        piercing: bool,
        owner_slot: Option<u8>,
    ) {
        if self.enemies[idx].dead {
            return;
        }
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

        let is_heavy = match self.enemies[idx].kind {
            EntityKind::Enemy(k) => k.is_heavy() || k == EnemyKind::Pod,
            EntityKind::Boss(_) => true,
        };
        if !is_heavy && bullet_vx.abs() > 1.0 {
            self.enemies[idx].vx += bullet_vx.signum() * 34.0;
        }
        if self.enemies[idx].hp <= 0.0 {
            self.kill_enemy_idx_owned(idx, owner_slot);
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

    fn kill_enemy_idx_owned(&mut self, idx: usize, owner_slot: Option<u8>) {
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
        let owner_idx = owner_slot.and_then(|s| self.index_of_slot(s));
        self.add_score_for_slot(owner_idx, score, cx, cy);
        self.difficulty.record_enemy_defeated();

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
        self.add_score_for_slot(None, n, x, y);
    }

    pub(super) fn add_score_for_slot(&mut self, player_idx: Option<usize>, n: i32, x: f32, y: f32) {
        self.score += n;
        if let Some(i) = player_idx {
            if i < self.player_count() {
                self.player_mut(i).score += n;
            }
        } else {
            self.player.score += n;
        }
        self.add_floater(x, y, &format!("+{}", n), 0xFFFFE45C);
        while self.score >= self.next_life_at {
            self.next_life_at += 6000;
            let count = self.player_count();
            let recipient = player_idx
                .filter(|&i| i < count && self.player_ref(i).lives < MAX_LIVES)
                .or_else(|| {
                    (0..count)
                        .filter(|&i| !self.player_ref(i).eliminated && self.player_ref(i).lives < MAX_LIVES)
                        .min_by_key(|&i| self.player_ref(i).lives)
                });
            if let Some(ri) = recipient {
                let (px, py) = {
                    let p = self.player_mut(ri);
                    p.lives += 1;
                    p.hud_vfx.update(0.0, p.hp, p.lives);
                    (p.x + p.w / 2.0, p.y - 14.0)
                };
                self.sync_slot0_mirror();
                self.audio_events.push(AudioEvent::OneUp);
                self.add_floater(px, py, "1 UP", 0xFF9BE564);
            }
        }
        if !self.is_coop && self.score > self.hi {
            self.hi = self.score;
        }
    }
}
