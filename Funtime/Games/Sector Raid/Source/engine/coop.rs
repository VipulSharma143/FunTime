use crate::constants::*;
use crate::level::generate_level_with_complexity;
use crate::types::*;

use super::Game;

impl Game {
    /// Initializes a 2..=4 player ephemeral co-op session (no saves updated).
    pub fn start_coop_match(&mut self, seed: u32, roster: &[RoomPlayerMeta], local_slot: u8) {
        let mut sorted: Vec<RoomPlayerMeta> = roster.iter().filter(|m| m.connected).cloned().collect();
        sorted.sort_by_key(|m| m.slot);
        if sorted.is_empty() {
            self.start_game();
            return;
        }
        self.is_coop = sorted.len() >= 2;
        self.local_slot = local_slot;
        self.net_diff_tier = None;
        self.net_player_count = None;
        self.stage = 1;
        self.score = 0;
        self.hi = 0; // Ephemeral multiplayer run: do not carry/save hi-score
        self.next_life_at = 6000;
        self.seed = seed.max(1);
        self.difficulty = AdaptiveDifficulty::new();
        self.difficulty.set_player_count(sorted.len());

        let first = &sorted[0];
        self.player = Self::make_player_with_meta(
            40.0,
            GROUND_ROW as f32 * TILE_F - 16.0,
            first.slot,
            first.name.clone(),
            first.avatar,
        );
        self.extra_players = sorted[1..]
            .iter()
            .enumerate()
            .map(|(i, m)| {
                Self::make_player_with_meta(
                    52.0 + i as f32 * 12.0,
                    GROUND_ROW as f32 * TILE_F - 16.0,
                    m.slot,
                    m.name.clone(),
                    m.avatar,
                )
            })
            .collect();

        self.load_stage(1);
        self.sync_slot0_mirror();
        self.mode = Mode::Playing;
        self.clear_reported = false;
        self.stage_summary = None;
        self.input = InputState::default();
        self.audio_events.push(AudioEvent::Start);
        self.audio_events.push(AudioEvent::StartMusic);
    }

    /// Synchronizes live co-op players during an active match when teammates drop in or disconnect.
    pub fn sync_coop_roster(&mut self, roster: &[RoomPlayerMeta]) {
        let mut active: Vec<RoomPlayerMeta> =
            roster.iter().filter(|m| m.connected).cloned().collect();
        active.sort_by_key(|m| m.slot);
        if active.is_empty() {
            return;
        }
        self.is_coop = self.is_coop || active.len() >= 2;

        // Update host slot 0 metadata cleanly
        if let Some(h) = active.iter().find(|m| m.slot == 0) {
            self.player.name = h.name.clone();
            self.player.avatar = h.avatar;
        }

        // Preserve existing non-host player entities that are still connected
        let mut updated_extras: Vec<PlayerState> = Vec::new();
        let (anchor_x, anchor_y, _, _, _, _) = self.nearest_living_player(self.player.x, self.player.y);
        let anchor_y = (anchor_y - PLAYER_H * 0.5).clamp(24.0, GROUND_ROW as f32 * TILE_F - PLAYER_H);

        for meta in active.into_iter().filter(|m| m.slot != 0) {
            if let Some(mut existing) = self
                .extra_players
                .iter()
                .find(|p| p.slot == meta.slot)
                .cloned()
            {
                existing.name = meta.name;
                existing.avatar = meta.avatar;
                updated_extras.push(existing);
            } else {
                // New drop-in teammate joins beside the team with fresh hearts & brief spawn shield
                let mut joined = Self::make_player_with_meta(
                    (anchor_x - PLAYER_W * 0.5 + meta.slot as f32 * 8.0)
                        .clamp(16.0, (self.level.width - 24.0).max(24.0)),
                    anchor_y,
                    meta.slot,
                    meta.name.clone(),
                    meta.avatar,
                );
                joined.invuln = 2.0;
                joined.has_cp = self.player.has_cp;
                joined.spawn_x = self.player.spawn_x;
                joined.spawn_y = self.player.spawn_y;
                self.floaters.push(Floater {
                    x: joined.x + joined.w * 0.5,
                    y: joined.y - 6.0,
                    text: format!("{} JOINED!", meta.name),
                    life: 1.5,
                    color: meta.avatar.accent_color(),
                });
                self.puff(joined.x + joined.w * 0.5, joined.y + joined.h * 0.5, meta.avatar.accent_color(), 8);
                updated_extras.push(joined);
            }
        }
        self.extra_players = updated_extras;
        self.difficulty.set_player_count(self.player_count());
    }

    pub fn tick_coop(
        &mut self,
        dt: f32,
        inputs: &[InputState; 4],
        jumps: &[bool; 4],
        cycles: &[bool; 4],
    ) {
        for idx in 0..self.player_count() {
            let slot = self.player_ref(idx).slot as usize;
            if slot < 4 {
                self.player_mut(idx).input = inputs[slot];
                if jumps[slot] {
                    self.player_mut(idx).jump_queued = true;
                }
                if cycles[slot] {
                    self.cycle_weapon_slot(idx);
                }
            }
        }
        self.tick(dt);
    }

    pub fn export_net_state(&mut self, clear_audio: bool) -> SectorRaidNetState {
        let audio = if clear_audio {
            std::mem::take(&mut self.audio_events)
        } else {
            Vec::new()
        };
        let enemies = self
            .enemies
            .iter()
            .filter(|e| e.active || (e.x > self.cam_x - 140.0 && e.x < self.cam_x + VIEW_W_F + 220.0))
            .cloned()
            .collect();
        let particles = if self.particles.len() > 20 {
            self.particles[self.particles.len() - 20..].to_vec()
        } else {
            self.particles.clone()
        };
        SectorRaidNetState {
            mode: self.mode,
            stage: self.stage,
            seed: self.seed,
            complexity: self.last_complexity,
            time: self.time,
            stage_time: self.stage_time,
            cam_x: self.cam_x,
            score: self.score,
            arena_locked: self.arena_locked,
            arena_x: self.arena_x,
            boss_intro: self.boss_intro,
            shake: self.shake,
            flash: self.flash,
            stage_clear_t: self.stage_clear_t,
            demo_t: self.demo_t,
            difficulty_tier: self.difficulty.tier(),
            player_count: self.player_count(),
            stage_summary: self.stage_summary.clone(),
            player: self.player.clone(),
            extra_players: self.extra_players.clone(),
            enemies,
            bullets: self.bullets.clone(),
            particles,
            floaters: self.floaters.clone(),
            pickups: self.pickups.clone(),
            portal: self.portal.clone(),
            boss: self.boss.clone(),
            audio_events: audio,
        }
    }

    pub fn apply_net_state(&mut self, net: SectorRaidNetState, local_slot: u8) -> Vec<AudioEvent> {
        let key = (net.stage, net.seed, (net.complexity * 100.0).round() as i32);
        if key != self.last_net_level_key {
            self.level = generate_level_with_complexity(net.stage, net.seed, net.complexity);
            self.last_net_level_key = key;
        }
        self.is_coop = net.player_count > 1;
        self.local_slot = local_slot;
        self.mode = net.mode;
        self.stage = net.stage;
        self.seed = net.seed;
        self.last_complexity = net.complexity;
        self.time = net.time;
        self.stage_time = net.stage_time;
        self.cam_x = net.cam_x;
        self.score = net.score;
        self.arena_locked = net.arena_locked;
        self.arena_x = net.arena_x;
        self.boss_intro = net.boss_intro;
        self.shake = net.shake;
        self.flash = net.flash;
        self.stage_clear_t = net.stage_clear_t;
        self.demo_t = net.demo_t;
        self.net_diff_tier = Some(net.difficulty_tier);
        self.net_player_count = Some(net.player_count);
        self.client_extrap_t = 0.0;
        self.stage_summary = net.stage_summary;

        // Preserve client-local smooth HUD animations per player while applying authoritative values
        let old_p0_vfx = self.player.hud_vfx;
        self.player = net.player;
        self.player.hud_vfx = old_p0_vfx;
        self.player.hud_vfx.update(STEP, self.player.hp, self.player.lives);

        let old_extras: Vec<HudVfx> = self.extra_players.iter().map(|p| p.hud_vfx).collect();
        self.extra_players = net.extra_players;
        for (i, ep) in self.extra_players.iter_mut().enumerate() {
            ep.hud_vfx = old_extras
                .get(i)
                .copied()
                .unwrap_or_else(|| HudVfx::new(ep.hp, ep.lives));
            ep.hud_vfx.update(STEP, ep.hp, ep.lives);
        }
        self.sync_slot0_mirror();

        self.enemies = net.enemies;
        self.bullets = net.bullets;
        self.particles = net.particles;
        self.floaters = net.floaters;
        self.pickups = net.pickups;
        self.portal = net.portal;
        self.boss = net.boss;
        net.audio_events
    }

    /// Lightweight client-side 60 Hz dead-reckoning between 20 Hz server snapshots (bounded <= 55ms).
    pub fn step_client_interpolation(&mut self, dt: f32) {
        if self.mode != Mode::Playing || self.client_extrap_t >= 0.055 {
            return;
        }
        let step_dt = dt.min(0.055 - self.client_extrap_t);
        self.client_extrap_t += step_dt;
        self.time += step_dt;
        for idx in 0..self.player_count() {
            let p = self.player_mut(idx);
            if !p.dead && !p.eliminated {
                p.x += p.vx * step_dt;
                if !p.on_ground {
                    p.y += p.vy * step_dt;
                }
                if p.vx.abs() > 8.0 {
                    p.anim_t += step_dt;
                }
            }
        }
        for b in &mut self.bullets {
            b.x += b.vx * step_dt;
            b.y += b.vy * step_dt;
        }
        self.update_particles(step_dt);
    }
}
