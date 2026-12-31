use crate::constants::*;
use crate::types::*;

use super::physics::{clamp, lerp};
use super::Game;

impl Game {
    pub(super) fn spawn_boss(&mut self) {
        if self.boss.is_some() {
            return;
        }
        let boss_kind = BossKind::for_stage(self.stage);
        let arena_x = self.arena_x;
        let mut b = self.make_enemy(EntityKind::Boss(boss_kind), arena_x + VIEW_W_F / 2.0, -60.0, GROUND_ROW);
        b.x = arena_x + VIEW_W_F - 150.0;
        b.y = match boss_kind {
            BossKind::GorgonMaw => GROUND_ROW as f32 * TILE_F - b.h,
            _ => -70.0,
        };
        if boss_kind == BossKind::GorgonMaw {
            b.x = arena_x + VIEW_W_F + 20.0;
        }
        b.base_y = match boss_kind {
            BossKind::GorgonMaw => GROUND_ROW as f32 * TILE_F - b.h,
            BossKind::CrimsonCommander => 136.0,
            _ => 138.0,
        };
        b.active = true;
        b.state = BossState::Enter;
        b.timer = 0.0;
        b.shots = 0;
        self.boss = Some(b);
        self.boss_intro = 2.5;
        self.audio_events.push(AudioEvent::Warning);
    }

    pub(super) fn update_boss(&mut self, dt: f32) {
        let Some(mut b) = self.boss.take() else {
            return;
        };
        if b.dead {
            self.boss = Some(b);
            return;
        }
        let EntityKind::Boss(boss_kind) = b.kind else {
            self.boss = Some(b);
            return;
        };

        let px = self.player.x;
        let py = self.player.y;
        let pw = self.player.w;
        let ph = self.player.h;
        let p_cx = px + pw * 0.5;
        let p_cy = py + ph * 0.5;

        b.t += dt;
        b.state_t += dt;
        b.hit_flash = (b.hit_flash - dt).max(0.0);
        b.vulnerable = (b.vulnerable - dt).max(0.0);
        let ratio = b.hp / b.max_hp.max(1.0);
        let phase = if ratio > 0.66 { 1 } else if ratio > 0.33 { 2 } else { 3 };
        if phase > b.phase {
            b.enraged = phase >= 2;
            self.audio_events.push(AudioEvent::BossRoar);
            self.shake = self.shake.max(6.0);
            self.burst(b.x + b.w * 0.5, b.y + b.h * 0.5, boss_kind.core_color(), 14, 180.0, ParticleShape::Shard);
        }
        b.phase = phase;

        let arena_start = self.arena_x.max(0.0);
        let min_x = arena_start + 14.0;
        let max_x = (self.level.width - b.w - 14.0).max(min_x + 20.0);
        let floor_y = GROUND_ROW as f32 * TILE_F - b.h;

        if b.state == BossState::Enter {
            let target_x = arena_start + VIEW_W_F * 0.62 - b.w * 0.5;
            b.x = lerp(b.x, target_x, 1.0 - (-dt * 2.4).exp());
            b.y = lerp(b.y, b.base_y, 1.0 - (-dt * 2.6).exp());
            b.dir = if p_cx >= b.x + b.w * 0.5 { 1 } else { -1 };
            b.timer += dt;
            if b.timer > 1.85 {
                b.state = BossState::Move;
                b.state_t = 0.0;
                b.timer = 0.9;
                b.shots = 0;
            }
            self.boss = Some(b);
            return;
        }

        if b.state == BossState::Dying {
            b.telegraph_active = false;
            b.shielded = false;
            let prof = self.difficulty.profile();
        let dt_mul = match b.state {
            BossState::Telegraph | BossState::Special if b.telegraph_active => 1.0 / prof.boss_telegraph_mul.max(0.5),
            BossState::Move => 1.0 / prof.fire_cooldown_mul.clamp(0.85, 1.35),
            _ => 1.0,
        };
        b.timer -= dt * dt_mul;
            b.y = (b.y + 18.0 * dt).min(floor_y);
            if self.rng.f32() < dt * 32.0 {
                let bx = b.x + self.rng.f32() * b.w;
                let by = b.y + self.rng.f32() * b.h;
                let col = if self.rng.f32() < 0.5 { 0xFFFFE45C } else { boss_kind.core_color() };
                self.burst(bx, by, col, 6, 210.0, ParticleShape::Sq);
            }
            if b.timer <= 0.0 {
                for i in 0..4 {
                    let bx = b.x + (i % 2) as f32 * b.w;
                    let by = b.y + (i / 2) as f32 * b.h;
                    let col = if i % 2 == 1 { boss_kind.core_color() } else { 0xFFFFE45C };
                    self.burst(bx, by, col, 16, 300.0, ParticleShape::Shard);
                }
                self.particles.push(Particle {
                    x: b.x + b.w / 2.0,
                    y: b.y + b.h / 2.0,
                    vx: 0.0,
                    vy: 0.0,
                    life: 0.7,
                    max: 0.7,
                    size: 28,
                    color: 0xFFFFFFFF,
                    grav: 0.0,
                    shape: ParticleShape::Ring,
                });
                self.shake = 16.0;
                self.flash = 0.9;
                self.audio_events.push(AudioEvent::Explode { big: true });
                self.add_score(4500 + self.stage * 600, b.x + b.w / 2.0, b.y + 10.0);
                b.dead = true;
                b.dead_t = 0.0;
                self.bullets.retain(|q| q.friendly);
                self.enemies.retain(|e| !e.hunter);
                if let Some(portal) = self.portal.as_mut() {
                    portal.active = true;
                    let pxp = portal.x + 10.0;
                    let pyp = portal.y - 16.0;
                    self.add_floater(pxp, pyp, "PORTAL OPEN", 0xFF4DE2FF);
                }
            }
            self.boss = Some(b);
            return;
        }

        let prof = self.difficulty.profile();
        let dt_mul = match b.state {
            BossState::Telegraph | BossState::Special if b.telegraph_active => 1.0 / prof.boss_telegraph_mul.max(0.5),
            BossState::Move => 1.0 / prof.fire_cooldown_mul.clamp(0.85, 1.35),
            _ => 1.0,
        };
        b.timer -= dt * dt_mul;
        match boss_kind {
            BossKind::IronColossus => self.update_boss_colossus(&mut b, dt, p_cx, p_cy, min_x, max_x, floor_y),
            BossKind::GorgonMaw => self.update_boss_gorgon(&mut b, dt, p_cx, p_cy, min_x, max_x, floor_y),
            BossKind::VoidArchitect => self.update_boss_architect(&mut b, dt, p_cx, p_cy, min_x, max_x, arena_start),
            BossKind::CrimsonCommander => self.update_boss_commander(&mut b, dt, p_cx, p_cy, min_x, max_x, floor_y),
        }

        self.boss = Some(b);
    }

    /// Boss 1: IRON COLOSSUS — Mechanical Titan (Laser sweeps, cluster shoulder missiles, rocket ground-slam)
    fn update_boss_colossus(&mut self, b: &mut Enemy, dt: f32, p_cx: f32, p_cy: f32, min_x: f32, max_x: f32, floor_y: f32) {
        let phase = b.phase;
        let hover_y = 136.0;
        let bcx = b.x + b.w * 0.5;
        let bcy = b.y + b.h * 0.5;
        b.dir = if p_cx >= bcx { 1 } else { -1 };

        match b.state {
            BossState::Move => {
                b.telegraph_active = false;
                let tx = clamp(p_cx - b.w * 0.5 + (b.t * 1.2).sin() * 68.0, min_x, max_x);
                let spd = 62.0 + phase as f32 * 20.0;
                b.x += clamp(tx - b.x, -spd * dt, spd * dt);
                b.y = lerp(b.y, hover_y + (b.t * 1.8).sin() * 6.0, 1.0 - (-dt * 2.5).exp());
                if b.timer <= 0.0 {
                    let seq = match phase {
                        1 => [BossState::Telegraph, BossState::AttackB],
                        2 => [BossState::Telegraph, BossState::AttackB],
                        _ => [BossState::Telegraph, BossState::Special],
                    };
                    let next = seq[b.shots % seq.len()];
                    b.shots += 1;
                    b.state = next;
                    b.state_t = 0.0;
                    b.burst = 0.0;
                    b.timer = match next {
                        BossState::Telegraph => 0.65,
                        BossState::AttackB => 0.2,
                        BossState::Special => 0.72,
                        _ => 0.5,
                    };
                    b.slam_x = clamp(p_cx - b.w * 0.5, min_x + 8.0, max_x - 8.0);
                    if next == BossState::Telegraph {
                        self.audio_events.push(AudioEvent::Charge);
                    }
                }
            }
            BossState::Telegraph => {
                // Locks thin red laser aim telegraph across arena before sweeping beam bolts
                b.telegraph_active = true;
                b.telegraph_x = p_cx;
                b.telegraph_y = p_cy;
                b.y = lerp(b.y, hover_y, 1.0 - (-dt * 4.0).exp());
                if b.timer <= 0.0 {
                    b.telegraph_active = false;
                    b.state = BossState::AttackA;
                    b.state_t = 0.0;
                    b.timer = 0.05;
                    b.burst = 0.0;
                    self.audio_events.push(AudioEvent::BeamFire);
                }
            }
            BossState::AttackA => {
                // Sweeping dual-cannon plasma laser fan
                if b.timer <= 0.0 {
                    let aim = (p_cy - bcy).atan2(p_cx - bcx);
                    let n = 3 + phase;
                    let spread = 0.18 + phase as f32 * 0.025;
                    let sp = 148.0 + self.stage as f32 * 4.0;
                    for i in 0..n {
                        let a = aim + (i as f32 - (n as f32 - 1.0) * 0.5) * spread;
                        self.add_bullet(
                            bcx + a.cos() * 14.0, bcy + a.sin() * 14.0,
                            a.cos() * sp, a.sin() * sp,
                            8.0, 5.0, 1.0, BulletKind::Beam, 0xFF4DE2FF, 0xFFFFFFFF, 0, 0.0, 3.2,
                        );
                    }
                    self.audio_events.push(AudioEvent::EnemyShoot);
                    b.burst += 1.0;
                    b.timer = (0.48 - (phase - 1) as f32 * 0.08).max(0.28);
                    if b.burst as i32 >= 2 + (phase / 2) {
                        // Next pattern: either Slam or Move
                        if phase >= 2 && b.shots % 2 == 1 {
                            b.state = BossState::Special;
                            b.timer = 0.68;
                            b.slam_x = clamp(p_cx - b.w * 0.5, min_x + 8.0, max_x - 8.0);
                        } else {
                            b.state = BossState::Recover;
                            b.timer = 1.05;
                            b.vulnerable = 1.05;
                        }
                        b.burst = 0.0;
                    }
                }
            }
            BossState::AttackB => {
                // Shoulder missile pod volley: fires arcing missiles across the arena
                let side = if b.shots % 2 == 0 { 1.0 } else { -1.0 };
                let tx = clamp(p_cx - b.w * 0.5 + side * 95.0, min_x, max_x);
                b.x += clamp(tx - b.x, -140.0 * dt, 140.0 * dt);
                if b.timer <= 0.0 {
                    for pod_x in [-18.0f32, 18.0] {
                        let vx = (p_cx - (bcx + pod_x)) * 0.85 + (self.rng.f32() - 0.5) * 45.0;
                        self.add_bullet(
                            bcx + pod_x, b.y + 8.0,
                            clamp(vx, -160.0, 160.0), -170.0,
                            7.0, 7.0, 1.0, BulletKind::Missile, 0xFFFF9A3C, 0xFFFFE45C, 0, 340.0, 3.0,
                        );
                    }
                    self.audio_events.push(AudioEvent::EnemyShoot);
                    self.puff(bcx, b.y + 8.0, 0xFFFF9A3C, 4);
                    b.burst += 1.0;
                    b.timer = 0.45;
                    if b.burst as i32 >= 2 + (phase / 2) {
                        b.state = BossState::Special;
                        b.timer = 0.65;
                        b.slam_x = clamp(p_cx - b.w * 0.5, min_x + 8.0, max_x - 8.0);
                        b.burst = 0.0;
                    }
                }
            }
            BossState::Special => {
                // Rocket Slam: rises above target marker, drops fast, emits ground shockwaves!
                b.telegraph_active = true;
                b.telegraph_x = b.slam_x + b.w * 0.5;
                b.telegraph_y = GROUND_ROW as f32 * TILE_F;
                if b.timer > 0.0 {
                    let tx = clamp(p_cx - b.w * 0.5, min_x + 8.0, max_x - 8.0);
                    b.x = lerp(b.x, tx, 1.0 - (-dt * 3.8).exp());
                    b.y = lerp(b.y, 34.0, 1.0 - (-dt * 4.2).exp());
                    b.slam_x = b.x;
                } else {
                    b.x = b.slam_x;
                    b.vy = 640.0;
                    b.y += b.vy * dt;
                    if b.y >= floor_y {
                        b.y = floor_y;
                        b.vy = 0.0;
                        b.telegraph_active = false;
                        self.shake = 13.0;
                        self.flash = self.flash.max(0.32);
                        self.audio_events.push(AudioEvent::Explode { big: true });
                        self.burst(b.x + b.w * 0.5, b.y + b.h, 0xFF4DE2FF, 20, 250.0, ParticleShape::Shard);
                        for d in [-1.0f32, 1.0] {
                            self.add_bullet(
                                b.x + b.w * 0.5 + d * 18.0, GROUND_ROW as f32 * TILE_F - 8.0,
                                d * 175.0, 0.0, 10.0, 12.0, 1.0, BulletKind::Shockwave,
                                0xFFFFD166, 0xFFFFFFFF, 0, 0.0, 2.3,
                            );
                        }
                        b.state = BossState::Recover;
                        b.timer = 1.45;
                        b.vulnerable = 1.45;
                    }
                }
            }
            BossState::Recover => {
                // Overheated reactor cooling window — takes 1.35x damage!
                b.telegraph_active = false;
                b.y = lerp(b.y, hover_y + 8.0, 1.0 - (-dt * 3.0).exp());
                if b.timer <= 0.0 {
                    b.state = BossState::Move;
                    b.timer = 0.8;
                }
            }
            _ => b.state = BossState::Move,
        }
    }

    /// Boss 2: GORGON MAW — Mutated Bio-Monster (Floor stampede charge, acid mortars, Skitter summons)
    fn update_boss_gorgon(&mut self, b: &mut Enemy, dt: f32, p_cx: f32, _p_cy: f32, min_x: f32, max_x: f32, floor_y: f32) {
        let phase = b.phase;
        let bcx = b.x + b.w * 0.5;

        match b.state {
            BossState::Move => {
                b.telegraph_active = false;
                b.dir = if p_cx >= bcx { 1 } else { -1 };
                let speed = 54.0 + phase as f32 * 16.0;
                b.x = clamp(b.x + b.dir as f32 * speed * dt, min_x, max_x);
                b.y = floor_y - ((b.t * 4.0).sin().abs() * 4.0);
                if b.timer <= 0.0 {
                    let seq = [BossState::Telegraph, BossState::AttackB, BossState::Special];
                    let next = seq[b.shots % seq.len()];
                    b.shots += 1;
                    b.state = next;
                    b.state_t = 0.0;
                    b.burst = 0.0;
                    b.timer = match next {
                        BossState::Telegraph => 0.65,
                        BossState::AttackB => 0.18,
                        BossState::Special => 0.5,
                        _ => 0.5,
                    };
                    if next == BossState::Telegraph {
                        self.audio_events.push(AudioEvent::BossRoar);
                    }
                }
            }
            BossState::Telegraph => {
                // Crouches & illuminates floor lane before high-speed stampede charge across arena!
                b.y = floor_y;
                b.dir = if p_cx >= bcx { 1 } else { -1 };
                b.telegraph_active = true;
                b.telegraph_x = if b.dir > 0 { max_x + b.w * 0.5 } else { min_x + b.w * 0.5 };
                b.telegraph_y = floor_y + b.h * 0.65;
                if b.timer <= 0.0 {
                    b.telegraph_active = false;
                    b.state = BossState::AttackA;
                    b.state_t = 0.0;
                    b.timer = 1.05;
                    b.vx = b.dir as f32 * (245.0 + phase as f32 * 25.0);
                    self.audio_events.push(AudioEvent::Dash);
                    self.shake = self.shake.max(5.0);
                }
            }
            BossState::AttackA => {
                // Stampede charge across arena floor — jump to catwalks to dodge!
                b.x += b.vx * dt;
                b.y = floor_y - ((b.t * 14.0).sin().abs() * 3.0);
                if self.rng.f32() < dt * 20.0 {
                    self.puff(bcx, floor_y + b.h, 0xFF84CC16, 2);
                }
                if b.x <= min_x || b.x >= max_x || b.timer <= 0.0 {
                    b.x = clamp(b.x, min_x, max_x);
                    b.vx = 0.0;
                    self.shake = self.shake.max(8.0);
                    self.burst(bcx, floor_y + b.h * 0.5, 0xFF84CC16, 10, 180.0, ParticleShape::Shard);
                    b.state = BossState::Recover;
                    b.timer = 1.2;
                    b.vulnerable = 1.2;
                }
            }
            BossState::AttackB => {
                // Acid Mortar Rain: lobs heavy parabolic toxic orbs high into the air!
                b.y = floor_y;
                if b.timer <= 0.0 {
                    let count = 3 + phase;
                    for i in 0..count {
                        let frac = if count > 1 { i as f32 / (count - 1) as f32 - 0.5 } else { 0.0 };
                        let vx = (p_cx - bcx) * 0.75 + frac * 170.0;
                        self.add_bullet(
                            bcx, b.y + 8.0,
                            clamp(vx, -195.0, 195.0), -285.0 - (i % 2) as f32 * 40.0,
                            9.0, 9.0, 1.0, BulletKind::Acid, 0xFF84CC16, 0xFFBEF264, 0, 440.0, 3.2,
                        );
                    }
                    self.audio_events.push(AudioEvent::EnemyShoot);
                    b.burst += 1.0;
                    b.timer = 0.65;
                    if b.burst as i32 >= 2 {
                        b.state = BossState::Recover;
                        b.timer = 1.0;
                        b.vulnerable = 1.0;
                    }
                }
            }
            BossState::Special => {
                // Tentacle Lash + Summon Skitter mites!
                b.y = lerp(b.y, floor_y - 36.0, 1.0 - (-dt * 4.5).exp());
                if b.timer <= 0.0 {
                    b.y = floor_y;
                    self.shake = 9.0;
                    self.audio_events.push(AudioEvent::Explode { big: false });
                    let alive_adds = self.enemies.iter().filter(|e| !e.dead && e.kind == EntityKind::Enemy(EnemyKind::Skitter)).count();
                    if alive_adds < 2 {
                        self.add_hunter(EnemyKind::Skitter, clamp(bcx - 36.0, min_x, max_x), Some(b.y));
                        if phase >= 2 {
                            self.add_hunter(EnemyKind::Skitter, clamp(bcx + 36.0, min_x, max_x), Some(b.y));
                        }
                    }
                    for ang in [-2.4f32, -2.0, -1.57, -1.14, -0.74] {
                        self.add_bullet(
                            bcx, b.y + 18.0,
                            ang.cos() * 130.0, ang.sin() * 130.0,
                            7.0, 7.0, 1.0, BulletKind::Acid, 0xFFF43F5E, 0xFFBEF264, 0, 160.0, 2.8,
                        );
                    }
                    b.state = BossState::Recover;
                    b.timer = 1.2;
                    b.vulnerable = 1.2;
                }
            }
            BossState::Recover => {
                b.y = floor_y;
                if b.timer <= 0.0 {
                    b.state = BossState::Move;
                    b.timer = 0.85;
                }
            }
            _ => b.state = BossState::Move,
        }
    }

    /// Boss 3: VOID ARCHITECT — Alien Entity (Phase teleportation, psychic shield cycles, mandala spirals & plasma lanes)
    fn update_boss_architect(&mut self, b: &mut Enemy, dt: f32, p_cx: f32, p_cy: f32, min_x: f32, max_x: f32, arena_start: f32) {
        let phase = b.phase;
        let bcx = b.x + b.w * 0.5;
        let bcy = b.y + b.h * 0.5;
        b.dir = if p_cx >= bcx { 1 } else { -1 };

        match b.state {
            BossState::Move => {
                b.telegraph_active = false;
                b.shielded = false;
                let tx = arena_start + VIEW_W_F * 0.5 - b.w * 0.5 + (b.t * 1.4).sin() * 115.0;
                let ty = 92.0 + (b.t * 2.3).cos() * 34.0;
                b.x = lerp(b.x, clamp(tx, min_x, max_x), 1.0 - (-dt * 2.6).exp());
                b.y = lerp(b.y, ty, 1.0 - (-dt * 2.6).exp());
                if b.timer <= 0.0 {
                    let seq = [BossState::Special, BossState::AttackA, BossState::Telegraph];
                    let next = seq[b.shots % seq.len()];
                    b.shots += 1;
                    b.state = next;
                    b.state_t = 0.0;
                    b.burst = 0.0;
                    b.timer = match next {
                        BossState::Special => 0.35,
                        BossState::Telegraph => 0.72,
                        _ => 0.15,
                    };
                    b.slam_x = p_cx;
                    if next == BossState::Telegraph {
                        self.audio_events.push(AudioEvent::Charge);
                    }
                }
            }
            BossState::Special => {
                // Phase Teleport + brief Psychic Crystal Shield!
                if b.timer <= 0.0 {
                    self.particles.push(Particle {
                        x: bcx, y: bcy, vx: 0.0, vy: 0.0, life: 0.35, max: 0.35,
                        size: 20, color: 0xFFC084FC, grav: 0.0, shape: ParticleShape::Ring,
                    });
                    let target_x = if bcx > arena_start + VIEW_W_F * 0.5 {
                        min_x + 28.0
                    } else {
                        max_x - 28.0
                    };
                    b.x = clamp(target_x, min_x, max_x);
                    b.y = 74.0 + (self.rng.f32() * 62.0);
                    b.shielded = phase >= 2;
                    self.audio_events.push(AudioEvent::Dash);
                    self.particles.push(Particle {
                        x: b.x + b.w * 0.5, y: b.y + b.h * 0.5, vx: 0.0, vy: 0.0, life: 0.35, max: 0.35,
                        size: 20, color: 0xFF4DE2FF, grav: 0.0, shape: ParticleShape::Ring,
                    });
                    b.state = BossState::AttackA;
                    b.timer = 0.25;
                    b.burst = 0.0;
                }
            }
            BossState::AttackA => {
                // Rotating eldritch mandala spiral burst
                b.y += (b.t * 3.0).sin() * 14.0 * dt;
                if b.timer <= 0.0 {
                    b.shielded = false;
                    let n = 8 + phase * 2;
                    let off = b.t * 1.1;
                    let sp = 95.0 + phase as f32 * 10.0;
                    for i in 0..n {
                        let a = off + (i as f32 / n as f32) * std::f32::consts::TAU;
                        self.add_bullet(
                            bcx + a.cos() * 16.0, bcy + a.sin() * 16.0,
                            a.cos() * sp, a.sin() * sp,
                            7.0, 7.0, 1.0, BulletKind::Boss, 0xFFC084FC, 0xFF4DE2FF, 0, 0.0, 3.8,
                        );
                    }
                    self.audio_events.push(AudioEvent::EnemyShoot);
                    b.burst += 1.0;
                    b.timer = 0.58;
                    if b.burst as i32 >= 2 {
                        b.state = BossState::Recover;
                        b.timer = 1.15;
                        b.vulnerable = 1.15;
                    }
                }
            }
            BossState::Telegraph => {
                // Telegraphs 3 vertical plasma strike columns targeting player zone
                b.telegraph_active = true;
                b.telegraph_x = b.slam_x;
                b.telegraph_y = 0.0;
                if b.timer <= 0.0 {
                    b.telegraph_active = false;
                    b.state = BossState::AttackB;
                    b.timer = 0.2;
                    self.audio_events.push(AudioEvent::BeamFire);
                    for offset in [-76.0f32, 0.0, 76.0] {
                        let lx = clamp(b.slam_x + offset, arena_start + 20.0, arena_start + VIEW_W_F - 20.0);
                        self.add_bullet(
                            lx, 8.0, 0.0, 260.0,
                            10.0, 20.0, 1.0, BulletKind::Beam, 0xFF22D3EE, 0xFFFFFFFF, 0, 0.0, 1.6,
                        );
                        self.puff(lx, 18.0, 0xFFC084FC, 4);
                    }
                    // Also fire 1 aimed eye orb
                    let aim = (p_cy - bcy).atan2(p_cx - bcx);
                    self.add_bullet(
                        bcx, bcy, aim.cos() * 145.0, aim.sin() * 145.0,
                        8.0, 8.0, 1.0, BulletKind::Boss, 0xFFFF4FA3, 0xFFFFFFFF, 0, 0.0, 3.0,
                    );
                }
            }
            BossState::AttackB => {
                if b.timer <= 0.0 {
                    b.state = BossState::Recover;
                    b.timer = 1.25;
                    b.vulnerable = 1.25;
                }
            }
            BossState::Recover => {
                b.shielded = false;
                b.y = lerp(b.y, 132.0, 1.0 - (-dt * 3.0).exp());
                if b.timer <= 0.0 {
                    b.state = BossState::Move;
                    b.timer = 0.85;
                }
            }
            _ => b.state = BossState::Move,
        }
    }

    /// Boss 4: CRIMSON COMMANDER — Apex Humanoid Exosuit (Platform-hopping, dash-slash with afterimages, bouncing chakrams)
    fn update_boss_commander(&mut self, b: &mut Enemy, dt: f32, p_cx: f32, p_cy: f32, min_x: f32, max_x: f32, floor_y: f32) {
        let phase = b.phase;
        let bcx = b.x + b.w * 0.5;
        let bcy = b.y + b.h * 0.5;

        match b.state {
            BossState::Move => {
                b.telegraph_active = false;
                b.dir = if p_cx >= bcx { 1 } else { -1 };
                let tx = clamp(p_cx - b.w * 0.5 + if (b.shots % 2) == 0 { 110.0 } else { -110.0 }, min_x, max_x);
                let ty = if p_cy < 150.0 { 76.0 } else { 132.0 } + (b.t * 3.2).sin() * 14.0;
                b.x = lerp(b.x, tx, 1.0 - (-dt * 4.0).exp());
                b.y = lerp(b.y, ty, 1.0 - (-dt * 4.0).exp());
                if b.timer <= 0.0 {
                    let seq = [BossState::Telegraph, BossState::AttackB, BossState::Special];
                    let next = seq[b.shots % seq.len()];
                    b.shots += 1;
                    b.state = next;
                    b.state_t = 0.0;
                    b.burst = 0.0;
                    b.timer = match next {
                        BossState::Telegraph => 0.48,
                        BossState::AttackB => 0.15,
                        BossState::Special => 0.25,
                        _ => 0.4,
                    };
                    b.slam_x = clamp(p_cx - b.w * 0.5, min_x, max_x);
                    b.slam_y = clamp(p_cy - b.h * 0.5, 42.0, floor_y);
                    if next == BossState::Telegraph {
                        self.audio_events.push(AudioEvent::Charge);
                    }
                }
            }
            BossState::Telegraph => {
                // Locks high-speed dash-slash vector line before zooming across arena!
                b.dir = if p_cx >= bcx { 1 } else { -1 };
                b.telegraph_active = true;
                b.telegraph_x = b.slam_x + b.w * 0.5;
                b.telegraph_y = b.slam_y + b.h * 0.5;
                if b.timer <= 0.0 {
                    b.telegraph_active = false;
                    b.state = BossState::AttackA;
                    b.state_t = 0.0;
                    b.timer = 0.45;
                    let dx = b.slam_x - b.x;
                    let dy = b.slam_y - b.y;
                    let len = dx.hypot(dy).max(1.0);
                    let dash_spd = 310.0 + phase as f32 * 30.0;
                    b.vx = (dx / len) * dash_spd;
                    b.vy = (dy / len) * dash_spd;
                    self.audio_events.push(AudioEvent::Dash);
                }
            }
            BossState::AttackA => {
                // High-speed jet-dash slash leaving spark trails
                b.x = clamp(b.x + b.vx * dt, min_x, max_x);
                b.y = clamp(b.y + b.vy * dt, 36.0, floor_y);
                if self.rng.f32() < dt * 36.0 {
                    self.puff(bcx, bcy, 0xFFFF4FA3, 2);
                }
                if b.timer <= 0.0 {
                    b.vx = 0.0;
                    b.vy = 0.0;
                    // Fires 3-way energy wave at end of slash
                    let aim = (p_cy - bcy).atan2(p_cx - bcx);
                    for off in [-0.25f32, 0.0, 0.25] {
                        let a = aim + off;
                        self.add_bullet(
                            bcx, bcy, a.cos() * 155.0, a.sin() * 155.0,
                            7.0, 7.0, 1.0, BulletKind::Beam, 0xFFFF4FA3, 0xFFFFFFFF, 0, 0.0, 2.5,
                        );
                    }
                    b.state = BossState::Recover;
                    b.timer = 0.95;
                    b.vulnerable = 0.95;
                }
            }
            BossState::AttackB => {
                // Throws bouncing plasma chakrams!
                b.dir = if p_cx >= bcx { 1 } else { -1 };
                if b.timer <= 0.0 {
                    let count = 1 + (phase / 2);
                    for i in 0..count {
                        let sign = if i % 2 == 0 { 1.0 } else { -1.0 };
                        let vx = b.dir as f32 * 145.0 * sign;
                        self.add_bullet(
                            bcx, bcy, vx, -140.0,
                            8.0, 8.0, 1.0, BulletKind::Chakram, 0xFF4DE2FF, 0xFFFFFFFF, 0, 320.0, 3.6,
                        );
                    }
                    self.audio_events.push(AudioEvent::EnemyShoot);
                    b.burst += 1.0;
                    b.timer = 0.45;
                    if b.burst as i32 >= 2 {
                        b.state = BossState::Recover;
                        b.timer = 1.0;
                        b.vulnerable = 1.0;
                    }
                }
            }
            BossState::Special => {
                // Jetpack hover high + aimed fan salvo
                b.y = lerp(b.y, 52.0, 1.0 - (-dt * 4.0).exp());
                if b.timer <= 0.0 {
                    let n = 5 + phase;
                    let aim = (p_cy - bcy).atan2(p_cx - bcx);
                    for i in 0..n {
                        let a = aim + (i as f32 - (n as f32 - 1.0) * 0.5) * 0.22;
                        self.add_bullet(
                            bcx, bcy, a.cos() * 140.0, a.sin() * 140.0,
                            6.0, 6.0, 1.0, BulletKind::Boss, 0xFFFFE45C, 0xFFFF4FA3, 0, 0.0, 3.0,
                        );
                    }
                    self.audio_events.push(AudioEvent::EnemyShoot);
                    b.burst += 1.0;
                    b.timer = 0.42;
                    if b.burst as i32 >= 2 {
                        b.state = BossState::Recover;
                        b.timer = 1.1;
                        b.vulnerable = 1.1;
                    }
                }
            }
            BossState::Recover => {
                b.y = lerp(b.y, floor_y - 16.0, 1.0 - (-dt * 3.0).exp());
                if b.timer <= 0.0 {
                    b.state = BossState::Move;
                    b.timer = 0.65;
                }
            }
            _ => b.state = BossState::Move,
        }
    }
}
