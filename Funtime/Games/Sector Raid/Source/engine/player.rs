use crate::constants::*;
use crate::level::{is_hazard, is_solid};
use crate::types::*;

use super::physics::{approach, clamp, move_body_raw, overlaps, standing_on_one_way};
use super::Game;

impl Game {
    pub(super) fn make_player_with_meta(
        x: f32,
        y: f32,
        slot: u8,
        name: String,
        avatar: PlayerAvatar,
    ) -> PlayerState {
        PlayerState {
            slot,
            name,
            avatar,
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
            prev_jump: false,
            jump_queued: false,
            input: InputState::default(),
            aim_x: 1,
            aim_y: 0,
            hp: START_HP,
            lives: START_LIVES,
            hud_vfx: HudVfx::new(START_HP, START_LIVES),
            score: 0,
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
            eliminated: false,
            spawn_x: x,
            spawn_y: y,
            has_cp: false,
            next_life_at: 6000,
        }
    }

    pub(super) fn make_player(x: f32, y: f32) -> PlayerState {
        Self::make_player_with_meta(x, y, 0, "PLAYER 1".into(), PlayerAvatar::Striker)
    }

    pub(super) fn update_all_players(&mut self, dt: f32) {
        if !self.is_coop {
            self.player.input = self.input;
            if self.jump_queued {
                self.player.jump_queued = true;
                self.jump_queued = false;
            }
        }
        let count = self.player_count();
        for idx in 0..count {
            self.update_player_slot(idx, dt);
        }
        self.sync_slot0_mirror();
    }

    pub(super) fn update_player_slot(&mut self, idx: usize, dt: f32) {
        if self.player_ref(idx).eliminated {
            return;
        }
        let input = self.player_ref(idx).input;
        let jump_pressed = input.jump && !self.player_ref(idx).prev_jump;
        let down_pressed = input.down && !self.player_ref(idx).prev_down;
        {
            let p = self.player_mut(idx);
            p.prev_jump = input.jump;
            p.prev_down = input.down;
            if p.drop_t > 0.0 {
                p.drop_t = (p.drop_t - dt).max(0.0);
            }
        }

        // Contra-style drop-through: Down+Jump always drops; tapping/holding Down drops when not aiming/running.
        let mut consumed_jump_for_drop = false;
        let standing_plat = {
            let p = self.player_ref(idx);
            !p.dead
                && p.on_ground
                && standing_on_one_way(&self.level, p.x, p.y, p.w, p.h)
        };
        let queued_now = self.player_ref(idx).jump_queued;
        let manual_drop_combo = input.down && (jump_pressed || queued_now);
        let passive_down_drop = input.down && !input.fire && !input.left && !input.right;
        if standing_plat && (manual_drop_combo || (down_pressed && passive_down_drop)) {
            let (px, py) = {
                let p = self.player_mut(idx);
                p.drop_t = 0.13;
                p.on_ground = false;
                p.coyote = 0.0;
                p.jump_buf = 0.0;
                p.vy = p.vy.max(70.0);
                p.jump_queued = false;
                (p.x + p.w / 2.0, p.y + p.h)
            };
            consumed_jump_for_drop = true;
            self.puff(px, py, 0xFFCBD5E1, 3);
        }

        {
            let p = self.player_mut(idx);
            if !consumed_jump_for_drop && (jump_pressed || p.jump_queued) {
                p.jump_buf = 0.13;
                p.jump_queued = false;
            }
            p.invuln = (p.invuln - dt).max(0.0);
            p.fire_cd = (p.fire_cd - dt).max(0.0);
            p.muzzle = (p.muzzle - dt).max(0.0);
            p.weapon_fx_t = (p.weapon_fx_t - dt).max(0.0);
        }

        if self.player_ref(idx).dead {
            let done_death = {
                let p = self.player_mut(idx);
                p.dead_t += dt;
                p.vy = (p.vy + GRAVITY * dt).min(MAX_FALL);
                p.x += p.vx * dt;
                p.y += p.vy * dt;
                p.dead_t > 1.25
            };
            if done_death {
                self.after_death_slot(idx);
            }
            return;
        }

        let dir = (if input.right { 1 } else { 0 }) - (if input.left { 1 } else { 0 });
        let arena_locked = self.arena_locked;
        let arena_x = self.arena_x;
        let level_w = self.level.width;
        let is_coop = self.is_coop;
        let cam_x = self.cam_x;
        let mut jumped_puff: Option<(f32, f32)> = None;
        {
            let level = &self.level;
            let p = if idx == 0 {
                &mut self.player
            } else {
                &mut self.extra_players[idx - 1]
            };
            if dir != 0 {
                p.facing = if dir > 0 { 1 } else { -1 };
                p.vx = approach(p.vx, dir as f32 * RUN_SPEED, 1500.0 * dt);
                p.anim_t += dt;
            } else {
                p.vx = approach(p.vx, 0.0, 1500.0 * dt);
            }

            // True 8-way Contra aim vector: Up/Down standalone OR diagonal with Left/Right; else facing horizontal.
            let aim_v = (if input.down { 1i8 } else { 0 }) - (if input.up { 1i8 } else { 0 });
            if aim_v != 0 {
                p.aim_x = dir as i8;
                p.aim_y = aim_v;
            } else {
                p.aim_x = p.facing as i8;
                p.aim_y = 0;
            }

            p.jump_buf = (p.jump_buf - dt).max(0.0);
            p.coyote = if p.on_ground { 0.09 } else { (p.coyote - dt).max(0.0) };

            if p.jump_buf > 0.0 && p.coyote > 0.0 {
                p.vy = -JUMP_V;
                p.on_ground = false;
                p.coyote = 0.0;
                p.jump_buf = 0.0;
                p.jump_cut = false;
                jumped_puff = Some((p.x + p.w / 2.0, p.y + p.h));
            }
            if p.vy < 0.0 && !input.jump && !p.jump_cut {
                p.vy = p.vy.max(-JUMP_CUT);
                p.jump_cut = true;
            }
            if input.jump {
                p.jump_cut = p.jump_cut && p.vy > 0.0;
            }

            p.vy = (p.vy + GRAVITY * dt).min(MAX_FALL);
            let drop_now = p.drop_t > 0.0 || (input.down && !input.fire && !input.left && !input.right);
            move_body_raw(level, &mut p.x, &mut p.y, p.w, p.h, &mut p.vx, &mut p.vy, &mut p.on_ground, dt, true, drop_now);

            if arena_locked {
                p.x = clamp(p.x, arena_x + 8.0, level_w - 12.0 - p.w);
            } else if is_coop {
                let min_coop_x = (cam_x + 4.0).max(2.0);
                let max_coop_x = (cam_x + VIEW_W_F - p.w - 4.0).min(level_w - 4.0 - p.w);
                p.x = clamp(p.x, min_coop_x, max_coop_x.max(min_coop_x));
            } else {
                p.x = clamp(p.x, 2.0, level_w - 4.0 - p.w);
            }
        }
        if let Some((px, py)) = jumped_puff {
            self.audio_events.push(AudioEvent::Jump);
            self.puff(px, py, 0xFFFFFFFF, 5);
        }

        if self.player_ref(idx).y > VIEW_H_F + 40.0 {
            self.kill_player_slot(idx, true);
            return;
        }

        if input.fire && self.player_ref(idx).fire_cd <= 0.0 {
            self.player_shoot_slot(idx);
        }

        if self.player_ref(idx).invuln <= 0.0 {
            let p = self.player_ref(idx);
            let x0 = ((p.x + 2.0) / TILE_F).floor() as i32;
            let x1 = ((p.x + p.w - 2.0) / TILE_F).floor() as i32;
            let y0 = ((p.y + 4.0) / TILE_F).floor() as i32;
            let y1 = ((p.y + p.h - 1.0) / TILE_F).floor() as i32;
            let pcx = p.x + p.w / 2.0;
            let pfacing = p.facing;
            let mut hit_hazard = false;
            'outer: for c in x0..=x1 {
                for r in y0..=y1 {
                    if is_hazard(self.level.tile_at(c, r)) {
                        hit_hazard = true;
                        break 'outer;
                    }
                }
            }
            if hit_hazard {
                let from_x = pcx + if pfacing > 0 { -40.0 } else { 40.0 };
                self.hurt_player_slot(idx, 1, from_x, false);
            }
        }
    }

    pub fn cycle_weapon(&mut self) -> bool {
        let local_idx = self.index_of_slot(self.local_slot).unwrap_or(0);
        self.cycle_weapon_slot(local_idx)
    }

    pub fn cycle_weapon_slot(&mut self, idx: usize) -> bool {
        if idx >= self.player_count() {
            return false;
        }
        let p = self.player_ref(idx);
        if p.dead || p.eliminated || self.mode != Mode::Playing {
            return false;
        }
        const ORDER: [(WeaponKind, u8); 3] = [
            (WeaponKind::Pulse, 1),
            (WeaponKind::Spread, 2),
            (WeaponKind::Laser, 4),
        ];
        let cur_idx = ORDER.iter().position(|&(w, _)| w == p.weapon).unwrap_or(0);
        let unlocked = p.unlocked_weapons;
        let px_mid = p.x + p.w * 0.5;
        let py_top = p.y - 12.0;
        for off in 1..ORDER.len() {
            let (cand, bit) = ORDER[(cur_idx + off) % ORDER.len()];
            if (unlocked & bit) != 0 {
                {
                    let pm = self.player_mut(idx);
                    pm.weapon = cand;
                    pm.weapon_fx_t = 0.35;
                }
                let info = cand.info();
                self.add_floater(px_mid, py_top, info.label, info.color);
                self.audio_events.push(AudioEvent::Pickup);
                return true;
            }
        }
        false
    }

    fn player_shoot_slot(&mut self, idx: usize) {
        let (slot, weapon, rapid, ax, ay, cx, cy) = {
            let p = self.player_mut(idx);
            let info = p.weapon.info();
            let rate = info.rate * if p.rapid { 0.55 } else { 1.0 };
            p.fire_cd = rate;
            p.muzzle = 0.11;
            (
                p.slot,
                p.weapon,
                p.rapid,
                p.aim_x as f32,
                p.aim_y as f32,
                p.x + p.w * 0.5,
                p.y + 8.5,
            )
        };
        let _ = rapid;
        let info = weapon.info();
        self.difficulty.record_shot_fired();

        let len = (ax * ax + ay * ay).sqrt().max(1.0);
        let dx = ax / len;
        let dy = ay / len;
        let base_ang = dy.atan2(dx);

        let reach = match weapon {
            WeaponKind::Pulse => 10.5,
            WeaponKind::Spread => 11.5,
            WeaponKind::Laser => 13.5,
        };
        let mx = cx + dx * reach;
        let my = cy + dy * reach;
        self.audio_events.push(AudioEvent::Shoot(weapon));

        match weapon {
            WeaponKind::Spread => {
                for offset in [-0.28f32, 0.0, 0.28] {
                    let ang = base_ang + offset;
                    self.add_bullet_owned(
                        slot,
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
                self.add_bullet_owned(
                    slot,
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
                self.add_bullet_owned(
                    slot,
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

    #[cfg(test)]
    pub(super) fn hurt_player(&mut self, amount: i32, from_x: f32, by_enemy: bool) {
        self.hurt_player_slot(0, amount, from_x, by_enemy);
    }

    pub(super) fn hurt_player_slot(&mut self, idx: usize, _amount: i32, from_x: f32, by_enemy: bool) {
        if idx >= self.player_count() || self.mode != Mode::Playing {
            return;
        }
        {
            let p = self.player_ref(idx);
            if p.dead || p.eliminated || p.invuln > 0.0 {
                return;
            }
        }
        let (cx, cy, py, has_shield) = {
            let p = self.player_ref(idx);
            (p.x + p.w / 2.0, p.y + p.h / 2.0, p.y, p.shield)
        };
        if has_shield {
            {
                let p = self.player_mut(idx);
                p.shield = false;
                p.invuln = 1.25;
            }
            self.shake = self.shake.max(5.0);
            self.flash = self.flash.max(0.25);
            self.burst(cx, cy, 0xFF7CFF9B, 14, 150.0, ParticleShape::Sq);
            self.add_floater(cx, py - 12.0, "SHIELD BLOCK", 0xFF7CFF9B);
            self.audio_events.push(AudioEvent::ShieldBlock);
            self.sync_slot0_mirror();
            return;
        }

        // Every valid hit removes exactly 1 health point (never modified by adaptive difficulty).
        let (new_hp, lives) = {
            let p = self.player_mut(idx);
            p.hp = (p.hp - 1).max(0);
            p.invuln = 1.6;
            p.hud_vfx.update(0.0, p.hp, p.lives);
            (p.hp, p.lives)
        };
        let _ = lives;
        let team_hp = self.team_hp_ratio();
        self.difficulty.record_damage_taken(1, team_hp);

        if by_enemy {
            let knock_dir = if cx < from_x { -1.0 } else { 1.0 };
            self.drop_equipped_power_ups_slot(idx, -knock_dir);
        }

        {
            let p = self.player_mut(idx);
            p.vx = if cx < from_x { -1.0 } else { 1.0 } * 150.0;
            p.vy = -240.0;
            p.on_ground = false;
            p.jump_cut = true;
        }
        self.shake = self.shake.max(7.0);
        self.flash = self.flash.max(0.3);
        self.burst(cx, cy, 0xFFFF5D6C, 12, 170.0, ParticleShape::Shard);
        self.audio_events.push(AudioEvent::Hurt);
        self.sync_slot0_mirror();
        if new_hp <= 0 {
            self.kill_player_slot(idx, false);
        }
    }

    fn drop_equipped_power_ups_slot(&mut self, idx: usize, drop_dir: f32) {
        let (weapon, rapid, cx, cy, py) = {
            let p = self.player_ref(idx);
            (p.weapon, p.rapid, p.x + p.w * 0.5, p.y + p.h * 0.5, p.y)
        };
        let mut to_drop: [Option<PickupKind>; 2] = [None, None];
        let mut count = 0usize;
        match weapon {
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
        if rapid && count < 2 {
            to_drop[count] = Some(PickupKind::Rapid);
            count += 1;
        }
        if count == 0 {
            return;
        }

        // Remove equipped weapon & active power-up immediately and restore default Pulse attack.
        {
            let p = self.player_mut(idx);
            p.weapon = WeaponKind::Pulse;
            p.unlocked_weapons = 1;
            p.rapid = false;
            p.weapon_fx_t = 0.0;
        }

        for (i, slot) in to_drop.into_iter().take(count).enumerate() {
            if let Some(kind) = slot {
                let offset_x = drop_dir * (18.0 + i as f32 * 14.0);
                let vx = drop_dir * (52.0 + i as f32 * 24.0);
                self.spawn_pickup_at(cx + offset_x, cy - 2.0, vx, -145.0, 0.22, kind);
            }
        }
        self.add_floater(cx, py - 12.0, "WEAPON DROPPED!", 0xFFFF9A3C);
    }

    #[cfg(test)]
    pub(super) fn kill_player(&mut self, pit: bool) {
        self.kill_player_slot(0, pit);
    }

    pub(super) fn kill_player_slot(&mut self, idx: usize, pit: bool) {
        if idx >= self.player_count() || self.mode != Mode::Playing {
            return;
        }
        let (cx, cy) = {
            let p = self.player_mut(idx);
            if p.dead || p.eliminated {
                return;
            }
            p.dead = true;
            p.dead_t = 0.0;
            p.hp = 0;
            p.invuln = 0.0;
            if pit {
                p.vy = 0.0;
                p.vx = 0.0;
                p.dead_t = 0.65;
            } else {
                p.vy = -330.0;
                p.vx = 0.0;
            }
            p.lives = (p.lives - 1).max(0);
            p.hud_vfx.update(0.0, 0, p.lives);
            (p.x + p.w / 2.0, p.y + p.h / 2.0)
        };
        self.sync_slot0_mirror();
        self.difficulty.record_player_death();
        self.shake = self.shake.max(10.0);
        self.flash = self.flash.max(0.4);
        if !pit {
            self.burst(cx, cy, 0xFF4DE2FF, 18, 200.0, ParticleShape::Sq);
            self.burst(cx, cy, 0xFFFFFFFF, 10, 150.0, ParticleShape::Sq);
        }
        self.audio_events.push(AudioEvent::Death);
    }

    fn safe_respawn_pos(&self, idx: usize) -> (f32, f32) {
        let fighting_boss = self.arena_locked && self.boss.as_ref().is_some_and(|b| !b.dead);
        if fighting_boss {
            return (
                self.arena_x + 28.0 + (idx as f32 * 10.0),
                GROUND_ROW as f32 * TILE_F - PLAYER_H,
            );
        }
        if self.is_coop {
            // Find any living teammate to respawn safely beside
            for i in 0..self.player_count() {
                if i != idx {
                    let ally = self.player_ref(i);
                    if !ally.dead && !ally.eliminated {
                        let ax = clamp(ally.x, self.cam_x + 16.0, self.cam_x + VIEW_W_F - 28.0);
                        return (ax, ally.y.min(GROUND_ROW as f32 * TILE_F - PLAYER_H));
                    }
                }
            }
            // Fall back to solid ground inside current camera frame
            let start_c = ((self.cam_x + 32.0) / TILE_F).floor() as i32;
            for c in start_c..(start_c + 20) {
                if is_solid(self.level.tile_at(c, GROUND_ROW)) && self.level.tile_at(c, GROUND_ROW - 1) == 0 {
                    return (c as f32 * TILE_F, GROUND_ROW as f32 * TILE_F - PLAYER_H);
                }
            }
        }
        let p = self.player_ref(idx);
        if p.has_cp {
            (p.spawn_x, p.spawn_y)
        } else {
            (self.level.spawn.x + idx as f32 * 10.0, self.level.spawn.y)
        }
    }

    fn after_death_slot(&mut self, idx: usize) {
        if self.mode != Mode::Playing || idx >= self.player_count() {
            return;
        }
        if self.player_ref(idx).lives <= 0 {
            let (px, py, name) = {
                let p = self.player_mut(idx);
                p.eliminated = true;
                (p.x + p.w * 0.5, p.y - 12.0, p.name.clone())
            };
            let all_eliminated = (0..self.player_count()).all(|i| self.player_ref(i).eliminated);
            if all_eliminated {
                self.difficulty.record_attempt_failed();
                self.mode = Mode::GameOver;
                self.game_over_t = 1.2;
                self.audio_events.push(AudioEvent::StopMusic);
                self.audio_events.push(AudioEvent::GameOver);
                if !self.is_coop && self.score > self.hi {
                    self.hi = self.score;
                }
            } else {
                self.add_floater(px, py, &format!("{} KO!", name), 0xFFFF5D6C);
            }
            self.sync_slot0_mirror();
            return;
        }

        let (sx, sy) = self.safe_respawn_pos(idx);
        {
            let p = self.player_mut(idx);
            let old = p.clone();
            let mut fresh = Self::make_player_with_meta(sx, sy, old.slot, old.name, old.avatar);
            fresh.hp = START_HP;
            fresh.lives = old.lives;
            fresh.score = old.score;
            fresh.hud_vfx = old.hud_vfx;
            fresh.hud_vfx.update(0.0, START_HP, old.lives);
            fresh.invuln = 2.4;
            fresh.weapon = old.weapon;
            fresh.unlocked_weapons = old.unlocked_weapons;
            fresh.rapid = old.rapid;
            fresh.shield = old.shield;
            fresh.has_cp = old.has_cp;
            fresh.spawn_x = old.spawn_x;
            fresh.spawn_y = old.spawn_y;
            fresh.next_life_at = old.next_life_at;
            *p = fresh;
        }
        self.sync_slot0_mirror();

        if !self.is_coop {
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
    }

    pub(super) fn check_checkpoints(&mut self) {
        let count = self.player_count();
        for idx in 0..count {
            let (dead, elim, px, py, has_cp, old_sx) = {
                let p = self.player_ref(idx);
                (p.dead, p.eliminated, p.x + p.w / 2.0, p.y + p.h, p.has_cp, p.spawn_x)
            };
            if dead || elim {
                continue;
            }
            let mut marked_cp = false;
            let mut triggered: Option<(f32, f32)> = None;
            for cp in &self.level.checkpoints {
                if (px - cp.x).abs() < 12.0 && (py - cp.y).abs() < 40.0 {
                    let is_new = !has_cp || (old_sx + PLAYER_W / 2.0 - cp.x).abs() > 4.0;
                    marked_cp = true;
                    if is_new {
                        triggered = Some((cp.x, cp.y));
                    }
                }
            }
            if marked_cp {
                self.player_mut(idx).has_cp = true;
            }
            if let Some((cx, cy)) = triggered {
                {
                    let p = self.player_mut(idx);
                    p.spawn_x = cx - p.w / 2.0;
                    p.spawn_y = cy - p.h;
                }
                self.add_floater(cx, cy - 52.0, "CHECKPOINT", 0xFF7CFF9B);
                self.burst(cx, cy - 38.0, 0xFF7CFF9B, 14, 140.0, ParticleShape::Plus);
                self.add_score_for_slot(Some(idx), 150, cx, cy - 28.0);
                self.audio_events.push(AudioEvent::Pickup);
            }
        }
    }

    pub(super) fn check_portal(&mut self) {
        if self.mode != Mode::Playing {
            return;
        }
        let Some(portal) = self.portal.as_ref().cloned() else {
            return;
        };
        if !portal.active {
            return;
        }
        let mut entered_by: Option<(f32, f32, i32)> = None;
        for idx in 0..self.player_count() {
            let p = self.player_ref(idx);
            if p.is_alive_on_field()
                && overlaps(p.x, p.y, p.w, p.h, portal.x + 2.0, portal.y + 2.0, portal.w - 4.0, portal.h - 4.0)
            {
                entered_by = Some((p.x + p.w / 2.0, p.y - 12.0, p.hp));
                break;
            }
        }
        let Some((fx, fy, lead_hp)) = entered_by else {
            return;
        };
        self.mode = Mode::Clear;
        self.stage_clear_t = LEVEL_CLEAR_TIME;
        self.clear_reported = false;
        for idx in 0..self.player_count() {
            let p = self.player_mut(idx);
            p.vx = 0.0;
            p.invuln = 99.0;
        }
        let bonus = 800 + self.stage * 250 + lead_hp * 200;
        self.score += bonus;
        if !self.is_coop && self.score > self.hi {
            self.hi = self.score;
        }
        self.add_floater(fx, fy, &format!("BONUS +{}", bonus), 0xFFFFE45C);
        self.flash = 0.7;
        self.confetti();
        self.audio_events.push(AudioEvent::StageClear);
        self.audio_events.push(AudioEvent::StopMusic);
    }
}
