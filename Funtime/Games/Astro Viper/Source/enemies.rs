use crate::assets::*;
use crate::config::*;
use crate::types::*;
use funtime_common::{AudioEvent, DifficultyProfile, DifficultyTier, StepOutcome};
use funtime_utilities::{FastRng, VIEW_H_F, VIEW_W_F};

use super::game::AstroViperCartridge;

pub(super) struct EnemyUpdateContext {
    pub px: f32,
    pub py: f32,
    pub pvx: f32,
    pub pvy: f32,
    pub wave: i32,
    pub prof: DifficultyProfile,
    pub threatened_pts: [Option<(f32, f32)>; 4],
}

pub(super) fn spawn_wave_entities(
    wave: i32,
    prof: &DifficultyProfile,
    next_id: &mut u32,
    rng: &mut FastRng,
    enemies: &mut Vec<SpaceEnemy>,
    pending_out: &mut Vec<SpaceEnemy>,
    boss_out: &mut Option<SpaceBoss>,
    out: &mut StepOutcome,
) {
    enemies.clear();
    pending_out.clear();
    *boss_out = None;

    if let Some(bk) = SpaceBossKind::for_wave(wave) {
        let (bw, bh) = bk.size();
        let base_hp = match bk {
            SpaceBossKind::Dreadnought => 56 + wave * 6,
            SpaceBossKind::LeviathanHydra => 68 + wave * 7,
            SpaceBossKind::AstralOvermind => 62 + wave * 6,
            SpaceBossKind::ValkyriePrime => 58 + wave * 6,
        };
        let max_hp = ((base_hp as f32) * prof.boss_hp_mul).round().max(24.0) as i32;
        *boss_out = Some(SpaceBoss {
            kind: bk,
            x: VIEW_W_F * 0.5 - bw * 0.5,
            y: -bh - 10.0,
            w: bw,
            h: bh,
            vx: 0.0,
            vy: 0.0,
            hp: max_hp,
            max_hp,
            phase: 1,
            t: 0.0,
            state: SpaceBossState::Enter,
            timer: 0.0,
            burst: 0.0,
            shots: 0,
            hit_flash: 0.0,
            shielded: false,
            vulnerable: 0.0,
            telegraph_active: false,
            telegraph_x: VIEW_W_F * 0.5,
            telegraph_y: 80.0,
            target_x: VIEW_W_F * 0.5,
            target_y: 72.0,
            dead: false,
        });
        out.audio_events.push(AudioEvent::Warning);
        return;
    }

    // Tailored enemy rosters per wave! Wave 1 starts genuinely approachable and scales gently.
    let squad: Vec<(SpaceEnemyKind, f32, f32)> = match wave {
        1 => {
            let scout_count = if prof.tier == DifficultyTier::Beginner {
                4
            } else if prof.tier == DifficultyTier::Easy {
                5
            } else {
                6
            };
            let mite_count = if prof.tier == DifficultyTier::Beginner {
                1
            } else if prof.tier == DifficultyTier::Easy {
                2
            } else {
                3
            };
            let mut v = Vec::new();
            let spacing = (320.0 / (scout_count as f32 - 1.0).max(1.0)).min(72.0);
            for c in 0..scout_count {
                v.push((SpaceEnemyKind::XenoScout, 80.0 + c as f32 * spacing, 44.0 + (c % 2) as f32 * 16.0));
            }
            for c in 0..mite_count {
                v.push((SpaceEnemyKind::BioMite, 120.0 + c as f32 * 96.0, 74.0));
            }
            v
        }
        2 => {
            // Asteroid Belt: StarLeech chargers + BlightPod spawners + XenoScouts (or Corsair escorts at high complexity)
            let mut v = Vec::new();
            let leech_n = if prof.encounter_complexity >= 0.52 { 4 } else { 3 };
            for c in 0..leech_n {
                v.push((SpaceEnemyKind::StarLeech, 86.0 + c as f32 * 102.0, 52.0));
            }
            for c in 0..3 {
                v.push((SpaceEnemyKind::BlightPod, 120.0 + c as f32 * 120.0, 40.0));
            }
            for c in 0..5 {
                let kind = if prof.encounter_complexity >= 0.65 && c % 2 == 1 {
                    SpaceEnemyKind::CorsairAce
                } else {
                    SpaceEnemyKind::XenoScout
                };
                v.push((kind, 80.0 + c as f32 * 78.0, 84.0));
            }
            v
        }
        4 => {
            // Nebula Rift: VoidWeaver blinkers + NebulaJelly medusas + CorsairAce
            let mut v = Vec::new();
            for c in 0..4 {
                v.push((SpaceEnemyKind::VoidWeaver, 90.0 + c as f32 * 98.0, 56.0));
            }
            for c in 0..4 {
                v.push((SpaceEnemyKind::NebulaJelly, 76.0 + c as f32 * 108.0, 88.0));
            }
            for c in 0..2 {
                v.push((SpaceEnemyKind::CorsairAce, 150.0 + c as f32 * 180.0, 42.0));
            }
            v
        }
        5 => {
            // Iron Convoy: Shielded AegisDrones + RailTurret snipers + CorsairAce escorts
            let mut v = Vec::new();
            for c in 0..4 {
                v.push((SpaceEnemyKind::RailTurret, 84.0 + c as f32 * 104.0, 42.0));
            }
            for c in 0..4 {
                v.push((SpaceEnemyKind::AegisDrone, 72.0 + c as f32 * 110.0, 74.0));
            }
            for c in 0..3 {
                v.push((SpaceEnemyKind::CorsairAce, 110.0 + c as f32 * 130.0, 102.0));
            }
            v
        }
        7 => {
            // Mutation Core: GorgonEye brutes + BlightPod + BioMite + VoidWeaver
            let mut v = Vec::new();
            for c in 0..3 {
                v.push((SpaceEnemyKind::GorgonEye, 110.0 + c as f32 * 130.0, 48.0));
            }
            for c in 0..3 {
                v.push((SpaceEnemyKind::BlightPod, 80.0 + c as f32 * 155.0, 80.0));
            }
            for c in 0..4 {
                v.push((SpaceEnemyKind::VoidWeaver, 75.0 + c as f32 * 108.0, 106.0));
            }
            v
        }
        8 => {
            // Corsair Citadel: CorsairAce squadron + RailTurrets + StarLeeches
            let mut v = Vec::new();
            for c in 0..5 {
                v.push((SpaceEnemyKind::CorsairAce, 76.0 + c as f32 * 82.0, 50.0 + (c % 2) as f32 * 22.0));
            }
            for c in 0..3 {
                v.push((SpaceEnemyKind::RailTurret, 108.0 + c as f32 * 132.0, 38.0));
            }
            for c in 0..4 {
                v.push((SpaceEnemyKind::StarLeech, 86.0 + c as f32 * 98.0, 96.0));
            }
            v
        }
        _ => {
            // Omega Sector & higher loops: curated mixed waves using all 10 creature types!
            const ALL: [SpaceEnemyKind; 10] = [
                SpaceEnemyKind::XenoScout,
                SpaceEnemyKind::VoidWeaver,
                SpaceEnemyKind::NebulaJelly,
                SpaceEnemyKind::StarLeech,
                SpaceEnemyKind::GorgonEye,
                SpaceEnemyKind::BlightPod,
                SpaceEnemyKind::BioMite,
                SpaceEnemyKind::CorsairAce,
                SpaceEnemyKind::AegisDrone,
                SpaceEnemyKind::RailTurret,
            ];
            let count = (10 + (wave.min(8) as usize)).min(16);
            let mut v = Vec::with_capacity(count);
            for i in 0..count {
                let kind = ALL[(i * 3 + wave as usize) % ALL.len()];
                let col = i % 6;
                let row = i / 6;
                v.push((kind, 68.0 + col as f32 * 68.0 + (row % 2) as f32 * 18.0, 42.0 + row as f32 * 28.0));
            }
            v
        }
    };

    let active_cap = active_wave_cap(wave, prof);
    for (idx, (kind, x, y)) in squad.into_iter().enumerate() {
        let mut e = make_space_enemy(kind, x, y, idx, wave, prof, next_id, rng);
        if enemies.len() < active_cap {
            enemies.push(e);
        } else {
            e.fire_cd += 0.6;
            pending_out.push(e);
        }
    }
}

pub(super) fn active_wave_cap(wave: i32, prof: &DifficultyProfile) -> usize {
    let base = (5 + ((wave - 1).max(0) / 2) as usize).min(11) as f32;
    (base * prof.spawn_cap_mul).round().clamp(3.0, 14.0) as usize
}

pub(super) fn make_space_enemy(
    kind: SpaceEnemyKind,
    x: f32,
    y: f32,
    idx: usize,
    wave: i32,
    prof: &DifficultyProfile,
    next_id: &mut u32,
    rng: &mut FastRng,
) -> SpaceEnemy {
    let spec = kind.spec();
    let hp_bonus = if wave >= 7 && spec.hp >= 3 { 1 } else { 0 };
    let max_hp = (((spec.hp + hp_bonus) as f32) * prof.enemy_hp_mul).round().max(1.0) as i32;
    let id = *next_id;
    *next_id += 1;
    let dir = if idx % 2 == 0 { 1.0 } else { -1.0 };
    SpaceEnemy {
        id,
        kind,
        x,
        y,
        home_x: x,
        base_y: y,
        vx: dir * (36.0 + (wave as f32 * 2.5).min(24.0)) * prof.move_speed_mul,
        vy: 0.0,
        hp: max_hp,
        max_hp,
        t: idx as f32 * 0.55 + rng.f32() * 0.8,
        state_t: 0.0,
        anim_state: SpaceAnimState::Move,
        ai_cd: (0.7 + rng.f32() * 1.4) / prof.special_aggression.max(0.3),
        fire_cd: (1.2 + (idx as f32 * 0.28).min(2.2) + rng.f32() * 1.5) * prof.fire_cooldown_mul,
        hit_flash: 0.0,
        dead: false,
        dead_t: 0.0,
        shielded: kind == SpaceEnemyKind::AegisDrone,
        telegraph_active: false,
        telegraph_x: x,
        telegraph_y: y,
        spawned_add: false,
    }
}

impl AstroViperCartridge {
    pub(super) fn update_enemies(&mut self, dt: f32, out: &mut StepOutcome) {
        let prof = self.difficulty.profile();
        let active_cap = active_wave_cap(self.wave, &prof);
        if !prof.breather_active && !self.pending_spawns.is_empty() {
            let alive = self.enemies.iter().filter(|e| !e.dead).count();
            if alive < active_cap {
                let next_e = self.pending_spawns.remove(0);
                self.enemies.push(next_e);
            }
        }

        let current_attackers = self
            .enemies
            .iter()
            .filter(|e| !e.dead && matches!(e.anim_state, SpaceAnimState::Windup | SpaceAnimState::Attack))
            .count();
        let mut attacker_budget = prof.max_simultaneous_attackers.saturating_sub(current_attackers);

        let mut threats: [Option<(f32, f32)>; 4] = [None; 4];
        let mut ti = 0usize;
        if prof.special_aggression >= 0.45 {
            for b in &self.bolts {
                if b.friendly && ti < 4 {
                    threats[ti] = Some((b.x, b.y));
                    ti += 1;
                }
            }
        }
        let ctx = EnemyUpdateContext {
            px: self.px,
            py: self.py,
            pvx: self.pvx,
            pvy: self.pvy,
            wave: self.wave,
            prof,
            threatened_pts: threats,
        };

        let mut spawned_bolts: Vec<SpaceBolt> = Vec::new();
        let mut spawned_adds: Vec<(SpaceEnemyKind, f32, f32)> = Vec::new();
        let mut sparks_to_add: Vec<(f32, f32, u32)> = Vec::new();
        let mut audio_to_add: Vec<AudioEvent> = Vec::new();

        for e in &mut self.enemies {
            if e.dead {
                e.dead_t += dt;
                e.anim_state = SpaceAnimState::Dead;
                e.telegraph_active = false;
                continue;
            }

            e.t += dt;
            e.state_t += dt;
            e.hit_flash = (e.hit_flash - dt).max(0.0);
            e.ai_cd = (e.ai_cd - dt * ctx.prof.special_aggression).max(0.0);
            e.fire_cd -= dt / ctx.prof.fire_cooldown_mul.max(0.5);

            if ctx.prof.breather_active && e.fire_cd <= 0.2 {
                e.fire_cd = 0.7;
            }
            let prev_state = e.anim_state;
            if attacker_budget == 0
                && !matches!(prev_state, SpaceAnimState::Windup | SpaceAnimState::Attack)
            {
                if e.fire_cd <= 0.05 {
                    e.fire_cd = 0.30;
                }
                if e.ai_cd <= 0.05 {
                    e.ai_cd = 0.30;
                }
            }

            let bolt_before = spawned_bolts.len();
            match e.kind {
                SpaceEnemyKind::XenoScout => {
                    // Swooping figure-8 alien flyers that dive periodically
                    e.x = (e.home_x + (e.t * 1.9).sin() * 58.0).clamp(18.0, VIEW_W_F - 18.0);
                    e.y = (e.base_y + (e.t * 3.1).sin() * 14.0 + (ctx.wave as f32 * 0.6) * e.t.min(6.0)).clamp(30.0, VIEW_H_F - 70.0);
                    e.anim_state = SpaceAnimState::Move;
                    if e.fire_cd <= 0.0 {
                        e.fire_cd = (2.2 - ctx.wave as f32 * 0.1).max(0.95) + self.rng.f32() * 1.2;
                        let vy = 148.0 + ctx.wave as f32 * 6.0;
                        let (tx, _) = ctx.prof.lead_target(e.x, e.y + 7.0, ctx.px, ctx.py, ctx.pvx, ctx.pvy, vy);
                        spawned_bolts.push(SpaceBolt {
                            x: e.x, y: e.y + 7.0,
                            vx: ((tx - e.x) * 0.28).clamp(-55.0, 55.0),
                            vy,
                            w: 3.0, h: 7.0, friendly: false, pierce: false,
                            kind: BoltKind::EnemyDart, color: BOLT_ENEMY, life: 3.2, t: 0.0, grazed: false,
                        });
                        audio_to_add.push(AudioEvent::EnemyShoot);
                    }
                }

                SpaceEnemyKind::VoidWeaver => {
                    // Teleports laterally when player shots approach, then fires 3-way fan bolts
                    let threatened = e.ai_cd <= 0.0
                        && ctx.threatened_pts.iter().flatten().any(|&(bx, by)| (bx - e.x).abs() < 26.0 && by > e.y && by < e.y + 65.0);
                    if threatened {
                        sparks_to_add.push((e.x, e.y, 0xFFC084FC));
                        e.x = if e.x > VIEW_W_F * 0.5 { e.x - 76.0 } else { e.x + 76.0 };
                        e.x = e.x.clamp(24.0, VIEW_W_F - 24.0);
                        e.home_x = e.x;
                        e.ai_cd = 2.6;
                        e.anim_state = SpaceAnimState::Special;
                        e.state_t = 0.0;
                        sparks_to_add.push((e.x, e.y, 0xFF4DE2FF));
                        audio_to_add.push(AudioEvent::Dash);
                    } else {
                        e.x = (e.home_x + (e.t * 1.4).sin() * 24.0).clamp(22.0, VIEW_W_F - 22.0);
                        e.y = e.base_y + (e.t * 2.4).cos() * 8.0;
                        if e.state_t > 0.35 {
                            e.anim_state = SpaceAnimState::Idle;
                        }
                        if e.fire_cd <= 0.0 {
                            e.fire_cd = (2.6 - ctx.wave as f32 * 0.08).max(1.3) + self.rng.f32() * 0.8;
                            e.anim_state = SpaceAnimState::Attack;
                            e.state_t = 0.0;
                            let fan = ctx.prof.volley_count(3, 1, 3);
                            let vxs: &[f32] = match fan {
                                1 => &[0.0],
                                2 => &[-30.0, 30.0],
                                _ => &[-46.0, 0.0, 46.0],
                            };
                            for &vx in vxs {
                                spawned_bolts.push(SpaceBolt {
                                    x: e.x, y: e.y + 8.0, vx, vy: 138.0,
                                    w: 4.0, h: 6.0, friendly: false, pierce: false,
                                    kind: BoltKind::EnemyAimed, color: 0xFFC084FC, life: 3.5, t: 0.0, grazed: false,
                                });
                            }
                            audio_to_add.push(AudioEvent::EnemyShoot);
                        }
                    }
                }

                SpaceEnemyKind::NebulaJelly => {
                    // Drifts smoothly & releases radial spore rings
                    e.x = (e.home_x + (e.t * 1.1).sin() * 32.0).clamp(22.0, VIEW_W_F - 22.0);
                    e.y = (e.base_y + (e.t * 1.8).sin() * 12.0).clamp(32.0, VIEW_H_F - 80.0);
                    e.anim_state = SpaceAnimState::Move;
                    if e.fire_cd <= 0.0 {
                        e.fire_cd = 2.8 + self.rng.f32() * 0.9;
                        e.anim_state = SpaceAnimState::Attack;
                        let spokes = ctx.prof.volley_count(6, 4, 8);
                        for i in 0..spokes {
                            let a = e.t + i as f32 * (std::f32::consts::TAU / spokes as f32);
                            spawned_bolts.push(SpaceBolt {
                                x: e.x, y: e.y,
                                vx: a.cos() * 92.0, vy: a.sin() * 92.0,
                                w: 4.0, h: 4.0, friendly: false, pierce: false,
                                kind: BoltKind::EnemyAcid, color: 0xFF38BDF8, life: 3.0, t: 0.0, grazed: false,
                            });
                        }
                        audio_to_add.push(AudioEvent::EnemyShoot);
                    }
                }

                SpaceEnemyKind::StarLeech => {
                    // Monster predator: stalks laterally, telegraphs red vertical lane, then charges fast downward!
                    match e.anim_state {
                        SpaceAnimState::Windup => {
                            e.telegraph_active = true;
                            e.telegraph_x = e.x;
                            e.telegraph_y = VIEW_H_F - 18.0;
                            if e.state_t >= 0.36 {
                                e.telegraph_active = false;
                                e.anim_state = SpaceAnimState::Attack;
                                e.state_t = 0.0;
                                e.vy = 235.0;
                                audio_to_add.push(AudioEvent::Dash);
                            }
                        }
                        SpaceAnimState::Attack => {
                            e.y += e.vy * dt;
                            if e.y > VIEW_H_F - 24.0 || e.state_t > 0.72 {
                                e.vy = -125.0;
                                e.anim_state = SpaceAnimState::Special;
                                e.state_t = 0.0;
                            }
                        }
                        SpaceAnimState::Special => {
                            e.y += e.vy * dt;
                            if e.y <= e.base_y {
                                e.y = e.base_y;
                                e.vy = 0.0;
                                e.anim_state = SpaceAnimState::Move;
                                e.ai_cd = 1.9 + self.rng.f32() * 0.9;
                            }
                        }
                        _ => {
                            e.x += (ctx.px - e.x).clamp(-58.0 * dt, 58.0 * dt);
                            e.x = e.x.clamp(20.0, VIEW_W_F - 20.0);
                            e.y = e.base_y + (e.t * 3.0).sin() * 6.0;
                            if e.ai_cd <= 0.0 && (ctx.px - e.x).abs() < 42.0 {
                                e.anim_state = SpaceAnimState::Windup;
                                e.state_t = 0.0;
                            }
                        }
                    }
                }

                SpaceEnemyKind::GorgonEye => {
                    // Heavy space monster: slow advance, telegraphs eye glow, fires fast piercing crimson eye-lance
                    e.x = (e.home_x + (e.t * 0.9).sin() * 44.0).clamp(24.0, VIEW_W_F - 24.0);
                    e.y = e.base_y + (e.t * 1.6).sin() * 5.0;
                    if e.anim_state == SpaceAnimState::Windup {
                        e.telegraph_active = true;
                        e.telegraph_x = ctx.px;
                        e.telegraph_y = ctx.py;
                        if e.state_t >= 0.50 {
                            e.telegraph_active = false;
                            e.anim_state = SpaceAnimState::Attack;
                            e.state_t = 0.0;
                            e.fire_cd = 2.4 + self.rng.f32() * 0.8;
                            let (tx, ty) = ctx.prof.lead_target(e.x, e.y, ctx.px, ctx.py, ctx.pvx, ctx.pvy, 210.0);
                            let dx = tx - e.x;
                            let dy = ty - e.y;
                            let len = dx.hypot(dy).max(1.0);
                            spawned_bolts.push(SpaceBolt {
                                x: e.x, y: e.y + 6.0,
                                vx: (dx / len) * 210.0, vy: (dy / len) * 210.0,
                                w: 5.0, h: 8.0, friendly: false, pierce: false,
                                kind: BoltKind::EnemyBeam, color: 0xFFF43F5E, life: 2.6, t: 0.0, grazed: false,
                            });
                            audio_to_add.push(AudioEvent::BeamFire);
                        }
                    } else {
                        if e.state_t > 0.25 {
                            e.anim_state = SpaceAnimState::Idle;
                        }
                        if e.fire_cd <= 0.0 {
                            e.anim_state = SpaceAnimState::Windup;
                            e.state_t = 0.0;
                            audio_to_add.push(AudioEvent::Charge);
                        }
                    }
                }

                SpaceEnemyKind::BlightPod => {
                    // Mutant organism: pulses and hatches up to 1 agile BioMite, lobs acid clusters
                    e.x = (e.home_x + (e.t * 1.2).sin() * 20.0).clamp(22.0, VIEW_W_F - 22.0);
                    e.y = e.base_y + (e.t * 2.2).sin() * 5.0;
                    e.anim_state = SpaceAnimState::Move;
                    if !e.spawned_add && e.t > 3.0 {
                        e.spawned_add = true;
                        spawned_adds.push((SpaceEnemyKind::BioMite, e.x, e.y + 12.0));
                        sparks_to_add.push((e.x, e.y, 0xFF84CC16));
                    }
                    if e.fire_cd <= 0.0 {
                        e.fire_cd = 2.6 + self.rng.f32() * 1.0;
                        let spread: &[f32] = if ctx.prof.volley_count(2, 1, 2) <= 1 { &[0.0] } else { &[-36.0, 36.0] };
                        for &vx in spread {
                            spawned_bolts.push(SpaceBolt {
                                x: e.x, y: e.y + 8.0, vx, vy: 118.0,
                                w: 4.0, h: 4.0, friendly: false, pierce: false,
                                kind: BoltKind::EnemyAcid, color: 0xFF84CC16, life: 3.2, t: 0.0, grazed: false,
                            });
                        }
                        audio_to_add.push(AudioEvent::EnemyShoot);
                    }
                }

                SpaceEnemyKind::BioMite => {
                    // Tiny hyper-fast mutant zig-zagging aggressively downward
                    e.anim_state = SpaceAnimState::Move;
                    let target_vx = (ctx.px - e.x).clamp(-95.0, 95.0) + (e.t * 7.5).sin() * 75.0;
                    e.x = (e.x + ctx.prof.effective_speed(target_vx) * dt).clamp(14.0, VIEW_W_F - 14.0);
                    e.y += ctx.prof.effective_speed(32.0 + ctx.wave as f32 * 2.5) * dt;
                    if e.y > VIEW_H_F - 28.0 {
                        e.y = 32.0;
                    }
                }

                SpaceEnemyKind::CorsairAce => {
                    // Humanoid starfighter pilot: flanks player X, dodges incoming bolts, fires twin bursts
                    let dodging = e.ai_cd <= 0.0
                        && ctx.threatened_pts.iter().flatten().any(|&(bx, by)| (bx - e.x).abs() < 20.0 && by > e.y && by < e.y + 58.0);
                    if dodging {
                        e.vx = if e.x > ctx.px { 160.0 } else { -160.0 };
                        e.ai_cd = 1.4;
                        e.anim_state = SpaceAnimState::Special;
                        e.state_t = 0.0;
                        audio_to_add.push(AudioEvent::Dash);
                    } else {
                        if e.state_t > 0.28 {
                            e.anim_state = SpaceAnimState::Move;
                            let desired = (ctx.px + (e.t * 1.8).sin() * 55.0).clamp(24.0, VIEW_W_F - 24.0);
                            let spd = ctx.prof.effective_speed(105.0);
                            e.vx = (desired - e.x).clamp(-spd, spd);
                        }
                        e.x = (e.x + e.vx * dt).clamp(20.0, VIEW_W_F - 20.0);
                        e.y = e.base_y + (e.t * 2.6).sin() * 10.0;
                        if e.fire_cd <= 0.0 {
                            e.fire_cd = (1.9 - ctx.wave as f32 * 0.08).max(0.9) + self.rng.f32() * 0.7;
                            let (tx, _) = ctx.prof.lead_target(e.x, e.y, ctx.px, ctx.py, ctx.pvx, ctx.pvy, 175.0);
                            let offsets: &[f32] = if ctx.prof.volley_count(2, 1, 2) <= 1 { &[0.0] } else { &[-5.0, 5.0] };
                            for &ox in offsets {
                                spawned_bolts.push(SpaceBolt {
                                    x: e.x + ox, y: e.y + 8.0,
                                    vx: ((tx - e.x) * 0.32).clamp(-65.0, 65.0),
                                    vy: 175.0,
                                    w: 3.0, h: 7.0, friendly: false, pierce: false,
                                    kind: BoltKind::EnemyDart, color: 0xFFFF4FA3, life: 2.8, t: 0.0, grazed: false,
                                });
                            }
                            audio_to_add.push(AudioEvent::EnemyShoot);
                        }
                    }
                }

                SpaceEnemyKind::AegisDrone => {
                    // Mechanical shielded drone: cycles cyan energy barrier (blocks normal bolts when shielded; Twin/Spread/overdrive breaks/bypasses or shoot between cycles!)
                    e.x = (e.home_x + (e.t * 1.2).sin() * 42.0).clamp(22.0, VIEW_W_F - 22.0);
                    e.y = e.base_y + (e.t * 2.0).cos() * 4.0;
                    e.shielded = (e.t % 3.2) < 1.7;
                    e.anim_state = if e.shielded { SpaceAnimState::Special } else { SpaceAnimState::Move };
                    if !e.shielded && e.fire_cd <= 0.0 {
                        e.fire_cd = 2.0 + self.rng.f32() * 0.8;
                        spawned_bolts.push(SpaceBolt {
                            x: e.x, y: e.y + 8.0, vx: 0.0, vy: 155.0,
                            w: 4.0, h: 7.0, friendly: false, pierce: false,
                            kind: BoltKind::EnemyDart, color: 0xFF67E8F9, life: 3.0, t: 0.0, grazed: false,
                        });
                        audio_to_add.push(AudioEvent::EnemyShoot);
                    }
                }

                SpaceEnemyKind::RailTurret => {
                    // Mechanical sniper probe: locks thin red laser sight onto player, then fires high-speed rail beam!
                    e.x = (e.home_x + (e.t * 0.7).sin() * 20.0).clamp(22.0, VIEW_W_F - 22.0);
                    e.y = e.base_y;
                    if e.anim_state == SpaceAnimState::Windup {
                        e.telegraph_active = true;
                        e.telegraph_x = ctx.px;
                        e.telegraph_y = ctx.py;
                        if e.state_t >= 0.65 {
                            e.telegraph_active = false;
                            e.anim_state = SpaceAnimState::Attack;
                            e.state_t = 0.0;
                            e.fire_cd = 2.6 + self.rng.f32() * 0.8;
                            let (tx, ty) = ctx.prof.lead_target(e.x, e.y, ctx.px, ctx.py, ctx.pvx, ctx.pvy, 245.0);
                            let dx = tx - e.x;
                            let dy = ty - e.y;
                            let len = dx.hypot(dy).max(1.0);
                            spawned_bolts.push(SpaceBolt {
                                x: e.x, y: e.y + 8.0,
                                vx: (dx / len) * 245.0, vy: (dy / len) * 245.0,
                                w: 4.0, h: 10.0, friendly: false, pierce: false,
                                kind: BoltKind::EnemyBeam, color: 0xFFFFB347, life: 2.2, t: 0.0, grazed: false,
                            });
                            audio_to_add.push(AudioEvent::BeamFire);
                        }
                    } else {
                        if e.state_t > 0.25 {
                            e.anim_state = SpaceAnimState::Idle;
                        }
                        if e.fire_cd <= 0.0 {
                            e.anim_state = SpaceAnimState::Windup;
                            e.state_t = 0.0;
                            audio_to_add.push(AudioEvent::Charge);
                        }
                    }
                }
            }
            if !matches!(prev_state, SpaceAnimState::Windup | SpaceAnimState::Attack)
                && (matches!(e.anim_state, SpaceAnimState::Windup | SpaceAnimState::Attack)
                    || spawned_bolts.len() > bolt_before)
            {
                attacker_budget = attacker_budget.saturating_sub(1);
            }
        }

        let spd_mul = ctx.prof.projectile_speed_mul;
        for mut b in spawned_bolts {
            b.vx *= spd_mul;
            b.vy *= spd_mul;
            b.grazed = false;
            self.bolts.push(b);
        }
        for (idx, (kind, ax, ay)) in spawned_adds.into_iter().enumerate() {
            if self.enemies.len() < active_cap.max(12) {
                let add = make_space_enemy(kind, ax, ay, idx, self.wave, &ctx.prof, &mut self.next_id, &mut self.rng);
                self.enemies.push(add);
            }
        }
        for (sx, sy, col) in sparks_to_add {
            self.emit_burst(sx, sy, col, 8);
        }
        out.audio_events.extend(audio_to_add);
    }
}
