use funtime_common::{
    draw_avatar_mini_face, draw_avatar_portrait, draw_pixel_btn, draw_small_btn, HitButton,
    UiAction, VIEW_H, VIEW_W,
};
use funtime_utilities::FrameBuffer;

use super::{
    ActiveRoomState, RoomLobbyUi, TextFieldFocus, ACT_AVATAR_NEXT, ACT_AVATAR_PREV, ACT_BACK,
    ACT_CARD_BASE, ACT_CHAR_BASE, ACT_CREATE_ROOM, ACT_FOCUS_CODE, ACT_FOCUS_NAME, ACT_JOIN_CODE,
    ACT_KEY_BACK, ACT_KEY_CLEAR, ACT_KEY_DONE, ACT_SCAN, ACT_START_MATCH, ACT_TOGGLE_KEYPAD,
    ACT_TOGGLE_READY, KEYPAD_CHARS,
};

impl RoomLobbyUi {
    pub fn render(&self, fb: &mut FrameBuffer, buttons: &mut Vec<HitButton>) {
        fb.fill_rect(0, 0, VIEW_W as i32, VIEW_H as i32, 0xFF0A0C18);
        for sy in (0..VIEW_H as i32).step_by(3) {
            fb.fill_rect_alpha(0, sy, VIEW_W as i32, 1, 0xFF1E293B, 0.22);
        }

        // Top Header Bar
        fb.fill_rect(0, 0, VIEW_W as i32, 24, 0xFF12162A);
        fb.fill_rect(0, 24, VIEW_W as i32, 1, 0xFF4DE2FF);
        draw_small_btn(
            fb,
            buttons,
            6,
            3,
            64,
            18,
            if self.focus.is_some() && self.show_keypad {
                "◄ CLOSE"
            } else if self.in_room() {
                "◄ LEAVE"
            } else {
                "◄ BACK"
            },
            UiAction::RoomUiAction(ACT_BACK),
        );
        fb.draw_text(
            "CO-OP ROOM CARDS (2-4 PLAYERS · 4-LETTER CODE)",
            78,
            8,
            1,
            0xFF67E8F9,
        );
        draw_small_btn(
            fb,
            buttons,
            VIEW_W as i32 - 44,
            3,
            38,
            18,
            if self.show_keypad { "KB*" } else { "KB" },
            UiAction::RoomUiAction(ACT_TOGGLE_KEYPAD),
        );

        if self.show_keypad && self.focus.is_some() {
            self.render_keypad(fb, buttons);
        } else if let Some(act) = &self.active {
            self.render_in_room(fb, buttons, act);
        } else {
            self.render_browser(fb, buttons);
        }

        // Bottom Status Strip
        fb.fill_rect(0, VIEW_H as i32 - 16, VIEW_W as i32, 16, 0xFF070914);
        let st_col = if self.is_error { 0xFFF87171 } else { 0xFFA5F3FC };
        let clipped: String = self.status.chars().take(74).collect();
        fb.draw_text_centered(&clipped, VIEW_W as i32 / 2, VIEW_H as i32 - 11, 1, st_col);
    }

    fn render_browser(&self, fb: &mut FrameBuffer, buttons: &mut Vec<HitButton>) {
        // Left Panel: Hero + Create Room + 4-Letter Room Code Join (clean, mobile-readable)
        let lx = 8;
        let ly = 29;
        let lw = 202;
        let lh = 219;
        fb.fill_rect(lx, ly, lw, lh, 0xFF101528);
        fb.draw_rect_border(lx, ly, lw, lh, 0xFF2D3558);

        fb.draw_text("YOUR HERO", lx + 8, ly + 7, 1, 0xFFFDE047);

        // Avatar Preview Card
        fb.fill_rect(lx + 8, ly + 19, lw - 16, 44, 0xFF090D19);
        fb.draw_rect_border(lx + 8, ly + 19, lw - 16, 44, self.avatar.accent_color());
        draw_avatar_portrait(fb, lx + 16, ly + 31, 3, self.avatar);
        fb.draw_text(self.avatar.label(), lx + 44, ly + 26, 1, self.avatar.trim_color());
        fb.draw_text("HERO STYLE", lx + 44, ly + 39, 1, 0xFF94A3B8);
        draw_small_btn(fb, buttons, lx + 128, ly + 25, 28, 22, "◄", UiAction::RoomUiAction(ACT_AVATAR_PREV));
        draw_small_btn(fb, buttons, lx + 160, ly + 25, 28, 22, "►", UiAction::RoomUiAction(ACT_AVATAR_NEXT));

        // Player Name Field (touch-friendly height)
        fb.draw_text("NAME:", lx + 8, ly + 76, 1, 0xFFCBD5E1);
        draw_text_box(
            fb,
            buttons,
            lx + 46,
            ly + 70,
            lw - 54,
            20,
            &self.player_name,
            self.focus == Some(TextFieldFocus::Name),
            self.time,
            ACT_FOCUS_NAME,
            1,
        );

        // Big Create Room Button
        draw_pixel_btn(
            fb,
            buttons,
            lx + lw / 2,
            ly + 100,
            lw - 18,
            28,
            "▶ CREATE ROOM",
            0xFFFFD166,
            0xFF8A4A10,
            0xFF2A0D12,
            UiAction::RoomUiAction(ACT_CREATE_ROOM),
        );

        fb.fill_rect(lx + 10, ly + 137, lw - 20, 1, 0xFF2D3558);
        fb.draw_text("4-LETTER ROOM CODE", lx + 8, ly + 146, 1, 0xFF67E8F9);

        // Large 2x-scale 4-letter Room Code box + big JOIN button
        draw_text_box(
            fb,
            buttons,
            lx + 8,
            ly + 162,
            102,
            26,
            if self.join_code.is_empty() { "____" } else { &self.join_code },
            self.focus == Some(TextFieldFocus::RoomCode),
            self.time,
            ACT_FOCUS_CODE,
            2,
        );
        draw_pixel_btn(
            fb,
            buttons,
            lx + 154,
            ly + 162,
            78,
            26,
            "JOIN ▶",
            0xFF38BDF8,
            0xFF0C4A6E,
            0xFF082F49,
            UiAction::RoomUiAction(ACT_JOIN_CODE),
        );

        let scope = if self.relay_url.is_some() {
            "4-LETTER CODE · ANY NETWORK"
        } else {
            "4-LETTER CODE · SAME WI-FI"
        };
        fb.draw_text_centered(scope, lx + lw / 2, ly + 202, 1, 0xFF6EE7B7);

        // Right Panel: Live Room Cards List
        let rx = 216;
        let ry = 29;
        let rw = VIEW_W as i32 - rx - 8;
        let rh = 219;
        fb.fill_rect(rx, ry, rw, rh, 0xFF101528);
        fb.draw_rect_border(rx, ry, rw, rh, 0xFF2D3558);
        fb.draw_text("OPEN ROOM CARDS", rx + 8, ry + 8, 1, 0xFF67E8F9);
        draw_small_btn(fb, buttons, rx + rw - 76, ry + 4, 68, 18, "↻ REFRESH", UiAction::RoomUiAction(ACT_SCAN));

        if self.discovered.is_empty() {
            fb.fill_rect(rx + 10, ry + 30, rw - 20, 178, 0xFF090D19);
            fb.draw_rect_border(rx + 10, ry + 30, rw - 20, 178, 0xFF1E293B);
            fb.draw_text_centered("NO ROOM CARDS FOUND YET", rx + rw / 2, ry + 82, 1, 0xFF94A3B8);
            fb.draw_text_centered("TAP CREATE ROOM FOR A 4-LETTER CODE,", rx + rw / 2, ry + 106, 1, 0xFF64748B);
            fb.draw_text_centered("OR TAP THE CODE BOX & ENTER 4 LETTERS!", rx + rw / 2, ry + 122, 1, 0xFF64748B);
        } else {
            for (i, card) in self.discovered.iter().take(4).enumerate() {
                let cy = ry + 26 + i as i32 * 47;
                let cx = rx + 8;
                let cw = rw - 16;
                let ch = 43;
                let joinable = card.has_open_slot();
                let border = if !joinable {
                    0xFF475569
                } else if card.in_game {
                    0xFFFACC15
                } else {
                    0xFF4DE2FF
                };
                fb.fill_rect(cx, cy, cw, ch, 0xFF090D19);
                fb.draw_rect_border(cx, cy, cw, ch, border);

                fb.fill_rect(cx + 6, cy + 6, 54, 16, 0xFF1E3A5F);
                fb.draw_text_centered(&card.code, cx + 33, cy + 10, 1, 0xFFFFE45C);

                fb.draw_text(&format!("HOST: {}", card.host_name), cx + 66, cy + 7, 1, 0xFFFFFFFF);
                let state_str = if !joinable {
                    "FULL"
                } else if card.in_game {
                    "DROP IN!"
                } else {
                    "OPEN"
                };
                let state_col = if !joinable {
                    0xFFF87171
                } else if card.in_game {
                    0xFFFDE047
                } else {
                    0xFF6EE7B7
                };
                fb.draw_text(
                    &format!("{}/{} PLAYERS · {}", card.player_count(), card.max_players, state_str),
                    cx + 66,
                    cy + 19,
                    1,
                    state_col,
                );

                for (ai, p) in card.players.iter().take(4).enumerate() {
                    draw_avatar_mini_face(fb, cx + 6 + ai as i32 * 10, cy + 29, p.avatar);
                }
                let hint = if !joinable {
                    "ROOM FULL (4/4)"
                } else if card.in_game {
                    "TAP TO JOIN LIVE MISSION"
                } else {
                    "TAP TO JOIN ROOM"
                };
                fb.draw_text(hint, cx + 52, cy + 30, 1, 0xFF94A3B8);

                if joinable {
                    buttons.push(HitButton {
                        x: cx,
                        y: cy,
                        w: cw,
                        h: ch,
                        action: UiAction::RoomUiAction(ACT_CARD_BASE + i as u8),
                    });
                }
            }
        }
    }

    fn render_in_room(&self, fb: &mut FrameBuffer, buttons: &mut Vec<HitButton>, act: &ActiveRoomState) {
        let room = &act.room;
        let bx = 8;
        let by = 28;
        let bw = VIEW_W as i32 - 16;
        let bh = 38;
        fb.fill_rect(bx, by, bw, bh, 0xFF11172E);
        fb.draw_rect_border(bx, by, bw, bh, 0xFF4DE2FF);

        fb.fill_rect(bx + 8, by + 5, 146, 28, 0xFF090D19);
        fb.draw_rect_border(bx + 8, by + 5, 146, 28, 0xFFFFE45C);
        fb.draw_text("ROOM CODE", bx + 14, by + 10, 1, 0xFF67E8F9);
        fb.draw_text(&room.code, bx + 84, by + 11, 2, 0xFFFFE45C);

        fb.draw_text("SHARE THIS 4-LETTER CODE", bx + 162, by + 8, 1, 0xFFCBD5E1);

        let count = room.player_count();
        let (diff_lbl, diff_col) = match count {
            0 | 1 => ("NEED 2-4 PLAYERS · DROP-IN OK", 0xFFF87171),
            2 => ("2P CO-OP · CHALLENGE UP", 0xFF4DE2FF),
            3 => ("3P CO-OP · HARDER ENEMIES", 0xFFFFE45C),
            _ => ("4P CO-OP · MAXIMUM CHALLENGE", 0xFFFF5D6C),
        };
        fb.draw_text(diff_lbl, bx + 162, by + 22, 1, diff_col);

        let ready_cnt = room.ready_count();
        let gate_col = if room.can_start() { 0xFF6EE7B7 } else { 0xFFFBBF24 };
        fb.draw_text(&format!("READY {}/{}", ready_cnt, count), bx + bw - 70, by + 15, 1, gate_col);

        // 2x2 Synced Player Roster Cards
        for slot in 0..4usize {
            let col = slot % 2;
            let row = slot / 2;
            let cx = 8 + col as i32 * 234;
            let cy = 70 + row as i32 * 59;
            let cw = 228;
            let ch = 55;

            if let Some(p) = room.players.iter().find(|m| m.slot as usize == slot && m.connected) {
                let is_you = p.slot == act.local_slot;
                let border = if p.ready {
                    0xFF22C55E
                } else if is_you {
                    p.avatar.accent_color()
                } else {
                    0xFF334155
                };
                fb.fill_rect(cx, cy, cw, ch, 0xFF101528);
                fb.draw_rect_border(cx, cy, cw, ch, border);

                let bob = if p.ready {
                    ((self.time * 8.0 + slot as f32).sin().abs() * 2.0) as i32
                } else {
                    0
                };
                fb.fill_rect(cx + 8, cy + 8, 34, 38, 0xFF090D19);
                fb.draw_rect_border(cx + 8, cy + 8, 34, 38, p.avatar.accent_color());
                draw_avatar_portrait(fb, cx + 16, cy + 17 - bob, 3, p.avatar);

                let mut header = p.name.clone();
                if p.is_host {
                    header.push_str(" [HOST]");
                } else if is_you {
                    header.push_str(" [YOU]");
                }
                fb.draw_text(&header, cx + 48, cy + 10, 1, 0xFFFFFFFF);
                fb.draw_text(
                    &format!("AVATAR: {} · P{}", p.avatar.label(), p.slot + 1),
                    cx + 48,
                    cy + 23,
                    1,
                    p.avatar.trim_color(),
                );

                let pill_fill = if p.ready { 0xFF14532D } else { 0xFF451A03 };
                let pill_fg = if p.ready { 0xFF86EFAC } else { 0xFFFDE047 };
                let pill_txt = if p.ready { "✓ READY TO PLAY" } else { "WAITING..." };
                fb.fill_rect(cx + 48, cy + 35, 118, 13, pill_fill);
                fb.draw_rect_border(cx + 48, cy + 35, 118, 13, border);
                fb.draw_text_centered(pill_txt, cx + 107, cy + 38, 1, pill_fg);
            } else {
                fb.fill_rect(cx, cy, cw, ch, 0xFF090D19);
                fb.draw_rect_border(cx, cy, cw, ch, 0xFF1E293B);
                fb.draw_text_centered(&format!("SLOT P{} — OPEN", slot + 1), cx + cw / 2, cy + 18, 1, 0xFF475569);
                fb.draw_text_centered(&format!("CODE: {}", room.code), cx + cw / 2, cy + 31, 1, 0xFF334155);
            }
        }

        // Bottom Personal Profile Customizer (touch-friendly controls)
        let py = 191;
        fb.fill_rect(8, py, VIEW_W as i32 - 16, 25, 0xFF101528);
        fb.draw_rect_border(8, py, VIEW_W as i32 - 16, 25, 0xFF2D3558);
        fb.draw_text("NAME:", 14, py + 9, 1, 0xFFCBD5E1);
        draw_text_box(
            fb,
            buttons,
            48,
            py + 4,
            116,
            17,
            &self.player_name,
            self.focus == Some(TextFieldFocus::Name),
            self.time,
            ACT_FOCUS_NAME,
            1,
        );
        fb.draw_text("AVATAR:", 172, py + 9, 1, 0xFFCBD5E1);
        draw_small_btn(fb, buttons, 220, py + 4, 24, 17, "◄", UiAction::RoomUiAction(ACT_AVATAR_PREV));
        fb.fill_rect(248, py + 4, 102, 17, 0xFF090D19);
        fb.draw_rect_border(248, py + 4, 102, 17, self.avatar.accent_color());
        draw_avatar_mini_face(fb, 254, py + 9, self.avatar);
        fb.draw_text(self.avatar.label(), 266, py + 9, 1, self.avatar.trim_color());
        draw_small_btn(fb, buttons, 354, py + 4, 24, 17, "►", UiAction::RoomUiAction(ACT_AVATAR_NEXT));
        draw_small_btn(fb, buttons, 386, py + 4, 80, 17, "KEYPAD", UiAction::RoomUiAction(ACT_TOGGLE_KEYPAD));

        // Ready + Host Start Mission Bar
        let ay = 222;
        let is_ready = room
            .players
            .iter()
            .find(|p| p.slot == act.local_slot)
            .is_some_and(|p| p.ready);
        draw_pixel_btn(
            fb,
            buttons,
            80,
            ay,
            142,
            24,
            if is_ready { "✓ READY (UNDO)" } else { "CLICK TO READY" },
            if is_ready { 0xFF22C55E } else { 0xFF38BDF8 },
            0xFF08060F,
            0xFF06040E,
            UiAction::RoomUiAction(ACT_TOGGLE_READY),
        );

        let can_start = act.local_slot == 0 && room.can_start();
        let start_lbl = if act.local_slot != 0 {
            "WAIT FOR HOST START"
        } else if room.can_start() {
            "▶ START MISSION"
        } else {
            room.start_block_reason()
        };
        if can_start {
            draw_pixel_btn(
                fb,
                buttons,
                258,
                ay,
                182,
                24,
                start_lbl,
                0xFFFFD166,
                0xFF8A4A10,
                0xFF2A0D12,
                UiAction::RoomUiAction(ACT_START_MATCH),
            );
        } else {
            fb.fill_rect(167, ay, 182, 24, 0xFF1E293B);
            fb.draw_rect_border(167, ay, 182, 24, 0xFF334155);
            fb.draw_text_centered(start_lbl, 258, ay + 8, 1, 0xFF94A3B8);
            buttons.push(HitButton {
                x: 167,
                y: ay,
                w: 182,
                h: 24,
                action: UiAction::RoomUiAction(ACT_START_MATCH),
            });
        }

        draw_pixel_btn(
            fb,
            buttons,
            416,
            ay,
            112,
            24,
            "◄ LEAVE ROOM",
            0xFFFF6B7A,
            0xFF6D0F24,
            0xFF23050B,
            UiAction::RoomUiAction(ACT_BACK),
        );
    }

    /// Full-panel, large, mobile-readable touch keyboard that never squishes the game viewport.
    fn render_keypad(&self, fb: &mut FrameBuffer, buttons: &mut Vec<HitButton>) {
        let kx = 12;
        let ky = 28;
        let kw = VIEW_W as i32 - 24;
        let kh = 222;
        fb.fill_rect(kx, ky, kw, kh, 0xFF0E1326);
        fb.draw_rect_border(kx, ky, kw, kh, 0xFF4DE2FF);

        let is_code = self.focus == Some(TextFieldFocus::RoomCode);
        let title = if is_code {
            "ENTER 4-LETTER ROOM CODE"
        } else {
            "ENTER YOUR HERO NAME"
        };
        fb.draw_text_centered(title, VIEW_W as i32 / 2, ky + 8, 1, 0xFFFDE047);

        let preview = if is_code {
            let mut spaced = String::new();
            let chars: Vec<char> = self.join_code.chars().collect();
            for slot in 0..4 {
                if slot > 0 {
                    spaced.push(' ');
                }
                spaced.push(*chars.get(slot).unwrap_or(&'_'));
            }
            spaced
        } else if ((self.time * 3.0) as i32 & 1) == 0 {
            format!("{}_", self.player_name)
        } else {
            self.player_name.clone()
        };

        let box_w = if is_code { 190 } else { 250 };
        let box_x = VIEW_W as i32 / 2 - box_w / 2;
        fb.fill_rect(box_x, ky + 21, box_w, 24, 0xFF060914);
        fb.draw_rect_border(box_x, ky + 21, box_w, 24, 0xFFFFE45C);
        fb.draw_text_centered(&preview, VIEW_W as i32 / 2, ky + 26, 2, 0xFFFFFFFF);

        // Large 10x4 key grid (41x26 px keys with generous touch spacing)
        let gx = kx + 10;
        let gy = ky + 52;
        for (i, &ch) in KEYPAD_CHARS.iter().enumerate() {
            if is_code && !ch.is_ascii_alphanumeric() {
                continue;
            }
            let col = (i % 10) as i32;
            let row = (i / 10) as i32;
            let bx = gx + col * 44;
            let by = gy + row * 31;
            let bw = 40;
            let bh = 27;
            let label = if ch == ' ' { "SPC".to_string() } else { ch.to_string() };
            fb.fill_rect(bx, by, bw, bh, 0xFF1D2442);
            fb.draw_rect_border(bx, by, bw, bh, 0xFF3B4978);
            fb.draw_text_centered(&label, bx + bw / 2, by + 6, if ch == ' ' { 1 } else { 2 }, 0xFFF8FAFC);
            buttons.push(HitButton {
                x: bx,
                y: by,
                w: bw,
                h: bh,
                action: UiAction::RoomUiAction(ACT_CHAR_BASE + i as u8),
            });
        }

        // Bottom large touch action buttons
        let ay = ky + 184;
        draw_pixel_btn(
            fb,
            buttons,
            kx + 66,
            ay,
            96,
            26,
            "CLEAR",
            0xFF475569,
            0xFF1E293B,
            0xFFFFFFFF,
            UiAction::RoomUiAction(ACT_KEY_CLEAR),
        );
        draw_pixel_btn(
            fb,
            buttons,
            kx + 174,
            ay,
            96,
            26,
            "◄ DEL",
            0xFF6D28D9,
            0xFF3B0764,
            0xFFFFFFFF,
            UiAction::RoomUiAction(ACT_KEY_BACK),
        );
        if is_code {
            draw_pixel_btn(
                fb,
                buttons,
                kx + 282,
                ay,
                96,
                26,
                "DONE",
                0xFF2B2450,
                0xFF0C0918,
                0xFFE2E8F0,
                UiAction::RoomUiAction(ACT_KEY_DONE),
            );
            draw_pixel_btn(
                fb,
                buttons,
                kx + 392,
                ay,
                104,
                26,
                "JOIN ▶",
                0xFF22C55E,
                0xFF14532D,
                0xFF06040E,
                UiAction::RoomUiAction(ACT_JOIN_CODE),
            );
        } else {
            draw_pixel_btn(
                fb,
                buttons,
                kx + 340,
                ay,
                200,
                26,
                "✓ DONE",
                0xFF22C55E,
                0xFF14532D,
                0xFF06040E,
                UiAction::RoomUiAction(ACT_KEY_DONE),
            );
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn draw_text_box(
    fb: &mut FrameBuffer,
    buttons: &mut Vec<HitButton>,
    x: i32,
    y: i32,
    w: i32,
    h: i32,
    text: &str,
    focused: bool,
    time: f32,
    act: u8,
    scale: i32,
) {
    let border = if focused { 0xFFFFE45C } else { 0xFF334155 };
    fb.fill_rect(x, y, w, h, 0xFF060914);
    fb.draw_rect_border(x, y, w, h, border);
    let char_w = 6 * scale.max(1);
    let max_chars = ((w - 8) / char_w).max(4) as usize;
    let shown: String = if text.len() > max_chars {
        text.chars().skip(text.len() - max_chars).collect()
    } else {
        text.to_string()
    };
    let display = if focused && ((time * 3.0) as i32 & 1 == 0) {
        format!("{}_", shown)
    } else {
        shown
    };
    if scale >= 2 {
        fb.draw_text_centered(&display, x + w / 2, y + (h - 7 * scale) / 2, scale, 0xFFFFFFFF);
    } else {
        fb.draw_text(&display, x + 4, y + (h - 7) / 2, 1, 0xFFFFFFFF);
    }
    buttons.push(HitButton {
        x,
        y,
        w,
        h,
        action: UiAction::RoomUiAction(act),
    });
}
