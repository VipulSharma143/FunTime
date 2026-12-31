use crate::config::*;
use crate::types::*;
use funtime_common::AudioEvent;
use funtime_utilities::{VIEW_H_F, VIEW_W_F};

use super::enemies::make_space_enemy;
use super::game::AstroViperCartridge;

impl AstroViperCartridge {
    pub(super) fn update_boss(&mut self, dt: f32, out: &mut funtime_common::StepOutcome) {
        let Some(mut b) = self.boss.take() else {
            return;
        };
        if b.dead {
            self.boss = Some(b);
            return;
        }

        b.t += dt;
        b.hit_flash = (b.hit_flash - dt).max(0.0);
        b.vulnerable = (b.vulnerable - dt).max(0.0);
        let ratio = b.hp as f32 / b.max_hp.max(1) as f32;
        let new_phase = if ratio > 0.66 { 1 } else if ratio > 0.33 { 2 } else { 3 };
        if new_phase > b.phase {
            b.phase = new_phase;
            out.audio_events.push(AudioEvent::BossRoar);
            self.shake = self.shake.max(6.0);
            self.emit_burst(b.x + b.w * 0.5, b.y + b.h * 0.5, b.kind.color(), 18);
        }

        if b.state == SpaceBossState::Enter {
            b.y += (54.0 - b.y) * (1.0 - (-dt * 3.0).exp());
            b.timer += dt;
            if b.timer >= 1.5 {
                b.state = SpaceBossState::Move;
                b.timer = 0.8;
            }
            self.boss = Some(b);
            return;
        }

        if b.state == SpaceBossState::Dying {
            b.telegraph_active = false;
            b.shielded = false;
            b.timer -= dt;
            if self.rng.f32() < dt * 28.0 {
                let sx = b.x + self.rng.f32() * b.w;
                let sy = b.y + self.rng.f32() * b.h;
                self.emit_burst(sx, sy, b.kind.color(), 6);
            }
            if b.timer <= 0.0 {
                b.dead = true;
                self.score += 2500 + self.wave * 350;
                if self.score > self.hi {
                    self.hi = self.score;
                }
                self.shake = 14.0;
                self.emit_burst(b.x + b.w * 0.5, b.y + b.h * 0.5, 0xFFFFE45C, 34);
                self.add_floater(b.x + b.w * 0.5, b.y + b.h * 0.5, "BOSS DESTROYED!", 0xFFFFE45C);
                self.spawn_pickup(b.x + b.w * 0.5, b.y + b.h * 0.5, Some(SpacePickupKind::Overdrive));
                self.bolts.retain(|q| q.friendly);
                self.enemies.clear();
                out.audio_events.push(AudioEvent::Explode { big: true });
            }
            self.boss = Some(b);
            return;
        }

        let prof = self.difficulty.profile();
        let dt_mul = match b.state {
            SpaceBossState::Telegraph => 1.0 / prof.boss_telegraph_mul.max(0.5),
            SpaceBossState::Move => 1.0 / prof.fire_cooldown_mul.clamp(0.85, 1.35),
            _ => 1.0,
        };
        b.timer -= dt * dt_mul;
        let bcx = b.x + b.w * 0.5;
        let bcy = b.y + b.h * 0.5;
        let bolts_before = self.bolts.len();

        match b.kind {
            SpaceBossKind::Dreadnought => self.tick_dreadnought(&mut b, dt, bcx, bcy, out),
            SpaceBossKind::LeviathanHydra => self.tick_leviathan(&mut b, dt, bcx, bcy, out),
            SpaceBossKind::AstralOvermind => self.tick_overmind(&mut b, dt, bcx, bcy, out),
            SpaceBossKind::ValkyriePrime => self.tick_valkyrie(&mut b, dt, bcx, bcy, out),
        }

        let bolt_spd = prof.projectile_speed_mul.clamp(0.82, 1.12);
        for new_b in &mut self.bolts[bolts_before..] {
            if !new_b.friendly {
                new_b.vx *= bolt_spd;
                new_b.vy *= bolt_spd;
            }
        }

        self.boss = Some(b);
    }

    fn tick_dreadnought(&mut self, b: &mut SpaceBoss, dt: f32, bcx: f32, bcy: f32, out: &mut funtime_common::StepOutcome) {
        match b.state {
            SpaceBossState::Move => {
                b.telegraph_active = false;
                b.shielded = b.phase >= 2 && ((b.t as i32) % 4 == 0);
                let tx = (VIEW_W_F * 0.5 - b.w * 0.5) + (b.t * 1.1).sin() * 140.0;
                b.x += (tx - b.x).clamp(-90.0 * dt, 90.0 * dt);
                b.y = 48.0 + (b.t * 1.6).sin() * 6.0;
                if b.timer <= 0.0 {
                    let next = [SpaceBossState::Telegraph, SpaceBossState::AttackB, SpaceBossState::Special][b.shots % 3];
                    b.shots += 1;
                    b.state = next;
                    b.burst = 0.0;
                    b.timer = match next {
                        SpaceBossState::Telegraph => 0.7,
                        SpaceBossState::AttackB => 0.15,
                        _ => 0.4,
                    };
                    b.target_x = self.px;
                    if next == SpaceBossState::Telegraph {
                        out.audio_events.push(AudioEvent::Charge);
                    }
                }
            }
            SpaceBossState::Telegraph => {
                b.shielded = false;
                b.telegraph_active = true;
                b.telegraph_x = bcx;
                b.telegraph_y = VIEW_H_F - 10.0;
                if b.timer <= 0.0 {
                    b.telegraph_active = false;
                    b.state = SpaceBossState::AttackA;
                    b.timer = 0.05;
                    b.burst = 0.0;
                    out.audio_events.push(AudioEvent::BeamFire);
                }
            }
            SpaceBossState::AttackA => {
                // Heavy central railgun burst + side laser darts
                if b.timer <= 0.0 {
                    for vx in [-55.0f32, 0.0, 55.0] {
                        self.bolts.push(SpaceBolt {
                            x: bcx, y: b.y + b.h, vx, vy: 220.0,
                            w: 5.0, h: 12.0, friendly: false, pierce: false,
                            kind: BoltKind::EnemyBeam, color: 0xFF4DE2FF, life: 2.2, t: 0.0, grazed: false,
                        });
                    }
                    b.burst += 1.0;
                    b.timer = 0.28;
                    if b.burst as i32 >= 2 + b.phase {
                        b.state = SpaceBossState::Recover;
                        b.timer = 1.0;
                        b.vulnerable = 1.0;
                    }
                }
            }
            SpaceBossState::AttackB => {
                // Twin wing turret fans
                if b.timer <= 0.0 {
                    for wing_x in [b.x + 8.0, b.x + b.w - 8.0] {
                        for vx in [-35.0f32, 0.0, 35.0] {
                            self.bolts.push(SpaceBolt {
                                x: wing_x, y: b.y + b.h - 4.0, vx, vy: 155.0 + b.phase as f32 * 10.0,
                                w: 4.0, h: 7.0, friendly: false, pierce: false,
                                kind: BoltKind::EnemyDart, color: 0xFFFF9A3C, life: 3.0, t: 0.0, grazed: false,
                            });
                        }
                    }
                    out.audio_events.push(AudioEvent::EnemyShoot);
                    b.burst += 1.0;
                    b.timer = 0.55;
                    if b.burst as i32 >= 2 {
                        b.state = SpaceBossState::Recover;
                        b.timer = 0.9;
                        b.vulnerable = 0.9;
                    }
                }
            }
            SpaceBossState::Special => {
                if self.enemies.len() < 2 {
                    let prof = self.difficulty.profile();
                    let e = make_space_enemy(SpaceEnemyKind::AegisDrone, bcx, b.y + b.h + 12.0, b.shots, self.wave, &prof, &mut self.next_id, &mut self.rng);
                    self.enemies.push(e);
                    self.emit_burst(bcx, bcy, 0xFF4DE2FF, 10);
                }
                b.state = SpaceBossState::Recover;
                b.timer = 0.9;
                b.vulnerable = 0.9;
            }
            SpaceBossState::Recover => {
                b.shielded = false;
                if b.timer <= 0.0 {
                    b.state = SpaceBossState::Move;
                    b.timer = 0.85;
                }
            }
            _ => b.state = SpaceBossState::Move,
        }
    }

    fn tick_leviathan(&mut self, b: &mut SpaceBoss, dt: f32, bcx: f32, _bcy: f32, out: &mut funtime_common::StepOutcome) {
        match b.state {
            SpaceBossState::Move => {
                b.telegraph_active = false;
                let tx = (self.px - b.w * 0.5 + (b.t * 1.4).sin() * 80.0).clamp(18.0, VIEW_W_F - b.w - 18.0);
                b.x += (tx - b.x).clamp(-85.0 * dt, 85.0 * dt);
                b.y += (52.0 - b.y) * (1.0 - (-dt * 4.0).exp());
                if b.timer <= 0.0 {
                    let next = [SpaceBossState::Telegraph, SpaceBossState::AttackB, SpaceBossState::Special][b.shots % 3];
                    b.shots += 1;
                    b.state = next;
                    b.burst = 0.0;
                    b.timer = match next {
                        SpaceBossState::Telegraph => 0.65,
                        SpaceBossState::AttackB => 0.2,
                        _ => 0.4,
                    };
                    if next == SpaceBossState::Telegraph {
                        out.audio_events.push(AudioEvent::BossRoar);
                    }
                }
            }
            SpaceBossState::Telegraph => {
                // Red vertical lunge lane warning before monster dive!
                b.telegraph_active = true;
                b.telegraph_x = bcx;
                b.telegraph_y = VIEW_H_F - 24.0;
                if b.timer <= 0.0 {
                    b.telegraph_active = false;
                    b.state = SpaceBossState::AttackA;
                    b.timer = 0.85;
                    b.vy = 225.0;
                    out.audio_events.push(AudioEvent::Dash);
                }
            }
            SpaceBossState::AttackA => {
                b.y += b.vy * dt;
                if b.y > VIEW_H_F - 90.0 || b.timer <= 0.0 {
                    // Snap jaws & retreat back up firing 5-way acid burst!
                    for vx in [-110.0f32, -55.0, 0.0, 55.0, 110.0] {
                        self.bolts.push(SpaceBolt {
                            x: bcx, y: b.y + b.h, vx, vy: 145.0,
                            w: 5.0, h: 5.0, friendly: false, pierce: false,
                            kind: BoltKind::EnemyAcid, color: 0xFF84CC16, life: 2.8, t: 0.0, grazed: false,
                        });
                    }
                    out.audio_events.push(AudioEvent::EnemyShoot);
                    b.state = SpaceBossState::Recover;
                    b.timer = 1.2;
                    b.vulnerable = 1.2;
                }
            }
            SpaceBossState::AttackB => {
                if b.timer <= 0.0 {
                    for i in 0..(5 + b.phase) {
                        let a = 0.45 + (i as f32 / (4 + b.phase) as f32) * (std::f32::consts::PI - 0.9);
                        self.bolts.push(SpaceBolt {
                            x: bcx, y: b.y + b.h - 6.0,
                            vx: a.cos() * 140.0, vy: a.sin() * 140.0,
                            w: 4.0, h: 5.0, friendly: false, pierce: false,
                            kind: BoltKind::EnemyAcid, color: 0xFFF43F5E, life: 3.0, t: 0.0, grazed: false,
                        });
                    }
                    out.audio_events.push(AudioEvent::EnemyShoot);
                    b.burst += 1.0;
                    b.timer = 0.6;
                    if b.burst as i32 >= 2 {
                        b.state = SpaceBossState::Recover;
                        b.timer = 0.95;
                        b.vulnerable = 0.95;
                    }
                }
            }
            SpaceBossState::Special => {
                if self.enemies.len() < 2 {
                    let prof = self.difficulty.profile();
                    let e = make_space_enemy(SpaceEnemyKind::StarLeech, bcx, b.y + b.h + 10.0, b.shots, self.wave, &prof, &mut self.next_id, &mut self.rng);
                    self.enemies.push(e);
                }
                b.state = SpaceBossState::Recover;
                b.timer = 0.9;
                b.vulnerable = 0.9;
            }
            SpaceBossState::Recover => {
                b.y += (52.0 - b.y) * (1.0 - (-dt * 4.5).exp());
                if b.timer <= 0.0 {
                    b.state = SpaceBossState::Move;
                    b.timer = 0.85;
                }
            }
            _ => b.state = SpaceBossState::Move,
        }
    }

    fn tick_overmind(&mut self, b: &mut SpaceBoss, dt: f32, bcx: f32, bcy: f32, out: &mut funtime_common::StepOutcome) {
        match b.state {
            SpaceBossState::Move => {
                b.telegraph_active = false;
                b.shielded = false;
                let tx = (VIEW_W_F * 0.5 - b.w * 0.5) + (b.t * 1.5).cos() * 145.0;
                let ty = 52.0 + (b.t * 2.2).sin() * 16.0;
                b.x += (tx - b.x).clamp(-110.0 * dt, 110.0 * dt);
                b.y += (ty - b.y).clamp(-60.0 * dt, 60.0 * dt);
                if b.timer <= 0.0 {
                    let next = [SpaceBossState::Special, SpaceBossState::AttackA, SpaceBossState::Telegraph][b.shots % 3];
                    b.shots += 1;
                    b.state = next;
                    b.burst = 0.0;
                    b.timer = match next {
                        SpaceBossState::Special => 0.35,
                        SpaceBossState::Telegraph => 0.7,
                        _ => 0.15,
                    };
                    b.target_x = self.px;
                    if next == SpaceBossState::Telegraph {
                        out.audio_events.push(AudioEvent::Charge);
                    }
                }
            }
            SpaceBossState::Special => {
                if b.timer <= 0.0 {
                    self.emit_burst(bcx, bcy, 0xFFC084FC, 14);
                    b.x = if bcx > VIEW_W_F * 0.5 { 56.0 } else { VIEW_W_F - b.w - 56.0 };
                    b.y = 44.0 + (self.rng.f32() * 34.0);
                    b.shielded = b.phase >= 2;
                    self.emit_burst(b.x + b.w * 0.5, b.y + b.h * 0.5, 0xFF4DE2FF, 14);
                    out.audio_events.push(AudioEvent::Dash);
                    b.state = SpaceBossState::AttackA;
                    b.timer = 0.2;
                }
            }
            SpaceBossState::AttackA => {
                // Rotating psionic mandala ring
                if b.timer <= 0.0 {
                    b.shielded = false;
                    let n = 10 + b.phase * 2;
                    for i in 0..n {
                        let a = b.t * 1.2 + (i as f32 / n as f32) * std::f32::consts::TAU;
                        self.bolts.push(SpaceBolt {
                            x: bcx, y: bcy,
                            vx: a.cos() * 115.0, vy: a.sin() * 115.0,
                            w: 4.0, h: 6.0, friendly: false, pierce: false,
                            kind: BoltKind::EnemyAimed, color: 0xFFC084FC, life: 3.4, t: 0.0, grazed: false,
                        });
                    }
                    out.audio_events.push(AudioEvent::EnemyShoot);
                    b.burst += 1.0;
                    b.timer = 0.55;
                    if b.burst as i32 >= 2 {
                        b.state = SpaceBossState::Recover;
                        b.timer = 1.05;
                        b.vulnerable = 1.05;
                    }
                }
            }
            SpaceBossState::Telegraph => {
                b.telegraph_active = true;
                b.telegraph_x = b.target_x;
                b.telegraph_y = VIEW_H_F;
                if b.timer <= 0.0 {
                    b.telegraph_active = false;
                    b.state = SpaceBossState::AttackB;
                    b.timer = 0.25;
                    out.audio_events.push(AudioEvent::BeamFire);
                    for off in [-80.0f32, 0.0, 80.0] {
                        let bx = (b.target_x + off).clamp(24.0, VIEW_W_F - 24.0);
                        self.bolts.push(SpaceBolt {
                            x: bx, y: 24.0, vx: 0.0, vy: 255.0,
                            w: 8.0, h: 16.0, friendly: false, pierce: false,
                            kind: BoltKind::EnemyBeam, color: 0xFF22D3EE, life: 1.8, t: 0.0, grazed: false,
                        });
                    }
                }
            }
            SpaceBossState::AttackB | SpaceBossState::Recover => {
                if b.timer <= 0.0 {
                    b.state = SpaceBossState::Move;
                    b.timer = 0.85;
                }
            }
            _ => b.state = SpaceBossState::Move,
        }
    }

    fn tick_valkyrie(&mut self, b: &mut SpaceBoss, dt: f32, bcx: f32, bcy: f32, out: &mut funtime_common::StepOutcome) {
        match b.state {
            SpaceBossState::Move => {
                b.telegraph_active = false;
                let tx = (self.px - b.w * 0.5 + if b.shots % 2 == 0 { 110.0 } else { -110.0 }).clamp(22.0, VIEW_W_F - b.w - 22.0);
                b.x += (tx - b.x) * (1.0 - (-dt * 4.5).exp());
                b.y += (54.0 + (b.t * 3.0).sin() * 12.0 - b.y) * (1.0 - (-dt * 4.0).exp());
                if b.timer <= 0.0 {
                    let next = [SpaceBossState::Telegraph, SpaceBossState::AttackB, SpaceBossState::Special][b.shots % 3];
                    b.shots += 1;
                    b.state = next;
                    b.burst = 0.0;
                    b.timer = match next {
                        SpaceBossState::Telegraph => 0.45,
                        SpaceBossState::AttackB => 0.15,
                        _ => 0.25,
                    };
                    b.target_x = (self.px - b.w * 0.5).clamp(24.0, VIEW_W_F - b.w - 24.0);
                    b.target_y = (self.py - 85.0).clamp(62.0, VIEW_H_F - 110.0);
                    if next == SpaceBossState::Telegraph {
                        out.audio_events.push(AudioEvent::Charge);
                    }
                }
            }
            SpaceBossState::Telegraph => {
                b.telegraph_active = true;
                b.telegraph_x = b.target_x + b.w * 0.5;
                b.telegraph_y = b.target_y + b.h * 0.5;
                if b.timer <= 0.0 {
                    b.telegraph_active = false;
                    b.state = SpaceBossState::AttackA;
                    b.timer = 0.4;
                    let dx = b.target_x - b.x;
                    let dy = b.target_y - b.y;
                    let len = dx.hypot(dy).max(1.0);
                    b.vx = (dx / len) * 280.0;
                    b.vy = (dy / len) * 280.0;
                    out.audio_events.push(AudioEvent::Dash);
                }
            }
            SpaceBossState::AttackA => {
                b.x = (b.x + b.vx * dt).clamp(16.0, VIEW_W_F - b.w - 16.0);
                b.y = (b.y + b.vy * dt).clamp(32.0, VIEW_H_F - 90.0);
                if b.timer <= 0.0 {
                    b.vx = 0.0;
                    b.vy = 0.0;
                    for off in [-0.35f32, 0.0, 0.35] {
                        let a = std::f32::consts::FRAC_PI_2 + off;
                        self.bolts.push(SpaceBolt {
                            x: bcx, y: b.y + b.h,
                            vx: a.cos() * 195.0, vy: a.sin() * 195.0,
                            w: 4.0, h: 9.0, friendly: false, pierce: false,
                            kind: BoltKind::EnemyBeam, color: 0xFFFF4FA3, life: 2.5, t: 0.0, grazed: false,
                        });
                    }
                    b.state = SpaceBossState::Recover;
                    b.timer = 0.95;
                    b.vulnerable = 0.95;
                }
            }
            SpaceBossState::AttackB => {
                // Proximity mine drop + side darts
                if b.timer <= 0.0 {
                    for ox in [-32.0f32, 0.0, 32.0] {
                        self.bolts.push(SpaceBolt {
                            x: (bcx + ox).clamp(20.0, VIEW_W_F - 20.0), y: b.y + b.h,
                            vx: ox * 0.4, vy: 62.0,
                            w: 6.0, h: 6.0, friendly: false, pierce: false,
                            kind: BoltKind::EnemyMine, color: 0xFFFFE45C, life: 4.5, t: 0.0, grazed: false,
                        });
                    }
                    out.audio_events.push(AudioEvent::EnemyShoot);
                    b.state = SpaceBossState::Recover;
                    b.timer = 0.95;
                    b.vulnerable = 0.95;
                }
            }
            SpaceBossState::Special => {
                // Rapid aimed twin fan
                if b.timer <= 0.0 {
                    let aim = (self.py - bcy).atan2(self.px - bcx);
                    for off in [-0.22f32, -0.07, 0.07, 0.22] {
                        let a = aim + off;
                        self.bolts.push(SpaceBolt {
                            x: bcx, y: bcy + 10.0,
                            vx: a.cos() * 185.0, vy: a.sin() * 185.0,
                            w: 4.0, h: 8.0, friendly: false, pierce: false,
                            kind: BoltKind::EnemyDart, color: 0xFF4DE2FF, life: 2.8, t: 0.0, grazed: false,
                        });
                    }
                    out.audio_events.push(AudioEvent::EnemyShoot);
                    b.burst += 1.0;
                    b.timer = 0.4;
                    if b.burst as i32 >= 2 {
                        b.state = SpaceBossState::Recover;
                        b.timer = 0.9;
                        b.vulnerable = 0.9;
                    }
                }
            }
            SpaceBossState::Recover => {
                b.y += (54.0 - b.y) * (1.0 - (-dt * 3.5).exp());
                if b.timer <= 0.0 {
                    b.state = SpaceBossState::Move;
                    b.timer = 0.7;
                }
            }
            _ => b.state = SpaceBossState::Move,
        }
    }
}
