use crate::assets::*;
use crate::config::*;
use funtime_common::{
    icon_glyph, ArcadeGame, AudioEvent, DiscInfo, Hotkey, InputState, Mode, NavKey, SaveData,
    StepOutcome, WeaponKind,
};
use funtime_common::{HitButton, UiAction};
use funtime_utilities::{FastRng, FrameBuffer, VIEW_H, VIEW_H_F, VIEW_W, VIEW_W_F};

struct Star {
    x: f32,
    y: f32,
    speed: f32,
    color: u32,
}

struct Bolt {
    x: f32,
    y: f32,
    vx: f32,
    vy: f32,
    friendly: bool,
    color: u32,
}

struct Alien {
    x: f32,
    y: f32,
    vx: f32,
    vy: f32,
    hp: i32,
    kind: u8,
    phase: f32,
    fire_cd: f32,
}

struct Spark {
    x: f32,
    y: f32,
    vx: f32,
    vy: f32,
    life: f32,
    color: u32,
}

pub struct AstroViperCartridge {
    mode: Mode,
    muted: bool,
    time: f32,
    px: f32,
    py: f32,
    hp: i32,
    shield_t: f32,
    twin_t: f32,
    invuln: f32,
    fire_cd: f32,
    wave: i32,
    score: i32,
    hi: i32,
    wave_clear_t: f32,
    stars: Vec<Star>,
    bolts: Vec<Bolt>,
    aliens: Vec<Alien>,
    sparks: Vec<Spark>,
    rng: FastRng,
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
            hp: START_HP,
            shield_t: 0.0,
            twin_t: 0.0,
            invuln: 0.0,
            fire_cd: 0.0,
            wave: 1,
            score: 0,
            hi: 0,
            wave_clear_t: 0.0,
            stars,
            bolts: Vec::with_capacity(48),
            aliens: Vec::with_capacity(28),
            sparks: Vec::with_capacity(64),
            rng,
        }
    }

    fn reset_run(&mut self, out: &mut StepOutcome) {
        self.mode = Mode::Playing;
        self.px = VIEW_W_F * 0.5;
        self.py = VIEW_H_F - PLAYER_START_OFFSET_Y;
        self.hp = START_HP;
        self.shield_t = INITIAL_SHIELD_SEC;
        self.twin_t = 0.0;
        self.invuln = INITIAL_INVULN_SEC;
        self.fire_cd = 0.0;
        self.wave = 1;
        self.score = 0;
        self.wave_clear_t = 0.0;
        self.bolts.clear();
        self.aliens.clear();
        self.sparks.clear();
        self.spawn_wave(1);
        out.audio_events.push(AudioEvent::Start);
        out.audio_events.push(AudioEvent::StartMusic);
    }

    fn spawn_wave(&mut self, wave: i32) {
        self.aliens.clear();
        let cols = (6 + wave.min(4)) as usize;
        let rows = (2 + (wave - 1) / 2).min(4) as usize;
        let spacing = (VIEW_W_F - 96.0) / cols.max(1) as f32;
        for r in 0..rows {
            for c in 0..cols {
                let kind = ((r + wave as usize) % 3) as u8;
                let hp = match kind {
                    2 => 3,
                    1 => 2,
                    _ => 1,
                };
                self.aliens.push(Alien {
                    x: 48.0 + c as f32 * spacing + (r % 2) as f32 * 10.0,
                    y: 34.0 + r as f32 * 24.0,
                    vx: 38.0 + wave as f32 * 4.5,
                    vy: 0.0,
                    hp,
                    kind,
                    phase: c as f32 * 0.7 + r as f32,
                    fire_cd: 1.0 + self.rng.f32() * 2.4,
                });
            }
        }
    }

    fn emit_burst(&mut self, x: f32, y: f32, color: u32, n: usize) {
        for _ in 0..n {
            let ang = self.rng.f32() * std::f32::consts::TAU;
            let spd = 40.0 + self.rng.f32() * 110.0;
            self.sparks.push(Spark {
                x,
                y,
                vx: ang.cos() * spd,
                vy: ang.sin() * spd,
                life: 0.35 + self.rng.f32() * 0.25,
                color,
            });
        }
    }

    fn hurt_ship(&mut self, out: &mut StepOutcome) {
        if self.invuln > 0.0 || self.shield_t > 0.0 {
            if self.shield_t > 0.0 {
                self.shield_t = 0.0;
                self.invuln = 1.2;
                out.audio_events.push(AudioEvent::Hit);
            }
            return;
        }
        self.hp -= 1;
        self.invuln = INITIAL_INVULN_SEC;
        self.emit_burst(self.px, self.py, BOLT_ENEMY, 16);
        if self.hp <= 0 {
            self.mode = Mode::GameOver;
            if self.score > self.hi {
                self.hi = self.score;
            }
            out.audio_events.push(AudioEvent::StopMusic);
            out.audio_events.push(AudioEvent::GameOver);
        } else {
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

        if self.mode != Mode::Playing {
            return;
        }

        self.invuln = (self.invuln - dt).max(0.0);
        self.shield_t = (self.shield_t - dt).max(0.0);
        self.twin_t = (self.twin_t - dt).max(0.0);
        self.fire_cd = (self.fire_cd - dt).max(0.0);

        let dx = (if input.right { 1.0 } else { 0.0 }) - (if input.left { 1.0 } else { 0.0 });
        let dy = (if input.down { 1.0 } else { 0.0 }) - (if input.up { 1.0 } else { 0.0 });
        self.px = (self.px + dx * PLAYER_SPEED_X * dt).clamp(PLAYER_MARGIN_X, VIEW_W_F - PLAYER_MARGIN_X);
        self.py = (self.py + dy * PLAYER_SPEED_Y * dt).clamp(PLAYER_MIN_Y, VIEW_H_F - PLAYER_MARGIN_BOTTOM);

        if (input.fire || input.jump) && self.fire_cd <= 0.0 {
            let rapid = self.twin_t > 0.0;
            self.fire_cd = if rapid {
                RAPID_FIRE_COOLDOWN
            } else {
                NORMAL_FIRE_COOLDOWN
            };
            out.audio_events.push(AudioEvent::Shoot(if rapid {
                WeaponKind::Laser
            } else {
                WeaponKind::Pulse
            }));
            if rapid {
                self.bolts.push(Bolt {
                    x: self.px - 5.0,
                    y: self.py - 8.0,
                    vx: -18.0,
                    vy: -320.0,
                    friendly: true,
                    color: BOLT_TWIN,
                });
                self.bolts.push(Bolt {
                    x: self.px + 5.0,
                    y: self.py - 8.0,
                    vx: 18.0,
                    vy: -320.0,
                    friendly: true,
                    color: BOLT_TWIN,
                });
            } else {
                self.bolts.push(Bolt {
                    x: self.px,
                    y: self.py - 9.0,
                    vx: 0.0,
                    vy: -310.0,
                    friendly: true,
                    color: BOLT_NORMAL,
                });
            }
        }

        let mut hit_edge = false;
        for a in &mut self.aliens {
            a.phase += dt * 3.0;
            a.x += a.vx * dt;
            a.y += (a.phase.sin() * 14.0 + a.vy) * dt;
            if a.x < 18.0 || a.x > VIEW_W_F - 18.0 {
                hit_edge = true;
            }
            a.fire_cd -= dt;
            if a.fire_cd <= 0.0 {
                a.fire_cd = (2.1 - self.wave as f32 * 0.12).max(0.65) + self.rng.f32() * 1.8;
                self.bolts.push(Bolt {
                    x: a.x,
                    y: a.y + 8.0,
                    vx: ((self.px - a.x) * 0.25).clamp(-45.0, 45.0),
                    vy: 145.0 + self.wave as f32 * 8.0,
                    friendly: false,
                    color: BOLT_ENEMY,
                });
            }
        }
        if hit_edge {
            for a in &mut self.aliens {
                a.vx = -a.vx;
                a.y += 10.0;
                a.x = a.x.clamp(18.0, VIEW_W_F - 18.0);
            }
        }

        for b in &mut self.bolts {
            b.x += b.vx * dt;
            b.y += b.vy * dt;
        }
        self.bolts.retain(|b| b.y > -12.0 && b.y < VIEW_H_F + 12.0);

        let mut hit_events = Vec::new();
        for (bi, b) in self.bolts.iter().enumerate() {
            if !b.friendly {
                if (b.x - self.px).abs() < 7.0 && (b.y - self.py).abs() < 7.0 {
                    hit_events.push((bi, usize::MAX));
                }
                continue;
            }
            for (ai, a) in self.aliens.iter().enumerate() {
                if (b.x - a.x).abs() < 9.0 && (b.y - a.y).abs() < 8.0 {
                    hit_events.push((bi, ai));
                    break;
                }
            }
        }

        let mut remove_bolts = vec![false; self.bolts.len()];
        let mut killed = Vec::new();
        for (bi, ai) in hit_events {
            remove_bolts[bi] = true;
            if ai == usize::MAX {
                self.hurt_ship(out);
            } else if let Some(a) = self.aliens.get_mut(ai) {
                a.hp -= 1;
                if a.hp <= 0 {
                    killed.push((a.x, a.y, a.kind));
                } else {
                    out.audio_events.push(AudioEvent::Hit);
                }
            }
        }

        let mut idx = 0;
        self.bolts.retain(|_| {
            let keep = !remove_bolts[idx];
            idx += 1;
            keep
        });
        for (kx, ky, kind) in killed {
            self.score += match kind {
                2 => 200,
                1 => 140,
                _ => 100,
            };
            if self.score > self.hi {
                self.hi = self.score;
            }
            self.emit_burst(
                kx,
                ky,
                if kind == 2 { DISC.trim_color } else { BOLT_NORMAL },
                10,
            );
            out.audio_events.push(AudioEvent::Explode { big: kind == 2 });
            if self.rng.f32() < TWIN_DROP_CHANCE {
                self.twin_t = TWIN_LASER_DURATION_SEC;
                out.audio_events.push(AudioEvent::Pickup);
            }
        }
        self.aliens.retain(|a| a.hp > 0);

        for a in &self.aliens {
            if (a.x - self.px).abs() < 12.0 && (a.y - self.py).abs() < 12.0 {
                self.hurt_ship(out);
                break;
            }
        }

        if self.aliens.is_empty() {
            self.wave_clear_t += dt;
            if self.wave_clear_t > WAVE_CLEAR_DELAY_SEC {
                self.wave_clear_t = 0.0;
                self.wave += 1;
                self.score += WAVE_CLEAR_BONUS;
                if self.score > self.hi {
                    self.hi = self.score;
                }
                self.spawn_wave(self.wave);
                out.audio_events.push(AudioEvent::StageClear);
            }
        }
    }

    fn render(&mut self, fb: &mut FrameBuffer, buttons: &mut Vec<HitButton>, _show_touch: bool) {
        fb.fill_rect(0, 0, VIEW_W as i32, VIEW_H as i32, BG_SPACE);

        let neb_drift = (self.time * 6.0) % VIEW_H_F;
        fb.fill_circle_alpha(110, (70.0 + neb_drift * 0.3) as i32, 72, NEBULA_PURPLE, 0.22);
        fb.fill_circle_alpha(360, (130.0 + neb_drift * 0.2) as i32, 86, NEBULA_CYAN, 0.18);
        fb.fill_circle_alpha(396, 62, 22, PLANET_BASE, 0.65);
        fb.fill_circle_alpha(392, 58, 17, PLANET_GLOW, 0.22);
        fb.fill_rect_alpha(364, 62, 64, 2, PLANET_RING, 0.42);

        for st in &self.stars {
            fb.fill_rect(
                st.x as i32,
                st.y as i32,
                if st.speed > 70.0 { 2 } else { 1 },
                2,
                st.color,
            );
        }

        for a in &self.aliens {
            let x = a.x as i32;
            let y = a.y as i32;
            let (body, wing, eye) = match a.kind {
                2 => ALIEN_BOSS_PALETTE,
                1 => ALIEN_MID_PALETTE,
                _ => ALIEN_GRUNT_PALETTE,
            };
            fb.fill_rect(x - 6, y - 4, 12, 8, body);
            fb.fill_rect(x - 9, y - 1, 18, 4, wing);
            fb.fill_rect(x - 3, y - 2, 2, 2, eye);
            fb.fill_rect(x + 1, y - 2, 2, 2, eye);
        }

        if self.mode == Mode::Playing || self.mode == Mode::Paused {
            let blink = self.invuln > 0.0 && ((self.time * 24.0) as i32 % 2 == 0);
            if !blink {
                let x = self.px as i32;
                let y = self.py as i32;
                fb.fill_rect(x - 2, y - 8, 4, 14, SHIP_HULL);
                fb.fill_rect(x - 8, y, 16, 5, SHIP_WING);
                fb.fill_rect(x - 1, y - 6, 2, 4, SHIP_COCKPIT);
                let flame_h = 3 + ((self.time * 25.0) as i32 % 2);
                fb.fill_rect(x - 3, y + 6, 2, flame_h, SHIP_THRUSTER);
                fb.fill_rect(x + 1, y + 6, 2, flame_h, SHIP_THRUSTER);
            }
            if self.shield_t > 0.0 {
                fb.fill_circle_alpha(self.px as i32, self.py as i32, 13, SHIP_SHIELD, 0.28);
            }
        }

        for b in &self.bolts {
            let bx = b.x as i32;
            let by = b.y as i32;
            fb.fill_circle_alpha(bx, by, 5, b.color, 0.25);
            fb.fill_rect(bx - 1, by - 4, 2, 8, b.color);
            fb.fill_rect(bx, by - 3, 1, 5, 0xFFFFFFFF);
        }
        for sp in &self.sparks {
            fb.fill_rect_alpha(
                sp.x as i32,
                sp.y as i32,
                2,
                2,
                sp.color,
                (sp.life * 2.0).min(1.0),
            );
        }

        fb.fill_rect_alpha(0, 0, VIEW_W as i32, 22, HUD_BAR_BG, 0.8);
        fb.draw_text(&format!("SCORE {:06}", self.score), 8, 7, 1, 0xFFFFFFFF);
        fb.draw_text(&format!("HI {:06}", self.hi), 96, 7, 1, 0xFFFDE047);
        fb.draw_text(&format!("WAVE {:02}", self.wave), 178, 7, 1, 0xFF67E8F9);
        for i in 0..START_HP {
            let col = if i < self.hp { BOLT_ENEMY } else { 0xFF334155 };
            fb.draw_bitmap_icon(icon_glyph("heart"), 240 + i * 10, 7, 1, col);
        }

        let add_btn = |fb: &mut FrameBuffer,
                       btns: &mut Vec<HitButton>,
                       x: i32,
                       y: i32,
                       w: i32,
                       h: i32,
                       label: &str,
                       act: UiAction| {
            fb.fill_rect(x, y, w, h, BTN_BG);
            fb.draw_rect_border(x, y, w, h, BTN_BORDER);
            fb.draw_text_centered(label, x + w / 2, y + 4, 1, BTN_TEXT);
            btns.push(HitButton { x, y, w, h, action: act });
        };
        add_btn(fb, buttons, VIEW_W as i32 - 88, 4, 48, 14, "CD DECK", UiAction::EjectDisc);
        add_btn(fb, buttons, VIEW_W as i32 - 36, 4, 14, 14, "=", UiAction::TogglePause);
        add_btn(
            fb,
            buttons,
            VIEW_W as i32 - 19,
            4,
            14,
            14,
            if self.muted { "X" } else { "M" },
            UiAction::ToggleMute,
        );

        match self.mode {
            Mode::Title => {
                fb.fill_rect_alpha(0, 22, VIEW_W as i32, VIEW_H as i32 - 22, OVERLAY_DARK, 0.78);
                fb.draw_text_centered_outlined("ASTRO VIPER", VIEW_W as i32 / 2, 56, 3, BOLT_TWIN, 0xFF1D3A8A);
                fb.draw_text_centered("BONUS DISC 02  ·  STARFIGHTER DEFENSE", VIEW_W as i32 / 2, 92, 1, DISC.trim_color);
                add_btn(fb, buttons, VIEW_W as i32 / 2 - 58, 126, 116, 20, "▶ LAUNCH SHIP", UiAction::StartGame);
                add_btn(fb, buttons, VIEW_W as i32 / 2 - 58, 154, 116, 18, "⏏ CD PLAYER", UiAction::EjectDisc);
                fb.draw_text_centered("WASD/ARROWS: FLY   SPACE/J/Z: FIRE   TAB: CD DECK", VIEW_W as i32 / 2, 198, 1, 0xFF94A3B8);
            }
            Mode::Paused => {
                fb.fill_rect_alpha(0, 22, VIEW_W as i32, VIEW_H as i32 - 22, OVERLAY_DARK, 0.80);
                fb.draw_text_centered_outlined("PAUSED", VIEW_W as i32 / 2, 54, 3, BOLT_NORMAL, 0xFFD13A2A);
                add_btn(fb, buttons, VIEW_W as i32 / 2 - 62, 98, 124, 18, "▶ RESUME", UiAction::Resume);
                add_btn(fb, buttons, VIEW_W as i32 / 2 - 62, 122, 124, 18, "⚙ CONTROLS", UiAction::OpenControls);
                add_btn(fb, buttons, VIEW_W as i32 / 2 - 62, 146, 124, 18, "RESTART", UiAction::RestartStage);
                add_btn(fb, buttons, VIEW_W as i32 / 2 - 62, 170, 124, 18, "⏏ EJECT DISC", UiAction::EjectDisc);
            }
            Mode::GameOver => {
                fb.fill_rect_alpha(0, 22, VIEW_W as i32, VIEW_H as i32 - 22, OVERLAY_DARK, 0.82);
                fb.draw_text_centered_outlined("SHIP DESTROYED", VIEW_W as i32 / 2, 66, 2, BOLT_ENEMY, 0xFF450A0A);
                fb.draw_text_centered(&format!("FINAL SCORE {:06}", self.score), VIEW_W as i32 / 2, 102, 1, 0xFFFEF08A);
                add_btn(fb, buttons, VIEW_W as i32 / 2 - 58, 130, 116, 18, "↻ RETRY", UiAction::RestartStage);
                add_btn(fb, buttons, VIEW_W as i32 / 2 - 58, 154, 116, 18, "⏏ CD PLAYER", UiAction::EjectDisc);
            }
            _ => {}
        }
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
                    self.reset_run(out);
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
            Hotkey::ToggleGfx => false,
        }
    }

    fn on_nav(&mut self, nav: NavKey, out: &mut StepOutcome) -> bool {
        if nav != NavKey::Confirm {
            return false;
        }
        match self.mode {
            Mode::Title | Mode::GameOver => {
                self.reset_run(out);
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
            UiAction::StartGame | UiAction::RestartStage | UiAction::ContinueGame => {
                self.reset_run(out);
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
            _ => false,
        }
    }

    fn is_playing(&self) -> bool {
        self.mode == Mode::Playing
    }

    fn current_muted(&self) -> bool {
        self.muted
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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
}
