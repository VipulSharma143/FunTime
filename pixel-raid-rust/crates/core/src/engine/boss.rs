use crate::constants::*;
use crate::types::*;

use super::physics::{clamp, lerp};
use super::Game;

impl Game {
    pub(super) fn spawn_boss(&mut self) {
        if self.boss.is_some() {
            return;
        }
        let arena_x = self.arena_x;
        let mut b = self.make_enemy(EntityKind::Boss, arena_x + VIEW_W_F / 2.0, -60.0, GROUND_ROW);
        b.x = arena_x + VIEW_W_F - 150.0;
        b.y = -70.0;
        b.base_y = 150.0;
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

        let px = self.player.x;
        let py = self.player.y;
        let pw = self.player.w;
        let ph = self.player.h;

        b.t += dt;
        b.hit_flash = (b.hit_flash - dt).max(0.0);
        b.vulnerable = (b.vulnerable - dt).max(0.0);
        let ratio = b.hp / b.max_hp;
        let phase = if ratio > 0.66 { 1 } else if ratio > 0.33 { 2 } else { 3 };
        b.phase = phase;

        let arena_start = self.arena_x.max(0.0);
        let min_x = arena_start + 16.0;
        let max_x = self.level.width - b.w - 12.0;
        let hover_base_y = 140.0;

        if b.state == BossState::Enter {
            b.x = lerp(b.x, arena_start + VIEW_W_F / 2.0 - b.w / 2.0, 1.0 - (-dt * 2.2).exp());
            b.y = lerp(b.y, hover_base_y, 1.0 - (-dt * 2.4).exp());
            b.timer += dt;
            if b.timer > 1.9 {
                b.state = BossState::Hover;
                b.timer = 0.9;
                b.shots = 0;
            }
            self.boss = Some(b);
            return;
        }

        if b.state == BossState::Dying {
            b.timer -= dt;
            b.y += 22.0 * dt;
            if self.rng.f32() < dt * 30.0 {
                let bx = b.x + self.rng.f32() * b.w;
                let by = b.y + self.rng.f32() * b.h;
                let col = if self.rng.f32() < 0.5 { 0xFFFFE45C } else { 0xFFFF6B3A };
                self.burst(bx, by, col, 6, 200.0, ParticleShape::Sq);
            }
            if b.timer <= 0.0 {
                for i in 0..4 {
                    let bx = b.x + (i % 2) as f32 * b.w;
                    let by = b.y + (i / 2) as f32 * b.h;
                    let col = if i % 2 == 1 { 0xFFFF9A3C } else { 0xFFFFE45C };
                    self.burst(bx, by, col, 16, 300.0, ParticleShape::Shard);
                }
                self.particles.push(Particle {
                    x: b.x + b.w / 2.0,
                    y: b.y + b.h / 2.0,
                    vx: 0.0,
                    vy: 0.0,
                    life: 0.7,
                    max: 0.7,
                    size: 26,
                    color: 0xFFFFFFFF,
                    grav: 0.0,
                    shape: ParticleShape::Ring,
                });
                self.shake = 16.0;
                self.flash = 0.9;
                self.audio_events.push(AudioEvent::Explode { big: true });
                self.add_score(4000 + self.stage * 500, b.x + b.w / 2.0, b.y + 10.0);
                b.dead = true;
                b.dead_t = 0.0;
                self.bullets.retain(|q| q.friendly);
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

        b.timer -= dt;
        match b.state {
            BossState::Hover => {
                let weave = (b.t * 1.3).sin() * 56.0;
                let target_x = clamp(px + pw / 2.0 - b.w / 2.0 + weave, min_x + 6.0, max_x);
                let speed = 58.0 + phase as f32 * 24.0;
                b.x += clamp(target_x - b.x, -speed * dt, speed * dt);
                let target_y = hover_base_y + (b.t * 1.7).sin() * 6.0;
                b.y = lerp(b.y, target_y, 1.0 - (-dt * 2.2).exp());
                b.x = clamp(b.x, min_x, max_x);
                if b.timer <= 0.0 {
                    let list: &[BossState] = match phase {
                        1 => &[BossState::Fan, BossState::Slam],
                        2 => &[BossState::Fan, BossState::Slam, BossState::Spread],
                        _ => &[BossState::Spread, BossState::Fan, BossState::Slam, BossState::Rain],
                    };
                    let next = list[b.shots % list.len()];
                    b.shots += 1;
                    b.state = next;
                    b.timer = match next {
                        BossState::Slam => 0.7,
                        BossState::Rain => 1.9,
                        _ => 0.25,
                    };
                    b.vulnerable = 0.0;
                    b.burst = 0.0;
                    b.slam_x = px + pw / 2.0 - b.w / 2.0;
                }
            }
            BossState::Fan => {
                b.vulnerable = 0.0;
                let side = if b.shots % 2 == 0 { 1.0 } else { -1.0 };
                let tx = clamp(px + pw / 2.0 - b.w / 2.0 + side * 92.0, min_x + 6.0, max_x);
                b.x += clamp(tx - b.x, -150.0 * dt, 150.0 * dt);
                b.y = lerp(b.y, hover_base_y + (b.t * 2.0).sin() * 5.0, 1.0 - (-dt * 3.0).exp());
                if b.timer <= 0.0 {
                    let volleys = 2 + phase.min(2);
                    let aim = (py + ph / 2.0 - (b.y + b.h * 0.55)).atan2(px + pw / 2.0 - (b.x + b.w / 2.0));
                    let n = 3 + phase;
                    let spread = 0.2 + phase as f32 * 0.03;
                    let sp = 108.0 + (self.stage as f32 * 6.0).min(50.0);
                    for i in 0..n {
                        let a = aim + (i as f32 - (n as f32 - 1.0) / 2.0) * spread;
                        self.add_bullet(
                            b.x + b.w / 2.0 + a.cos() * 12.0,
                            b.y + b.h * 0.55 + a.sin() * 12.0,
                            a.cos() * sp,
                            a.sin() * sp,
                            7.0,
                            7.0,
                            1.0,
                            BulletKind::Boss,
                            0xFFFF9A3C,
                            0xFFFFE45C,
                            0,
                            0.0,
                            4.0,
                        );
                    }
                    self.audio_events.push(AudioEvent::EnemyShoot);
                    self.puff(b.x + b.w / 2.0, b.y + b.h * 0.55, 0xFFFFB347, 5);
                    b.burst += 1.0;
                    b.timer = (0.62 - (phase - 1) as f32 * 0.1).max(0.34);
                    if b.burst as i32 >= volleys {
                        b.state = BossState::Hover;
                        b.timer = 1.0 - (phase - 1) as f32 * 0.12;
                        b.shots += 1;
                        b.burst = 0.0;
                    }
                }
            }
            BossState::Spread => {
                b.vulnerable = 0.0;
                let side2 = if b.shots % 2 == 0 { -1.0 } else { 1.0 };
                let tx2 = clamp(px + pw / 2.0 - b.w / 2.0 + side2 * 84.0, min_x + 6.0, max_x);
                b.x += clamp(tx2 - b.x, -150.0 * dt, 150.0 * dt);
                b.y = lerp(b.y, hover_base_y - 8.0, 1.0 - (-dt * 3.0).exp());
                if b.timer <= 0.0 {
                    let n = 10 + phase * 2;
                    let sp = 82.0 + (self.stage as f32 * 4.0).min(30.0);
                    let off = b.t * 0.8;
                    for i in 0..n {
                        let a = off + (i as f32 / n as f32) * std::f32::consts::TAU;
                        self.add_bullet(
                            b.x + b.w / 2.0 + a.cos() * 16.0,
                            b.y + b.h * 0.5 + a.sin() * 16.0,
                            a.cos() * sp,
                            a.sin() * sp,
                            7.0,
                            7.0,
                            1.0,
                            BulletKind::Boss,
                            0xFFFF5D6C,
                            0xFFFFE45C,
                            0,
                            0.0,
                            4.0,
                        );
                    }
                    self.audio_events.push(AudioEvent::EnemyShoot);
                    self.particles.push(Particle {
                        x: b.x + b.w / 2.0,
                        y: b.y + b.h / 2.0,
                        vx: 0.0,
                        vy: 0.0,
                        life: 0.3,
                        max: 0.3,
                        size: 18,
                        color: 0xFFFF5D6C,
                        grav: 0.0,
                        shape: ParticleShape::Ring,
                    });
                    b.burst += 1.0;
                    b.timer = 0.62;
                    if b.burst as i32 >= 2 {
                        b.state = BossState::Hover;
                        b.timer = 1.05 - (phase - 1) as f32 * 0.12;
                        b.shots += 1;
                        b.burst = 0.0;
                    }
                }
            }
            BossState::Slam => {
                b.vulnerable = 0.0;
                if b.timer > 0.0 {
                    let tx = clamp(px + pw / 2.0 - b.w / 2.0, min_x + 10.0, max_x.min(arena_start + VIEW_W_F - b.w - 20.0));
                    b.x = lerp(b.x, tx, 1.0 - (-dt * 3.2).exp());
                    b.y = lerp(b.y, 34.0, 1.0 - (-dt * 4.0).exp());
                    b.slam_x = b.x;
                } else {
                    b.x = b.slam_x;
                    b.vy = 620.0;
                    b.y += b.vy * dt;
                    let floor = GROUND_ROW as f32 * TILE_F - b.h;
                    if b.y >= floor {
                        b.y = floor;
                        b.vy = 0.0;
                        self.shake = 13.0;
                        self.flash = self.flash.max(0.35);
                        self.audio_events.push(AudioEvent::Explode { big: true });
                        self.burst(b.x + b.w / 2.0, b.y + b.h, 0xFFFFD166, 26, 260.0, ParticleShape::Shard);
                        self.particles.push(Particle {
                            x: b.x + b.w / 2.0,
                            y: b.y + b.h - 4.0,
                            vx: 0.0,
                            vy: 0.0,
                            life: 0.4,
                            max: 0.4,
                            size: 26,
                            color: 0xFFFFD166,
                            grav: 0.0,
                            shape: ParticleShape::Ring,
                        });
                        for d in [-1.0f32, 1.0] {
                            for i in 0..3 {
                                self.add_bullet(
                                    b.x + b.w / 2.0 + d * (20.0 + i as f32 * 6.0),
                                    GROUND_ROW as f32 * TILE_F - 10.0,
                                    d * (150.0 + i as f32 * 22.0),
                                    0.0,
                                    8.0,
                                    12.0,
                                    1.0,
                                    BulletKind::Boss,
                                    0xFFFFD166,
                                    0xFFFFFFFF,
                                    0,
                                    0.0,
                                    2.3,
                                );
                            }
                        }
                        for ang in [-2.2f32, -1.9, -1.57, -1.25, -0.95] {
                            let sp = 150.0 + (phase - 1) as f32 * 18.0;
                            self.add_bullet(
                                b.x + b.w / 2.0,
                                b.y + b.h - 8.0,
                                ang.cos() * sp,
                                ang.sin() * sp,
                                7.0,
                                7.0,
                                1.0,
                                BulletKind::Boss,
                                0xFFFFD166,
                                0xFFFFE45C,
                                0,
                                0.0,
                                2.6,
                            );
                        }
                        b.state = BossState::Hover;
                        b.timer = 1.75;
                        b.vulnerable = 1.75;
                        b.shots += 1;
                    }
                }
            }
            BossState::Rain => {
                b.vulnerable = 0.0;
                let tx = clamp(
                    px + pw / 2.0 - b.w / 2.0 + (b.t * 1.7).sin() * 30.0,
                    min_x + 10.0,
                    max_x.min(arena_start + VIEW_W_F - b.w - 20.0),
                );
                b.x = lerp(b.x, tx, 1.0 - (-dt * 2.2).exp());
                b.y = lerp(b.y, 30.0, 1.0 - (-dt * 3.0).exp());
                if b.timer <= 0.0 {
                    b.state = BossState::Hover;
                    b.timer = 1.1 - (phase - 1) as f32 * 0.12;
                    b.shots += 1;
                    b.burst = 0.0;
                } else {
                    b.burst -= dt;
                    if b.burst <= 0.0 {
                        b.burst = 0.38;
                        let ox = (self.rng.f32() - 0.5) * 28.0;
                        let vx = (self.rng.f32() - 0.5) * 30.0;
                        self.add_bullet(
                            b.x + b.w / 2.0 + ox,
                            b.y + b.h - 4.0,
                            vx,
                            60.0,
                            12.0,
                            12.0,
                            1.0,
                            BulletKind::Orb,
                            0xFFFF6B3A,
                            0xFFFFE45C,
                            0,
                            420.0,
                            3.0,
                        );
                        self.audio_events.push(AudioEvent::EnemyShoot);
                    }
                }
            }
            _ => {
                b.state = BossState::Hover;
                b.timer = 1.0;
            }
        }

        self.boss = Some(b);
    }
}
