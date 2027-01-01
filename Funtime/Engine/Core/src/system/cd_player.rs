use crate::catalog::GAME_CATALOG;
use funtime_common::{HitButton, SaveData, UiAction, VIEW_H, VIEW_W};
use funtime_utilities::FrameBuffer;

const CHASSIS_BG: u32 = 0xFF0A0C18;
const DECK_PANEL: u32 = 0xFF12162A;
const DECK_BORDER: u32 = 0xFF2D3558;
const VFD_BG: u32 = 0xFF090D19;

pub struct CdPlayerUi {
    pub selected: usize,
    pub time: f32,
    pub launch_timer: Option<f32>,
}

impl CdPlayerUi {
    pub fn new(initial_disc: usize) -> Self {
        let len = GAME_CATALOG.len().max(1);
        Self {
            selected: initial_disc % len,
            time: 0.0,
            launch_timer: None,
        }
    }

    pub fn prev_disc(&mut self) {
        if self.launch_timer.is_some() || GAME_CATALOG.is_empty() {
            return;
        }
        let len = GAME_CATALOG.len();
        self.selected = if self.selected == 0 { len - 1 } else { self.selected - 1 };
    }

    pub fn next_disc(&mut self) {
        if self.launch_timer.is_some() || GAME_CATALOG.is_empty() {
            return;
        }
        self.selected = (self.selected + 1) % GAME_CATALOG.len();
    }

    pub fn select_disc(&mut self, index: usize) {
        if self.launch_timer.is_some() || index >= GAME_CATALOG.len() {
            return;
        }
        self.selected = index;
    }

    pub fn begin_launch(&mut self) {
        if self.launch_timer.is_none() {
            self.launch_timer = Some(0.32);
        }
    }

    /// Advances deck animation; returns `Some(disc_index)` when spin-up finishes.
    pub fn step(&mut self, dt: f32) -> Option<usize> {
        self.time += dt;
        if let Some(ref mut t) = self.launch_timer {
            *t -= dt;
            if *t <= 0.0 {
                self.launch_timer = None;
                return Some(self.selected);
            }
        }
        None
    }

    pub fn render(&self, fb: &mut FrameBuffer, buttons: &mut Vec<HitButton>, save: &SaveData) {
        fb.fill_rect(0, 0, VIEW_W as i32, VIEW_H as i32, CHASSIS_BG);
        for sy in (0..VIEW_H as i32).step_by(3) {
            fb.fill_rect_alpha(0, sy, VIEW_W as i32, 1, 0xFF1E293B, 0.22);
        }
        let entry = &GAME_CATALOG[self.selected % GAME_CATALOG.len()];
        let disc = entry.info;

        // Top bezel header
        fb.fill_rect(0, 0, VIEW_W as i32, 24, DECK_PANEL);
        fb.fill_rect(0, 24, VIEW_W as i32, 1, disc.trim_color);
        fb.draw_text(&format!("Funtime v{}", crate::APP_VERSION), 10, 8, 1, 0xFF67E8F9);
        fb.draw_text(
            &format!("DISC {:02}/{:02}", self.selected + 1, GAME_CATALOG.len()),
            118,
            8,
            1,
            0xFFFDE047,
        );

        draw_deck_btn(fb, buttons, VIEW_W as i32 - 210, 5, 48, 15, "NOTES", 0xFF1E3A5F, 0xFF67E8F9, UiAction::OpenChangelog);
        draw_deck_btn(fb, buttons, VIEW_W as i32 - 156, 5, 70, 15, "CONTROLS", 0xFF1D4ED8, 0xFFE0F2FE, UiAction::OpenControls);
        draw_deck_btn(fb, buttons, VIEW_W as i32 - 80, 5, 52, 15, "↻ BOOT", 0xFF232946, 0xFFCBD5E1, UiAction::ReplayBoot);
        draw_deck_btn(
            fb,
            buttons,
            VIEW_W as i32 - 23,
            5,
            15,
            15,
            if save.muted { "X" } else { "M" },
            0xFF232946,
            0xFFFEF08A,
            UiAction::ToggleMute,
        );

        // Disc tray slot tabs (automatically displays all registered GAME_CATALOG entries)
        let mut sx = 10;
        let max_tabs_x = VIEW_W as i32 - 122;
        for (i, item) in GAME_CATALOG.iter().enumerate() {
            let label = format!("{:02} {}", item.info.disc_number, short_title(item.info.title));
            let w = (label.len() as i32 * 6 + 12).max(58);
            if sx + w > max_tabs_x {
                break;
            }
            let active = i == self.selected;
            let fill = if active { item.info.trim_color } else { 0xFF1A1F38 };
            let fg = if active { 0xFF06040E } else { 0xFF94A3B8 };
            draw_deck_btn(fb, buttons, sx, 30, w, 15, &label, fill, fg, UiAction::CdSelectDisc(i));
            sx += w + 6;
        }
        fb.draw_text("+ MORE: games/mod.rs", VIEW_W as i32 - 134, 34, 1, 0xFF475569);

        // Left bay: Open-lid turntable with animated spinning CD
        let bay_x = 10;
        let bay_y = 52;
        let bay_w = 186;
        let bay_h = 186;
        fb.fill_rect(bay_x, bay_y, bay_w, bay_h, DECK_PANEL);
        fb.draw_rect_border(bay_x, bay_y, bay_w, bay_h, DECK_BORDER);

        let cx = bay_x + bay_w / 2;
        let cy = bay_y + 84;
        fb.fill_circle_alpha(cx, cy, 70, disc.trim_color, 0.14);
        fb.fill_circle_alpha(cx, cy, 62, 0xFF060812, 1.0);
        fb.fill_circle_alpha(cx, cy, 60, 0xFF28304A, 1.0);
        fb.fill_circle_alpha(cx, cy, 57, 0xFF080A15, 1.0);

        let launching = self.launch_timer.is_some();
        let spin_rate = if launching { 18.0 } else { 2.4 };
        let badge = format!("D{:02}", disc.disc_number);
        draw_cd_disc(
            fb,
            cx,
            cy,
            52,
            self.time * spin_rate,
            disc.disc_color,
            disc.trim_color,
            disc.accent_color,
            &badge,
            self.time,
        );

        // Optical laser sled & pulsing status indicator below disc
        fb.fill_rect(cx - 3, cy + 54, 6, 18, 0xFF334155);
        let laser_col = if launching || ((self.time * 5.0) as i32 % 2 == 0) {
            0xFFFF4D6A
        } else {
            0xFF4DE2FF
        };
        fb.fill_rect(cx - 1, cy + 56, 2, 3, laser_col);

        let deck_msg = if launching {
            "LOADING DISC..."
        } else {
            "CLICK DISC TO PLAY"
        };
        fb.draw_text_centered(deck_msg, cx, bay_y + bay_h - 16, 1, if launching { 0xFFFFE45C } else { 0xFF94A3B8 });
        buttons.push(HitButton {
            x: cx - 54,
            y: cy - 54,
            w: 108,
            h: 108,
            action: UiAction::CdLaunchDisc,
        });

        // Right bay: VFD cartridge readout card & transport buttons
        let rx = 204;
        let ry = 52;
        let rw = VIEW_W as i32 - rx - 10;
        let rh = 186;
        fb.fill_rect(rx, ry, rw, rh, VFD_BG);
        fb.draw_rect_border(rx, ry, rw, rh, disc.trim_color);

        fb.fill_rect(rx + 8, ry + 8, rw - 16, 14, 0xFF161C34);
        fb.draw_text(&format!("DISC {:02} // {}", disc.disc_number, disc.genre), rx + 13, ry + 11, 1, disc.trim_color);

        // Live animated VFD audio spectrum visualizer bars in upper-right corner
        for bi in 0..9 {
            let phase = (self.time * 7.5 + bi as f32 * 0.85).sin().abs();
            let h = 2 + (phase * 8.0).round() as i32;
            let bar_col = if h > 8 { disc.accent_color } else { disc.trim_color };
            fb.fill_rect(rx + rw - 44 + bi * 4, ry + 19 - h, 2, h, bar_col);
        }

        fb.draw_text_outlined(disc.title, rx + 10, ry + 30, 2, disc.accent_color, 0xFF06040E);
        fb.draw_text(disc.subtitle, rx + 10, ry + 50, 1, 0xFFCBD5E1);

        fb.draw_text(&format!("{}  ·  {}", disc.year, disc.players), rx + 10, ry + 64, 1, 0xFF94A3B8);
        if disc.id == "pixel-raid" {
            fb.draw_text(&format!("HI-SCORE {:06}", save.hi.max(0)), rx + rw - 98, ry + 64, 1, 0xFFFDE047);
        }

        fb.fill_rect(rx + 8, ry + 78, rw - 16, 1, DECK_BORDER);
        draw_wrapped_text(fb, disc.summary, rx + 10, ry + 86, 40, 10, 0xFFE2E8F0);
        fb.fill_rect(rx + 8, ry + 114, rw - 16, 22, 0xFF11162B);
        draw_wrapped_text(fb, disc.controls_hint, rx + 12, ry + 119, 39, 9, 0xFF67E8F9);

        // Transport bar: Prev | Play Disc | Co-op | Next
        let btn_y = ry + 148;
        draw_deck_btn(fb, buttons, rx + 10, btn_y, 44, 24, "◄ PREV", 0xFF232946, 0xFFE2E8F0, UiAction::CdPrevDisc);
        if disc.id == "pixel-raid" {
            draw_deck_btn(
                fb,
                buttons,
                rx + 58,
                btn_y,
                82,
                24,
                if launching { "SPIN..." } else { "▶ SOLO" },
                disc.accent_color,
                0xFF0B0814,
                UiAction::CdLaunchDisc,
            );
            draw_deck_btn(
                fb,
                buttons,
                rx + 144,
                btn_y,
                64,
                24,
                "2-4P ROOM",
                0xFF4DE2FF,
                0xFF08060F,
                UiAction::OpenCoopRooms,
            );
        } else {
            draw_deck_btn(
                fb,
                buttons,
                rx + 58,
                btn_y,
                150,
                24,
                if launching { "SPINNING UP..." } else { "▶ PLAY DISC" },
                disc.accent_color,
                0xFF0B0814,
                UiAction::CdLaunchDisc,
            );
        }
        draw_deck_btn(fb, buttons, rx + 212, btn_y, 44, 24, "NEXT ►", 0xFF232946, 0xFFE2E8F0, UiAction::CdNextDisc);

        // Bottom system guide
        fb.fill_rect(0, VIEW_H as i32 - 22, VIEW_W as i32, 22, 0xFF070914);
        fb.draw_text_centered(
            "←/→: CHANGE DISC  ·  ENTER: PLAY  ·  CONTROLS: REMAP KEYS & STICK",
            VIEW_W as i32 / 2,
            VIEW_H as i32 - 14,
            1,
            0xFF64748B,
        );
    }
}

fn short_title(t: &str) -> &str {
    if t.len() <= 11 { t } else { &t[..11] }
}

fn draw_deck_btn(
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

fn draw_wrapped_text(fb: &mut FrameBuffer, text: &str, x: i32, mut y: i32, max_chars: usize, line_h: i32, color: u32) {
    let mut line = String::new();
    for word in text.split_whitespace() {
        if !line.is_empty() && line.len() + 1 + word.len() > max_chars {
            fb.draw_text(&line, x, y, 1, color);
            y += line_h;
            line.clear();
        }
        if !line.is_empty() {
            line.push(' ');
        }
        line.push_str(word);
    }
    if !line.is_empty() {
        fb.draw_text(&line, x, y, 1, color);
    }
}

/// Renders an animated pixel compact disc centered at `(cx, cy)` with rotating optical sheen.
#[allow(clippy::too_many_arguments)]
pub fn draw_cd_disc(
    fb: &mut FrameBuffer,
    cx: i32,
    cy: i32,
    radius: i32,
    angle: f32,
    disc_color: u32,
    trim_color: u32,
    accent_color: u32,
    badge: &str,
    time: f32,
) {
    let r2 = radius * radius;
    let hub_outer = (radius * 32) / 100;
    let hub_outer2 = hub_outer * hub_outer;
    let hole_r = (radius * 13) / 100;
    let hole_r2 = hole_r * hole_r;
    let label_outer = (radius * 62) / 100;
    let label_outer2 = label_outer * label_outer;

    let d_col = unpack_rgb(disc_color);
    let t_col = unpack_rgb(trim_color);
    let a_col = unpack_rgb(accent_color);
    let cos_a = angle.cos();
    let sin_a = angle.sin();

    for dy in -radius..=radius {
        let dy2 = dy * dy;
        let max_dx = ((r2 - dy2).max(0) as f32).sqrt() as i32;
        let py = cy + dy;
        for dx in -max_dx..=max_dx {
            let d2 = dx * dx + dy2;
            if d2 <= hole_r2 {
                continue;
            }
            let px = cx + dx;
            let px_col = if d2 <= hub_outer2 {
                if ((dx + dy) & 3) == 0 { [180, 192, 212, 255] } else { [226, 232, 240, 255] }
            } else if d2 <= label_outer2 {
                // Painted label art with rotating wedge stripe
                let rx = dx as f32 * cos_a - dy as f32 * sin_a;
                let ry = dx as f32 * sin_a + dy as f32 * cos_a;
                if rx.abs() < 4.0 && ry > 0.0 {
                    [a_col[0], a_col[1], a_col[2], 255]
                } else if d2 > (label_outer - 3) * (label_outer - 3) {
                    [t_col[0], t_col[1], t_col[2], 255]
                } else {
                    [d_col[0], d_col[1], d_col[2], 255]
                }
            } else {
                // Mirror polycarbonate surface with dual rotating iridescence cones
                let dot = (dx as f32 * cos_a + dy as f32 * sin_a).abs() / (radius as f32).max(1.0);
                let ring = ((d2 as f32).sqrt() as i32) % 5 == 0;
                if dot > 0.84 {
                    [240, 250, 255, 255]
                } else if dot > 0.65 {
                    [t_col[0].max(110), t_col[1].max(160), t_col[2].max(200), 255]
                } else if ring {
                    [118, 134, 164, 255]
                } else {
                    [148, 164, 192, 255]
                }
            };
            fb.put_px(px, py, px_col);
        }
    }

    // Orbiting disc glint dot + crisp badge label on upper half
    let orb_a = time * 2.5;
    let gx = cx + (orb_a.cos() * (radius - 5) as f32).round() as i32;
    let gy = cy + (orb_a.sin() * (radius - 5) as f32).round() as i32;
    fb.fill_rect(gx, gy, 2, 2, 0xFFFFFFFF);
    if radius >= 40 {
        fb.draw_text_centered_outlined(badge, cx, cy - 19, 1, 0xFFFFFFFF, 0xFF06040E);
    }
}

#[inline]
fn unpack_rgb(c: u32) -> [u8; 3] {
    [((c >> 16) & 0xFF) as u8, ((c >> 8) & 0xFF) as u8, (c & 0xFF) as u8]
}
