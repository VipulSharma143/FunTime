use crate::assets::*;
use crate::config::*;
use crate::types::*;
use funtime_common::{AudioEvent, StepOutcome};
use funtime_utilities::{FastRng, VIEW_H_F, VIEW_W_F};

use super::game::AstroViperCartridge;

pub(super) struct EnemyUpdateContext {
    pub px: f32,
    pub py: f32,
    pub wave: i32,
    pub threatened_pts: [Option<(f32, f32)>; 4],
}

pub(super) fn spawn_wave_entities(
    wave: i32,
    next_id: &mut u32,
    rng: &mut FastRng,
    enemies: &mut Vec<SpaceEnemy>,
    boss_out: &mut Option<SpaceBoss>,
    out: &mut StepOutcome,
) {
    enemies.clear();
    *boss_out = None;

    if let Some(bk) = SpaceBossKind::for_wave(wave) {
        let (bw, bh) = bk.size();
        let max_hp = match bk {
            SpaceBossKind::Dreadnought => 56 + wave * 6,
            SpaceBossKind::LeviathanHydra => 68 + wave * 7,
            SpaceBossKind::AstralOvermind => 62 + wave * 6,
            SpaceBossKind::ValkyriePrime => 58 + wave * 6,
        };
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

    // Tailored enemy rosters per wave!
    let squad: Vec<(SpaceEnemyKind, f32, f32)> = match wave {
        1 => {
            // Sector Orion: XenoScout swoopers + agile BioMite flankers
            let mut v = Vec::new();
            for c in 0..7 {
                v.push((SpaceEnemyKind::XenoScout, 72.0 + c as f32 * 54.0, 44.0 + (c % 2) as f32 * 18.0));
            }
            for c in 0..4 {
                v.push((SpaceEnemyKind::BioMite, 110.0 + c as f32 * 84.0, 82.0));
            }
            v
        }
        2 => {
            // Asteroid Belt: StarLeech chargers + BlightPod spawners + XenoScouts
            let mut v = Vec::new();
            for c in 0..4 {
                v.push((SpaceEnemyKind::StarLeech, 86.0 + c as f32 * 102.0, 52.0));
            }
            for c in 0..3 {
                v.push((SpaceEnemyKind::BlightPod, 120.0 + c as f32 * 120.0, 40.0));
            }
            for c in 0..5 {
                v.push((SpaceEnemyKind::XenoScout, 80.0 + c as f32 * 78.0, 84.0));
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

    for (idx, (kind, x, y)) in squad.into_iter().enumerate() {
        enemies.push(make_space_enemy(kind, x, y, idx, wave, next_id, rng));
    }
}

pub(super) fn make_space_enemy(
    kind: SpaceEnemyKind,
    x: f32,
    y: f32,
    idx: usize,
    wave: i32,
    next_id: &mut u32,
    rng: &mut FastRng,
) -> SpaceEnemy {
    let spec = kind.spec();
    let hp_bonus = if wave >= 7 && spec.hp >= 3 { 1 } else { 0 };
    let max_hp = spec.hp + hp_bonus;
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
        vx: dir * (40.0 + (wave as f32 * 3.0).min(24.0)),
        vy: 0.0,
        hp: max_hp,
        max_hp,
        t: idx as f32 * 0.55 + rng.f32() * 0.8,
        state_t: 0.0,
        anim_state: SpaceAnimState::Move,
        ai_cd: 0.6 + rng.f32() * 1.4,
        fire_cd: 0.9 + rng.f32() * 1.8,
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
        let mut threats: [Option<(f32, f32)>; 4] = [None; 4];
        let mut ti = 0usize;
        for b in &self.bolts {
            if b.friendly && ti < 4 {
                threats[ti] = Some((b.x, b.y));
                ti += 1;
            }
        }
        let ctx = EnemyUpdateContext {
            px: self.px,
            py: self.py,
            wave: self.wave,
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
            e.ai_cd = (e.ai_cd - dt).max(0.0);
            e.fire_cd -= dt;

            match e.kind {
                SpaceEnemyKind::XenoScout => {
                    // Swooping figure-8 alien flyers that dive periodically
                    e.x = (e.home_x + (e.t * 1.9).sin() * 58.0).clamp(18.0, VIEW_W_F - 18.0);
                    e.y = (e.base_y + (e.t * 3.1).sin() * 14.0 + (ctx.wave as f32 * 0.6) * e.t.min(6.0)).clamp(30.0, VIEW_H_F - 70.0);
                    e.anim_state = SpaceAnimState::Move;
                    if e.fire_cd <= 0.0 {
                        e.fire_cd = (2.2 - ctx.wave as f32 * 0.1).max(0.95) + self.rng.f32() * 1.2;
                        spawned_bolts.push(SpaceBolt {
                            x: e.x, y: e.y + 7.0,
                            vx: ((ctx.px - e.x) * 0.22).clamp(-40.0, 40.0),
                            vy: 148.0 + ctx.wave as f32 * 6.0,
                            w: 3.0, h: 7.0, friendly: false, pierce: false,
                            kind: BoltKind::EnemyDart, color: BOLT_ENEMY, life: 3.2, t: 0.0,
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
                            for vx in [-46.0f32, 0.0, 46.0] {
                                spawned_bolts.push(SpaceBolt {
                                    x: e.x, y: e.y + 8.0, vx, vy: 138.0,
                                    w: 4.0, h: 6.0, friendly: false, pierce: false,
                                    kind: BoltKind::EnemyAimed, color: 0xFFC084FC, life: 3.5, t: 0.0,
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
                        for i in 0..6 {
                            let a = e.t + i as f32 * (std::f32::consts::TAU / 6.0);
                            spawned_bolts.push(SpaceBolt {
                                x: e.x, y: e.y,
                                vx: a.cos() * 92.0, vy: a.sin() * 92.0,
                                w: 4.0, h: 4.0, friendly: false, pierce: false,
                                kind: BoltKind::EnemyAcid, color: 0xFF38BDF8, life: 3.0, t: 0.0,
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
                            let dx = ctx.px - e.x;
                            let dy = ctx.py - e.y;
                            let len = dx.hypot(dy).max(1.0);
                            spawned_bolts.push(SpaceBolt {
                                x: e.x, y: e.y + 6.0,
                                vx: (dx / len) * 210.0, vy: (dy / len) * 210.0,
                                w: 5.0, h: 8.0, friendly: false, pierce: false,
                                kind: BoltKind::EnemyBeam, color: 0xFFF43F5E, life: 2.6, t: 0.0,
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
                        for vx in [-36.0f32, 36.0] {
                            spawned_bolts.push(SpaceBolt {
                                x: e.x, y: e.y + 8.0, vx, vy: 118.0,
                                w: 4.0, h: 4.0, friendly: false, pierce: false,
                                kind: BoltKind::EnemyAcid, color: 0xFF84CC16, life: 3.2, t: 0.0,
                            });
                        }
                        audio_to_add.push(AudioEvent::EnemyShoot);
                    }
                }

                SpaceEnemyKind::BioMite => {
                    // Tiny hyper-fast mutant zig-zagging aggressively downward
                    e.anim_state = SpaceAnimState::Move;
                    let target_vx = (ctx.px - e.x).clamp(-95.0, 95.0) + (e.t * 7.5).sin() * 75.0;
                    e.x = (e.x + target_vx * dt).clamp(14.0, VIEW_W_F - 14.0);
                    e.y += (32.0 + ctx.wave as f32 * 2.5) * dt;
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
                            e.vx = (desired - e.x).clamp(-105.0, 105.0);
                        }
                        e.x = (e.x + e.vx * dt).clamp(20.0, VIEW_W_F - 20.0);
                        e.y = e.base_y + (e.t * 2.6).sin() * 10.0;
                        if e.fire_cd <= 0.0 {
                            e.fire_cd = (1.9 - ctx.wave as f32 * 0.08).max(0.9) + self.rng.f32() * 0.7;
                            for ox in [-5.0f32, 5.0] {
                                spawned_bolts.push(SpaceBolt {
                                    x: e.x + ox, y: e.y + 8.0,
                                    vx: ((ctx.px - e.x) * 0.3).clamp(-55.0, 55.0),
                                    vy: 175.0,
                                    w: 3.0, h: 7.0, friendly: false, pierce: false,
                                    kind: BoltKind::EnemyDart, color: 0xFFFF4FA3, life: 2.8, t: 0.0,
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
                            kind: BoltKind::EnemyDart, color: 0xFF67E8F9, life: 3.0, t: 0.0,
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
                            let dx = ctx.px - e.x;
                            let dy = ctx.py - e.y;
                            let len = dx.hypot(dy).max(1.0);
                            spawned_bolts.push(SpaceBolt {
                                x: e.x, y: e.y + 8.0,
                                vx: (dx / len) * 245.0, vy: (dy / len) * 245.0,
                                w: 4.0, h: 10.0, friendly: false, pierce: false,
                                kind: BoltKind::EnemyBeam, color: 0xFFFFB347, life: 2.2, t: 0.0,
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
        }

        for b in spawned_bolts {
            self.bolts.push(b);
        }
        for (idx, (kind, ax, ay)) in spawned_adds.into_iter().enumerate() {
            if self.enemies.len() < 26 {
                let add = make_space_enemy(kind, ax, ay, idx, self.wave, &mut self.next_id, &mut self.rng);
                self.enemies.push(add);
            }
        }
        for (sx, sy, col) in sparks_to_add {
            self.emit_burst(sx, sy, col, 8);
        }
        out.audio_events.extend(audio_to_add);
    }
}
