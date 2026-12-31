use crate::assets::sprites::SpaceSpriteBank;
use crate::assets::*;
use crate::config::*;
use crate::types::*;
use funtime_common::{
    AdaptiveDifficulty, ArcadeGame, AudioEvent, DiscInfo, Hotkey, HudVfx, InputState, Mode,
    NavKey, SaveData, StepOutcome, WeaponKind,
};
use funtime_common::{HitButton, UiAction};
use funtime_utilities::{FastRng, FrameBuffer, VIEW_H_F, VIEW_W_F};

use super::enemies::spawn_wave_entities;

pub struct AstroViperCartridge {
    pub(super) mode: Mode,
    pub(super) muted: bool,
    pub(super) time: f32,
    pub(super) px: f32,
    pub(super) py: f32,
    pub(super) bank_dir: i8,
    pub(super) pvx: f32,
    pub(super) pvy: f32,
    pub(super) hp: i32,
    pub(super) lives: i32,
    pub(super) shield_t: f32,
    pub(super) weapon: SpaceWeapon,
    pub(super) unlocked_weapons: u8,
    pub(super) weapon_t: f32,
    pub(super) muzzle_t: f32,
    pub(super) weapon_fx_t: f32,
    pub(super) overdrive_t: f32,
    pub(super) invuln: f32,
    pub(super) fire_cd: f32,
    pub(super) wave: i32,
    pub(super) score: i32,
    pub(super) hi: i32,
    pub(super) shake: f32,
    pub(super) wave_clear_t: f32,
    pub(super) wave_banner_t: f32,
    pub(super) kills_since_drop: u32,
    pub(super) next_id: u32,
    pub(super) stars: Vec<Star>,
    pub(super) bolts: Vec<SpaceBolt>,
    pub(super) enemies: Vec<SpaceEnemy>,
    pub(super) pending_spawns: Vec<SpaceEnemy>,
    pub(super) boss: Option<SpaceBoss>,
    pub(super) pickups: Vec<SpacePickup>,
    pub(super) sparks: Vec<Spark>,
    pub(super) floaters: Vec<SpaceFloater>,
    pub(super) difficulty: AdaptiveDifficulty,
    pub(super) hud_vfx: HudVfx,
    pub(super) sprites: SpaceSpriteBank,
    pub(super) rng: FastRng,
}

pub fn create(seed: u64, save: &SaveData) -> Box<dyn ArcadeGame> {
    Box::new(AstroViperCartridge::new(seed, save.muted))
}

impl AstroViperCartridge {
    pub fn new(seed: u64, muted: bool) -> Self {
        let mut rng = FastRng::new(seed ^ 0xA572_0911);
        let mut stars = Vec::with_capacity(STAR_COUNT);
        for i in 0..STAR_COUNT {
            let layer = i % 3;
            stars.push(Star {
                x: rng.f32() * VIEW_W_F,
                y: rng.f32() * VIEW_H_F,
                speed: match layer {
                    0 => 22.0,
                    1 => 48.0,
                    _ => 92.0,
                },
                color: STAR_COLORS[layer],
            });
        }
        Self {
            mode: Mode::Title,
            muted,
            time: 0.0,
            px: VIEW_W_F * 0.5,
            py: VIEW_H_F - PLAYER_START_OFFSET_Y,
            bank_dir: 0,
            pvx: 0.0,
            pvy: 0.0,
            hp: START_HP,
            lives: START_LIVES,
            shield_t: 0.0,
            weapon: SpaceWeapon::Pulse,
            unlocked_weapons: 1,
            weapon_t: 0.0,
            muzzle_t: 0.0,
            weapon_fx_t: 0.0,
            overdrive_t: 0.0,
            invuln: 0.0,
            fire_cd: 0.0,
            wave: 1,
            score: 0,
            hi: 0,
            shake: 0.0,
            wave_clear_t: 0.0,
            wave_banner_t: 0.0,
            kills_since_drop: 0,
            next_id: 1,
            stars,
            bolts: Vec::with_capacity(64),
            enemies: Vec::with_capacity(28),
            pending_spawns: Vec::with_capacity(16),
            boss: None,
            pickups: Vec::with_capacity(8),
            sparks: Vec::with_capacity(128),
            floaters: Vec::with_capacity(16),
            difficulty: AdaptiveDifficulty::new(),
            hud_vfx: HudVfx::new(START_HP, START_LIVES),
            sprites: SpaceSpriteBank::new(),
            rng,
        }
    }

    pub fn start_wave(&mut self, wave: i32, out: &mut StepOutcome) {
        self.wave = wave;
        self.wave_banner_t = 2.0;
        self.bolts.clear();
        let hp_ratio = (self.hp as f32 / START_HP as f32).clamp(0.0, 1.0);
        self.difficulty.begin_stage(expected_wave_time(wave), hp_ratio);
        let prof = self.difficulty.profile();
        spawn_wave_entities(
            wave,
            &prof,
            &mut self.next_id,
            &mut self.rng,
            &mut self.enemies,
            &mut self.pending_spawns,
            &mut self.boss,
            out,
        );
    }

    fn reset_run(&mut self, preserve_difficulty: bool, out: &mut StepOutcome) {
        if preserve_difficulty {
            self.difficulty.record_attempt_failed();
        } else {
            self.difficulty = AdaptiveDifficulty::new();
        }
        self.mode = Mode::Playing;
        self.px = VIEW_W_F * 0.5;
        self.py = VIEW_H_F - PLAYER_START_OFFSET_Y;
        self.bank_dir = 0;
        self.pvx = 0.0;
        self.pvy = 0.0;
        self.hp = START_HP;
        self.lives = START_LIVES;
        self.shield_t = INITIAL_SHIELD_SEC;
        self.weapon = SpaceWeapon::Pulse;
        self.unlocked_weapons = 1;
        self.weapon_t = 0.0;
        self.muzzle_t = 0.0;
        self.weapon_fx_t = 0.0;
        self.overdrive_t = 0.0;
        self.invuln = INITIAL_INVULN_SEC;
        self.fire_cd = 0.0;
        self.score = 0;
        self.shake = 0.0;
        self.wave_clear_t = 0.0;
        self.kills_since_drop = 0;
        self.hud_vfx.reset(START_HP, START_LIVES);
        self.pickups.clear();
        self.sparks.clear();
        self.floaters.clear();
        self.pending_spawns.clear();
        self.start_wave(1, out);
        out.audio_events.push(AudioEvent::Start);
        out.audio_events.push(AudioEvent::StartMusic);
    }

    pub fn cycle_weapon(&mut self, out: &mut StepOutcome) -> bool {
        if self.mode != Mode::Playing {
            return false;
        }
        const ORDER: [(SpaceWeapon, u8, &str, u32); 3] = [
            (SpaceWeapon::Pulse, 1, "PULSE", BOLT_NORMAL),
            (SpaceWeapon::Twin, 2, "TWIN LASER", BOLT_TWIN),
            (SpaceWeapon::Spread, 4, "SPREAD", BOLT_SPREAD),
        ];
        let cur = ORDER.iter().position(|&(w, _, _, _)| w == self.weapon).unwrap_or(0);
        for off in 1..ORDER.len() {
            let (cand, bit, label, col) = ORDER[(cur + off) % ORDER.len()];
            if (self.unlocked_weapons & bit) != 0 {
                self.weapon = cand;
                self.weapon_fx_t = 0.35;
                self.add_floater(self.px, self.py - 12.0, label, col);
                out.audio_events.push(AudioEvent::Pickup);
                return true;
            }
        }
        false
    }

    pub(super) fn emit_burst(&mut self, x: f32, y: f32, color: u32, n: usize) {
        for _ in 0..n {
            let ang = self.rng.f32() * std::f32::consts::TAU;
            let spd = 40.0 + self.rng.f32() * 120.0;
            let life = 0.30 + self.rng.f32() * 0.25;
            self.sparks.push(Spark {
                x,
                y,
                vx: ang.cos() * spd,
                vy: ang.sin() * spd,
                life,
                max: life,
                color,
            });
        }
        if self.sparks.len() > 256 {
            let excess = self.sparks.len() - 256;
            self.sparks.drain(0..excess);
        }
    }

    pub(super) fn add_floater(&mut self, x: f32, y: f32, text: &str, color: u32) {
        self.floaters.push(SpaceFloater {
            x,
            y,
            text: text.to_string(),
            life: 0.9,
            color,
        });
        if self.floaters.len() > 16 {
            self.floaters.remove(0);
        }
    }

    pub(super) fn spawn_pickup(&mut self, x: f32, y: f32, forced: Option<SpacePickupKind>) {
        let kind = forced.unwrap_or_else(|| {
            let need_life = self.lives < MAX_LIVES;
            let r = self.rng.f32();
            if need_life && r < 0.14 {
                SpacePickupKind::ExtraLife
            } else if r < 0.36 {
                SpacePickupKind::TwinLaser
            } else if r < 0.62 {
                SpacePickupKind::SpreadCannon
            } else if r < 0.82 {
                SpacePickupKind::ShieldCell
            } else {
                SpacePickupKind::Overdrive
            }
        });
        self.spawn_pickup_at(x, y, 26.0, 0.0, kind);
    }

    pub(super) fn spawn_pickup_at(
        &mut self,
        x: f32,
        y: f32,
        vy: f32,
        grace: f32,
        kind: SpacePickupKind,
    ) {
        let px = x.clamp(18.0, VIEW_W_F - 18.0);
        let py = y.clamp(34.0, VIEW_H_F - 30.0);
        self.pickups.push(SpacePickup {
            x: px,
            y: py,
            vy,
            kind,
            t: 0.0,
            life: PICKUP_LIFETIME_SEC,
            max_life: PICKUP_LIFETIME_SEC,
            pickup_grace: grace,
            collected: false,
        });
        self.emit_burst(px, py, kind.color(), 6);
    }

    fn apply_pickup(&mut self, kind: SpacePickupKind, out: &mut StepOutcome) {
        let mut msg = kind.label();
        match kind {
            SpacePickupKind::TwinLaser => {
                self.weapon = SpaceWeapon::Twin;
                self.unlocked_weapons |= 2;
                self.weapon_t = WEAPON_UPGRADE_SEC;
                self.weapon_fx_t = 0.45;
            }
            SpacePickupKind::SpreadCannon => {
                self.weapon = SpaceWeapon::Spread;
                self.unlocked_weapons |= 4;
                self.weapon_t = WEAPON_UPGRADE_SEC;
                self.weapon_fx_t = 0.45;
            }
            SpacePickupKind::ShieldCell => {
                self.shield_t = 6.0;
            }
            SpacePickupKind::ExtraLife => {
                if self.lives < MAX_LIVES {
                    self.lives += 1;
                    out.audio_events.push(AudioEvent::OneUp);
                } else {
                    self.score += 300;
                    if self.score > self.hi {
                        self.hi = self.score;
                    }
                    msg = "MAX LIVES";
                }
            }
            SpacePickupKind::Overdrive => {
                self.overdrive_t = OVERDRIVE_SEC;
                self.weapon_fx_t = 0.40;
            }
        }
        self.hud_vfx.update(0.0, self.hp, self.lives);
        self.add_floater(self.px, self.py - 12.0, msg, kind.color());
        self.emit_burst(self.px, self.py, kind.color(), 10);
        if kind != SpacePickupKind::ExtraLife {
            out.audio_events.push(AudioEvent::Pickup);
        }
    }

    fn drop_equipped_weapon_and_powerup(&mut self) {
        let mut dropped_any = false;
        let base_x = self.px;
        let base_y = (self.py - 6.0).clamp(36.0, VIEW_H_F - 32.0);
        let dir = if self.px > VIEW_W_F * 0.5 { -1.0 } else { 1.0 };

        match self.weapon {
            SpaceWeapon::Twin => {
                self.spawn_pickup_at(base_x + dir * 20.0, base_y, 18.0, 0.22, SpacePickupKind::TwinLaser);
                dropped_any = true;
            }
            SpaceWeapon::Spread => {
                self.spawn_pickup_at(base_x + dir * 20.0, base_y, 18.0, 0.22, SpacePickupKind::SpreadCannon);
                dropped_any = true;
            }
            SpaceWeapon::Pulse => {}
        }
        if self.overdrive_t > 0.0 {
            let offset = if dropped_any { -dir * 20.0 } else { dir * 20.0 };
            self.spawn_pickup_at(base_x + offset, base_y, 18.0, 0.22, SpacePickupKind::Overdrive);
            dropped_any = true;
        }
        if dropped_any {
            self.weapon = SpaceWeapon::Pulse;
            self.unlocked_weapons = 1;
            self.weapon_t = 0.0;
            self.overdrive_t = 0.0;
            self.weapon_fx_t = 0.0;
            self.add_floater(self.px, self.py - 16.0, "WEAPON DROPPED!", 0xFFFF9A3C);
        }
    }

    pub(super) fn hurt_ship(&mut self, out: &mut StepOutcome) {
        if self.invuln > 0.0 || self.mode != Mode::Playing {
            return;
        }
        if self.shield_t > 0.0 {
            self.shield_t = 0.0;
            self.invuln = 1.15;
            self.shake = self.shake.max(4.0);
            self.emit_burst(self.px, self.py, SHIP_SHIELD, 12);
            out.audio_events.push(AudioEvent::ShieldBlock);
            return;
        }

        // Every valid enemy hit removes exactly 1 health point and drops active weapon/power-up.
        self.hp = (self.hp - 1).max(0);
        self.invuln = INITIAL_INVULN_SEC;
        self.shake = self.shake.max(7.0);
        self.emit_burst(self.px, self.py, BOLT_ENEMY, 18);
        self.difficulty.record_damage_taken(1, (self.hp as f32 / START_HP as f32).clamp(0.0, 1.0));
        self.drop_equipped_weapon_and_powerup();

        if self.hp <= 0 {
            self.lives = (self.lives - 1).max(0);
            self.difficulty.record_player_death();
            if self.lives <= 0 {
                self.difficulty.record_attempt_failed();
                self.hp = 0;
                self.hud_vfx.update(0.0, 0, 0);
                self.mode = Mode::GameOver;
                if self.score > self.hi {
                    self.hi = self.score;
                }
                out.audio_events.push(AudioEvent::StopMusic);
                out.audio_events.push(AudioEvent::GameOver);
            } else {
                // Consume 1 life and restore health cleanly to START_HP (3)
                self.hp = START_HP;
                self.px = VIEW_W_F * 0.5;
                self.py = VIEW_H_F - PLAYER_START_OFFSET_Y;
                self.invuln = 2.2;
                self.bolts.retain(|b| b.friendly);
                self.hud_vfx.update(0.0, self.hp, self.lives);
                self.add_floater(self.px, self.py - 14.0, "LIFE LOST!", 0xFFFF5D6C);
                out.audio_events.push(AudioEvent::Death);
            }
        } else {
            self.hud_vfx.update(0.0, self.hp, self.lives);
            out.audio_events.push(AudioEvent::Hurt);
        }
    }
}

impl ArcadeGame for AstroViperCartridge {
    fn info(&self) -> &'static DiscInfo {
        &DISC
    }

    fn tick(&mut self, dt: f32, input: InputState, out: &mut StepOutcome) {
        self.time += dt;
        self.shake = (self.shake - dt * 28.0).max(0.0);
        for st in &mut self.stars {
            st.y += st.speed * dt;
            if st.y >= VIEW_H_F {
                st.y -= VIEW_H_F;
                st.x = self.rng.f32() * VIEW_W_F;
            }
        }
        for sp in &mut self.sparks {
            sp.life -= dt;
            sp.x += sp.vx * dt;
            sp.y += sp.vy * dt;
        }
        self.sparks.retain(|s| s.life > 0.0);
        for fl in &mut self.floaters {
            fl.life -= dt;
        }
        self.floaters.retain(|f| f.life > 0.0);

        if self.mode != Mode::Playing {
            return;
        }

        self.invuln = (self.invuln - dt).max(0.0);
        self.shield_t = (self.shield_t - dt).max(0.0);
        self.fire_cd = (self.fire_cd - dt).max(0.0);
        self.muzzle_t = (self.muzzle_t - dt).max(0.0);
        self.weapon_fx_t = (self.weapon_fx_t - dt).max(0.0);
        self.wave_banner_t = (self.wave_banner_t - dt).max(0.0);
        self.overdrive_t = (self.overdrive_t - dt).max(0.0);
        self.difficulty.tick(dt, (self.hp as f32 / START_HP as f32).clamp(0.0, 1.0));
        self.hud_vfx.update(dt, self.hp, self.lives);
        if self.weapon_t > 0.0 {
            self.weapon_t -= dt;
            if self.weapon_t <= 0.0 {
                self.weapon = SpaceWeapon::Pulse;
                self.unlocked_weapons = 1;
            }
        } else if self.weapon != SpaceWeapon::Pulse {
            self.weapon = SpaceWeapon::Pulse;
            self.unlocked_weapons = 1;
        }

        let dx = (if input.right { 1.0 } else { 0.0 }) - (if input.left { 1.0 } else { 0.0 });
        let dy = (if input.down { 1.0 } else { 0.0 }) - (if input.up { 1.0 } else { 0.0 });
        self.bank_dir = if dx < -0.1 { -1 } else if dx > 0.1 { 1 } else { 0 };
        let spd_mul = if self.overdrive_t > 0.0 { 1.2 } else { 1.0 };
        self.pvx = dx * PLAYER_SPEED_X * spd_mul;
        self.pvy = dy * PLAYER_SPEED_Y * spd_mul;
        self.px = (self.px + self.pvx * dt).clamp(PLAYER_MARGIN_X, VIEW_W_F - PLAYER_MARGIN_X);
        self.py = (self.py + self.pvy * dt).clamp(PLAYER_MIN_Y, VIEW_H_F - PLAYER_MARGIN_BOTTOM);

        if (input.fire || input.jump) && self.fire_cd <= 0.0 {
            let od_mul = if self.overdrive_t > 0.0 { 0.65 } else { 1.0 };
            let pierce = self.overdrive_t > 0.0 || self.weapon == SpaceWeapon::Twin;
            self.muzzle_t = 0.10;
            self.difficulty.record_shot_fired();
            match self.weapon {
                SpaceWeapon::Twin => {
                    self.fire_cd = 0.14 * od_mul;
                    out.audio_events.push(AudioEvent::Shoot(WeaponKind::Laser));
                    for (ox, vx) in [(-6.0f32, -10.0), (6.0, 10.0)] {
                        self.bolts.push(SpaceBolt {
                            x: self.px + ox, y: self.py - 8.0, vx, vy: -340.0,
                            w: 3.0, h: 8.0, friendly: true, pierce: true,
                            kind: BoltKind::PlayerTwin, color: BOLT_TWIN, life: 1.5, t: 0.0, grazed: false,
                        });
                    }
                }
                SpaceWeapon::Spread => {
                    self.fire_cd = 0.18 * od_mul;
                    out.audio_events.push(AudioEvent::Shoot(WeaponKind::Spread));
                    for (vx, vy) in [(-75.0f32, -295.0), (0.0, -315.0), (75.0, -295.0)] {
                        self.bolts.push(SpaceBolt {
                            x: self.px, y: self.py - 8.0, vx, vy,
                            w: 4.0, h: 7.0, friendly: true, pierce,
                            kind: BoltKind::PlayerSpread, color: BOLT_SPREAD, life: 1.5, t: 0.0, grazed: false,
                        });
                    }
                }
                SpaceWeapon::Pulse => {
                    self.fire_cd = 0.19 * od_mul;
                    out.audio_events.push(AudioEvent::Shoot(WeaponKind::Pulse));
                    self.bolts.push(SpaceBolt {
                        x: self.px, y: self.py - 9.0, vx: 0.0, vy: -315.0,
                        w: 3.0, h: 8.0, friendly: true, pierce,
                        kind: BoltKind::PlayerPulse, color: BOLT_NORMAL, life: 1.5, t: 0.0, grazed: false,
                    });
                }
            }
        }

        // Update enemies & active boss
        self.update_enemies(dt, out);
        self.update_boss(dt, out);

        // Update pickups (stay available on playfield for 3 seconds; remove immediately on collection)
        let mut collected = Vec::new();
        for p in &mut self.pickups {
            if p.collected || p.life <= 0.0 {
                continue;
            }
            p.t += dt;
            p.life -= dt;
            p.pickup_grace = (p.pickup_grace - dt).max(0.0);
            p.vy = (p.vy - 10.0 * dt).max(4.0);
            p.y = (p.y + p.vy * dt).min(VIEW_H_F - 26.0);
            if p.life <= 0.0001 {
                p.life = 0.0;
                continue;
            }
            if !p.collected
                && p.pickup_grace <= 0.0
                && (p.x - self.px).abs() < 15.0
                && (p.y - self.py).abs() < 15.0
            {
                p.collected = true;
                p.life = 0.0;
                collected.push(p.kind);
            }
        }
        self.pickups.retain(|p| !p.collected && p.life > 0.0001);
        for k in collected {
            self.apply_pickup(k, out);
        }

        // Update bolts
        for b in &mut self.bolts {
            b.t += dt;
            b.life -= dt;
            b.x += b.vx * dt;
            b.y += b.vy * dt;
        }
        self.bolts.retain(|b| b.life > 0.0 && b.y > -16.0 && b.y < VIEW_H_F + 16.0 && b.x > -16.0 && b.x < VIEW_W_F + 16.0);

        // Bolt collision checks
        let mut remove_bolts = vec![false; self.bolts.len()];
        let mut hit_enemies: Vec<(usize, bool)> = Vec::new();
        let mut hit_player = false;
        let mut dodged_count = 0u32;
        let mut boss_dmg = 0i32;
        let mut boss_blocked = false;

        let boss_box = self.boss.as_ref().and_then(|b| {
            if !b.dead && b.state != SpaceBossState::Enter && b.state != SpaceBossState::Dying {
                Some((b.x, b.y, b.w, b.h, b.shielded))
            } else {
                None
            }
        });

        for (bi, b) in self.bolts.iter_mut().enumerate() {
            if !b.friendly {
                if (b.x - self.px).abs() < (b.w * 0.5 + 5.5) && (b.y - self.py).abs() < (b.h * 0.5 + 5.5) {
                    remove_bolts[bi] = true;
                    hit_player = true;
                } else if !b.grazed && (b.x - self.px).abs() < 24.0 && (b.y - self.py).abs() < 24.0 {
                    b.grazed = true;
                    dodged_count += 1;
                }
                continue;
            }

            let mut hit_something = false;
            for (ei, e) in self.enemies.iter().enumerate() {
                if e.dead {
                    continue;
                }
                let spec = e.kind.spec();
                if (b.x - e.x).abs() < (spec.w * 0.5 + 2.0) && (b.y - e.y).abs() < (spec.h * 0.5 + 3.0) {
                    remove_bolts[bi] = true;
                    hit_enemies.push((ei, b.pierce));
                    hit_something = true;
                    break;
                }
            }
            if !hit_something {
                if let Some((bx, by, bw, bh, b_shielded)) = boss_box {
                    if b.x >= bx && b.x <= bx + bw && b.y >= by && b.y <= by + bh {
                        remove_bolts[bi] = true;
                        if b_shielded && !b.pierce {
                            boss_blocked = true;
                        } else {
                            boss_dmg += 1;
                        }
                    }
                }
            }
        }

        let mut bi_idx = 0usize;
        self.bolts.retain(|_| {
            let keep = !remove_bolts[bi_idx];
            bi_idx += 1;
            keep
        });

        for _ in 0..dodged_count {
            self.difficulty.record_attack_dodged();
        }
        if hit_player {
            self.hurt_ship(out);
        }

        let mut killed_drops: Vec<(f32, f32, SpaceEnemyKind, u32)> = Vec::new();
        for (ei, pierce) in hit_enemies {
            if let Some(e) = self.enemies.get_mut(ei) {
                if e.dead {
                    continue;
                }
                if e.shielded && !pierce {
                    out.audio_events.push(AudioEvent::ShieldBlock);
                    self.sparks.push(Spark {
                        x: e.x, y: e.y + 6.0, vx: (self.rng.f32() - 0.5) * 60.0, vy: 40.0,
                        life: 0.2, max: 0.2, color: 0xFF4DE2FF,
                    });
                    continue;
                }
                self.difficulty.record_shot_hit(1.0);
                e.hp -= 1;
                e.hit_flash = 0.09;
                if e.hp <= 0 {
                    e.dead = true;
                    e.dead_t = 0.0;
                    e.telegraph_active = false;
                    let spec = e.kind.spec();
                    self.score += spec.score;
                    if self.score > self.hi {
                        self.hi = self.score;
                    }
                    killed_drops.push((e.x, e.y, e.kind, spec.color));
                } else {
                    out.audio_events.push(AudioEvent::Hit);
                }
            }
        }

        let prof = self.difficulty.profile();
        for (kx, ky, kind, col) in killed_drops {
            self.difficulty.record_enemy_defeated();
            self.emit_burst(kx, ky, col, 12);
            self.add_floater(kx, ky - 4.0, &format!("+{}", kind.spec().score), 0xFFFFE45C);
            out.audio_events.push(AudioEvent::Explode { big: kind.spec().hp >= 4 });
            self.kills_since_drop += 1;
            let base_rate = if kind.spec().hp >= 4 { 0.42 } else { 0.18 };
            let wave1_bonus = if self.wave == 1 { 0.12 } else { 0.0 };
            let drop_rate = (base_rate + wave1_bonus + prof.drop_bonus).clamp(0.16, 0.85);
            let pity_limit = if prof.tier <= funtime_common::DifficultyTier::Easy { 3 } else { 4 };
            if self.kills_since_drop >= pity_limit || self.rng.f32() < drop_rate {
                self.kills_since_drop = 0;
                self.spawn_pickup(kx, ky, None);
            }
        }

        if boss_blocked {
            out.audio_events.push(AudioEvent::ShieldBlock);
        }
        if boss_dmg > 0 {
            self.difficulty.record_shot_hit(boss_dmg as f32);
            out.audio_events.push(AudioEvent::BossHit);
            let mut burst_pos = None;
            if let Some(b) = self.boss.as_mut() {
                let extra = if b.vulnerable > 0.0 { 1 } else { 0 };
                b.hp -= boss_dmg + extra;
                b.hit_flash = 0.08;
                burst_pos = Some((b.x + b.w * 0.5, b.y + b.h * 0.8));
                if b.hp <= 0 {
                    b.hp = 0;
                    b.state = SpaceBossState::Dying;
                    b.timer = 1.4;
                    b.telegraph_active = false;
                    self.shake = 10.0;
                    self.difficulty.record_enemy_defeated();
                }
            }
            if let Some((bx, by)) = burst_pos {
                self.emit_burst(bx, by, 0xFFFFE45C, 4);
            }
        }

        self.enemies.retain(|e| !(e.dead && e.dead_t > 0.40));

        // Enemy / Boss body collision with player
        let mut collided = false;
        for e in &self.enemies {
            if !e.dead && (e.x - self.px).abs() < 11.0 && (e.y - self.py).abs() < 11.0 {
                collided = true;
                break;
            }
        }
        if !collided {
            if let Some(b) = &self.boss {
                if !b.dead && b.state != SpaceBossState::Dying
                    && self.px >= b.x - 4.0 && self.px <= b.x + b.w + 4.0
                    && self.py >= b.y - 4.0 && self.py <= b.y + b.h + 4.0
                {
                    collided = true;
                }
            }
        }
        if collided {
            self.hurt_ship(out);
        }

        // Check wave completion (no remaining enemies onscreen, queued, or active boss)
        let alive_enemies = self.enemies.iter().any(|e| !e.dead);
        let alive_boss = self.boss.as_ref().is_some_and(|b| !b.dead);
        if !alive_enemies && self.pending_spawns.is_empty() && !alive_boss {
            self.wave_clear_t += dt;
            if self.wave_clear_t > WAVE_CLEAR_DELAY_SEC {
                self.wave_clear_t = 0.0;
                self.score += WAVE_CLEAR_BONUS;
                if self.score > self.hi {
                    self.hi = self.score;
                }
                self.difficulty.record_stage_clear((self.hp as f32 / START_HP as f32).clamp(0.0, 1.0));
                let next_wave = self.wave + 1;
                self.start_wave(next_wave, out);
                out.audio_events.push(AudioEvent::StageClear);
            }
        }
    }

    fn render(&mut self, fb: &mut FrameBuffer, buttons: &mut Vec<HitButton>, _show_touch: bool) {
        self.render_scene(fb, buttons);
    }

    fn on_hotkey(&mut self, key: Hotkey, out: &mut StepOutcome) -> bool {
        match key {
            Hotkey::BackOrPause => {
                self.mode = match self.mode {
                    Mode::Playing => {
                        out.audio_events.push(AudioEvent::StopMusic);
                        Mode::Paused
                    }
                    Mode::Paused => {
                        out.audio_events.push(AudioEvent::StartMusic);
                        Mode::Playing
                    }
                    _ => self.mode,
                };
                true
            }
            Hotkey::ToggleMute => {
                self.muted = !self.muted;
                out.audio_events.push(AudioEvent::SetMuted(self.muted));
                true
            }
            Hotkey::Restart => {
                if matches!(self.mode, Mode::Playing | Mode::Paused | Mode::GameOver) {
                    self.reset_run(true, out);
                    true
                } else {
                    false
                }
            }
            Hotkey::EjectDisc => {
                out.audio_events.push(AudioEvent::StopMusic);
                out.eject_to_cd = true;
                true
            }
            Hotkey::CycleWeapon => self.cycle_weapon(out),
            Hotkey::ToggleGfx => false,
        }
    }

    fn on_nav(&mut self, nav: NavKey, out: &mut StepOutcome) -> bool {
        if nav != NavKey::Confirm {
            return false;
        }
        match self.mode {
            Mode::Title => {
                self.reset_run(false, out);
                true
            }
            Mode::GameOver => {
                self.reset_run(true, out);
                true
            }
            Mode::Paused => {
                self.mode = Mode::Playing;
                out.audio_events.push(AudioEvent::StartMusic);
                true
            }
            _ => false,
        }
    }

    fn on_ui_action(&mut self, action: UiAction, out: &mut StepOutcome) -> bool {
        match action {
            UiAction::StartGame => {
                self.reset_run(false, out);
                true
            }
            UiAction::RestartStage | UiAction::ContinueGame => {
                self.reset_run(true, out);
                true
            }
            UiAction::Resume => {
                self.mode = Mode::Playing;
                out.audio_events.push(AudioEvent::StartMusic);
                true
            }
            UiAction::TogglePause => self.on_hotkey(Hotkey::BackOrPause, out),
            UiAction::ToggleMute => self.on_hotkey(Hotkey::ToggleMute, out),
            UiAction::EjectDisc => self.on_hotkey(Hotkey::EjectDisc, out),
            UiAction::CycleWeapon => self.cycle_weapon(out),
            _ => false,
        }
    }

    fn is_playing(&self) -> bool {
        self.mode == Mode::Playing
    }

    fn current_hi(&self) -> i32 {
        self.hi
    }

    fn current_muted(&self) -> bool {
        self.muted
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn astro_viper_launches_and_fires() {
        let mut game = AstroViperCartridge::new(42, false);
        assert_eq!(game.info().id, "astro-viper");
        let mut out = StepOutcome::default();
        assert!(game.on_nav(NavKey::Confirm, &mut out));
        assert!(game.is_playing());
        game.tick(
            1.0 / 60.0,
            InputState {
                fire: true,
                ..Default::default()
            },
            &mut out,
        );
        assert!(!game.bolts.is_empty());
    }

    #[test]
    fn astro_viper_wave_progression_covers_all_categories_and_bosses() {
        let mut game = AstroViperCartridge::new(777, false);
        let mut out = StepOutcome::default();
        game.reset_run(false, &mut out);

        let mut seen_kinds = HashSet::new();
        let mut seen_cats = HashSet::new();
        let mut seen_bosses = Vec::new();
        let mut fb = FrameBuffer::new();
        let mut buttons = Vec::new();

        for w in 1..=12 {
            game.start_wave(w, &mut out);
            for e in game.enemies.iter().chain(game.pending_spawns.iter()) {
                seen_kinds.insert(e.kind);
                seen_cats.insert(e.kind.spec().category);
            }
            if let Some(b) = &game.boss {
                seen_bosses.push(b.kind);
                seen_cats.insert(b.kind.category());
            }
            for _ in 0..90 {
                game.hp = START_HP;
                game.invuln = 1.0;
                game.tick(1.0 / 60.0, InputState { right: true, fire: true, ..Default::default() }, &mut out);
            }
            buttons.clear();
            game.render(&mut fb, &mut buttons, false);
        }

        assert_eq!(seen_kinds.len(), 10, "All 10 space enemy kinds should appear across waves");
        assert_eq!(seen_cats.len(), 5, "All 5 creature categories should appear");
        assert_eq!(
            seen_bosses,
            vec![
                SpaceBossKind::Dreadnought,
                SpaceBossKind::LeviathanHydra,
                SpaceBossKind::AstralOvermind,
                SpaceBossKind::ValkyriePrime,
            ]
        );
    }

    #[test]
    fn astro_viper_aegis_shield_and_pickups_work() {
        let mut game = AstroViperCartridge::new(99, false);
        let mut out = StepOutcome::default();
        game.reset_run(false, &mut out);
        game.enemies.clear();
        game.pending_spawns.clear();

        let prof = game.difficulty.profile();
        let mut drone = super::super::enemies::make_space_enemy(
            SpaceEnemyKind::AegisDrone,
            240.0,
            80.0,
            0,
            5,
            &prof,
            &mut game.next_id,
            &mut game.rng,
        );
        drone.t = 0.0;
        drone.shielded = true;
        let start_hp = drone.hp;
        game.enemies.push(drone);

        // Normal pulse bolt is blocked by active AegisDrone shield
        game.bolts.push(SpaceBolt {
            x: 240.0, y: 80.0, vx: 0.0, vy: -300.0,
            w: 3.0, h: 8.0, friendly: true, pierce: false,
            kind: BoltKind::PlayerPulse, color: BOLT_NORMAL, life: 1.0, t: 0.0, grazed: false,
        });
        game.tick(1.0 / 60.0, InputState::default(), &mut out);
        assert_eq!(game.enemies[0].hp, start_hp);

        // Twin Laser pierces the shield!
        let ex = game.enemies[0].x;
        let ey = game.enemies[0].y;
        game.bolts.push(SpaceBolt {
            x: ex, y: ey, vx: 0.0, vy: -300.0,
            w: 3.0, h: 8.0, friendly: true, pierce: true,
            kind: BoltKind::PlayerTwin, color: BOLT_TWIN, life: 1.0, t: 0.0, grazed: false,
        });
        game.tick(1.0 / 60.0, InputState::default(), &mut out);
        assert_eq!(game.enemies[0].hp, start_hp - 1);

        // Pickups apply upgrades cleanly
        game.spawn_pickup(game.px, game.py, Some(SpacePickupKind::SpreadCannon));
        game.tick(1.0 / 60.0, InputState::default(), &mut out);
        assert_eq!(game.weapon, SpaceWeapon::Spread);
    }

    #[test]
    fn astro_viper_boss_defeat_advances_wave_and_handles_dense_swarm() {
        let mut game = AstroViperCartridge::new(555, false);
        let mut out = StepOutcome::default();
        game.reset_run(false, &mut out);

        // Verify boss defeat on wave 3 transitions cleanly to wave 4
        game.start_wave(3, &mut out);
        assert!(game.boss.is_some());
        if let Some(b) = game.boss.as_mut() {
            b.state = SpaceBossState::Move;
            b.y = 54.0;
            b.hp = 1;
        }
        game.bolts.push(SpaceBolt {
            x: game.boss.as_ref().unwrap().x + 20.0,
            y: game.boss.as_ref().unwrap().y + 16.0,
            vx: 0.0, vy: -200.0, w: 3.0, h: 8.0,
            friendly: true, pierce: true, kind: BoltKind::PlayerTwin,
            color: BOLT_TWIN, life: 1.0, t: 0.0, grazed: false,
        });
        // Step through Dying sequence + wave clear delay -> wave 4
        for _ in 0..240 {
            game.hp = START_HP;
            game.invuln = 1.0;
            game.tick(1.0 / 60.0, InputState::default(), &mut out);
            if game.wave == 4 {
                break;
            }
        }
        assert_eq!(game.wave, 4);
        assert!(game.boss.is_none());

        // Stress test dense enemy count + sparks cap
        let prof = game.difficulty.profile();
        for i in 0..24 {
            let e = super::super::enemies::make_space_enemy(
                SpaceEnemyKind::NebulaJelly,
                30.0 + (i % 8) as f32 * 52.0,
                40.0 + (i / 8) as f32 * 30.0,
                i,
                10,
                &prof,
                &mut game.next_id,
                &mut game.rng,
            );
            game.enemies.push(e);
        }
        let mut fb = FrameBuffer::new();
        let mut btns = Vec::new();
        for _ in 0..120 {
            game.hp = START_HP;
            game.invuln = 1.0;
            game.tick(1.0 / 60.0, InputState { fire: true, ..Default::default() }, &mut out);
        }
        game.render(&mut fb, &mut btns, false);
        assert!(game.sparks.len() <= 256);
    }

    #[test]
    fn astro_viper_adaptive_difficulty_wave1_pacing_and_struggle() {
        let mut game = AstroViperCartridge::new(404, false);
        let mut out = StepOutcome::default();
        game.reset_run(false, &mut out);

        // Wave 1 must start at Beginner with bounded active enemies onscreen
        assert_eq!(game.difficulty.tier(), funtime_common::DifficultyTier::Beginner);
        assert!(game.enemies.len() <= 4, "Wave 1 Beginner should cap initial onscreen enemies, got {}", game.enemies.len());

        // Skilled performance climbs difficulty
        for sec in 0..45 {
            if sec % 2 == 0 {
                game.difficulty.record_shot_fired();
                game.difficulty.record_shot_hit(2.0);
                game.difficulty.record_enemy_defeated();
                game.difficulty.record_attack_dodged();
            }
            game.difficulty.tick(1.0, 1.0);
        }
        let peak = game.difficulty.tier();
        assert!(peak >= funtime_common::DifficultyTier::Normal);

        // Retrying after struggle lowers difficulty and engages breather protection
        game.difficulty.record_player_death();
        game.reset_run(true, &mut out);
        assert!(game.difficulty.tier() < peak);
        assert!(game.difficulty.breather_active());
    }

    #[test]
    fn astro_viper_weapon_visuals_switching_and_3s_drops() {
        let mut game = AstroViperCartridge::new(606, false);
        let mut out = StepOutcome::default();
        game.reset_run(false, &mut out);
        let mut fb = FrameBuffer::new();
        let mut btns = Vec::new();

        game.render(&mut fb, &mut btns, false);
        let pulse_pixels = fb.pixels.clone();

        // Collect TwinLaser -> weapon & ship visuals change immediately
        game.spawn_pickup(game.px, game.py, Some(SpacePickupKind::TwinLaser));
        game.tick(1.0 / 60.0, InputState::default(), &mut out);
        assert_eq!(game.weapon, SpaceWeapon::Twin);
        btns.clear();
        game.render(&mut fb, &mut btns, false);
        assert_ne!(pulse_pixels, fb.pixels, "Viper visual must reflect TwinLaser weapon pod");

        // Collect SpreadCannon -> changes weapon again; CycleWeapon switches back cleanly
        game.spawn_pickup(game.px, game.py, Some(SpacePickupKind::SpreadCannon));
        game.tick(1.0 / 60.0, InputState::default(), &mut out);
        assert_eq!(game.weapon, SpaceWeapon::Spread);
        assert!(game.cycle_weapon(&mut out));
        assert_eq!(game.weapon, SpaceWeapon::Pulse);

        // Verify dropped pickup stays available for 3 seconds and vanishes automatically after 3s
        game.pickups.clear();
        game.spawn_pickup(60.0, 80.0, Some(SpacePickupKind::ShieldCell));
        assert_eq!(game.pickups.len(), 1);
        for _ in 0..177 {
            game.tick(1.0 / 60.0, InputState::default(), &mut out); // 2.95s
        }
        assert_eq!(game.pickups.len(), 1, "Astro Viper pickup must last ~3s");
        for _ in 0..4 {
            game.tick(1.0 / 60.0, InputState::default(), &mut out); // > 3.0s
        }
        assert_eq!(game.pickups.len(), 0, "Astro Viper pickup must expire after 3s");

        // Verify ExtraLife pickup adds 1 life, caps at MAX_LIVES (4), never exceeds 4
        assert_eq!(game.hp, 3);
        assert_eq!(game.lives, 2);
        game.spawn_pickup(game.px, game.py, Some(SpacePickupKind::ExtraLife));
        for _ in 0..3 {
            game.tick(1.0 / 60.0, InputState::default(), &mut out);
        }
        assert_eq!(game.lives, 3);
        assert!(game.pickups.is_empty());

        game.spawn_pickup(game.px, game.py, Some(SpacePickupKind::ExtraLife));
        game.tick(1.0 / 60.0, InputState::default(), &mut out);
        assert_eq!(game.lives, 4);
        game.spawn_pickup(game.px, game.py, Some(SpacePickupKind::ExtraLife));
        game.tick(1.0 / 60.0, InputState::default(), &mut out);
        assert_eq!(game.lives, 4, "Astro Viper lives must never exceed 4");
    }

    #[test]
    fn astro_viper_health_lives_and_damage_weapon_drop() {
        let mut game = AstroViperCartridge::new(717, false);
        let mut out = StepOutcome::default();
        game.reset_run(false, &mut out);
        game.enemies.clear();
        game.pending_spawns.clear();
        game.shield_t = 0.0;
        let mut fb = FrameBuffer::new();
        let mut btns = Vec::new();

        // 1. Starts with 3 HP, 2 Lives, default clean Viper hull
        assert_eq!(game.hp, 3);
        assert_eq!(game.lives, 2);
        assert_eq!(game.weapon, SpaceWeapon::Pulse);
        game.render(&mut fb, &mut btns, false);
        let clean_hull = fb.pixels.clone();

        // 2. Equip TwinLaser -> visual & weapon change; invulnerable hit must NOT drop weapon
        game.spawn_pickup(game.px, game.py, Some(SpacePickupKind::TwinLaser));
        game.tick(1.0 / 60.0, InputState::default(), &mut out);
        assert_eq!(game.weapon, SpaceWeapon::Twin);
        btns.clear();
        game.render(&mut fb, &mut btns, false);
        assert_ne!(clean_hull, fb.pixels);

        game.pickups.clear();
        game.invuln = 1.0;
        game.hurt_ship(&mut out); // ignored during invuln
        assert_eq!(game.hp, 3);
        assert_eq!(game.weapon, SpaceWeapon::Twin);
        assert!(game.pickups.is_empty());

        // 3. Valid enemy hit removes exact 1 HP, drops TwinLaser onto playfield, restores Pulse & removes wing pods
        game.invuln = 0.0;
        game.hurt_ship(&mut out);
        assert_eq!(game.hp, 2);
        assert_eq!(game.weapon, SpaceWeapon::Pulse);
        assert_eq!(game.pickups.len(), 1);
        assert_eq!(game.pickups[0].kind, SpacePickupKind::TwinLaser);

        // Wait past 0.22s drop grace, then move ship to recollect dropped TwinLaser within 3s window
        for _ in 0..16 {
            game.invuln = 0.5;
            game.tick(1.0 / 60.0, InputState::default(), &mut out);
        }
        assert_eq!(game.pickups.len(), 1);
        game.px = game.pickups[0].x;
        game.py = game.pickups[0].y;
        game.tick(1.0 / 60.0, InputState::default(), &mut out);
        assert_eq!(game.weapon, SpaceWeapon::Twin);
        assert!(game.pickups.is_empty());

        // 4. Losing all 3 HP consumes 1 life and restores HP to 3 cleanly; 0 lives triggers GameOver
        game.hp = 1;
        game.invuln = 0.0;
        game.hurt_ship(&mut out);
        assert_eq!(game.lives, 1);
        assert_eq!(game.hp, 3);
        assert_eq!(game.mode, Mode::Playing);
        assert!(game.hud_vfx.life_lost_t > 0.0);

        // Drain second life -> GameOver
        game.hp = 1;
        game.invuln = 0.0;
        game.hurt_ship(&mut out);
        assert_eq!(game.lives, 0);
        assert_eq!(game.mode, Mode::GameOver);
    }
}
