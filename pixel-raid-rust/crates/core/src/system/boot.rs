use crate::constants::{VIEW_H, VIEW_W};
use crate::games::GAME_CATALOG;
use crate::renderer::{FrameBuffer, HitButton, UiAction};
use crate::types::AudioEvent;

use super::cd_player::draw_cd_disc;

pub const BOOT_DURATION: f32 = 2.4;

pub struct BootScreen {
    pub elapsed: f32,
    chime_fired: bool,
    ready_fired: bool,
}

impl BootScreen {
    pub fn new() -> Self {
        Self {
            elapsed: 0.0,
            chime_fired: false,
            ready_fired: false,
        }
    }

    /// Returns `true` when the boot sequence finishes and should transition to the CD Player.
    pub fn step(&mut self, dt: f32, muted: bool, audio: &mut Vec<AudioEvent>) -> bool {
        self.elapsed += dt;
        if !self.chime_fired && self.elapsed >= 0.12 {
            self.chime_fired = true;
            if !muted {
                audio.push(AudioEvent::Start);
            }
        }
        if !self.ready_fired && self.elapsed >= 1.45 {
            self.ready_fired = true;
            if !muted {
                audio.push(AudioEvent::Pickup);
            }
        }
        self.elapsed >= BOOT_DURATION
    }

    pub fn render(&self, fb: &mut FrameBuffer, buttons: &mut Vec<HitButton>) {
        fb.fill_rect(0, 0, VIEW_W as i32, VIEW_H as i32, 0xFF04030B);

        // Subtle CRT power-on horizontal aperture for first 0.35s
        if self.elapsed < 0.35 {
            let k = (self.elapsed / 0.35).clamp(0.05, 1.0);
            let half_h = ((VIEW_H as f32 * 0.5) * k * k) as i32;
            let cy = VIEW_H as i32 / 2;
            fb.fill_rect(0, cy - 1, VIEW_W as i32, 2, 0xFF9BE7FF);
            fb.fill_rect_alpha(0, cy - half_h, VIEW_W as i32, half_h * 2, 0xFF0D142B, 0.75);
            buttons.push(HitButton {
                x: 0,
                y: 0,
                w: VIEW_W as i32,
                h: VIEW_H as i32,
                action: UiAction::BootSkip,
            });
            return;
        }

        // Background matrix scanlines + synthwave perspective floor below logo
        for y in (0..VIEW_H as i32).step_by(4) {
            fb.fill_rect_alpha(0, y, VIEW_W as i32, 1, 0xFF1E293B, 0.35);
        }
        let scroll = (self.elapsed * 26.0) % 16.0;
        for row in 0..5 {
            let gy = 200 + row * 14 + (scroll * 0.6) as i32;
            if gy < VIEW_H as i32 {
                fb.fill_rect_alpha(0, gy, VIEW_W as i32, 1, 0xFF1D4ED8, 0.24);
            }
        }
        let cx = VIEW_W as i32 / 2;
        for ray in -6..=6 {
            let x_bot = cx + ray * 42;
            fb.fill_rect_alpha(x_bot - 1, 212, 2, 58, 0xFF38BDF8, 0.14);
        }

        let fade = ((self.elapsed - 0.35) / 0.45).clamp(0.0, 1.0);
        fb.fill_circle_alpha(cx, 66, 48, 0xFF1D6A9E, 0.22);
        fb.fill_circle_alpha(cx, 66, 36, 0xFF4DE2FF, 0.20);

        // Animated spinning optical CD emblem above the title
        draw_cd_disc(
            fb,
            cx,
            66,
            30,
            self.elapsed * 3.8,
            0xFF1D6A9E,
            0xFF4DE2FF,
            0xFFFFE45C,
            "BIOS",
            self.elapsed,
        );

        fb.draw_text_centered_outlined("FUNTIME", cx, 108, 3, 0xFFFFE45C, 0xFFD13A2A);
        let subtitle = format!("PIXEL-CD MULTI-GAME SYSTEM  ·  v{}", crate::APP_VERSION);
        fb.draw_text_centered(&subtitle, cx, 138, 1, 0xFF67E8F9);

        // Animated hardware POST checks
        let checks = [
            (0.55, "640K FRAMEBUFFER VRAM ............ OK"),
            (0.90, "FM CHIPTUNE SYNTH 22KHZ ........... READY"),
            (1.25, "OPTICAL DISC CAROUSEL ............. MOUNTED"),
        ];
        for (i, &(at, line)) in checks.iter().enumerate() {
            if self.elapsed >= at {
                fb.draw_text_centered(line, cx, 158 + i as i32 * 12, 1, 0xFF9BE564);
            }
        }
        if self.elapsed >= 1.50 {
            let mount = format!("DETECTED {:02} PLAYABLE GAME DISCS", GAME_CATALOG.len());
            fb.draw_text_centered(&mount, cx, 198, 1, 0xFFFEF08A);
        }

        // Loading bar
        let bar_w = 220;
        let bx = cx - bar_w / 2;
        let by = 220;
        fb.draw_rect_border(bx, by, bar_w, 8, 0xFF334155);
        let fill = ((self.elapsed / BOOT_DURATION).clamp(0.0, 1.0) * (bar_w - 4) as f32).round() as i32;
        fb.fill_rect(bx + 2, by + 2, fill, 4, 0xFF4DE2FF);

        let blink = ((self.elapsed * 4.0) as i32 % 2) == 0;
        if fade > 0.5 && blink {
            fb.draw_text_centered("PRESS ENTER, SPACE OR TAP TO SKIP", cx, 240, 1, 0xFF94A3B8);
        }

        // Clicking or tapping anywhere during boot skips straight to CD Player
        buttons.push(HitButton {
            x: 0,
            y: 0,
            w: VIEW_W as i32,
            h: VIEW_H as i32,
            action: UiAction::BootSkip,
        });
    }
}
