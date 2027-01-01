use funtime_utilities::FrameBuffer;

use crate::constants::{MAX_HP, MAX_LIVES, START_HP, START_LIVES};
use crate::controls::{TouchElement, TouchLayout, TouchVisualState};
use crate::types::Preset;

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
    OpenChangelog,
    CloseChangelog,
    ChangelogPrev,
    ChangelogNext,
    CycleWeapon,
    OpenCoopRooms,
    RoomUiAction(u8),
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
        px >= self.x as f32
            && px <= (self.x + self.w) as f32
            && py >= self.y as f32
            && py <= (self.y + self.h) as f32
    }
}

pub const HERO_FACE_ICON: &[&str] = &[".kkkk.", "krrrrk", "kssssk", "kspspk", "kssssk", "kwwwwk"];
pub const VIPER_SHIP_ICON: &[&str] = &["..##..", "..##..", ".####.", "######", "#.##.#"];

/// Shared HUD animation tracker for smooth health loss and life-loss feedback across both games.
#[derive(Debug, Clone, Copy)]
pub struct HudVfx {
    pub visual_hp: f32,
    pub hp_loss_t: f32,
    pub life_lost_t: f32,
    last_hp: i32,
    last_lives: i32,
}

impl Default for HudVfx {
    fn default() -> Self {
        Self::new(START_HP, START_LIVES)
    }
}

impl HudVfx {
    pub fn new(hp: i32, lives: i32) -> Self {
        let clamped_hp = hp.clamp(0, MAX_HP);
        Self {
            visual_hp: clamped_hp as f32,
            hp_loss_t: 0.0,
            life_lost_t: 0.0,
            last_hp: clamped_hp,
            last_lives: lives.clamp(0, MAX_LIVES),
        }
    }

    pub fn reset(&mut self, hp: i32, lives: i32) {
        *self = Self::new(hp, lives);
    }

    pub fn update(&mut self, dt: f32, hp: i32, lives: i32) {
        let clamped_hp = hp.clamp(0, MAX_HP);
        let clamped_lives = lives.clamp(0, MAX_LIVES);
        if clamped_lives < self.last_lives {
            self.life_lost_t = 1.6;
            self.hp_loss_t = 0.0;
            self.visual_hp = clamped_hp as f32;
        } else if clamped_hp < self.last_hp {
            self.hp_loss_t = 0.45;
        }
        self.last_hp = clamped_hp;
        self.last_lives = clamped_lives;

        let target = clamped_hp as f32;
        if self.visual_hp > target {
            self.visual_hp = (self.visual_hp - dt * 2.5).max(target);
        } else {
            self.visual_hp = target;
        }
        self.hp_loss_t = (self.hp_loss_t - dt).max(0.0);
        self.life_lost_t = (self.life_lost_t - dt).max(0.0);
    }

    /// Renders exactly `MAX_HP` (`3`) health hearts with smooth drain animation on damage.
    #[allow(clippy::too_many_arguments)]
    pub fn draw_hearts(
        &self,
        fb: &mut FrameBuffer,
        x: i32,
        y: i32,
        spacing: i32,
        hp: i32,
        full_col: u32,
        empty_col: u32,
    ) {
        let clamped = hp.clamp(0, MAX_HP);
        let glyph = icon_glyph("heart");
        let shake_y = if self.hp_loss_t > 0.0 && ((self.hp_loss_t * 36.0) as i32 & 1 == 0) {
            -1
        } else {
            0
        };
        for i in 0..MAX_HP {
            let hx = x + i * spacing;
            let hy = y + if i == clamped && self.hp_loss_t > 0.0 { shake_y } else { 0 };
            if i < clamped {
                fb.draw_bitmap_icon(glyph, hx, hy, 1, full_col);
            } else if (i as f32) < self.visual_hp {
                fb.draw_bitmap_icon(glyph, hx, hy, 1, empty_col);
                let frac = (self.visual_hp - i as f32).clamp(0.0, 1.0);
                let rows = ((glyph.len() as f32) * frac).ceil() as usize;
                let drain_col = if ((self.hp_loss_t * 24.0) as i32 & 1) == 0 {
                    0xFFFFFFFF
                } else {
                    0xFFFFE45C
                };
                for (ry, row) in glyph.iter().enumerate().take(rows.min(glyph.len())) {
                    for (rx, ch) in row.chars().enumerate() {
                        if ch != '.' {
                            fb.fill_rect(hx + rx as i32, hy + ry as i32, 1, 1, drain_col);
                        }
                    }
                }
            } else {
                fb.draw_bitmap_icon(glyph, hx, hy, 1, empty_col);
            }
        }
    }

    /// Renders crisp lives counter badge separately from hearts, pulsing clearly on life loss.
    pub fn draw_lives_badge(
        &self,
        fb: &mut FrameBuffer,
        x: i32,
        y: i32,
        icon: &[&str],
        icon_col: u32,
        lives: i32,
        warn_below: bool,
    ) {
        let clamped_lives = lives.clamp(0, MAX_LIVES);
        let lost_flash = self.life_lost_t > 0.0 && ((self.life_lost_t * 14.0) as i32 & 1 == 0);
        if self.life_lost_t > 0.0 {
            let alpha = (self.life_lost_t / 1.6).clamp(0.0, 0.85);
            fb.fill_rect_alpha(
                x - 3,
                y - 2,
                32,
                11,
                if lost_flash { 0xFFFF3B5C } else { 0xFFFF9A3C },
                alpha * 0.55,
            );
            let msg_y = if warn_below { y + 12 } else { y - 10 };
            fb.draw_text_outlined("-1 LIFE", x - 4, msg_y, 1, 0xFFFF5D6C, 0xFF06040E);
        }
        fb.draw_bitmap_icon(icon, x, y, 1, if lost_flash { 0xFFFFFFFF } else { icon_col });
        fb.draw_text_outlined(
            &format!("×{}", clamped_lives),
            x + 10,
            y,
            1,
            if lost_flash { 0xFFFFE45C } else { 0xFFFFFFFF },
            0xFF06040E,
        );
    }
}

pub fn icon_glyph(name: &str) -> &'static [&'static str] {
    match name {
        "plus" => &[".###.", "#####", "#####", "#####", ".###."],
        "S" => &["####.", "#....", "####.", "....#", "####."],
        "L" => &["#....", "#....", "#....", "#....", "#####"],
        "R" => &["####.", "#...#", "####.", "#.#..", "#..#."],
        "shield" => &["#####", "#...#", "#...#", ".#.#.", "..#.."],
        "heart" => &[".#.#.", "#####", "#####", ".###.", "..#.."],
        _ => &[".###.", "#####", "#####", "#####", ".###."],
    }
}

pub fn draw_small_btn(
    fb: &mut FrameBuffer,
    buttons: &mut Vec<HitButton>,
    x: i32,
    y: i32,
    w: i32,
    h: i32,
    label: &str,
    action: UiAction,
) {
    fb.fill_rect_alpha(x, y, w, h, 0xFF2B2450, 0.92);
    fb.draw_rect_border(x, y, w, h, 0xFF08060F);
    fb.draw_text_centered(label, x + w / 2, y + (h - 7) / 2, 1, 0xFFE9E6F7);
    buttons.push(HitButton { x, y, w, h, action });
}

#[allow(clippy::too_many_arguments)]
pub fn draw_pixel_btn(
    fb: &mut FrameBuffer,
    buttons: &mut Vec<HitButton>,
    cx: i32,
    y: i32,
    w: i32,
    h: i32,
    label: &str,
    fill: u32,
    shadow: u32,
    fg: u32,
    action: UiAction,
) {
    let x = cx - w / 2;
    fb.fill_rect(x, y + 3, w, h, shadow);
    fb.fill_rect(x, y, w, h, fill);
    fb.draw_rect_border(x, y, w, h, 0xFF08060F);
    fb.draw_text_centered(label, cx, y + (h - 7) / 2, 1, fg);
    buttons.push(HitButton { x, y, w, h, action });
}

pub fn draw_touch_overlay(
    fb: &mut FrameBuffer,
    layout: &TouchLayout,
    visual: &TouchVisualState,
    selected: Option<TouchElement>,
) {
    let sx = layout.stick.x.round() as i32;
    let sy = layout.stick.y.round() as i32;
    let sr = layout.radius(TouchElement::Stick).round() as i32;
    let stick_sel = selected == Some(TouchElement::Stick);

    fb.fill_circle_alpha(
        sx,
        sy,
        sr,
        0xFF12162A,
        if visual.stick_active || stick_sel { 0.56 } else { 0.36 },
    );
    fb.draw_circle_ring_alpha(
        sx,
        sy,
        sr,
        sr - 2,
        if stick_sel {
            0xFFFFE45C
        } else if visual.stick_active {
            0xFF67E8F9
        } else {
            0xFF4DE2FF
        },
        if stick_sel || visual.stick_active { 0.92 } else { 0.65 },
    );

    for step in 0..8 {
        let ang = step as f32 * std::f32::consts::FRAC_PI_4;
        let tick_r = (sr - 5).max(4) as f32;
        let tx = sx + (ang.cos() * tick_r).round() as i32;
        let ty = sy + (ang.sin() * tick_r).round() as i32;
        fb.fill_rect_alpha(tx - 1, ty - 1, 2, 2, 0xFF94A3B8, 0.72);
    }

    let knob_r = ((sr as f32) * 0.42).round().max(8.0) as i32;
    let max_travel = (sr - knob_r / 2 - 2).max(4) as f32;
    let kx = sx + (visual.stick_nx * max_travel).round() as i32;
    let ky = sy + (visual.stick_ny * max_travel).round() as i32;
    fb.fill_circle_alpha(
        kx,
        ky,
        knob_r,
        if visual.stick_active { 0xFF22D3EE } else { 0xFF2B355C },
        if visual.stick_active { 0.85 } else { 0.72 },
    );
    fb.draw_circle_ring_alpha(
        kx,
        ky,
        knob_r,
        knob_r - 2,
        if visual.stick_active { 0xFFFFFFFF } else { 0xFF67E8F9 },
        0.90,
    );
    if stick_sel {
        fb.draw_circle_ring_alpha(sx, sy, sr + 4, sr + 2, 0xFFFFE45C, 0.90);
        fb.draw_text_centered_outlined("STICK", sx, sy - sr - 10, 1, 0xFFFFE45C, 0xFF06040E);
    }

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
    fb.draw_circle_ring_alpha(
        cx,
        cy,
        r,
        r - 2,
        if selected {
            0xFFFFE45C
        } else if active {
            0xFFFFFFFF
        } else {
            rim
        },
        0.90,
    );
    if selected {
        fb.draw_circle_ring_alpha(cx, cy, r + 4, r + 2, 0xFFFFE45C, 0.90);
    }
    fb.draw_text_centered_outlined(label, cx, cy - 3, 1, 0xFFFFFFFF, 0xFF06040E);
}
