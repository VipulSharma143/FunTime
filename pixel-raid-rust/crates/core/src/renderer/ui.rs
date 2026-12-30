use crate::constants::{MAX_HP, VIEW_H, VIEW_W};
use crate::controls::{TouchElement, TouchLayout, TouchVisualState};
use crate::engine::RenderSnapshot;
use crate::sprites::{icon_glyph, HERO_FACE_ICON};
use crate::types::{GfxSettings, HudState, Mode, Preset, StageSummary, TimeMode, WeatherMode};

use super::themes::Theme;
use super::FrameBuffer;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UiAction {
    StartGame,
    Resume,
    RestartStage,
    ToTitle,
    NextStage,
    ContinueGame,
    TogglePause,
    ToggleMute,
    OpenGfx,
    CloseGfx,
    Preset(Preset),
    CycleGfxRow(usize),
    BootSkip,
    CdPrevDisc,
    CdNextDisc,
    CdSelectDisc(usize),
    CdLaunchDisc,
    ReplayBoot,
    EjectDisc,
    OpenControls,
    CloseControls,
    ControlsPrevGame,
    ControlsNextGame,
    ControlsTabKeyboard,
    ControlsTabTouch,
    ControlsBindSlot { row: usize, alt: bool },
    ControlsSwapKeysLR,
    ControlsResetGame,
    TouchSelectElement(TouchElement),
    TouchScaleDelta(i8),
    TouchScaleAllDelta(i8),
    TouchSwapSides,
    TouchSwapJumpFire,
    TouchToggleInvertX,
}

#[derive(Debug, Clone, Copy)]
pub struct HitButton {
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
    pub action: UiAction,
}

impl HitButton {
    #[inline]
    pub fn contains(&self, px: f32, py: f32) -> bool {
        px >= self.x as f32 && px <= (self.x + self.w) as f32 && py >= self.y as f32 && py <= (self.y + self.h) as f32
    }
}

pub fn draw_stage_intro(fb: &mut FrameBuffer, s: &RenderSnapshot<'_>, theme: &Theme) {
    let t = s.intro_t;
    let a = (t * 4.0).min((2.1 - t) * 3.0).clamp(0.0, 1.0);
    if a <= 0.0 {
        return;
    }
    let y = 92;
    fb.fill_rect_alpha(0, y, VIEW_W as i32, 54, 0xFF08060F, a.min(0.7));
    fb.fill_rect_alpha(0, y, VIEW_W as i32, 1, 0xFF4DE2FF, a);
    fb.fill_rect_alpha(0, y + 53, VIEW_W as i32, 1, 0xFF4DE2FF, a);
    let title = format!("STAGE {:02}", s.stage.max(1));
    fb.draw_text_centered_outlined(&title, VIEW_W as i32 / 2, y + 14, 2, 0xFFFFE45C, 0xFF0E0B16);
    fb.draw_text_centered(&theme.name, VIEW_W as i32 / 2, y + 38, 1, 0xFFB6F4FF);
}

pub fn draw_warning(fb: &mut FrameBuffer, time: f32) {
    let blink = (time * 8.0).floor() as i32 % 2 == 0;
    let y = 96;
    let h = 46;
    fb.fill_rect_alpha(0, y, VIEW_W as i32, h, 0xFF0E0B16, 0.72);
    let border = if blink { 0xFFFF2E4D } else { 0xFF7A0F22 };
    fb.fill_rect(0, y, VIEW_W as i32, 2, border);
    fb.fill_rect(0, y + h - 2, VIEW_W as i32, 2, border);
    let stripe = if blink { 0xFFFFD166 } else { 0xFF7A5A12 };
    for i in 0..40 {
        let sx = ((i * 24 + (time * 40.0).floor() as i32) % (VIEW_W as i32 + 24)) - 24;
        fb.fill_rect_alpha(sx, y + 4, 10, 4, stripe, 0.5);
        fb.fill_rect_alpha(sx + 12, y + h - 8, 10, 4, stripe, 0.5);
    }
    fb.draw_text_centered_outlined("WARNING", VIEW_W as i32 / 2, y + 16, 2, if blink { 0xFFFFE45C } else { 0xFFFF5D6C }, 0xFF0E0B16);
    fb.draw_text_centered_outlined("BOSS APPROACHING", VIEW_W as i32 / 2, y + h + 8, 1, 0xFFFFFFFF, 0xFF0E0B16);
}

pub fn draw_stage_banner(fb: &mut FrameBuffer, t: f32) {
    let k = (t * 2.0).min(1.0);
    fb.fill_rect_alpha(0, 108, VIEW_W as i32, 44, 0xFF0E0B16, 0.55 * k);
    let txt = if t > 1.1 { "STAGE CLEAR!" } else { "PORTAL ENTERED" };
    let col = if t > 1.1 {
        if (t * 8.0).floor() as i32 % 2 == 0 { 0xFFFFE45C } else { 0xFFFFFFFF }
    } else {
        0xFF4DE2FF
    };
    fb.draw_text_centered_outlined(txt, VIEW_W as i32 / 2, 123, 2, col, 0xFF0E0B16);
}

pub fn draw_hud(fb: &mut FrameBuffer, buttons: &mut Vec<HitButton>, hud: &HudState) {
    let title = hud.mode == Mode::Title;
    if !title {
        fb.fill_rect_alpha(0, 0, VIEW_W as i32, 3, 0xFF0B0814, 0.7);
        let pw = (hud.progress.clamp(0.0, 1.0) * VIEW_W as f32).round() as i32;
        fb.fill_rect(0, 0, pw, 3, 0xFF4DE2FF);

        fb.draw_text_outlined("SCORE", 8, 8, 1, 0xFF67E8F9, 0xFF06040E);
        fb.draw_text_outlined(&format!("{:06}", hud.score.max(0)), 42, 8, 1, 0xFFFFFFFF, 0xFF06040E);
        fb.draw_text_outlined("HI", 8, 18, 1, 0xFFFDE047, 0xFF06040E);
        fb.draw_text_outlined(&format!("{:06}", hud.hi.max(0)), 26, 18, 1, 0xFFFEF08A, 0xFF06040E);

        for i in 0..MAX_HP {
            let col = if i < hud.hp { 0xFFFF5D6C } else { 0xFF3A3355 };
            fb.draw_bitmap_icon(icon_glyph("heart"), 8 + i * 10, 28, 1, col);
        }
        if hud.shield {
            fb.draw_text_outlined("SHIELD", 64, 27, 1, 0xFF7CFF9B, 0xFF06040E);
        }

        fb.fill_rect_alpha(8, VIEW_H as i32 - 20, 62, 13, 0xFF161028, 0.85);
        fb.draw_rect_border(8, VIEW_H as i32 - 20, 62, 13, 0xFF08060F);
        fb.draw_text(&format!("STAGE {:02}", hud.stage.max(1)), 14, VIEW_H as i32 - 17, 1, 0xFFA5F3FC);
        if hud.checkpoint {
            fb.draw_text_outlined("✓ CHECKPOINT", 76, VIEW_H as i32 - 17, 1, 0xFF6EE7B7, 0xFF06040E);
        }

        if hud.boss_active {
            let bx = 130;
            let bw = 220;
            let by = 18;
            fb.draw_text_outlined(hud.boss_name, bx, by - 9, 1, 0xFFFCA5A5, 0xFF06040E);
            fb.draw_text_outlined("BOSS", bx + bw - 24, by - 9, 1, 0xFFFEF08A, 0xFF06040E);
            fb.fill_rect(bx, by, bw, 9, 0xFF08060F);
            fb.fill_rect(bx + 2, by + 2, bw - 4, 5, 0xFF2A0F1A);
            let pct = (hud.boss_hp / hud.boss_max.max(1.0)).clamp(0.0, 1.0);
            let fw = ((bw - 4) as f32 * pct).round() as i32;
            let bar_col = if pct > 0.6 { 0xFFFFB347 } else if pct > 0.3 { 0xFFFF5D3C } else { 0xFFFF2E4D };
            fb.fill_rect(bx + 2, by + 2, fw, 5, bar_col);
        }
    }

    let btn_y = 6;
    let mute_x = VIEW_W as i32 - 22;
    let pause_x = mute_x - 18;
    let gfx_x = pause_x - 28;
    draw_small_btn(fb, buttons, gfx_x, btn_y, 24, 14, "GFX", UiAction::OpenGfx);
    draw_small_btn(fb, buttons, pause_x, btn_y, 14, 14, if hud.mode == Mode::Paused { "▶" } else { "=" }, UiAction::TogglePause);
    draw_small_btn(fb, buttons, mute_x, btn_y, 14, 14, if hud.muted { "X" } else { "M" }, UiAction::ToggleMute);

    if !title {
        fb.draw_bitmap_icon(HERO_FACE_ICON, gfx_x - 36, btn_y + 3, 1, 0xFFFFB3A0);
        fb.draw_text_outlined(&format!("×{}", hud.lives.max(0)), gfx_x - 26, btn_y + 3, 1, 0xFFFFFFFF, 0xFF06040E);

        let winfo = hud.weapon.info();
        let wx = VIEW_W as i32 - 54;
        fb.fill_rect(wx, 24, 46, 11, winfo.color);
        fb.draw_rect_border(wx, 24, 46, 11, 0xFF08060F);
        fb.draw_text_centered(winfo.label, wx + 23, 26, 1, 0xFF08060F);
        if hud.rapid {
            fb.fill_rect(wx - 40, 24, 38, 11, 0xFFFF8AD8);
            fb.draw_rect_border(wx - 40, 24, 38, 11, 0xFF08060F);
            fb.draw_text_centered("RAPID", wx - 21, 26, 1, 0xFF2A0D24);
        }
    }
}

fn draw_small_btn(fb: &mut FrameBuffer, buttons: &mut Vec<HitButton>, x: i32, y: i32, w: i32, h: i32, label: &str, action: UiAction) {
    fb.fill_rect_alpha(x, y, w, h, 0xFF2B2450, 0.92);
    fb.draw_rect_border(x, y, w, h, 0xFF08060F);
    fb.draw_text_centered(label, x + w / 2, y + (h - 7) / 2, 1, 0xFFE9E6F7);
    buttons.push(HitButton { x, y, w, h, action });
}

fn draw_pixel_btn(fb: &mut FrameBuffer, buttons: &mut Vec<HitButton>, cx: i32, y: i32, w: i32, h: i32, label: &str, fill: u32, shadow: u32, fg: u32, action: UiAction) {
    let x = cx - w / 2;
    fb.fill_rect(x, y + 3, w, h, shadow);
    fb.fill_rect(x, y, w, h, fill);
    fb.draw_rect_border(x, y, w, h, 0xFF08060F);
    fb.draw_text_centered(label, cx, y + (h - 7) / 2, 1, fg);
    buttons.push(HitButton { x, y, w, h, action });
}

pub fn draw_title_overlay(fb: &mut FrameBuffer, buttons: &mut Vec<HitButton>, hud: &HudState) {
    fb.fill_rect_alpha(0, 0, VIEW_W as i32, VIEW_H as i32, 0xFF06040E, 0.80);
    draw_small_btn(fb, buttons, 8, 8, 76, 14, "◄ CD PLAYER", UiAction::EjectDisc);
    fb.draw_text(concat!("v", env!("CARGO_PKG_VERSION")), VIEW_W as i32 - 46, 11, 1, 0xFF94A3B8);
    fb.draw_text_centered_outlined("SECTOR RAID", VIEW_W as i32 / 2, 44, 4, 0xFFFFE45C, 0xFFD13A2A);
    fb.draw_text_centered("RUN · GUN · SURVIVE", VIEW_W as i32 / 2, 82, 1, 0xFF67E8F9);
    fb.draw_text_centered("BLAST GRUNT, HOPPER, DRONE & BOSSES.", VIEW_W as i32 / 2, 102, 1, 0xFFCBD5E1);
    fb.draw_text_centered("COLLECT PODS FOR SPREAD, LASER & SHIELD.", VIEW_W as i32 / 2, 113, 1, 0xFFCBD5E1);

    draw_pixel_btn(fb, buttons, VIEW_W as i32 / 2, 138, 128, 24, "▶ START GAME", 0xFFFFD166, 0xFF8A4A10, 0xFF2A0D12, UiAction::StartGame);
    fb.draw_text_centered("PRESS ENTER OR TAP TO PLAY", VIEW_W as i32 / 2, 174, 1, 0xFFFEF08A);
    fb.draw_text_centered(&format!("HI-SCORE {:06}", hud.hi.max(0)), VIEW_W as i32 / 2, 192, 1, 0xFF94A3B8);
    fb.draw_text_centered("MOVE A/D OR ←/→  ·  AIM W/S OR ↑/↓  ·  JUMP SPACE  ·  FIRE J/Z", VIEW_W as i32 / 2, 214, 1, 0xFF64748B);
    fb.draw_text_centered("DROP PLATFORMS: ↓+SPACE  ·  PAUSE: ESC/P  ·  CD DECK: TAB", VIEW_W as i32 / 2, 226, 1, 0xFF64748B);
}

pub fn draw_pause_overlay(fb: &mut FrameBuffer, buttons: &mut Vec<HitButton>, hud: &HudState) {
    fb.fill_rect_alpha(0, 0, VIEW_W as i32, VIEW_H as i32, 0xFF06040E, 0.82);
    fb.draw_text_centered_outlined("PAUSED", VIEW_W as i32 / 2, 34, 3, 0xFFFFE45C, 0xFFD13A2A);
    fb.draw_text_centered(&format!("STAGE {:02} — TAKE A BREATH", hud.stage.max(1)), VIEW_W as i32 / 2, 66, 1, 0xFF94A3B8);
    draw_pixel_btn(fb, buttons, VIEW_W as i32 / 2, 86, 140, 19, "▶ RESUME", 0xFFFFD166, 0xFF8A4A10, 0xFF2A0D12, UiAction::Resume);
    draw_pixel_btn(fb, buttons, VIEW_W as i32 / 2, 110, 140, 19, "⚙ CONTROLS", 0xFF1D4ED8, 0xFF0B1E4E, 0xFFE0F2FE, UiAction::OpenControls);
    draw_pixel_btn(fb, buttons, VIEW_W as i32 / 2, 134, 140, 19, "RESTART STAGE", 0xFF2B2450, 0xFF0C0918, 0xFFD9D4F5, UiAction::RestartStage);
    draw_pixel_btn(fb, buttons, VIEW_W as i32 / 2, 158, 140, 19, "QUIT TO TITLE", 0xFFFF6B7A, 0xFF6D0F24, 0xFF23050B, UiAction::ToTitle);
    draw_pixel_btn(fb, buttons, VIEW_W as i32 / 2, 182, 140, 19, "⏏ EJECT TO CD DECK", 0xFF1E3A5F, 0xFF091526, 0xFF67E8F9, UiAction::EjectDisc);
    fb.draw_text_centered("ESC/P: RESUME   R: RESTART   TAB: CD DECK   M: SOUND", VIEW_W as i32 / 2, 214, 1, 0xFF64748B);
}

pub fn draw_clear_overlay(fb: &mut FrameBuffer, buttons: &mut Vec<HitButton>, s: &StageSummary) {
    fb.fill_rect_alpha(0, 0, VIEW_W as i32, VIEW_H as i32, 0xFF06040E, 0.82);
    fb.draw_text_centered(&format!("STAGE {:02} COMPLETE", s.stage.max(1)), VIEW_W as i32 / 2, 40, 1, 0xFF67E8F9);
    fb.draw_text_centered_outlined("STAGE CLEAR!", VIEW_W as i32 / 2, 56, 3, 0xFFFFE45C, 0xFFD13A2A);

    let lx = 160;
    let rx = 320;
    fb.draw_text("SCORE", lx, 96, 1, 0xFF94A3B8);
    fb.draw_text(&format!("{:06}", s.score), rx - 36, 96, 1, 0xFFFEF08A);

    let sec = (s.time.max(0.0).floor() as i32).max(0);
    fb.draw_text("TIME", lx, 110, 1, 0xFF94A3B8);
    fb.draw_text(&format!("{:02}:{:02}", sec / 60, sec % 60), rx - 30, 110, 1, 0xFFA5F3FC);

    fb.draw_text("ARMOR", lx, 124, 1, 0xFF94A3B8);
    fb.draw_text(&format!("{} / {}", s.hp.max(0), MAX_HP), rx - 30, 124, 1, 0xFFF9A8D4);

    fb.draw_text("LIVES", lx, 138, 1, 0xFF94A3B8);
    fb.draw_text(&format!("×{}", s.lives), rx - 18, 138, 1, 0xFF6EE7B7);

    fb.draw_text_centered(&format!("NEXT: STAGE {:02} — LONGER · FASTER · MEANER", s.next_stage), VIEW_W as i32 / 2, 162, 1, 0xFF94A3B8);
    draw_pixel_btn(fb, buttons, VIEW_W as i32 / 2, 182, 136, 24, "NEXT STAGE ▶", 0xFFFFD166, 0xFF8A4A10, 0xFF2A0D12, UiAction::NextStage);
    fb.draw_text_centered("PRESS ENTER TO CONTINUE", VIEW_W as i32 / 2, 218, 1, 0xFFFEF08A);
}

pub fn draw_gameover_overlay(fb: &mut FrameBuffer, buttons: &mut Vec<HitButton>, hud: &HudState) {
    fb.fill_rect_alpha(0, 0, VIEW_W as i32, VIEW_H as i32, 0xFF06040E, 0.84);
    fb.draw_text_centered(&format!("STAGE {:02} — MISSION FAILED", hud.stage.max(1)), VIEW_W as i32 / 2, 46, 1, 0xFFF87171);
    fb.draw_text_centered_outlined("GAME OVER", VIEW_W as i32 / 2, 64, 3, 0xFFFFE45C, 0xFFD13A2A);
    fb.draw_text("SCORE", 160, 108, 1, 0xFF94A3B8);
    fb.draw_text(&format!("{:06}", hud.score), 280, 108, 1, 0xFFFEF08A);
    fb.draw_text("HI-SCORE", 160, 122, 1, 0xFF94A3B8);
    fb.draw_text(&format!("{:06}", hud.hi.max(hud.score)), 280, 122, 1, 0xFFA5F3FC);
    if hud.score > 0 && hud.score >= hud.hi {
        fb.draw_text_centered("★ NEW RECORD ★", VIEW_W as i32 / 2, 142, 1, 0xFFFEF08A);
    }
    draw_pixel_btn(fb, buttons, VIEW_W as i32 / 2 - 70, 166, 124, 24, "↻ CONTINUE", 0xFFFFD166, 0xFF8A4A10, 0xFF2A0D12, UiAction::ContinueGame);
    draw_pixel_btn(fb, buttons, VIEW_W as i32 / 2 + 70, 166, 124, 24, "MAIN MENU", 0xFF2B2450, 0xFF0C0918, 0xFFD9D4F5, UiAction::ToTitle);
    fb.draw_text_centered("ENTER — CONTINUE (SCORE KEPT, 3 LIVES)", VIEW_W as i32 / 2, 204, 1, 0xFF64748B);
}

pub fn draw_gfx_menu(fb: &mut FrameBuffer, buttons: &mut Vec<HitButton>, cursor: usize, gfx: &GfxSettings) {
    fb.fill_rect_alpha(0, 0, VIEW_W as i32, VIEW_H as i32, 0xFF06040E, 0.88);
    let mx = 52;
    let my = 20;
    let mw = VIEW_W as i32 - 104;
    let mh = VIEW_H as i32 - 40;
    fb.fill_rect(mx, my, mw, mh, 0xFF0E0B1C);
    fb.draw_rect_border(mx, my, mw, mh, 0xFF4DE2FF);

    fb.draw_text("GRAPHICS SETTINGS", mx + 12, my + 10, 1, 0xFFFEF08A);
    draw_small_btn(fb, buttons, mx + mw - 54, my + 6, 46, 14, "DONE", UiAction::CloseGfx);

    let presets = [
        (Preset::Low, "LOW"),
        (Preset::Medium, "MED"),
        (Preset::High, "HIGH"),
        (Preset::Ultra, "ULTRA"),
        (Preset::Cinematic, "CINE"),
    ];
    for (idx, (p, name)) in presets.iter().enumerate() {
        let bx = mx + 12 + idx as i32 * 56;
        let active = gfx.preset == *p;
        fb.fill_rect(bx, my + 28, 50, 13, if active { 0xFFFDE047 } else { 0xFF2B2450 });
        fb.draw_rect_border(bx, my + 28, 50, 13, 0xFF08060F);
        fb.draw_text_centered(name, bx + 25, my + 31, 1, if active { 0xFF08060F } else { 0xFFE9E6F7 });
        buttons.push(HitButton { x: bx, y: my + 28, w: 50, h: 13, action: UiAction::Preset(*p) });
    }

    let rows: [(&str, String); 10] = [
        ("DYNAMIC LIGHTS", if gfx.lights == 0 { "OFF".into() } else { format!("{}", gfx.lights) }),
        ("PARTICLES", format!("{}%", (gfx.particles * 100.0).round() as i32)),
        ("TIME OF DAY", format!("{:?}", gfx.time).to_uppercase()),
        ("WEATHER", format!("{:?}", gfx.weather).to_uppercase()),
        ("BLOOM GLOW", if gfx.bloom { "ON" } else { "OFF" }.into()),
        ("WATER REFLECT", if gfx.water { "ON" } else { "OFF" }.into()),
        ("ATMOSPHERIC FOG", if gfx.fog { "ON" } else { "OFF" }.into()),
        ("CRT SCANLINES", if gfx.scanlines { "ON" } else { "OFF" }.into()),
        ("VIGNETTE", if gfx.vignette { "ON" } else { "OFF" }.into()),
        ("FILM GRAIN", if gfx.grain { "ON" } else { "OFF" }.into()),
    ];

    for (i, (label, val)) in rows.iter().enumerate() {
        let ry = my + 50 + i as i32 * 16;
        if i == cursor {
            fb.fill_rect_alpha(mx + 10, ry - 2, mw - 20, 13, 0xFF2B2450, 0.7);
        }
        fb.draw_text(label, mx + 16, ry + 1, 1, 0xFFCBD5E1);
        let vx = mx + mw - 86;
        fb.fill_rect(vx, ry - 1, 72, 11, 0xFF161028);
        fb.draw_rect_border(vx, ry - 1, 72, 11, 0xFF3A3355);
        fb.draw_text_centered(val, vx + 36, ry + 1, 1, 0xFF67E8F9);
        buttons.push(HitButton { x: mx + 10, y: ry - 2, w: mw - 20, h: 13, action: UiAction::CycleGfxRow(i) });
    }

    fb.draw_text_centered("CLICK ROWS OR ↑/↓ + ENTER · ESC TO CLOSE", VIEW_W as i32 / 2, my + mh - 14, 1, 0xFF64748B);
}

pub fn draw_touch_overlay(
    fb: &mut FrameBuffer,
    layout: &TouchLayout,
    visual: &TouchVisualState,
    selected: Option<TouchElement>,
) {
    // 1. Virtual 8-Way Analog Joystick
    let sx = layout.stick.x.round() as i32;
    let sy = layout.stick.y.round() as i32;
    let sr = layout.radius(TouchElement::Stick).round() as i32;
    let stick_sel = selected == Some(TouchElement::Stick);

    fb.fill_circle_alpha(sx, sy, sr, 0xFF12162A, if visual.stick_active || stick_sel { 0.56 } else { 0.36 });
    fb.draw_circle_ring_alpha(
        sx,
        sy,
        sr,
        sr - 2,
        if stick_sel { 0xFFFFE45C } else if visual.stick_active { 0xFF67E8F9 } else { 0xFF4DE2FF },
        if stick_sel || visual.stick_active { 0.92 } else { 0.65 },
    );
    // 8 directional aim ticks around outer base rim
    for step in 0..8 {
        let ang = step as f32 * std::f32::consts::FRAC_PI_4;
        let tick_r = (sr - 5).max(4) as f32;
        let tx = sx + (ang.cos() * tick_r).round() as i32;
        let ty = sy + (ang.sin() * tick_r).round() as i32;
        fb.fill_rect_alpha(tx - 1, ty - 1, 2, 2, 0xFF94A3B8, 0.72);
    }

    // Inner draggable thumb puck
    let knob_r = ((sr as f32) * 0.42).round().max(8.0) as i32;
    let max_travel = (sr - knob_r / 2 - 2).max(4) as f32;
    let kx = sx + (visual.stick_nx * max_travel).round() as i32;
    let ky = sy + (visual.stick_ny * max_travel).round() as i32;
    fb.fill_circle_alpha(kx, ky, knob_r, if visual.stick_active { 0xFF22D3EE } else { 0xFF2B355C }, if visual.stick_active { 0.85 } else { 0.72 });
    fb.draw_circle_ring_alpha(kx, ky, knob_r, knob_r - 2, if visual.stick_active { 0xFFFFFFFF } else { 0xFF67E8F9 }, 0.90);
    if stick_sel {
        fb.draw_circle_ring_alpha(sx, sy, sr + 4, sr + 2, 0xFFFFE45C, 0.90);
        fb.draw_text_centered_outlined("STICK", sx, sy - sr - 10, 1, 0xFFFFE45C, 0xFF06040E);
    }

    // 2. Action Buttons (JUMP + FIRE)
    draw_touch_action_circle(
        fb,
        layout.jump.x.round() as i32,
        layout.jump.y.round() as i32,
        layout.radius(TouchElement::Jump).round() as i32,
        "JUMP",
        0xFF1F86C9,
        0xFF4DE2FF,
        visual.jump_held,
        selected == Some(TouchElement::Jump),
    );
    draw_touch_action_circle(
        fb,
        layout.fire.x.round() as i32,
        layout.fire.y.round() as i32,
        layout.radius(TouchElement::Fire).round() as i32,
        "FIRE",
        0xFFC01834,
        0xFFFF5D6C,
        visual.fire_held,
        selected == Some(TouchElement::Fire),
    );
}

#[allow(clippy::too_many_arguments)]
fn draw_touch_action_circle(
    fb: &mut FrameBuffer,
    cx: i32,
    cy: i32,
    r: i32,
    label: &str,
    fill: u32,
    rim: u32,
    active: bool,
    selected: bool,
) {
    fb.fill_circle_alpha(cx, cy, r, fill, if active { 0.84 } else { 0.52 });
    fb.draw_circle_ring_alpha(cx, cy, r, r - 2, if selected { 0xFFFFE45C } else if active { 0xFFFFFFFF } else { rim }, 0.90);
    if selected {
        fb.draw_circle_ring_alpha(cx, cy, r + 4, r + 2, 0xFFFFE45C, 0.90);
    }
    fb.draw_text_centered_outlined(label, cx, cy - 3, 1, 0xFFFFFFFF, 0xFF06040E);
}

pub fn cycle_gfx_row(gfx: &mut GfxSettings, row: usize) {
    gfx.preset = Preset::Custom;
    match row {
        0 => gfx.lights = match gfx.lights { 0 => 8, 8 => 16, 16 => 24, _ => 0 },
        1 => gfx.particles = if gfx.particles < 0.3 { 0.5 } else if gfx.particles < 0.6 { 0.7 } else if gfx.particles < 0.9 { 1.0 } else { 0.25 },
        2 => gfx.time = match gfx.time { TimeMode::Auto => TimeMode::Day, TimeMode::Day => TimeMode::Sunset, TimeMode::Sunset => TimeMode::Night, TimeMode::Night => TimeMode::Auto },
        3 => gfx.weather = match gfx.weather { WeatherMode::Auto => WeatherMode::Clear, WeatherMode::Clear => WeatherMode::Rain, WeatherMode::Rain => WeatherMode::Snow, WeatherMode::Snow => WeatherMode::Fog, WeatherMode::Fog => WeatherMode::Auto },
        4 => gfx.bloom = !gfx.bloom,
        5 => gfx.water = !gfx.water,
        6 => gfx.fog = !gfx.fog,
        7 => gfx.scanlines = !gfx.scanlines,
        8 => gfx.vignette = !gfx.vignette,
        9 => gfx.grain = !gfx.grain,
        _ => {}
    }
}
