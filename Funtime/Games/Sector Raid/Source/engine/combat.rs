use crate::constants::*;
use crate::types::*;

use super::physics::{approach, move_body_raw, overlaps};
use super::Game;

impl Game {
    #[allow(clippy::too_many_arguments)]
    pub(super) fn add_bullet(
        &mut self,
        cx: f32,
        cy: f32,
        vx: f32,
        vy: f32,
        w: f32,
        h: f32,
        dmg: f32,
        kind: BulletKind,
        color: u32,
        core: u32,
        pierce: i32,
        grav: f32,
        life: f32,
    ) {
        self.add_bullet_owned(0, cx, cy, vx, vy, w, h, dmg, kind, color, core, pierce, grav, life);
    }

    #[allow(clippy::too_many_arguments)]
    pub(super) fn add_bullet_owned(
        &mut self,
        owner_slot: u8,
        cx: f32,
        cy: f32,
        vx: f32,
        vy: f32,
        w: f32,
        h: f32,
        dmg: f32,
        kind: BulletKind,
        color: u32,
        core: u32,
        pierce: i32,
        grav: f32,
        life: f32,
    ) {
        let friendly = matches!(kind, BulletKind::Pulse | BulletKind::Spread | BulletKind::Laser);
        self.bullets.push(Bullet {
            x: cx - w / 2.0,
            y: cy - h / 2.0,
            vx,
            vy,
            w,
            h,
            life,
            dmg,
            friendly,
            owner_slot,
            kind,
            color,
            core,
            pierce,
            hits: Vec::new(),
            t: 0.0,
            grav,
            grazed: false,
        });
    }

    pub(super) fn update_bullets(&mut self, dt: f32) {
        let mut spawned_from_orbs: Vec<(f32, f32, f32, f32)> = Vec::new();
        let mut orb_puffs: Vec<(f32, f32, u32)> = Vec::new();
        let mut enemy_puffs: Vec<(f32, f32, u32, usize)> = Vec::new();
        let mut hurt_player_hits: Vec<(usize, i32, f32)> = Vec::new();
        let mut dodged_count = 0u32;
        let mut enemy_hits: Vec<(usize, f32, f32, bool, u8)> = Vec::new();
        let mut boss_hit_dmg = 0.0f32;
        let mut boss_hit_slot: u8 = 0;
        let mut boss_blocked = false;
        let mut boss_hit_puffs: Vec<(f32, f32)> = Vec::new();
        let mut boss_killed = false;

        let mut player_boxes: [(usize, f32, f32, f32, f32); 4] = [(0, 0.0, 0.0, 0.0, 0.0); 4];
        let mut pbox_count = 0usize;
        for idx in 0..self.player_count().min(4) {
            let p = self.player_ref(idx);
            if p.is_alive_on_field() {
                player_boxes[pbox_count] = (idx, p.x, p.y, p.w, p.h);
                pbox_count += 1;
            }
        }
        let all_players_dead = pbox_count == 0;

        let boss_info = self.boss.as_ref().and_then(|b| {
            if !b.dead && b.state != BossState::Enter && b.state != BossState::Dying {
                Some((
                    b.id,
                    b.x + 4.0,
                    b.y + 4.0,
                    b.w - 8.0,
                    b.h - 8.0,
                    b.vulnerable > 0.0,
                    b.shielded,
                ))
            } else {
                None
            }
        });

        let floor_limit = GROUND_ROW as f32 * TILE_F - 8.0;

        for b in &mut self.bullets {
            b.life -= dt;
            b.t += dt;
            b.x += b.vx * dt;
            b.y += b.vy * dt;
            if b.grav != 0.0 {
                b.vy = (b.vy + b.grav * dt).min(600.0);
            }

            // Bouncing chakram & floor-splashing acid/mine projectiles
            if b.kind == BulletKind::Chakram && b.y + b.h >= GROUND_ROW as f32 * TILE_F && b.vy > 0.0 {
                b.y = GROUND_ROW as f32 * TILE_F - b.h;
                b.vy = -210.0;
                orb_puffs.push((b.x + b.w * 0.5, b.y + b.h, b.color));
            }
            if b.kind == BulletKind::Acid && b.y + b.h >= GROUND_ROW as f32 * TILE_F && b.vy > 0.0 {
                orb_puffs.push((b.x + b.w * 0.5, GROUND_ROW as f32 * TILE_F - 2.0, b.color));
                b.life = 0.0;
                continue;
            }
            if b.kind == BulletKind::Mine && (b.y + b.h >= GROUND_ROW as f32 * TILE_F || b.life < 0.25) {
                for a in [-2.5f32, -1.8, -1.3, -0.6] {
                    spawned_from_orbs.push((b.x + b.w * 0.5, b.y + b.h * 0.5, a.cos() * 115.0, a.sin() * 115.0));
                }
                orb_puffs.push((b.x + b.w * 0.5, b.y + b.h * 0.5, 0xFF4DE2FF));
                b.life = 0.0;
                continue;
            }
            if b.kind == BulletKind::Orb && (b.y > floor_limit - 16.0 || b.life < 1.2) {
                let n = 5;
                for i in 0..n {
                    let a = std::f32::consts::PI * (0.18 + (i as f32 / (n - 1) as f32) * 0.64);
                    spawned_from_orbs.push((b.x + b.w / 2.0, b.y + b.h / 2.0, a.cos() * 120.0, a.sin() * 120.0));
                }
                orb_puffs.push((b.x + b.w / 2.0, b.y + b.h / 2.0, 0xFFFFB347));
                b.life = 0.0;
                continue;
            }

            if !b.friendly {
                let mut hit_any = false;
                for &(pidx, px, py, pw, ph) in &player_boxes[..pbox_count] {
                    if overlaps(b.x, b.y, b.w, b.h, px, py, pw, ph) {
                        hurt_player_hits.push((pidx, b.dmg as i32, b.x + b.w / 2.0));
                        enemy_puffs.push((b.x + b.w / 2.0, b.y + b.h / 2.0, b.color, 4));
                        b.life = 0.0;
                        hit_any = true;
                        break;
                    }
                }
                if !hit_any && !all_players_dead && !b.grazed {
                    let bcx = b.x + b.w * 0.5;
                    let bcy = b.y + b.h * 0.5;
                    for &(_, px, py, pw, ph) in &player_boxes[..pbox_count] {
                        let pcx = px + pw * 0.5;
                        let pcy = py + ph * 0.5;
                        if (bcx - pcx).abs() < 26.0 && (bcy - pcy).abs() < 26.0 {
                            b.grazed = true;
                            dodged_count += 1;
                            break;
                        }
                    }
                }
                continue;
            }
            if all_players_dead {
                continue;
            }
            let piercing = b.kind == BulletKind::Laser;
            for (ei, e) in self.enemies.iter().enumerate() {
                if e.dead || !e.active || b.hits.contains(&e.id) {
                    continue;
                }
                if !overlaps(b.x, b.y, b.w, b.h, e.x, e.y, e.w, e.h) {
                    continue;
                }
                enemy_hits.push((ei, b.dmg, b.vx, piercing, b.owner_slot));
                enemy_puffs.push((b.x + b.w / 2.0, b.y + b.h / 2.0, b.color, 3));
                if b.pierce > 0 {
                    b.pierce -= 1;
                    b.hits.push(e.id);
                } else {
                    b.life = 0.0;
                    break;
                }
            }
            if b.life <= 0.0 {
                continue;
            }
            if let Some((bid, hbx, hby, hbw, hbh, vuln, shielded)) = boss_info {
                if !b.hits.contains(&bid) && overlaps(b.x, b.y, b.w, b.h, hbx, hby, hbw, hbh) {
                    b.hits.push(bid);
                    if shielded && !piercing {
                        boss_blocked = true;
                        boss_hit_puffs.push((b.x + b.w / 2.0, b.y + b.h / 2.0));
                        b.life = 0.0;
                    } else {
                        let mult = if vuln { 1.4 } else { 1.0 };
                        boss_hit_dmg += b.dmg * mult;
                        boss_hit_slot = b.owner_slot;
                        boss_hit_puffs.push((b.x + b.w / 2.0, b.y + b.h / 2.0));
                        if b.pierce > 0 {
                            b.pierce -= 1;
                        } else {
                            b.life = 0.0;
                        }
                    }
                }
            }
        }

        for (x, y, vx, vy) in spawned_from_orbs {
            self.add_bullet(x, y, vx, vy, 6.0, 6.0, 1.0, BulletKind::Boss, 0xFFFF9A3C, 0xFFFFE45C, 0, 0.0, 2.8);
        }
        for (x, y, col) in orb_puffs {
            self.puff(x, y, col, 5);
            self.audio_events.push(AudioEvent::Hit);
        }
        for (x, y, col, cnt) in enemy_puffs {
            self.puff(x, y, col, cnt);
        }
        for _ in 0..dodged_count {
            self.difficulty.record_attack_dodged();
        }
        for (pidx, dmg, from_x) in hurt_player_hits {
            self.hurt_player_slot(pidx, dmg, from_x, true);
        }
        for (ei, dmg, bvx, piercing, owner_slot) in enemy_hits {
            self.difficulty.record_shot_hit(dmg);
            self.damage_enemy_by_idx_owned(ei, dmg, bvx, piercing, Some(owner_slot));
        }
        if boss_blocked {
            for &(x, y) in &boss_hit_puffs {
                self.puff(x, y, 0xFF4DE2FF, 4);
            }
            self.audio_events.push(AudioEvent::ShieldBlock);
        }
        if boss_hit_dmg > 0.0 {
            self.difficulty.record_shot_hit(boss_hit_dmg);
            for (x, y) in boss_hit_puffs {
                self.puff(x, y, 0xFFFFE45C, 4);
            }
            self.audio_events.push(AudioEvent::BossHit);
            let owner_idx = self.index_of_slot(boss_hit_slot);
            let mut boss_pos = None;
            if let Some(boss) = self.boss.as_mut() {
                boss.hp -= boss_hit_dmg;
                boss.hit_flash = 0.08;
                if boss.hp <= 0.0 {
                    boss.hp = 0.0;
                    boss.state = BossState::Dying;
                    boss.timer = 1.5;
                    boss.dead_t = 0.0;
                    boss.hit_flash = 0.0;
                    boss.telegraph_active = false;
                    boss_killed = true;
                    boss_pos = Some((boss.x + boss.w * 0.5, boss.y + 10.0));
                }
            }
            if boss_killed {
                let _ = (owner_idx, boss_pos);
                self.difficulty.record_enemy_defeated();
                self.audio_events.push(AudioEvent::StopMusic);
                self.flash = 0.5;
                self.shake = 10.0;
                self.bullets.retain(|q| q.friendly);
            }
        }
    }

    pub(super) fn update_pickups(&mut self, dt: f32) {
        let mut collected: Vec<(usize, PickupKind)> = Vec::new();
        let min_x = if self.arena_locked && self.arena_x >= 0.0 {
            self.arena_x + 10.0
        } else {
            10.0
        };
        let max_x = (self.level.width - 22.0).max(min_x + 10.0);

        let mut pboxes: [(usize, f32, f32, f32, f32); 4] = [(0, 0.0, 0.0, 0.0, 0.0); 4];
        let mut pcount = 0usize;
        for idx in 0..self.player_count().min(4) {
            let p = self.player_ref(idx);
            if p.is_alive_on_field() {
                pboxes[pcount] = (idx, p.x, p.y, p.w, p.h);
                pcount += 1;
            }
        }

        for k in &mut self.pickups {
            if k.collected || k.life <= 0.0 {
                continue;
            }
            k.t += dt;
            k.life -= dt;
            k.pickup_grace = (k.pickup_grace - dt).max(0.0);
            if !k.on_ground {
                k.vy = (k.vy + GRAVITY * dt).min(MAX_FALL);
                k.vx = approach(k.vx, 0.0, 95.0 * dt);
                let r = move_body_raw(&self.level, &mut k.x, &mut k.y, k.w, k.h, &mut k.vx, &mut k.vy, &mut k.on_ground, dt, true, false);
                k.x = k.x.clamp(min_x, max_x);
                if r.landed {
                    k.on_ground = true;
                    k.vx = 0.0;
                } else if k.y + k.h >= GROUND_Y - 2.0 {
                    // Hover slightly if dropped above a gap so pickups never vanish before 3 seconds
                    k.y = GROUND_Y - 14.0;
                    k.vy = 0.0;
                    k.vx = 0.0;
                    k.on_ground = true;
                }
            }
            if k.life <= 0.0001 {
                k.life = 0.0;
                continue;
            }
            if !k.collected && k.pickup_grace <= 0.0 {
                for &(idx, px, py, pw, ph) in &pboxes[..pcount] {
                    if overlaps(k.x, k.y, k.w, k.h, px, py, pw, ph) {
                        k.collected = true;
                        k.life = 0.0;
                        collected.push((idx, k.kind));
                        break;
                    }
                }
            }
        }
        self.pickups.retain(|k| !k.collected && k.life > 0.0001);
        for (idx, kind) in collected {
            self.apply_pickup_slot(idx, kind);
        }
    }

    pub(super) fn spawn_pickup(&mut self, x: f32, y: f32, forced: Option<PickupKind>) {
        let kind = if let Some(f) = forced {
            f
        } else {
            let need_weapon = (0..self.player_count()).any(|i| self.player_ref(i).weapon == WeaponKind::Pulse);
            let any_spread = (0..self.player_count()).all(|i| self.player_ref(i).weapon == WeaponKind::Spread);
            let any_laser = (0..self.player_count()).all(|i| self.player_ref(i).weapon == WeaponKind::Laser);
            let all_rapid = (0..self.player_count()).all(|i| self.player_ref(i).rapid);
            let all_shield = (0..self.player_count()).all(|i| self.player_ref(i).shield);
            let need_life = (0..self.player_count()).any(|i| self.player_ref(i).lives < MAX_LIVES);
            let table = [
                (PickupKind::Spread, if any_spread { 0.08 } else if need_weapon { 0.30 } else { 0.22 }),
                (PickupKind::Laser, if any_laser { 0.07 } else if need_weapon { 0.28 } else { 0.22 }),
                (PickupKind::Rapid, if all_rapid { 0.08 } else { 0.24 }),
                (PickupKind::Shield, if all_shield { 0.06 } else { 0.20 }),
                (PickupKind::Life, if need_life { 0.10 } else { 0.02 }),
            ];
            let total: f32 = table.iter().map(|t| t.1).sum();
            let mut roll = self.rng.f32() * total;
            let mut pick = PickupKind::Spread;
            for &(k, w) in &table {
                roll -= w;
                if roll <= 0.0 {
                    pick = k;
                    break;
                }
            }
            pick
        };
        let vx = (self.rng.f32() - 0.5) * 42.0;
        self.spawn_pickup_at(x, y, vx, -95.0, 0.0, kind);
    }

    pub(super) fn spawn_pickup_at(&mut self, x: f32, y: f32, vx: f32, vy: f32, grace: f32, kind: PickupKind) {
        let min_x = if self.arena_locked && self.arena_x >= 0.0 {
            self.arena_x + 12.0
        } else {
            12.0
        };
        let max_x = (self.level.width - 24.0).max(min_x + 10.0);
        let sx = (x - 6.0).clamp(min_x, max_x);
        let sy = (y - 8.0).clamp(24.0, GROUND_Y - 14.0);
        self.pickups.push(Pickup {
            x: sx,
            y: sy,
            w: 12.0,
            h: 12.0,
            vx,
            vy,
            kind,
            t: 0.0,
            on_ground: false,
            life: PICKUP_LIFETIME_SEC,
            max_life: PICKUP_LIFETIME_SEC,
            pickup_grace: grace,
            collected: false,
        });
        self.burst(sx + 6.0, sy + 6.0, kind.info().color, 6, 95.0, ParticleShape::Plus);
    }

    fn apply_pickup_slot(&mut self, idx: usize, kind: PickupKind) {
        if idx >= self.player_count() {
            return;
        }
        let info = kind.info();
        let (text, hp_now, lives_now, cx, cy, py, gained_life) = {
            let p = self.player_mut(idx);
            let mut gained = false;
            let txt = match kind {
                PickupKind::Spread => {
                    p.weapon = WeaponKind::Spread;
                    p.unlocked_weapons |= 2;
                    p.weapon_fx_t = 0.45;
                    info.label
                }
                PickupKind::Laser => {
                    p.weapon = WeaponKind::Laser;
                    p.unlocked_weapons |= 4;
                    p.weapon_fx_t = 0.45;
                    info.label
                }
                PickupKind::Rapid => {
                    p.rapid = true;
                    p.weapon_fx_t = 0.35;
                    "RAPID FIRE"
                }
                PickupKind::Shield => {
                    p.shield = true;
                    "SHIELD"
                }
                PickupKind::Life => {
                    if p.lives < MAX_LIVES {
                        p.lives += 1;
                        gained = true;
                        info.label
                    } else {
                        "MAX LIVES"
                    }
                }
            };
            p.hud_vfx.update(0.0, p.hp, p.lives);
            (txt, p.hp, p.lives, p.x + p.w / 2.0, p.y + p.h / 2.0, p.y, gained)
        };
        let _ = (hp_now, lives_now);
        if kind == PickupKind::Life {
            if gained_life {
                self.audio_events.push(AudioEvent::OneUp);
            } else {
                self.score += 300;
                self.player_mut(idx).score += 300;
                if !self.is_coop && self.score > self.hi {
                    self.hi = self.score;
                }
                self.audio_events.push(AudioEvent::Pickup);
            }
        } else {
            self.audio_events.push(AudioEvent::Pickup);
        }
        self.sync_slot0_mirror();
        self.add_floater(cx, py - 12.0, text, info.color);
        self.burst(cx, cy, info.color, 12, 140.0, ParticleShape::Plus);
    }

    pub(super) fn update_particles(&mut self, dt: f32) {
        let damp = 1.0 - (dt * 2.2).min(0.9);
        for q in &mut self.particles {
            q.life -= dt;
            q.x += q.vx * dt;
            q.y += q.vy * dt;
            q.vy += q.grav * dt;
            q.vx *= damp;
        }
        self.particles.retain(|q| q.life > 0.0);
    }

    pub(super) fn update_floaters(&mut self, dt: f32) {
        for f in &mut self.floaters {
            f.life -= dt;
        }
        self.floaters.retain(|f| f.life > 0.0);
    }

    pub(super) fn add_floater(&mut self, x: f32, y: f32, text: &str, color: u32) {
        self.floaters.push(Floater { x, y, text: text.to_string(), life: 0.95, color });
        if self.floaters.len() > 24 {
            self.floaters.remove(0);
        }
    }

    pub(super) fn burst(&mut self, x: f32, y: f32, color: u32, count: usize, speed: f32, shape: ParticleShape) {
        for _ in 0..count {
            let a = self.rng.f32() * std::f32::consts::TAU;
            let sp = speed * (0.35 + self.rng.f32() * 0.8);
            self.particles.push(Particle {
                x,
                y,
                vx: a.cos() * sp,
                vy: a.sin() * sp - speed * 0.2,
                life: 0.28 + self.rng.f32() * 0.35,
                max: 0.6,
                size: 1 + self.rng.usize(3) as i32,
                color,
                grav: 420.0,
                shape,
            });
        }
    }

    pub(super) fn puff(&mut self, x: f32, y: f32, color: u32, count: usize) {
        for _ in 0..count {
            self.particles.push(Particle {
                x: x + (self.rng.f32() - 0.5) * 6.0,
                y: y + (self.rng.f32() - 0.5) * 6.0,
                vx: (self.rng.f32() - 0.5) * 60.0,
                vy: -self.rng.f32() * 50.0,
                life: 0.22 + self.rng.f32() * 0.18,
                max: 0.4,
                size: 1 + self.rng.usize(2) as i32,
                color,
                grav: 60.0,
                shape: ParticleShape::Sq,
            });
        }
    }

    pub(super) fn confetti(&mut self) {
        const COLORS: [u32; 6] = [0xFFFFE45C, 0xFF4DE2FF, 0xFFFF5D6C, 0xFF7CFF9B, 0xFFFF8AD8, 0xFFFFFFFF];
        for _ in 0..70 {
            self.particles.push(Particle {
                x: self.cam_x + self.rng.f32() * VIEW_W_F,
                y: -10.0 - self.rng.f32() * 60.0,
                vx: (self.rng.f32() - 0.5) * 60.0,
                vy: 40.0 + self.rng.f32() * 90.0,
                life: 2.0 + self.rng.f32() * 1.5,
                max: 3.5,
                size: 1 + self.rng.usize(3) as i32,
                color: COLORS[self.rng.usize(COLORS.len())],
                grav: 60.0,
                shape: ParticleShape::Sq,
            });
        }
    }

    pub(super) fn resolve_player_hits(&mut self) {
        let count = self.player_count();
        for pidx in 0..count {
            let (alive, px, py, pw, ph, pvy, on_ground) = {
                let p = self.player_ref(pidx);
                (p.is_alive_on_field(), p.x, p.y, p.w, p.h, p.vy, p.on_ground)
            };
            if !alive {
                continue;
            }
            if let Some(boss) = self.boss.as_ref() {
                if !boss.dead && boss.state != BossState::Enter && boss.state != BossState::Dying {
                    if overlaps(px, py, pw, ph, boss.x + 8.0, boss.y + 8.0, boss.w - 16.0, boss.h - 16.0)
                        && (matches!(boss.state, BossState::Special | BossState::AttackA) || !on_ground)
                    {
                        let bx = boss.x + boss.w / 2.0;
                        self.hurt_player_slot(pidx, 1, bx, true);
                    }
                }
            }

            let mut stomped: Vec<(usize, f32, f32)> = Vec::new();
            let mut hurt_from: Option<f32> = None;

            for (i, e) in self.enemies.iter().enumerate() {
                if e.dead || !e.active {
                    continue;
                }
                if !overlaps(px, py, pw, ph, e.x, e.y, e.w, e.h) {
                    continue;
                }
                let EntityKind::Enemy(k) = e.kind else {
                    continue;
                };
                let feet = py + ph;
                if k.is_stompable() && pvy > 40.0 && feet - e.y < 12.0 {
                    stomped.push((i, e.y, px + pw / 2.0));
                    continue;
                }
                hurt_from = Some(e.x + e.w / 2.0);
            }

            for (idx, ey, px_mid) in stomped {
                {
                    let pm = self.player_mut(pidx);
                    pm.vy = -330.0;
                    pm.jump_cut = true;
                    pm.on_ground = false;
                    pm.y = ey - pm.h;
                }
                self.damage_enemy_by_idx_owned(idx, 1.0, 0.0, true, Some(self.player_ref(pidx).slot));
                self.puff(px_mid, ey, 0xFFFFFFFF, 5);
                self.audio_events.push(AudioEvent::Hit);
            }
            if let Some(from_x) = hurt_from {
                self.hurt_player_slot(pidx, 1, from_x, true);
            }
        }
    }
}
