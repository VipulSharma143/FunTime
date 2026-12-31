use crate::constants::*;
use crate::level::is_hazard;
use crate::types::*;

use super::physics::{approach, clamp, move_body_raw, overlaps, standing_on_one_way};
use super::Game;

impl Game {
    pub(super) fn make_player(x: f32, y: f32) -> PlayerState {
        PlayerState {
            x,
            y,
            w: PLAYER_W,
            h: PLAYER_H,
            vx: 0.0,
            vy: 0.0,
            facing: 1,
            on_ground: true,
            coyote: 0.0,
            jump_buf: 0.0,
            jump_cut: false,
            jump_held: false,
            drop_t: 0.0,
            prev_down: false,
            aim_x: 1,
            aim_y: 0,
            hp: MAX_HP,
            invuln: 0.0,
            shield: false,
            weapon: WeaponKind::Pulse,
            unlocked_weapons: 1,
            weapon_fx_t: 0.0,
            rapid: false,
            fire_cd: 0.0,
            anim_t: 0.0,
            muzzle: 0.0,
            dead: false,
            dead_t: 0.0,
            spawn_x: x,
            spawn_y: y,
            has_cp: false,
        }
    }

    pub(super) fn update_player(&mut self, dt: f32) {
        let input = self.input;
        let jump_pressed = input.jump && !self.prev_jump;
        let down_pressed = input.down && !self.player.prev_down;
        self.prev_jump = input.jump;
        self.player.prev_down = input.down;

        if self.player.drop_t > 0.0 {
            self.player.drop_t = (self.player.drop_t - dt).max(0.0);
        }

        // Contra-style drop-through: Down+Jump always drops; tapping/holding Down drops when not aiming/running.
        let mut consumed_jump_for_drop = false;
        let standing_plat = !self.player.dead
            && self.player.on_ground
            && standing_on_one_way(&self.level, self.player.x, self.player.y, self.player.w, self.player.h);
        let manual_drop_combo = input.down && (jump_pressed || self.jump_queued);
        let passive_down_drop = input.down && !input.fire && !input.left && !input.right;
        if standing_plat && (manual_drop_combo || (down_pressed && passive_down_drop)) {
            self.player.drop_t = 0.13;
            self.player.on_ground = false;
            self.player.coyote = 0.0;
            self.player.jump_buf = 0.0;
            self.player.vy = self.player.vy.max(70.0);
            self.jump_queued = false;
            consumed_jump_for_drop = true;
            let px = self.player.x + self.player.w / 2.0;
            let py = self.player.y + self.player.h;
            self.puff(px, py, 0xFFCBD5E1, 3);
        }

        if !consumed_jump_for_drop && (jump_pressed || self.jump_queued) {
            self.player.jump_buf = 0.13;
            self.jump_queued = false;
        }

        self.player.invuln = (self.player.invuln - dt).max(0.0);
        self.player.fire_cd = (self.player.fire_cd - dt).max(0.0);
        self.player.muzzle = (self.player.muzzle - dt).max(0.0);
        self.player.weapon_fx_t = (self.player.weapon_fx_t - dt).max(0.0);

        if self.player.dead {
            self.player.dead_t += dt;
            self.player.vy = (self.player.vy + GRAVITY * dt).min(MAX_FALL);
            self.player.x += self.player.vx * dt;
            self.player.y += self.player.vy * dt;
            if self.player.dead_t > 1.25 {
                self.after_death();
            }
            return;
        }

        let dir = (if input.right { 1 } else { 0 }) - (if input.left { 1 } else { 0 });
        if dir != 0 {
            self.player.facing = if dir > 0 { 1 } else { -1 };
            self.player.vx = approach(self.player.vx, dir as f32 * RUN_SPEED, 1500.0 * dt);
            self.player.anim_t += dt;
        } else {
            self.player.vx = approach(self.player.vx, 0.0, 1500.0 * dt);
        }

        // True 8-way Contra aim vector: Up/Down standalone OR diagonal with Left/Right; else facing horizontal.
        let aim_v = (if input.down { 1i8 } else { 0 }) - (if input.up { 1i8 } else { 0 });
        if aim_v != 0 {
            self.player.aim_x = dir as i8;
            self.player.aim_y = aim_v;
        } else {
            self.player.aim_x = self.player.facing as i8;
            self.player.aim_y = 0;
        }

        self.player.jump_buf = (self.player.jump_buf - dt).max(0.0);
        self.player.coyote = if self.player.on_ground { 0.09 } else { (self.player.coyote - dt).max(0.0) };

        if self.player.jump_buf > 0.0 && self.player.coyote > 0.0 {
            self.player.vy = -JUMP_V;
            self.player.on_ground = false;
            self.player.coyote = 0.0;
            self.player.jump_buf = 0.0;
            self.player.jump_cut = false;
            self.audio_events.push(AudioEvent::Jump);
            let px = self.player.x + self.player.w / 2.0;
            let py = self.player.y + self.player.h;
            self.puff(px, py, 0xFFFFFFFF, 5);
        }
        if self.player.vy < 0.0 && !input.jump && !self.player.jump_cut {
            self.player.vy = self.player.vy.max(-JUMP_CUT);
            self.player.jump_cut = true;
        }
        if input.jump {
            self.player.jump_cut = self.player.jump_cut && self.player.vy > 0.0;
        }

        self.player.vy = (self.player.vy + GRAVITY * dt).min(MAX_FALL);
        {
            let p = &mut self.player;
            let drop_now = p.drop_t > 0.0 || (input.down && !input.fire && !input.left && !input.right);
            move_body_raw(&self.level, &mut p.x, &mut p.y, p.w, p.h, &mut p.vx, &mut p.vy, &mut p.on_ground, dt, true, drop_now);
        }

        if self.arena_locked {
            self.player.x = clamp(self.player.x, self.arena_x + 8.0, self.level.width - 12.0 - self.player.w);
        } else {
            self.player.x = clamp(self.player.x, 2.0, self.level.width - 4.0 - self.player.w);
        }
        if self.player.y > VIEW_H_F + 40.0 {
            self.kill_player(true);
            return;
        }

        if input.fire && self.player.fire_cd <= 0.0 {
            self.player_shoot();
        }

        if self.player.invuln <= 0.0 {
            let x0 = ((self.player.x + 2.0) / TILE_F).floor() as i32;
            let x1 = ((self.player.x + self.player.w - 2.0) / TILE_F).floor() as i32;
            let y0 = ((self.player.y + 4.0) / TILE_F).floor() as i32;
            let y1 = ((self.player.y + self.player.h - 1.0) / TILE_F).floor() as i32;
            'outer: for c in x0..=x1 {
                for r in y0..=y1 {
                    if is_hazard(self.level.tile_at(c, r)) {
                        let from_x = self.player.x + self.player.w / 2.0 + if self.player.facing > 0 { -40.0 } else { 40.0 };
                        self.hurt_player(1, from_x, false);
                        break 'outer;
                    }
                }
            }
        }
    }

    pub fn cycle_weapon(&mut self) -> bool {
        if self.player.dead || self.mode != Mode::Playing {
            return false;
        }
        const ORDER: [(WeaponKind, u8); 3] = [
            (WeaponKind::Pulse, 1),
            (WeaponKind::Spread, 2),
            (WeaponKind::Laser, 4),
        ];
        let cur_idx = ORDER.iter().position(|&(w, _)| w == self.player.weapon).unwrap_or(0);
        for off in 1..ORDER.len() {
            let (cand, bit) = ORDER[(cur_idx + off) % ORDER.len()];
            if (self.player.unlocked_weapons & bit) != 0 {
                self.player.weapon = cand;
                self.player.weapon_fx_t = 0.35;
                let info = cand.info();
                self.add_floater(self.player.x + self.player.w * 0.5, self.player.y - 12.0, info.label, info.color);
                self.audio_events.push(AudioEvent::Pickup);
                return true;
            }
        }
        false
    }

    fn player_shoot(&mut self) {
        let weapon = self.player.weapon;
        let info = weapon.info();
        let rate = info.rate * if self.player.rapid { 0.55 } else { 1.0 };
        self.player.fire_cd = rate;
        self.player.muzzle = 0.11;
        self.difficulty.record_shot_fired();

        let ax = self.player.aim_x as f32;
        let ay = self.player.aim_y as f32;
        let len = (ax * ax + ay * ay).sqrt().max(1.0);
        let dx = ax / len;
        let dy = ay / len;
        let base_ang = dy.atan2(dx);

        let reach = match weapon {
            WeaponKind::Pulse => 10.5,
            WeaponKind::Spread => 11.5,
            WeaponKind::Laser => 13.5,
        };
        let cx = self.player.x + self.player.w * 0.5;
        let cy = self.player.y + 8.5;
        let mx = cx + dx * reach;
        let my = cy + dy * reach;
        self.audio_events.push(AudioEvent::Shoot(weapon));

        match weapon {
            WeaponKind::Spread => {
                for offset in [-0.28f32, 0.0, 0.28] {
                    let ang = base_ang + offset;
                    self.add_bullet(
                        mx,
                        my,
                        ang.cos() * info.speed,
                        ang.sin() * info.speed,
                        6.0,
                        6.0,
                        info.dmg,
                        BulletKind::Spread,
                        info.color,
                        info.core,
                        0,
                        0.0,
                        2.2,
                    );
                }
            }
            WeaponKind::Laser => {
                let bw = if dx.abs() > 0.85 { 22.0 } else if dx.abs() < 0.15 { 4.0 } else { 15.0 };
                let bh = if dy.abs() > 0.85 { 22.0 } else if dy.abs() < 0.15 { 4.0 } else { 15.0 };
                self.add_bullet(
                    mx,
                    my,
                    dx * info.speed,
                    dy * info.speed,
                    bw,
                    bh,
                    info.dmg,
                    BulletKind::Laser,
                    info.color,
                    info.core,
                    2,
                    0.0,
                    2.2,
                );
            }
            WeaponKind::Pulse => {
                let bw = (4.0 + 5.0 * dx.abs()).round();
                let bh = (4.0 + 5.0 * dy.abs()).round();
                self.add_bullet(
                    mx,
                    my,
                    dx * info.speed,
                    dy * info.speed,
                    bw,
                    bh,
                    info.dmg,
                    BulletKind::Pulse,
                    info.color,
                    info.core,
                    0,
                    0.0,
                    2.2,
                );
            }
        }
    }

    pub(super) fn hurt_player(&mut self, _amount: i32, from_x: f32, by_enemy: bool) {
        if self.player.dead || self.player.invuln > 0.0 || self.mode != Mode::Playing {
            return;
        }
        let cx = self.player.x + self.player.w / 2.0;
        let cy = self.player.y + self.player.h / 2.0;
        if self.player.shield {
            // Shield blocks damage cleanly without harming HP; drops only on actual HP damage or if active shield breaks.
            self.player.shield = false;
            self.player.invuln = 1.25;
            self.shake = self.shake.max(5.0);
            self.flash = self.flash.max(0.25);
            self.burst(cx, cy, 0xFF7CFF9B, 14, 150.0, ParticleShape::Sq);
            self.add_floater(cx, self.player.y - 12.0, "SHIELD BLOCK", 0xFF7CFF9B);
            self.audio_events.push(AudioEvent::ShieldBlock);
            return;
        }

        // Every valid hit removes exactly 1 health point (never modified by adaptive difficulty).
        self.player.hp = (self.player.hp - 1).max(0);
        self.player.invuln = 1.6;
        self.difficulty.record_damage_taken(
            1,
            (self.player.hp as f32 / MAX_HP as f32).clamp(0.0, 1.0),
        );
        self.hud_vfx.update(0.0, self.player.hp, self.lives);

        if by_enemy {
            let knock_dir = if cx < from_x { -1.0 } else { 1.0 };
            self.drop_equipped_power_ups(-knock_dir);
        }

        self.player.vx = if cx < from_x { -1.0 } else { 1.0 } * 150.0;
        self.player.vy = -240.0;
        self.player.on_ground = false;
        self.player.jump_cut = true;
        self.shake = self.shake.max(7.0);
        self.flash = self.flash.max(0.3);
        self.burst(cx, cy, 0xFFFF5D6C, 12, 170.0, ParticleShape::Shard);
        self.audio_events.push(AudioEvent::Hurt);
        if self.player.hp <= 0 {
            self.kill_player(false);
        }
    }

    fn drop_equipped_power_ups(&mut self, drop_dir: f32) {
        let mut to_drop: [Option<PickupKind>; 2] = [None, None];
        let mut count = 0usize;
        match self.player.weapon {
            WeaponKind::Spread => {
                to_drop[count] = Some(PickupKind::Spread);
                count += 1;
            }
            WeaponKind::Laser => {
                to_drop[count] = Some(PickupKind::Laser);
                count += 1;
            }
            WeaponKind::Pulse => {}
        }
        if self.player.rapid && count < 2 {
            to_drop[count] = Some(PickupKind::Rapid);
            count += 1;
        }
        if count == 0 {
            return;
        }

        // Remove equipped weapon & active power-up immediately and restore default Pulse attack.
        self.player.weapon = WeaponKind::Pulse;
        self.player.unlocked_weapons = 1;
        self.player.rapid = false;
        self.player.weapon_fx_t = 0.0;

        let cx = self.player.x + self.player.w * 0.5;
        let cy = self.player.y + self.player.h * 0.5;
        for (i, slot) in to_drop.into_iter().take(count).enumerate() {
            if let Some(kind) = slot {
                let offset_x = drop_dir * (18.0 + i as f32 * 14.0);
                let vx = drop_dir * (52.0 + i as f32 * 24.0);
                self.spawn_pickup_at(cx + offset_x, cy - 2.0, vx, -145.0, 0.22, kind);
            }
        }
        self.add_floater(cx, self.player.y - 12.0, "WEAPON DROPPED!", 0xFFFF9A3C);
    }

    pub(super) fn kill_player(&mut self, pit: bool) {
        if self.player.dead || self.mode != Mode::Playing {
            return;
        }
        self.player.dead = true;
        self.player.dead_t = 0.0;
        self.player.hp = 0;
        self.player.invuln = 0.0;
        if pit {
            self.player.vy = 0.0;
            self.player.vx = 0.0;
            self.player.dead_t = 0.65;
        } else {
            self.player.vy = -330.0;
            self.player.vx = 0.0;
        }
        self.lives = (self.lives - 1).max(0);
        self.hud_vfx.update(0.0, 0, self.lives);
        self.difficulty.record_player_death();
        self.shake = self.shake.max(10.0);
        self.flash = self.flash.max(0.4);
        if !pit {
            let cx = self.player.x + self.player.w / 2.0;
            let cy = self.player.y + self.player.h / 2.0;
            self.burst(cx, cy, 0xFF4DE2FF, 18, 200.0, ParticleShape::Sq);
            self.burst(cx, cy, 0xFFFFFFFF, 10, 150.0, ParticleShape::Sq);
        }
        self.audio_events.push(AudioEvent::Death);
    }

    fn after_death(&mut self) {
        if self.mode != Mode::Playing {
            return;
        }
        if self.lives <= 0 {
            self.difficulty.record_attempt_failed();
            self.mode = Mode::GameOver;
            self.game_over_t = 1.2;
            self.audio_events.push(AudioEvent::StopMusic);
            self.audio_events.push(AudioEvent::GameOver);
            if self.score > self.hi {
                self.hi = self.score;
            }
            return;
        }
        let fighting_boss = self.arena_locked && self.boss.as_ref().is_some_and(|b| !b.dead);
        let (sx, sy) = if fighting_boss {
            (self.arena_x + 28.0, GROUND_ROW as f32 * TILE_F - PLAYER_H)
        } else if self.player.has_cp {
            (self.player.spawn_x, self.player.spawn_y)
        } else {
            (self.level.spawn.x, self.level.spawn.y)
        };
        let mut fresh = Self::make_player(sx, sy);
        fresh.hp = START_HP;
        fresh.invuln = 2.4;
        fresh.weapon = self.player.weapon;
        fresh.unlocked_weapons = self.player.unlocked_weapons;
        fresh.rapid = self.player.rapid;
        fresh.shield = self.player.shield;
        fresh.has_cp = self.player.has_cp;
        fresh.spawn_x = self.player.spawn_x;
        fresh.spawn_y = self.player.spawn_y;
        self.player = fresh;
        self.hud_vfx.update(0.0, START_HP, self.lives);
        self.bullets.retain(|b| b.friendly);
        self.enemies.retain(|e| !e.hunter);
        self.spawn_t = SPAWN_FIRST_DELAY * self.difficulty.profile().spawn_interval_mul;
        if let Some(boss) = self.boss.as_mut() {
            if !boss.dead {
                boss.state = BossState::Move;
                boss.telegraph_active = false;
                boss.timer = 1.6;
                boss.active = true;
            }
        }
    }

    pub(super) fn check_checkpoints(&mut self) {
        if self.player.dead {
            return;
        }
        let px = self.player.x + self.player.w / 2.0;
        let py = self.player.y + self.player.h;
        let mut triggered: Option<(f32, f32)> = None;
        for cp in &self.level.checkpoints {
            if (px - cp.x).abs() < 12.0 && (py - cp.y).abs() < 40.0 {
                let is_new = !self.player.has_cp || (self.player.spawn_x + self.player.w / 2.0 - cp.x).abs() > 4.0;
                self.player.has_cp = true;
                if is_new {
                    triggered = Some((cp.x, cp.y));
                }
            }
        }
        if let Some((cx, cy)) = triggered {
            self.player.spawn_x = cx - self.player.w / 2.0;
            self.player.spawn_y = cy - self.player.h;
            self.add_floater(cx, cy - 52.0, "CHECKPOINT", 0xFF7CFF9B);
            self.burst(cx, cy - 38.0, 0xFF7CFF9B, 14, 140.0, ParticleShape::Plus);
            self.score += 150;
            if self.score > self.hi {
                self.hi = self.score;
            }
            self.audio_events.push(AudioEvent::Pickup);
        }
    }

    pub(super) fn check_portal(&mut self) {
        if self.player.dead || self.mode != Mode::Playing {
            return;
        }
        let Some(portal) = self.portal.as_ref() else {
            return;
        };
        if !portal.active {
            return;
        }
        if !overlaps(self.player.x, self.player.y, self.player.w, self.player.h, portal.x + 2.0, portal.y + 2.0, portal.w - 4.0, portal.h - 4.0) {
            return;
        }
        self.mode = Mode::Clear;
        self.stage_clear_t = LEVEL_CLEAR_TIME;
        self.clear_reported = false;
        self.player.vx = 0.0;
        self.player.invuln = 99.0;
        let bonus = 800 + self.stage * 250 + self.player.hp * 200;
        self.score += bonus;
        if self.score > self.hi {
            self.hi = self.score;
        }
        let fx = self.player.x + self.player.w / 2.0;
        let fy = self.player.y - 12.0;
        self.add_floater(fx, fy, &format!("BONUS +{}", bonus), 0xFFFFE45C);
        self.flash = 0.7;
        self.confetti();
        self.audio_events.push(AudioEvent::StageClear);
        self.audio_events.push(AudioEvent::StopMusic);
    }
}
