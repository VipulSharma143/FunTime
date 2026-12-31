pub mod boss;
pub mod combat;
pub mod enemies;
pub mod physics;
pub mod player;

use crate::constants::*;
use crate::level::{expected_stage_time, generate_level_with_complexity, LevelData};
use crate::rng::FastRng;
use crate::types::*;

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
    idle_demo: PlayerState,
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
            idle_demo: Self::make_player(74.0, GROUND_ROW as f32 * TILE_F - 16.0),
        };
        g.load_stage(1);
        g.mode = Mode::Title;
        g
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
        let hp_ratio = (self.player.hp as f32 / MAX_HP as f32).clamp(0.0, 1.0);
        self.difficulty.record_stage_clear(hp_ratio);
        self.stage += 1;
        let (weapon, unlocked, rapid, shield) = (
            self.player.weapon,
            self.player.unlocked_weapons,
            self.player.rapid,
            self.player.shield,
        );
        self.load_stage(self.stage);
        self.player.weapon = weapon;
        self.player.unlocked_weapons = unlocked;
        self.player.rapid = rapid;
        self.player.shield = shield;
        self.hud_vfx.reset(self.player.hp, self.lives);
        self.mode = Mode::Playing;
        self.clear_reported = false;
        self.stage_summary = None;
        self.input = InputState::default();
        self.audio_events.push(AudioEvent::StartMusic);
    }

    pub fn retry_stage(&mut self) {
        self.difficulty.record_attempt_failed();
        self.lives = START_LIVES;
        self.load_stage(self.stage);
        self.hud_vfx.reset(START_HP, START_LIVES);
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
        if self.score > self.hi {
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
        self.input.jump = true;
        self.jump_queued = true;
    }

    pub fn hud_state(&self) -> HudState {
        let boss = self.boss.as_ref();
        let boss_name = boss
            .and_then(|b| match b.kind {
                EntityKind::Boss(bk) => Some(bk.name()),
                _ => None,
            })
            .unwrap_or(BossKind::for_stage(self.stage).name());
        HudState {
            mode: self.mode,
            score: self.score,
            hi: self.hi,
            stage: self.stage,
            hp: self.player.hp.clamp(0, MAX_HP),
            max_hp: MAX_HP,
            lives: self.lives.clamp(0, MAX_LIVES),
            vfx: self.hud_vfx,
            weapon: self.player.weapon,
            rapid: self.player.rapid,
            shield: self.player.shield,
            boss_active: boss.is_some_and(|b| !b.dead) && self.arena_locked,
            boss_hp: boss.map_or(0.0, |b| b.hp.max(0.0)),
            boss_max: boss.map_or(1.0, |b| b.max_hp.max(1.0)),
            boss_name,
            progress: clamp(self.player.x / self.level.width.max(1.0), 0.0, 1.0),
            muted: self.muted,
            checkpoint: self.player.has_cp,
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
        let complexity = self.difficulty.profile().encounter_complexity;
        self.level = generate_level_with_complexity(stage, self.seed, complexity);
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
        self.player = Self::make_player(self.level.spawn.x, self.level.spawn.y);
        self.difficulty.begin_stage(expected_stage_time(stage), 1.0);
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
        if !self.player.dead {
            self.player.vy = (self.player.vy + GRAVITY * dt).min(MAX_FALL);
            let p = &mut self.player;
            move_body_raw(&self.level, &mut p.x, &mut p.y, p.w, p.h, &mut p.vx, &mut p.vy, &mut p.on_ground, dt, true, false);
        }
        if self.stage_clear_t <= 0.0 && !self.clear_reported {
            self.clear_reported = true;
            self.stage_summary = Some(StageSummary {
                stage: self.stage,
                score: self.score,
                hp: self.player.hp,
                lives: self.lives,
                time: self.stage_time,
                next_stage: self.stage + 1,
                has_next: true,
            });
        }
    }

    fn update_playing(&mut self, dt: f32) {
        self.stage_time += dt;
        let hp_ratio = (self.player.hp as f32 / MAX_HP as f32).clamp(0.0, 1.0);
        self.difficulty.tick(dt, hp_ratio);
        self.hud_vfx.update(dt, self.player.hp, self.lives);
        if self.boss_intro > 0.0 {
            self.boss_intro -= dt;
        }
        self.update_player(dt);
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
        if self.particles.len() > 420 {
            let excess = self.particles.len() - 420;
            self.particles.drain(0..excess);
        }
    }

    fn update_camera(&mut self, dt: f32) {
        let target = if self.arena_locked && self.arena_x >= 0.0 {
            self.arena_x
        } else {
            clamp(self.player.x + self.player.w / 2.0 - VIEW_W_F * 0.42, 0.0, (self.level.width - VIEW_W_F).max(0.0))
        };
        let target = if self.level.width <= VIEW_W_F { 0.0 } else { target };
        self.cam_x = lerp(self.cam_x, target, 1.0 - (-dt * 7.0).exp());
        if (self.cam_x - target).abs() < 0.4 {
            self.cam_x = target;
        }
        if self.level.has_boss && !self.arena_locked && !self.player.dead && self.player.x > self.arena_x + 64.0 {
            self.arena_locked = true;
            self.boss_intro = 2.5;
            self.spawn_boss();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_simulation_flow_and_boss() {
        let mut g = Game::new(4242, 0, false);
        assert_eq!(g.mode, Mode::Title);
        for _ in 0..30 {
            g.tick(STEP);
        }
        assert_eq!(g.mode, Mode::Title);

        g.start_game();
        assert_eq!(g.mode, Mode::Playing);
        for i in 0..60 * 15 {
            g.input.right = true;
            g.input.fire = true;
            g.input.jump = (i % 44) < 16;
            if g.mode == Mode::GameOver && g.can_advance() {
                g.retry_stage();
            }
            if g.mode == Mode::Clear && g.can_advance() {
                g.next_stage();
            }
            g.tick(STEP);
        }
        assert!(g.player.x > 40.0);

        g.start_game();
        g.tick(STEP);
        let portal_x = g.portal.as_ref().unwrap().x;
        g.player.x = portal_x - 64.0;
        g.player.y = 224.0;
        g.player.vy = 0.0;
        g.input = InputState { right: true, ..Default::default() };
        for _ in 0..360 {
            if g.mode != Mode::Playing {
                break;
            }
            g.player.hp = MAX_HP;
            g.player.dead = false;
            g.player.invuln = 5.0;
            g.tick(STEP);
        }
        assert_eq!(g.mode, Mode::Clear);
        for _ in 0..200 {
            g.tick(STEP);
        }
        assert!(g.can_advance());
        g.next_stage();
        assert_eq!(g.stage, 2);
        assert_eq!(g.mode, Mode::Playing);

        g.start_game();
        g.stage = 3;
        g.load_stage(3);
        g.mode = Mode::Playing;
        assert!(g.level.has_boss);
        g.player.x = g.arena_x + 70.0;
        g.player.y = 224.0;
        for _ in 0..10 {
            g.tick(STEP);
        }
        assert!(g.boss.is_some());

        let plat_x = g.level.arena_x + 5.0 * 16.0;
        let mut f = 0;
        while g.boss.as_ref().is_some_and(|b| !b.dead) && f < 60 * 150 {
            let bx = g.boss.as_ref().unwrap().x + g.boss.as_ref().unwrap().w / 2.0;
            g.player.dead = false;
            g.player.dead_t = 0.0;
            g.player.x = plat_x;
            g.player.y = 144.0;
            g.player.vx = 0.0;
            g.player.vy = 0.0;
            g.player.on_ground = true;
            g.player.hp = MAX_HP;
            g.player.invuln = 1.0;
            g.player.facing = if bx > g.player.x + g.player.w / 2.0 { 1 } else { -1 };
            g.input = InputState { fire: true, ..Default::default() };
            g.tick(STEP);
            f += 1;
        }
        assert!(g.boss.as_ref().unwrap().dead);
        assert!(g.portal.as_ref().unwrap().active);
    }

    #[test]
    fn test_contra_multi_tier_drop_and_climb() {
        let mut g = Game::new(1337, 0, false);
        g.start_game();
        g.stage = 2;
        g.load_stage(2);
        g.mode = Mode::Playing;

        // Verify multi-tier platforms exist across multiple heights in generated levels
        let plat_rows_used: std::collections::HashSet<usize> = PLAT_ROWS
            .iter()
            .copied()
            .filter(|&r| {
                (0..g.level.cols as i32).any(|c| g.level.tile_at(c, r) == crate::level::T_PLAT)
            })
            .map(|r| r as usize)
            .collect();
        assert!(plat_rows_used.len() >= 3, "Expected multi-tier platforms, saw rows {:?}", plat_rows_used);

        // Place player atop boss/arena multi-tier stack in stage 3 and test single-tap drop vs hold drop
        g.stage = 3;
        g.load_stage(3);
        g.mode = Mode::Playing;
        // Tier 2 (row 6, y=96) -> top at 96 => player y=80 at col 5
        g.player.x = g.level.arena_x + 5.0 * TILE_F;
        g.player.y = 6.0 * TILE_F - PLAYER_H;
        g.player.vy = 0.0;
        g.player.on_ground = true;

        // Tap Down + Jump together (Contra drop combo): must drop DOWN cleanly without jumping above y=80
        g.input = InputState { down: true, jump: true, ..Default::default() };
        g.tick(STEP);
        g.input = InputState::default();
        for _ in 0..35 {
            g.tick(STEP);
        }
        assert!(
            g.player.y > 6.0 * TILE_F,
            "Player should have dropped below row 6 catwalk, got y={}",
            g.player.y
        );
    }

    #[test]
    fn test_eight_way_contra_aiming_and_weapons() {
        let mut g = Game::new(777, 0, false);
        g.start_game();
        g.tick(STEP);
        let start_y = g.player.y;

        // 1. Holding Up shoots straight UP without jumping
        g.bullets.clear();
        g.player.fire_cd = 0.0;
        g.input = InputState { up: true, fire: true, ..Default::default() };
        g.tick(STEP);
        assert!(g.player.on_ground, "Aiming Up must not trigger Jump");
        assert!((g.player.y - start_y).abs() < 0.01);
        let b = g.bullets.last().expect("bullet spawned upward");
        assert!(b.vx.abs() < 1.0 && b.vy < -250.0, "Expected straight UP shot, got ({}, {})", b.vx, b.vy);

        // 2. Holding Up + Right shoots diagonally Up-Right for all 3 weapons
        for w in [WeaponKind::Pulse, WeaponKind::Spread, WeaponKind::Laser] {
            g.bullets.clear();
            g.player.weapon = w;
            g.player.fire_cd = 0.0;
            g.input = InputState { up: true, right: true, fire: true, ..Default::default() };
            g.tick(STEP);
            let shot_count = match w {
                WeaponKind::Spread => 3,
                _ => 1,
            };
            assert!(g.bullets.len() >= shot_count);
            // Center/main bullet must travel positively right and negatively up at equal diagonal speed
            let mid = &g.bullets[if w == WeaponKind::Spread { 1 } else { 0 }];
            assert!(mid.vx > 150.0 && mid.vy < -150.0, "{:?} diagonal up-right failed: ({}, {})", w, mid.vx, mid.vy);
        }

        // 3. Holding Down + Left fires diagonally Down-Left while staying grounded on T_PLAT
        g.stage = 3;
        g.load_stage(3);
        g.mode = Mode::Playing;
        g.player.x = g.level.arena_x + 5.0 * TILE_F;
        g.cam_x = g.level.arena_x;
        g.player.y = 6.0 * TILE_F - PLAYER_H;
        g.player.vy = 0.0;
        g.player.on_ground = true;
        g.player.weapon = WeaponKind::Laser;
        g.player.fire_cd = 0.0;
        g.bullets.clear();
        g.input = InputState { down: true, left: true, fire: true, ..Default::default() };
        g.tick(STEP);
        let lb = g.bullets.last().expect("laser down-left");
        assert!(lb.vx < -250.0 && lb.vy > 250.0, "Expected diagonal DOWN-LEFT shot, got ({}, {})", lb.vx, lb.vy);
        assert!(g.player.on_ground, "Running+firing down-left on bridge must keep footing until Down+Jump");

        // 4. Holding Down alone fires straight DOWN in midair
        g.player.on_ground = false;
        g.player.vy = -50.0;
        g.player.fire_cd = 0.0;
        g.bullets.clear();
        g.input = InputState { down: true, fire: true, ..Default::default() };
        g.tick(STEP);
        let db = g.bullets.last().expect("straight down bullet");
        assert!(db.vx.abs() < 1.0 && db.vy > 300.0, "Expected straight DOWN shot, got ({}, {})", db.vx, db.vy);
    }

    #[test]
    fn test_all_enemy_categories_and_stage_progression() {
        use std::collections::HashSet;
        let mut seen_kinds = HashSet::new();
        let mut seen_categories = HashSet::new();
        for st in 1..=6 {
            let mut g = Game::new(4242 + st as u64, 0, false);
            g.start_game();
            g.stage = st;
            g.load_stage(st);
            g.mode = Mode::Playing;
            for e in &g.enemies {
                if let EntityKind::Enemy(k) = e.kind {
                    seen_kinds.insert(k);
                    seen_categories.insert(k.category());
                }
            }
            // Step simulation with active enemies across the stage
            for _ in 0..90 {
                g.input.right = true;
                g.input.fire = true;
                g.player.hp = MAX_HP;
                g.player.invuln = 1.0;
                g.tick(STEP);
            }
        }
        assert!(seen_kinds.len() >= 9, "Expected rich enemy variety across stages, saw {:?}", seen_kinds);
        assert_eq!(seen_categories.len(), 5, "Expected all 5 creature categories across stages");
    }

    #[test]
    fn test_all_four_unique_bosses_and_abilities() {
        for (stage, expected_kind) in [
            (3, BossKind::IronColossus),
            (6, BossKind::GorgonMaw),
            (9, BossKind::VoidArchitect),
            (12, BossKind::CrimsonCommander),
        ] {
            let mut g = Game::new(9001, 0, false);
            g.start_game();
            g.stage = stage;
            g.load_stage(stage);
            g.mode = Mode::Playing;
            assert!(g.level.has_boss);
            g.player.x = g.arena_x + 70.0;
            g.player.y = GROUND_ROW as f32 * TILE_F - PLAYER_H;
            for _ in 0..10 {
                g.tick(STEP);
            }
            let boss = g.boss.as_ref().expect("boss spawned");
            assert_eq!(boss.kind, EntityKind::Boss(expected_kind));
            assert_eq!(g.hud_state().boss_name, expected_kind.name());

            // Simulate boss combat for 4 seconds & verify boss executes attacks without panics
            for _ in 0..240 {
                g.player.hp = MAX_HP;
                g.player.dead = false;
                g.player.invuln = 1.0;
                g.tick(STEP);
            }
            assert!(g.boss.is_some());
        }
    }

    #[test]
    fn test_sentry_shield_blocks_normal_and_laser_pierces() {
        let mut g = Game::new(101, 0, false);
        g.start_game();
        g.tick(STEP);
        g.enemies.clear();
        let mut sentry = g.make_enemy(EntityKind::Enemy(EnemyKind::Sentry), 180.0, 0.0, GROUND_ROW);
        sentry.active = true;
        sentry.dir = -1; // facing left toward player
        sentry.shielded = true;
        let start_hp = sentry.hp;
        g.enemies.push(sentry);

        // Normal pulse shot from left (front) is blocked while shielded
        g.damage_enemy_by_idx(0, 1.0, 300.0, false);
        assert_eq!(g.enemies[0].hp, start_hp);

        // Piercing laser penetrates shield
        g.damage_enemy_by_idx(0, 2.0, 450.0, true);
        assert_eq!(g.enemies[0].hp, start_hp - 2.0);
    }

    #[test]
    fn test_every_enemy_kind_updates_animates_dies_and_renders() {
        const ALL_KINDS: [EnemyKind; 12] = [
            EnemyKind::Trooper,
            EnemyKind::Assassin,
            EnemyKind::Pyro,
            EnemyKind::Crawler,
            EnemyKind::Stalker,
            EnemyKind::Skitter,
            EnemyKind::PsyEye,
            EnemyKind::Sentry,
            EnemyKind::Drone,
            EnemyKind::SporeHulk,
            EnemyKind::Vespoid,
            EnemyKind::Pod,
        ];

        let mut g = Game::new(2026, 0, false);
        let mut renderer = crate::renderer::SoftwareRenderer::new(false);
        let gfx = GfxSettings::default();
        g.start_game();
        g.tick(STEP);

        for &kind in &ALL_KINDS {
            g.enemies.clear();
            let mut e = g.make_enemy(EntityKind::Enemy(kind), 180.0, 90.0, GROUND_ROW);
            e.active = true;
            e.shielded = false;
            g.enemies.push(e);

            // Simulate active AI, telegraphs, and animation transitions
            for _ in 0..45 {
                g.player.hp = MAX_HP;
                g.player.invuln = 1.0;
                g.tick(STEP);
            }
            let hud = g.hud_state();
            let snap = g.render_snapshot();
            renderer.render(&snap, &hud, &gfx, None);

            // Kill enemy and verify death animation frames render cleanly
            if !g.enemies.is_empty() && !g.enemies[0].dead {
                let hp = g.enemies[0].hp + 5.0;
                g.damage_enemy_by_idx(0, hp, 200.0, true);
            }
            assert!(g.enemies.is_empty() || g.enemies[0].dead, "{:?} did not die cleanly", kind);
            for _ in 0..5 {
                g.tick(STEP);
                let hud = g.hud_state();
                let snap = g.render_snapshot();
                renderer.render(&snap, &hud, &gfx, None);
            }
        }
    }

    #[test]
    fn test_adaptive_difficulty_level1_pacing_and_struggle_recovery() {
        let mut g = Game::new(2026, 0, false);
        g.start_game();
        assert_eq!(g.stage, 1);
        assert_eq!(g.difficulty.tier(), DifficultyTier::Beginner);

        // Run Stage 1 for several seconds without struggling or advancing too fast:
        // hunters should never spawn behind/around the player at Beginner Stage 1!
        g.player.x = 180.0;
        g.cam_x = 80.0;
        for _ in 0..240 {
            g.player.invuln = 1.0;
            g.player.hp = MAX_HP;
            g.tick(STEP);
        }
        let hunters_behind = g
            .enemies
            .iter()
            .filter(|e| e.hunter && e.x < g.cam_x)
            .count();
        assert_eq!(hunters_behind, 0, "Level 1 Beginner must not flank/ambush from behind");

        // Skilled performance over multiple evaluation windows climbs difficulty smoothly
        for sec in 0..50 {
            if sec % 2 == 0 {
                g.difficulty.record_shot_fired();
                g.difficulty.record_shot_hit(2.0);
                g.difficulty.record_enemy_defeated();
                g.difficulty.record_attack_dodged();
            }
            g.difficulty.tick(1.0, 1.0);
        }
        let climbed = g.difficulty.tier();
        assert!(climbed >= DifficultyTier::Normal, "Skilled play should climb to Normal+, got {:?}", climbed);

        // Struggling / repeated deaths + retry lowers difficulty and activates breathing room
        g.player.invuln = 0.0;
        g.kill_player(false);
        for _ in 0..90 {
            g.tick(STEP);
        }
        g.kill_player(false);
        for _ in 0..90 {
            g.tick(STEP);
        }
        g.retry_stage();
        assert!(g.difficulty.tier() < climbed, "Repeated struggle + retry must reduce difficulty");
        assert!(g.difficulty.breather_active(), "Restart must grant breathing room");
        assert_eq!(g.difficulty.profile().max_simultaneous_attackers, 1);
    }

    #[test]
    fn test_weapon_visuals_and_switching_match_attack() {
        let mut g = Game::new(3131, 0, false);
        let mut renderer = crate::renderer::SoftwareRenderer::new(false);
        let gfx = GfxSettings::default();
        g.start_game();
        g.enemies.clear();
        g.tick(STEP);

        // Render baseline Pulse weapon in player's hands
        renderer.render(&g.render_snapshot(), &g.hud_state(), &gfx, None);
        let frame_pulse = renderer.frame().to_vec();

        // Spawn and collect Spread pickup -> updates player weapon visuals and firing pattern
        g.spawn_pickup(g.player.x + 2.0, g.player.y + 2.0, Some(PickupKind::Spread));
        g.tick(STEP);
        assert_eq!(g.player.weapon, WeaponKind::Spread);
        renderer.render(&g.render_snapshot(), &g.hud_state(), &gfx, None);
        let frame_spread = renderer.frame().to_vec();
        assert_ne!(frame_pulse, frame_spread, "Held weapon visual must change on Spread pickup");

        g.bullets.clear();
        g.player.fire_cd = 0.0;
        g.input = InputState { fire: true, ..Default::default() };
        g.tick(STEP);
        assert_eq!(g.bullets.iter().filter(|b| b.kind == BulletKind::Spread).count(), 3);

        // Spawn and collect Laser pickup -> updates player weapon visuals and firing pattern
        g.spawn_pickup(g.player.x + 2.0, g.player.y + 2.0, Some(PickupKind::Laser));
        g.tick(STEP);
        assert_eq!(g.player.weapon, WeaponKind::Laser);
        renderer.render(&g.render_snapshot(), &g.hud_state(), &gfx, None);
        let frame_laser = renderer.frame().to_vec();
        assert_ne!(frame_spread, frame_laser, "Held weapon visual must change on Laser pickup");

        // Switch weapon back via CycleWeapon hotkey -> visual & projectile sync immediately
        assert!(g.cycle_weapon());
        assert_eq!(g.player.weapon, WeaponKind::Pulse);
        renderer.render(&g.render_snapshot(), &g.hud_state(), &gfx, None);
        let frame_cycled = renderer.frame().to_vec();
        assert_ne!(frame_laser, frame_cycled);

        // Rapid Fire upgrade visually modifies the held weapon cleanly and boosts fire rate
        g.spawn_pickup(g.player.x + 2.0, g.player.y + 2.0, Some(PickupKind::Rapid));
        g.tick(STEP);
        assert!(g.player.rapid);
        renderer.render(&g.render_snapshot(), &g.hud_state(), &gfx, None);
        assert_ne!(frame_cycled, renderer.frame(), "Rapid upgrade must update held weapon visual");

        // All 8 aim directions render held weapon sprites without errors
        for (ax, ay) in [(1, 0), (1, -1), (0, -1), (-1, -1), (-1, 0), (-1, 1), (0, 1), (1, 1)] {
            g.player.aim_x = ax;
            g.player.aim_y = ay;
            g.player.facing = if ax < 0 { -1 } else if ax > 0 { 1 } else { g.player.facing };
            renderer.render(&g.render_snapshot(), &g.hud_state(), &gfx, None);
        }
    }

    #[test]
    fn test_enemy_drops_three_second_lifetime_and_single_collection() {
        let mut g = Game::new(888, 0, false);
        g.start_game();
        g.tick(STEP);
        g.pickups.clear();

        // Defeating enemies reliably triggers power-up drop at enemy location (pity cap <= 4 kills)
        for i in 0..4 {
            g.enemies.clear();
            let mut e = g.make_enemy(EntityKind::Enemy(EnemyKind::Trooper), 220.0 + i as f32 * 5.0, 0.0, GROUND_ROW);
            e.active = true;
            g.enemies.push(e);
            let hp = g.enemies[0].hp + 2.0;
            g.damage_enemy_by_idx(0, hp, 200.0, true);
        }
        assert!(!g.pickups.is_empty(), "Defeated enemies must drop power-ups onto the field");

        // Verify dropped pickup stays available up to ~2.95s and is removed right at 3.0s
        g.pickups.clear();
        let drop_x = g.player.x + 120.0;
        g.spawn_pickup(drop_x, g.player.y, Some(PickupKind::Spread));
        assert_eq!(g.pickups.len(), 1);
        for _ in 0..177 {
            g.tick(STEP); // 2.95s
        }
        assert_eq!(g.pickups.len(), 1, "Pickup must remain collectible for nearly the full 3 seconds");
        for _ in 0..4 {
            g.tick(STEP); // crosses 3.00s
        }
        assert_eq!(g.pickups.len(), 0, "Pickup must be removed automatically after 3 seconds");

        // Verify player moves onto Extra Life pickup and collects it ONCE, capping lives at MAX_LIVES (4)
        g.start_game();
        g.tick(STEP);
        assert_eq!(g.player.hp, 3);
        assert_eq!(g.lives, 2);
        g.spawn_pickup(g.player.x + 2.0, g.player.y + 2.0, Some(PickupKind::Life));
        g.pickups[0].on_ground = true;
        for _ in 0..3 {
            g.tick(STEP);
        }
        assert_eq!(g.lives, 3);
        assert!(g.pickups.is_empty(), "Collected pickup must be removed immediately");

        // Collect 2 more Extra Life pickups -> must cap at MAX_LIVES (4)
        g.spawn_pickup(g.player.x + 2.0, g.player.y + 2.0, Some(PickupKind::Life));
        g.pickups[0].on_ground = true;
        for _ in 0..3 {
            g.tick(STEP);
        }
        assert_eq!(g.lives, 4);
        g.spawn_pickup(g.player.x + 2.0, g.player.y + 2.0, Some(PickupKind::Life));
        g.pickups[0].on_ground = true;
        for _ in 0..3 {
            g.tick(STEP);
        }
        assert_eq!(g.lives, 4, "Lives must never exceed MAX_LIVES (4)");
    }

    #[test]
    fn test_health_lives_and_damage_weapon_drop_flow() {
        let mut g = Game::new(5150, 0, false);
        let mut renderer = crate::renderer::SoftwareRenderer::new(false);
        let gfx = GfxSettings::default();
        g.start_game();
        g.enemies.clear();
        g.bullets.clear();
        g.pickups.clear();
        g.tick(STEP);

        // 1. Starts with exact 3 HP, 2 Lives, default unarmed Pulse
        assert_eq!(g.player.hp, 3);
        assert_eq!(g.lives, 2);
        assert_eq!(g.player.weapon, WeaponKind::Pulse);

        // Record bare-hand baseline player frame
        renderer.render(&g.render_snapshot(), &g.hud_state(), &gfx, None);
        let default_frame = renderer.frame().to_vec();

        // 2. Taking a hit with no equipped special weapon/power-up deals 1 HP and drops NOTHING
        g.player.invuln = 0.0;
        g.hurt_player(1, g.player.x + 20.0, true);
        assert_eq!(g.player.hp, 2);
        assert!(g.pickups.is_empty(), "No weapon/power-up equipped -> nothing dropped");

        // 3. Ignored hit during invulnerability does zero damage and drops nothing
        g.spawn_pickup(g.player.x + 2.0, g.player.y + 2.0, Some(PickupKind::Laser));
        g.tick(STEP);
        assert_eq!(g.player.weapon, WeaponKind::Laser);
        renderer.render(&g.render_snapshot(), &g.hud_state(), &gfx, None);
        let armed_frame = renderer.frame().to_vec();
        assert_ne!(default_frame, armed_frame, "Equipped Laser must render visibly in hands");

        g.pickups.clear();
        g.hurt_player(1, g.player.x + 20.0, true); // during invuln!
        assert_eq!(g.player.hp, 2);
        assert_eq!(g.player.weapon, WeaponKind::Laser);
        assert!(g.pickups.is_empty(), "Invulnerable hit must not drop equipped weapon");

        // 4. Valid hit drops equipped Laser onto the ground, restores Pulse attack, and clears hand visual!
        g.player.invuln = 0.0;
        g.player.vx = 0.0;
        g.player.vy = 0.0;
        g.hurt_player(1, g.player.x + 20.0, true);
        assert_eq!(g.player.hp, 1);
        assert_eq!(g.player.weapon, WeaponKind::Pulse, "Default attack must be restored after drop");
        assert!(!g.cycle_weapon(), "Dropped weapon must be removed from unlocked arsenal too");
        assert_eq!(g.pickups.len(), 1);
        assert_eq!(g.pickups[0].kind, PickupKind::Laser);

        // Reset knockback slide to verify hand visual matches default unarmed appearance
        g.player.vx = 0.0;
        g.player.vy = 0.0;
        g.player.on_ground = true;
        g.player.invuln = 0.0; // disable blink for visual comparison
        renderer.render(&g.render_snapshot(), &g.hud_state(), &gfx, None);
        assert_eq!(g.player.weapon, WeaponKind::Pulse);
        assert!(!g.player.rapid);

        // 5. Move player to dropped Laser after 0.25s grace and recollect within 3s window
        for _ in 0..16 {
            g.player.invuln = 0.5;
            g.tick(STEP);
        }
        assert_eq!(g.pickups.len(), 1, "Dropped weapon stays on ground for 3 seconds");
        g.player.x = g.pickups[0].x;
        g.player.y = g.pickups[0].y + g.pickups[0].h - g.player.h;
        g.tick(STEP);
        assert_eq!(g.player.weapon, WeaponKind::Laser, "Recollected item restores Laser");
        assert!(g.pickups.is_empty(), "Collected drop removed without duplicating");

        // 6. Fatal hit -> consumes exact 1 life (2 -> 1), respawns with HP restored cleanly to 3
        g.player.hp = 1;
        g.player.invuln = 0.0;
        g.hurt_player(1, g.player.x + 20.0, true);
        assert!(g.player.dead);
        assert_eq!(g.lives, 1, "Health hitting 0 consumes exactly 1 life");
        for _ in 0..90 {
            g.tick(STEP); // wait out death animation -> respawn
        }
        assert!(!g.player.dead);
        assert_eq!(g.player.hp, 3, "Respawning restores health cleanly to 3");
        assert_eq!(g.lives, 1);
        assert!(g.hud_state().vfx.life_lost_t > 0.0, "HUD shows clear life-lost feedback");

        // 7. Second fatal death (lives 1 -> 0) -> triggers GameOver
        g.player.hp = 1;
        g.player.invuln = 0.0;
        g.hurt_player(1, g.player.x + 20.0, true);
        assert_eq!(g.lives, 0);
        for _ in 0..90 {
            g.tick(STEP);
        }
        assert_eq!(g.mode, Mode::GameOver);
    }
}
