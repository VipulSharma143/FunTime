use funtime_utilities::FrameBuffer;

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
