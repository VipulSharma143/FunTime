use crate::constants::{VIEW_H, VIEW_W};
use crate::controls::{BindAction, GameControls, TouchElement, TouchVisualState};
use crate::games::GAME_CATALOG;
use crate::renderer::ui::draw_touch_overlay;
use crate::renderer::{FrameBuffer, HitButton, UiAction};
use crate::session::SaveData;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ControlsTab {
    Keyboard,
    Touch,
}

/// Interactive per-game Controls Settings overlay (shared across Main Menu and Pause Screen).
pub struct ControlsMenu {
    pub disc_index: usize,
    pub tab: ControlsTab,
    pub key_cursor: usize,
    pub key_alt: bool,
    pub capturing: Option<(BindAction, bool)>,
    pub selected_elem: TouchElement,
}

impl ControlsMenu {
    pub fn new(disc_index: usize, prefer_touch: bool) -> Self {
        let len = GAME_CATALOG.len().max(1);
        Self {
            disc_index: disc_index % len,
            tab: if prefer_touch { ControlsTab::Touch } else { ControlsTab::Keyboard },
            key_cursor: 0,
            key_alt: false,
            capturing: None,
            selected_elem: TouchElement::Stick,
        }
    }

    pub fn active_disc_id(&self) -> &'static str {
        GAME_CATALOG[self.disc_index % GAME_CATALOG.len()].info.id
    }

    pub fn prev_game(&mut self) {
        self.capturing = None;
        let len = GAME_CATALOG.len();
        self.disc_index = if self.disc_index == 0 { len - 1 } else { self.disc_index - 1 };
    }

    pub fn next_game(&mut self) {
        self.capturing = None;
        self.disc_index = (self.disc_index + 1) % GAME_CATALOG.len();
    }

    pub fn render(&self, fb: &mut FrameBuffer, buttons: &mut Vec<HitButton>, save: &SaveData) {
        let entry = &GAME_CATALOG[self.disc_index % GAME_CATALOG.len()];
        let disc = entry.info;
        let controls = save.controls_for_disc(disc.id);

        match self.tab {
            ControlsTab::Keyboard => self.render_keyboard_tab(fb, buttons, disc, &controls),
            ControlsTab::Touch => self.render_touch_editor_tab(fb, buttons, disc, &controls),
        }
    }

    fn render_keyboard_tab(
        &self,
        fb: &mut FrameBuffer,
        buttons: &mut Vec<HitButton>,
        disc: &crate::arcade::DiscInfo,
        controls: &GameControls,
    ) {
        fb.fill_rect_alpha(0, 0, VIEW_W as i32, VIEW_H as i32, 0xFF06040E, 0.90);
        let mx = 34;
        let my = 16;
        let mw = VIEW_W as i32 - 68;
        let mh = VIEW_H as i32 - 32;
        fb.fill_rect(mx, my, mw, mh, 0xFF0E0B1C);
        fb.draw_rect_border(mx, my, mw, mh, 0xFF4DE2FF);

        fb.draw_text("CONTROLS SETTINGS", mx + 12, my + 10, 1, 0xFFFEF08A);
        draw_btn(fb, buttons, mx + mw - 54, my + 6, 46, 14, "DONE", 0xFF1E3A5F, 0xFFE0F2FE, UiAction::CloseControls);

        // Per-game selector row
        let gy = my + 26;
        draw_btn(fb, buttons, mx + 12, gy, 24, 15, "◄", 0xFF232946, 0xFFE2E8F0, UiAction::ControlsPrevGame);
        fb.fill_rect(mx + 40, gy, 210, 15, 0xFF161C34);
        fb.draw_rect_border(mx + 40, gy, 210, 15, disc.trim_color);
        fb.draw_text_centered(
            &format!("GAME {:02}: {}", disc.disc_number, disc.title),
            mx + 145,
            gy + 4,
            1,
            disc.accent_color,
        );
        draw_btn(fb, buttons, mx + 254, gy, 24, 15, "►", 0xFF232946, 0xFFE2E8F0, UiAction::ControlsNextGame);

        // Mode Tabs (Keyboard / Touch)
        draw_btn(fb, buttons, mx + mw - 122, gy, 54, 15, "KEYS", 0xFFFDE047, 0xFF06040E, UiAction::ControlsTabKeyboard);
        draw_btn(fb, buttons, mx + mw - 64, gy, 56, 15, "TOUCH", 0xFF1E293B, 0xFFCBD5E1, UiAction::ControlsTabTouch);

        fb.draw_text("ACTION", mx + 16, gy + 24, 1, 0xFF94A3B8);
        fb.draw_text_centered("PRIMARY KEY", mx + 236, gy + 24, 1, 0xFF94A3B8);
        fb.draw_text_centered("ALT KEY", mx + 332, gy + 24, 1, 0xFF94A3B8);

        for (i, action) in BindAction::ALL.iter().enumerate() {
            let ry = gy + 38 + i as i32 * 21;
            let row_sel = i == self.key_cursor;
            if row_sel {
                fb.fill_rect_alpha(mx + 10, ry - 2, mw - 20, 18, 0xFF2B2450, 0.72);
            }
            fb.draw_text(action.label(), mx + 16, ry + 3, 1, 0xFFE2E8F0);

            for (slot_idx, is_alt) in [(0usize, false), (1usize, true)] {
                let bx = if slot_idx == 0 { mx + 196 } else { mx + 292 };
                let is_cap = self.capturing == Some((*action, is_alt));
                let is_focus = row_sel && self.key_alt == is_alt;
                let klabel = if is_cap {
                    "PRESS KEY..."
                } else {
                    controls.keys.get(*action, is_alt).label()
                };
                let fill = if is_cap {
                    0xFFFDE047
                } else if is_focus {
                    0xFF1E3A5F
                } else {
                    0xFF161028
                };
                let fg = if is_cap { 0xFF06040E } else { 0xFF67E8F9 };
                draw_btn(
                    fb,
                    buttons,
                    bx,
                    ry,
                    82,
                    14,
                    klabel,
                    fill,
                    fg,
                    UiAction::ControlsBindSlot { row: i, alt: is_alt },
                );
            }
        }

        let by = my + mh - 36;
        draw_btn(fb, buttons, mx + 12, by, 106, 15, "⇄ SWAP L/R KEYS", 0xFF232946, 0xFF67E8F9, UiAction::ControlsSwapKeysLR);
        draw_btn(fb, buttons, mx + mw - 118, by, 106, 15, "↺ RESET DEFAULTS", 0xFF450A0A, 0xFFFCA5A5, UiAction::ControlsResetGame);

        fb.draw_text_centered(
            "CLICK OR ENTER TO REBIND · BKSP CLEARS ALT · ESC CLOSES",
            VIEW_W as i32 / 2,
            my + mh - 13,
            1,
            0xFF64748B,
        );
    }

    fn render_touch_editor_tab(
        &self,
        fb: &mut FrameBuffer,
        buttons: &mut Vec<HitButton>,
        disc: &crate::arcade::DiscInfo,
        controls: &GameControls,
    ) {
        // Subtle arena grid background matching playfield scale
        fb.fill_rect(0, 0, VIEW_W as i32, VIEW_H as i32, 0xFF07060F);
        for gx in (0..VIEW_W as i32).step_by(24) {
            fb.fill_rect_alpha(gx, 0, 1, VIEW_H as i32, 0xFF1E293B, 0.35);
        }
        for gy in (0..VIEW_H as i32).step_by(24) {
            fb.fill_rect_alpha(0, gy, VIEW_W as i32, 1, 0xFF1E293B, 0.35);
        }

        // Render live customizable virtual joystick + Jump & Fire pads cleanly
        let preview_vis = TouchVisualState {
            stick_active: true,
            stick_nx: 0.45,
            stick_ny: -0.35,
            jump_held: false,
            fire_held: false,
        };
        draw_touch_overlay(fb, &controls.touch, &preview_vis, Some(self.selected_elem));

        // If any control is dragged high near the top bar, dock the editor toolbar cleanly at the bottom
        let any_top = controls.touch.stick.y < 86.0
            || controls.touch.jump.y < 86.0
            || controls.touch.fire.y < 86.0;
        let bar_y = if any_top { VIEW_H as i32 - 54 } else { 0 };

        fb.fill_rect_alpha(0, bar_y, VIEW_W as i32, 54, 0xFF0E0B1C, 0.94);
        fb.fill_rect(0, if any_top { bar_y } else { 53 }, VIEW_W as i32, 1, 0xFF4DE2FF);

        // Row 1: Game Picker + Keyboard Tab + Done
        let r1 = bar_y + 4;
        draw_btn(fb, buttons, 6, r1, 20, 16, "◄", 0xFF232946, 0xFFE2E8F0, UiAction::ControlsPrevGame);
        fb.fill_rect(28, r1, 166, 16, 0xFF161C34);
        fb.draw_rect_border(28, r1, 166, 16, disc.trim_color);
        fb.draw_text_centered(
            &format!("{:02}: {}", disc.disc_number, disc.title),
            111,
            r1 + 4,
            1,
            disc.accent_color,
        );
        draw_btn(fb, buttons, 196, r1, 20, 16, "►", 0xFF232946, 0xFFE2E8F0, UiAction::ControlsNextGame);

        draw_btn(fb, buttons, 224, r1, 50, 16, "KEYS", 0xFF1E293B, 0xFFCBD5E1, UiAction::ControlsTabKeyboard);
        draw_btn(fb, buttons, 278, r1, 52, 16, "TOUCH", 0xFFFDE047, 0xFF06040E, UiAction::ControlsTabTouch);
        draw_btn(fb, buttons, VIEW_W as i32 - 52, r1, 46, 16, "DONE", 0xFF1E3A5F, 0xFFE0F2FE, UiAction::CloseControls);

        // Row 2: Element selection + Shrink / Enlarge + L/R Mirror + Button Swap + Invert X + Reset
        let r2 = bar_y + 26;
        let sel_pad = controls.touch.pad(self.selected_elem);
        let pct = (sel_pad.scale * 100.0).round() as i32;

        // Clickable element pills
        for (idx, elem, bx, bw, label) in [
            (0, TouchElement::Stick, 6, 44, "STICK"),
            (1, TouchElement::Jump, 52, 38, "JUMP"),
            (2, TouchElement::Fire, 92, 36, "FIRE"),
        ] {
            let _ = idx;
            let active = self.selected_elem == elem;
            draw_btn(
                fb,
                buttons,
                bx,
                r2,
                bw,
                16,
                label,
                if active { 0xFF22D3EE } else { 0xFF1A1F38 },
                if active { 0xFF06040E } else { 0xFFCBD5E1 },
                UiAction::TouchSelectElement(elem),
            );
        }

        draw_btn(fb, buttons, 134, r2, 30, 16, &format!("-"), 0xFF232946, 0xFFE2E8F0, UiAction::TouchScaleDelta(-1));
        fb.fill_rect(166, r2, 34, 16, 0xFF12162A);
        fb.draw_rect_border(166, r2, 34, 16, 0xFF334155);
        fb.draw_text_centered(&format!("{pct}%"), 183, r2 + 4, 1, 0xFFFFE45C);
        draw_btn(fb, buttons, 202, r2, 30, 16, "+", 0xFF232946, 0xFFE2E8F0, UiAction::TouchScaleDelta(1));

        draw_btn(fb, buttons, 238, r2, 34, 16, "ALL-", 0xFF1E293B, 0xFFCBD5E1, UiAction::TouchScaleAllDelta(-1));
        draw_btn(fb, buttons, 274, r2, 34, 16, "ALL+", 0xFF1E293B, 0xFFCBD5E1, UiAction::TouchScaleAllDelta(1));

        draw_btn(fb, buttons, 314, r2, 54, 16, "SWAP L/R", 0xFF1D4ED8, 0xFFE0F2FE, UiAction::TouchSwapSides);
        draw_btn(fb, buttons, 370, r2, 32, 16, "J⇄F", 0xFF2B2450, 0xFFE9E6F7, UiAction::TouchSwapJumpFire);
        draw_btn(
            fb,
            buttons,
            404,
            r2,
            34,
            16,
            if controls.touch.invert_x { "INVX" } else { "STD" },
            if controls.touch.invert_x { 0xFFD97706 } else { 0xFF232946 },
            0xFFFFFFFF,
            UiAction::TouchToggleInvertX,
        );
        draw_btn(fb, buttons, 440, r2, 34, 16, "RST", 0xFF450A0A, 0xFFFCA5A5, UiAction::ControlsResetGame);

        if !any_top {
            fb.draw_text_centered(
                "DRAG JOYSTICK OR BUTTONS ANYWHERE ON SCREEN TO MOVE · +/- TO RESIZE",
                VIEW_W as i32 / 2,
                62,
                1,
                0xFF94A3B8,
            );
        } else {
            fb.draw_text_centered(
                "DRAG JOYSTICK OR BUTTONS ANYWHERE ON SCREEN TO MOVE · +/- TO RESIZE",
                VIEW_W as i32 / 2,
                VIEW_H as i32 - 66,
                1,
                0xFF94A3B8,
            );
        }
    }
}

fn draw_btn(
    fb: &mut FrameBuffer,
    buttons: &mut Vec<HitButton>,
    x: i32,
    y: i32,
    w: i32,
    h: i32,
    label: &str,
    fill: u32,
    fg: u32,
    action: UiAction,
) {
    fb.fill_rect(x, y, w, h, fill);
    fb.draw_rect_border(x, y, w, h, 0xFF06040E);
    fb.draw_text_centered(label, x + w / 2, y + (h - 7) / 2, 1, fg);
    buttons.push(HitButton { x, y, w, h, action });
}
