pub mod boss;
pub mod combat;
pub mod coop;
pub mod enemies;
pub mod physics;
pub mod player;

use crate::constants::*;
use crate::level::{expected_stage_time, generate_level_with_complexity, LevelData};
use crate::rng::FastRng;
use crate::types::*;

use enemies::EnemyScratch;
use physics::{clamp, lerp, move_body_raw};

#[derive(Debug, Clone)]
pub struct RenderSnapshot<'a> {
    pub mode: Mode,
    pub stage: i32,
    pub theme: usize,
    pub time: f32,
    pub cam_x: f32,
    pub level: &'a LevelData,
    pub player: &'a PlayerState,
    pub extra_players: &'a [PlayerState],
    pub is_coop: bool,
    pub local_slot: u8,
    pub difficulty_tier: DifficultyTier,
    pub player_count: usize,
    pub enemies: &'a [Enemy],
    pub bullets: &'a [Bullet],
    pub particles: &'a [Particle],
    pub floaters: &'a [Floater],
    pub pickups: &'a [Pickup],
    pub portal: Option<&'a Portal>,
    pub boss: Option<&'a Enemy>,
    pub boss_intro: f32,
    pub shake: f32,
    pub flash: f32,
    pub stage_clear_t: f32,
    pub demo_x: f32,
    pub intro_t: f32,
}

pub struct Game {
    pub input: InputState,
    pub mode: Mode,
    pub stage: i32,
    pub score: i32,
    pub hi: i32,
    pub lives: i32,
    pub muted: bool,

    pub level: LevelData,
    pub seed: u32,
    pub player: PlayerState,
    pub extra_players: Vec<PlayerState>,
    pub is_coop: bool,
    pub local_slot: u8,
    pub enemies: Vec<Enemy>,
    pub bullets: Vec<Bullet>,
    pub particles: Vec<Particle>,
    pub floaters: Vec<Floater>,
    pub pickups: Vec<Pickup>,
    pub portal: Option<Portal>,
    pub boss: Option<Enemy>,

    pub spawn_t: f32,
    pub spawn_index: usize,
    pub kills_since_drop: u32,
    pub hud_vfx: HudVfx,
    pub cam_x: f32,
    pub time: f32,
    pub stage_time: f32,
    pub demo_t: f32,
    pub shake: f32,
    pub flash: f32,
    pub boss_intro: f32,
    pub arena_locked: bool,
    pub arena_x: f32,
    pub stage_clear_t: f32,
    pub clear_reported: bool,
    pub stage_summary: Option<StageSummary>,
    pub next_life_at: i32,
    pub game_over_t: f32,
    pub prev_jump: bool,
    pub jump_queued: bool,
    pub next_id: u32,

    pub rng: FastRng,
    pub difficulty: AdaptiveDifficulty,
    pub audio_events: Vec<AudioEvent>,
    pub max_particles_cap: usize,
    idle_demo: PlayerState,
    pub(super) last_complexity: f32,
    pub(super) last_net_level_key: (i32, u32, i32),
    pub(super) net_diff_tier: Option<DifficultyTier>,
    pub(super) net_player_count: Option<usize>,
    pub(super) client_extrap_t: f32,
    scratch_enemies: EnemyScratch,
}

impl Game {
    pub fn new(seed: u64, saved_hi: i32, muted: bool) -> Self {
        let level_seed = ((seed % 90000) + 1) as u32;
        let mut g = Self {
            input: InputState::default(),
            mode: Mode::Title,
            stage: 1,
            score: 0,
            hi: saved_hi.max(0),
            lives: START_LIVES,
            muted,
            level: generate_level_with_complexity(1, level_seed, 0.12),
            seed: level_seed,
            player: Self::make_player(40.0, GROUND_ROW as f32 * TILE_F - 16.0),
            extra_players: Vec::new(),
            is_coop: false,
            local_slot: 0,
            enemies: Vec::with_capacity(32),
            bullets: Vec::with_capacity(64),
            particles: Vec::with_capacity(256),
            floaters: Vec::with_capacity(24),
            pickups: Vec::with_capacity(16),
            portal: None,
            boss: None,
            spawn_t: SPAWN_FIRST_DELAY,
            spawn_index: 0,
            kills_since_drop: 0,
            hud_vfx: HudVfx::new(START_HP, START_LIVES),
            cam_x: 0.0,
            time: 0.0,
            stage_time: 0.0,
            demo_t: 0.0,
            shake: 0.0,
            flash: 0.0,
            boss_intro: 0.0,
            arena_locked: false,
            arena_x: -1.0,
            stage_clear_t: 0.0,
            clear_reported: false,
            stage_summary: None,
            next_life_at: 6000,
            game_over_t: 0.0,
            prev_jump: false,
            jump_queued: false,
            next_id: 1,
            rng: FastRng::new(seed),
            difficulty: AdaptiveDifficulty::new(),
            audio_events: Vec::with_capacity(16),
            max_particles_cap: 420,
            idle_demo: Self::make_player(74.0, GROUND_ROW as f32 * TILE_F - 16.0),
            last_complexity: 0.12,
            last_net_level_key: (1, level_seed, 12),
            net_diff_tier: None,
            net_player_count: None,
            client_extrap_t: 0.0,
            scratch_enemies: EnemyScratch::with_capacity(),
        };
        g.load_stage(1);
        g.mode = Mode::Title;
        g
    }

    #[inline]
    pub fn player_count(&self) -> usize {
        1 + self.extra_players.len()
    }

    #[inline]
    pub fn player_ref(&self, idx: usize) -> &PlayerState {
        if idx == 0 {
            &self.player
        } else {
            &self.extra_players[idx - 1]
        }
    }

    #[inline]
    pub fn player_mut(&mut self, idx: usize) -> &mut PlayerState {
        if idx == 0 {
            &mut self.player
        } else {
            &mut self.extra_players[idx - 1]
        }
    }

    #[inline]
    pub fn index_of_slot(&self, slot: u8) -> Option<usize> {
        if self.player.slot == slot {
            Some(0)
        } else {
            self.extra_players
                .iter()
                .position(|p| p.slot == slot)
                .map(|i| i + 1)
        }
    }

    #[inline]
    pub(super) fn sync_slot0_mirror(&mut self) {
        self.lives = self.player.lives;
        self.hud_vfx = self.player.hud_vfx;
    }

    pub fn nearest_living_player(&self, x: f32, y: f32) -> (f32, f32, f32, f32, i32, bool) {
        let mut best: Option<(f32, (f32, f32, f32, f32, i32))> = None;
        for idx in 0..self.player_count() {
            let p = self.player_ref(idx);
            if p.is_alive_on_field() {
                let cx = p.x + p.w * 0.5;
                let cy = p.y + p.h * 0.5;
                let d2 = (cx - x) * (cx - x) + (cy - y) * (cy - y);
                if best.is_none_or(|(bd2, _)| d2 < bd2) {
                    best = Some((d2, (cx, cy, p.vx, p.vy, p.facing)));
                }
            }
        }
        if let Some((_, vals)) = best {
            (vals.0, vals.1, vals.2, vals.3, vals.4, false)
        } else {
            (
                self.player.x + self.player.w * 0.5,
                self.player.y + self.player.h * 0.5,
                self.player.vx,
                self.player.vy,
                self.player.facing,
                true,
            )
        }
    }

    pub fn team_span_x(&self) -> (f32, f32, bool) {
        let mut min_x = f32::MAX;
        let mut max_x = f32::MIN;
        let mut any = false;
        for idx in 0..self.player_count() {
            let p = self.player_ref(idx);
            if p.is_alive_on_field() {
                min_x = min_x.min(p.x);
                max_x = max_x.max(p.x);
                any = true;
            }
        }
        if any {
            (min_x, max_x, false)
        } else {
            (self.player.x, self.player.x, true)
        }
    }

    pub fn team_hp_ratio(&self) -> f32 {
        let mut sum = 0.0f32;
        let mut count = 0usize;
        for idx in 0..self.player_count() {
            let p = self.player_ref(idx);
            if !p.eliminated {
                sum += (p.hp.max(0) as f32 / MAX_HP as f32).clamp(0.0, 1.0);
                count += 1;
            }
        }
        if count == 0 {
            0.0
        } else {
            (sum / count as f32).clamp(0.0, 1.0)
        }
    }

    pub fn take_audio_events(&mut self) -> Vec<AudioEvent> {
        std::mem::take(&mut self.audio_events)
    }

    pub fn set_muted(&mut self, m: bool) {
        self.muted = m;
        self.audio_events.push(AudioEvent::SetMuted(m));
    }

    pub fn toggle_mute(&mut self) -> bool {
        let next = !self.muted;
        self.set_muted(next);
        next
    }

    pub fn start_game(&mut self) {
        self.is_coop = false;
        self.local_slot = 0;
        self.extra_players.clear();
        self.net_diff_tier = None;
        self.net_player_count = None;
        self.stage = 1;
        self.score = 0;
        self.lives = START_LIVES;
        self.next_life_at = 6000;
        self.seed = ((self.rng.next_u64() % 90000) + 1) as u32;
        self.difficulty = AdaptiveDifficulty::new();
        self.load_stage(1);
        self.hud_vfx.reset(START_HP, START_LIVES);
        self.mode = Mode::Playing;
        self.clear_reported = false;
        self.stage_summary = None;
        self.input = InputState::default();
        self.audio_events.push(AudioEvent::Start);
        self.audio_events.push(AudioEvent::StartMusic);
    }

    pub fn next_stage(&mut self) {
        if self.mode != Mode::Clear {
            return;
        }
        let hp_ratio = self.team_hp_ratio();
        self.difficulty.record_stage_clear(hp_ratio);
        self.stage += 1;
        let saved: Vec<(WeaponKind, u8, bool, bool, i32, i32, bool)> = (0..self.player_count())
            .map(|i| {
                let p = self.player_ref(i);
                (
                    p.weapon,
                    p.unlocked_weapons,
                    p.rapid,
                    p.shield,
                    p.lives,
                    p.score,
                    p.eliminated,
                )
            })
            .collect();
        self.load_stage(self.stage);
        for (i, (weapon, unlocked, rapid, shield, lives, score, elim)) in saved.into_iter().enumerate() {
            let p = self.player_mut(i);
            p.score = score;
            if elim {
                // Spectator teammate returns at stage clear with 1 life and full 3 HP
                p.lives = 1;
                p.eliminated = false;
            } else {
                p.lives = lives.max(1).min(MAX_LIVES);
                p.weapon = weapon;
                p.unlocked_weapons = unlocked;
                p.rapid = rapid;
                p.shield = shield;
            }
            p.hp = START_HP;
            p.hud_vfx.reset(p.hp, p.lives);
        }
        self.sync_slot0_mirror();
        self.mode = Mode::Playing;
        self.clear_reported = false;
        self.stage_summary = None;
        self.input = InputState::default();
        self.audio_events.push(AudioEvent::StartMusic);
    }

    pub fn retry_stage(&mut self) {
        self.difficulty.record_attempt_failed();
        for i in 0..self.player_count() {
            let p = self.player_mut(i);
            p.lives = START_LIVES;
            p.eliminated = false;
            p.hp = START_HP;
        }
        self.load_stage(self.stage);
        self.sync_slot0_mirror();
        self.mode = Mode::Playing;
        self.clear_reported = false;
        self.stage_summary = None;
        self.input = InputState::default();
        self.audio_events.push(AudioEvent::StartMusic);
    }

    pub fn pause(&mut self) {
        if self.mode != Mode::Playing {
            return;
        }
        self.mode = Mode::Paused;
        self.audio_events.push(AudioEvent::StopMusic);
    }

    pub fn resume(&mut self) {
        if self.mode != Mode::Paused {
            return;
        }
        self.mode = Mode::Playing;
        self.audio_events.push(AudioEvent::StartMusic);
    }

    pub fn toggle_pause(&mut self) {
        if self.mode == Mode::Playing {
            self.pause();
        } else if self.mode == Mode::Paused {
            self.resume();
        }
    }

    pub fn to_title(&mut self) {
        if !self.is_coop && self.score > self.hi {
            self.hi = self.score;
        }
        self.load_stage(1);
        self.mode = Mode::Title;
        self.stage_summary = None;
        self.input = InputState::default();
        self.audio_events.push(AudioEvent::StopMusic);
    }

    pub fn can_advance(&self) -> bool {
        match self.mode {
            Mode::Clear => self.clear_reported,
            Mode::GameOver => self.game_over_t <= 0.0,
            _ => false,
        }
    }

    pub fn press_jump(&mut self) {
        let local_idx = self.index_of_slot(self.local_slot).unwrap_or(0);
        self.input.jump = true;
        self.jump_queued = true;
        if local_idx < self.player_count() {
            let p = self.player_mut(local_idx);
            p.input.jump = true;
            p.jump_queued = true;
        }
    }

    pub fn hud_state(&self) -> HudState {
        let boss = self.boss.as_ref();
        let boss_name = boss
            .and_then(|b| match b.kind {
                EntityKind::Boss(bk) => Some(bk.name()),
                _ => None,
            })
            .unwrap_or(BossKind::for_stage(self.stage).name());
        let local_idx = self.index_of_slot(self.local_slot).unwrap_or(0);
        let view_p = self.player_ref(local_idx);
        HudState {
            mode: self.mode,
            score: self.score,
            hi: self.hi,
            stage: self.stage,
            hp: view_p.hp.clamp(0, MAX_HP),
            max_hp: MAX_HP,
            lives: view_p.lives.clamp(0, MAX_LIVES),
            vfx: view_p.hud_vfx,
            weapon: view_p.weapon,
            rapid: view_p.rapid,
            shield: view_p.shield,
            boss_active: boss.is_some_and(|b| !b.dead) && self.arena_locked,
            boss_hp: boss.map_or(0.0, |b| b.hp.max(0.0)),
            boss_max: boss.map_or(1.0, |b| b.max_hp.max(1.0)),
            boss_name,
            progress: clamp(view_p.x / self.level.width.max(1.0), 0.0, 1.0),
            muted: self.muted,
            checkpoint: view_p.has_cp,
        }
    }

    pub fn render_snapshot(&self) -> RenderSnapshot<'_> {
        let title = self.mode == Mode::Title;
        RenderSnapshot {
            mode: self.mode,
            stage: self.stage,
            theme: self.level.theme,
            time: self.time,
            cam_x: if title { 46.0 + (self.demo_t * 0.22).sin() * 44.0 } else { self.cam_x },
            level: &self.level,
            player: if title { &self.idle_demo } else { &self.player },
            extra_players: if title { &[] } else { &self.extra_players },
            is_coop: !title && self.is_coop,
            local_slot: self.local_slot,
            difficulty_tier: self.net_diff_tier.unwrap_or_else(|| self.difficulty.tier()),
            player_count: self.net_player_count.unwrap_or_else(|| self.player_count()),
            enemies: &self.enemies,
            bullets: &self.bullets,
            particles: &self.particles,
            floaters: &self.floaters,
            pickups: &self.pickups,
            portal: self.portal.as_ref(),
            boss: self.boss.as_ref(),
            boss_intro: if title { 0.0 } else { self.boss_intro },
            shake: self.shake,
            flash: self.flash,
            stage_clear_t: if self.mode == Mode::Clear { self.stage_clear_t } else { 0.0 },
            demo_x: self.demo_t,
            intro_t: self.stage_time,
        }
    }

    pub fn load_stage(&mut self, stage: i32) {
        self.difficulty.set_player_count(self.player_count());
        let complexity = self.difficulty.profile().encounter_complexity;
        self.last_complexity = complexity;
        self.level = generate_level_with_complexity(stage, self.seed, complexity);
        self.last_net_level_key = (stage, self.seed, (complexity * 100.0).round() as i32);
        self.arena_x = self.level.arena_x;
        self.arena_locked = false;
        self.boss = None;
        self.boss_intro = 0.0;
        self.enemies.clear();
        self.bullets.clear();
        self.particles.clear();
        self.floaters.clear();
        self.pickups.clear();
        self.spawn_t = SPAWN_FIRST_DELAY;
        self.spawn_index = 0;
        self.kills_since_drop = 0;
        self.cam_x = 0.0;
        self.stage_time = 0.0;
        self.stage_clear_t = 0.0;
        self.clear_reported = false;
        self.stage_summary = None;
        self.game_over_t = 0.0;
        self.next_id = 1;
        self.jump_queued = false;
        self.prev_jump = false;

        let count = self.player_count();
        let spawn_x = self.level.spawn.x;
        let spawn_y = self.level.spawn.y;
        for idx in 0..count {
            let old = self.player_ref(idx).clone();
            let mut p = Self::make_player_with_meta(
                spawn_x + idx as f32 * 12.0,
                spawn_y,
                old.slot,
                old.name,
                old.avatar,
            );
            p.lives = old.lives.max(START_LIVES).min(MAX_LIVES);
            p.score = old.score;
            p.hud_vfx.reset(START_HP, p.lives);
            *self.player_mut(idx) = p;
        }
        if !self.is_coop {
            self.player.lives = self.lives.clamp(1, MAX_LIVES);
            self.player.hud_vfx.reset(START_HP, self.player.lives);
        }
        self.sync_slot0_mirror();
        self.difficulty.begin_stage_with_players(expected_stage_time(stage), 1.0, count);
        self.idle_demo = Self::make_player(self.level.spawn.x + 34.0, self.level.spawn.y);
        self.portal = Some(Portal {
            x: self.level.portal.x,
            y: self.level.portal.y,
            w: self.level.portal.w,
            h: self.level.portal.h,
            active: !self.level.has_boss,
            t: 0.0,
        });
        let spawns = self.level.enemies.clone();
        for s in spawns {
            let e = self.make_enemy(EntityKind::Enemy(s.kind), s.x, s.y, s.row);
            self.enemies.push(e);
        }
    }

    pub fn tick(&mut self, dt: f32) {
        self.time += dt;
        match self.mode {
            Mode::Paused => {}
            Mode::Title => {
                self.demo_t += dt;
            }
            Mode::Playing => self.update_playing(dt),
            Mode::Clear => self.update_clear(dt),
            Mode::GameOver => {
                self.update_particles(dt);
                self.update_floaters(dt);
                self.shake = (self.shake - dt * 32.0).max(0.0);
                self.flash = (self.flash - dt * 2.4).max(0.0);
                self.game_over_t -= dt;
            }
        }
    }

    fn update_clear(&mut self, dt: f32) {
        self.update_particles(dt);
        self.update_floaters(dt);
        self.shake = (self.shake - dt * 32.0).max(0.0);
        self.flash = (self.flash - dt * 2.4).max(0.0);
        self.stage_clear_t -= dt;
        if let Some(p) = self.portal.as_mut() {
            p.t += dt;
        }
        for idx in 0..self.player_count() {
            let level = &self.level;
            let p = if idx == 0 {
                &mut self.player
            } else {
                &mut self.extra_players[idx - 1]
            };
            if !p.dead && !p.eliminated {
                p.vy = (p.vy + GRAVITY * dt).min(MAX_FALL);
                move_body_raw(level, &mut p.x, &mut p.y, p.w, p.h, &mut p.vx, &mut p.vy, &mut p.on_ground, dt, true, false);
            }
        }
        if self.stage_clear_t <= 0.0 && !self.clear_reported {
            self.clear_reported = true;
            let local_idx = self.index_of_slot(self.local_slot).unwrap_or(0);
            let vp = self.player_ref(local_idx);
            self.stage_summary = Some(StageSummary {
                stage: self.stage,
                score: self.score,
                hp: vp.hp,
                lives: vp.lives,
                time: self.stage_time,
                next_stage: self.stage + 1,
                has_next: true,
            });
        }
    }

    fn update_playing(&mut self, dt: f32) {
        self.stage_time += dt;
        self.difficulty.set_player_count(self.player_count());
        let hp_ratio = self.team_hp_ratio();
        self.difficulty.tick(dt, hp_ratio);
        for idx in 0..self.player_count() {
            let p = self.player_mut(idx);
            p.hud_vfx.update(dt, p.hp, p.lives);
        }
        self.sync_slot0_mirror();
        if self.boss_intro > 0.0 {
            self.boss_intro -= dt;
        }
        self.update_all_players(dt);
        self.update_spawner(dt);
        self.update_enemies(dt);
        self.update_boss(dt);
        self.update_bullets(dt);
        self.update_pickups(dt);
        self.update_particles(dt);
        self.update_floaters(dt);
        self.resolve_player_hits();
        self.check_checkpoints();
        self.check_portal();
        self.update_camera(dt);
        self.shake = (self.shake - dt * 32.0).max(0.0);
        self.flash = (self.flash - dt * 2.4).max(0.0);
        if let Some(portal) = self.portal.as_mut() {
            portal.t += dt;
        }
        self.enemies.retain(|e| !(e.dead && e.dead_t > 0.45));
        let min_bx = self.cam_x - 80.0;
        let max_bx = self.cam_x + VIEW_W_F + 80.0;
        self.bullets.retain(|b| b.life > 0.0 && b.x > min_bx && b.x < max_bx && b.y > -60.0 && b.y < VIEW_H_F + 40.0);
        let cap = self.max_particles_cap.max(32);
        if self.particles.len() > cap {
            let excess = self.particles.len() - cap;
            self.particles.drain(0..excess);
        }
    }

    fn update_camera(&mut self, dt: f32) {
        let (min_x, max_x, all_dead) = self.team_span_x();
        let focus_x = if self.is_coop {
            min_x.max(max_x - VIEW_W_F * 0.72) + PLAYER_W * 0.5
        } else {
            self.player.x + self.player.w / 2.0
        };
        let target = if self.arena_locked && self.arena_x >= 0.0 {
            self.arena_x
        } else {
            clamp(focus_x - VIEW_W_F * 0.42, 0.0, (self.level.width - VIEW_W_F).max(0.0))
        };
        let target = if self.level.width <= VIEW_W_F { 0.0 } else { target };
        self.cam_x = lerp(self.cam_x, target, 1.0 - (-dt * 7.0).exp());
        if (self.cam_x - target).abs() < 0.4 {
            self.cam_x = target;
        }
        if self.level.has_boss && !self.arena_locked && !all_dead && max_x > self.arena_x + 64.0 {
            self.arena_locked = true;
            self.boss_intro = 2.5;
            let arena_x = self.arena_x;
            for idx in 0..self.player_count() {
                let p = self.player_mut(idx);
                if p.is_alive_on_field() && p.x < arena_x + 16.0 {
                    p.x = arena_x + 24.0 + idx as f32 * 10.0;
                    p.y = GROUND_ROW as f32 * TILE_F - p.h;
                    p.vy = 0.0;
                    p.invuln = p.invuln.max(1.2);
                }
            }
            self.spawn_boss();
        }
    }
}

#[cfg(test)]
mod tests;
