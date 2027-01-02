use funtime_common::{
    draw_avatar_mini_face, draw_avatar_portrait, draw_pixel_btn, draw_small_btn, HitButton,
    UiAction, VIEW_H, VIEW_W,
};
use funtime_utilities::FrameBuffer;

use super::{
    ActiveRoomState, RoomLobbyUi, TextFieldFocus, ACT_AVATAR_NEXT, ACT_AVATAR_PREV, ACT_BACK,
    ACT_CARD_BASE, ACT_CHAR_BASE, ACT_CLEAR_RELAY, ACT_COPY_CARD, ACT_CREATE_ROOM,
    ACT_FOCUS_CODE, ACT_FOCUS_NAME, ACT_FOCUS_RELAY, ACT_JOIN_CODE, ACT_KEY_BACK, ACT_KEY_DONE,
    ACT_PASTE_CODE, ACT_SCAN, ACT_START_MATCH, ACT_TOGGLE_KEYPAD, ACT_TOGGLE_READY, KEYPAD_CHARS,
};
use crate::net::format_room_card_share;

impl RoomLobbyUi {
    pub fn render(&self, fb: &mut FrameBuffer, buttons: &mut Vec<HitButton>) {
        fb.fill_rect(0, 0, VIEW_W as i32, VIEW_H as i32, 0xFF0A0C18);
        for sy in (0..VIEW_H as i32).step_by(3) {
            fb.fill_rect_alpha(0, sy, VIEW_W as i32, 1, 0xFF1E293B, 0.22);
        }

        // Top Header Bar
        fb.fill_rect(0, 0, VIEW_W as i32, 22, 0xFF12162A);
        fb.fill_rect(0, 22, VIEW_W as i32, 1, 0xFF4DE2FF);
        draw_small_btn(
            fb,
            buttons,
            6,
            4,
            56,
            14,
            if self.in_room() { "◄ LEAVE" } else { "◄ BACK" },
            UiAction::RoomUiAction(ACT_BACK),
        );
        fb.draw_text(
            "CO-OP ROOM CARDS (2-4 PLAYERS · ANYTIME)",
            70,
            7,
            1,
            0xFF67E8F9,
        );
        draw_small_btn(
            fb,
            buttons,
            VIEW_W as i32 - 40,
            4,
            34,
            14,
            if self.show_keypad { "KB*" } else { "KB" },
            UiAction::RoomUiAction(ACT_TOGGLE_KEYPAD),
        );

        if let Some(act) = &self.active {
            self.render_in_room(fb, buttons, act);
        } else {
            self.render_browser(fb, buttons);
        }

        if self.show_keypad && self.focus.is_some() {
            self.render_keypad(fb, buttons);
        }

        // Bottom Status Strip
        fb.fill_rect(0, VIEW_H as i32 - 16, VIEW_W as i32, 16, 0xFF070914);
        let st_col = if self.is_error { 0xFFF87171 } else { 0xFFA5F3FC };
        let clipped: String = self.status.chars().take(74).collect();
        fb.draw_text_centered(&clipped, VIEW_W as i32 / 2, VIEW_H as i32 - 11, 1, st_col);
    }

    fn render_browser(&self, fb: &mut FrameBuffer, buttons: &mut Vec<HitButton>) {
        // Left Panel: Hero + Create Room + Join by Code/Card + Relay URL
        let lx = 8;
        let ly = 28;
        let lw = 198;
        let lh = 220;
        fb.fill_rect(lx, ly, lw, lh, 0xFF101528);
        fb.draw_rect_border(lx, ly, lw, lh, 0xFF2D3558);

        fb.draw_text("YOUR HERO", lx + 8, ly + 7, 1, 0xFFFDE047);

        // Avatar Preview Card
        fb.fill_rect(lx + 8, ly + 18, lw - 16, 40, 0xFF090D19);
        fb.draw_rect_border(lx + 8, ly + 18, lw - 16, 40, self.avatar.accent_color());
        draw_avatar_portrait(fb, lx + 16, ly + 29, 3, self.avatar);
        fb.draw_text(self.avatar.label(), lx + 44, ly + 24, 1, self.avatar.trim_color());
        fb.draw_text("HERO STYLE", lx + 44, ly + 36, 1, 0xFF94A3B8);
        draw_small_btn(fb, buttons, lx + 128, ly + 24, 22, 16, "◄", UiAction::RoomUiAction(ACT_AVATAR_PREV));
        draw_small_btn(fb, buttons, lx + 156, ly + 24, 22, 16, "►", UiAction::RoomUiAction(ACT_AVATAR_NEXT));

        // Player Name Field
        fb.draw_text("NAME:", lx + 8, ly + 68, 1, 0xFFCBD5E1);
        draw_text_box(
            fb,
            buttons,
            lx + 46,
            ly + 64,
            lw - 54,
            16,
            &self.player_name,
            self.focus == Some(TextFieldFocus::Name),
            self.time,
            ACT_FOCUS_NAME,
        );

        // Big Create Room Button
        draw_pixel_btn(
            fb,
            buttons,
            lx + lw / 2,
            ly + 88,
            lw - 20,
            24,
            "▶ CREATE ROOM",
            0xFFFFD166,
            0xFF8A4A10,
            0xFF2A0D12,
            UiAction::RoomUiAction(ACT_CREATE_ROOM),
        );

        fb.fill_rect(lx + 10, ly + 120, lw - 20, 1, 0xFF2D3558);
        fb.draw_text("ROOM CODE / CARD", lx + 8, ly + 127, 1, 0xFF67E8F9);
        draw_small_btn(fb, buttons, lx + lw - 48, ly + 125, 40, 12, "PASTE", UiAction::RoomUiAction(ACT_PASTE_CODE));

        draw_text_box(
            fb,
            buttons,
            lx + 8,
            ly + 141,
            110,
            20,
            if self.join_code.is_empty() { "CODE / @IP" } else { &self.join_code },
            self.focus == Some(TextFieldFocus::RoomCode),
            self.time,
            ACT_FOCUS_CODE,
        );
        draw_pixel_btn(
            fb,
            buttons,
            lx + 157,
            ly + 141,
            66,
            20,
            "JOIN ▶",
            0xFF38BDF8,
            0xFF0C4A6E,
            0xFF082F49,
            UiAction::RoomUiAction(ACT_JOIN_CODE),
        );

        fb.fill_rect(lx + 10, ly + 170, lw - 20, 1, 0xFF2D3558);
        fb.draw_text("RELAY:", lx + 8, ly + 178, 1, 0xFF94A3B8);
        draw_text_box(
            fb,
            buttons,
            lx + 46,
            ly + 174,
            lw - 78,
            15,
            if self.relay_input.is_empty() { "AUTO (LAN+UPNP)" } else { &self.relay_input },
            self.focus == Some(TextFieldFocus::RelayUrl),
            self.time,
            ACT_FOCUS_RELAY,
        );
        draw_small_btn(fb, buttons, lx + lw - 28, ly + 174, 20, 15, "X", UiAction::RoomUiAction(ACT_CLEAR_RELAY));

        let scope = if self.relay_url.is_some() {
            "ONLINE RELAY · ANYWHERE ANYTIME"
        } else {
            "LAN + UPNP · OR CODE@IP:PORT"
        };
        fb.draw_text(scope, lx + 8, ly + 201, 1, 0xFF6EE7B7);

        // Right Panel: Live Room Cards List
        let rx = 212;
        let ry = 28;
        let rw = VIEW_W as i32 - rx - 8;
        let rh = 220;
        fb.fill_rect(rx, ry, rw, rh, 0xFF101528);
        fb.draw_rect_border(rx, ry, rw, rh, 0xFF2D3558);
        fb.draw_text("OPEN ROOM CARDS (CLICK JOIN)", rx + 8, ry + 7, 1, 0xFF67E8F9);
        draw_small_btn(fb, buttons, rx + rw - 68, ry + 4, 60, 14, "↻ REFRESH", UiAction::RoomUiAction(ACT_SCAN));

        if self.discovered.is_empty() {
            fb.fill_rect(rx + 10, ry + 30, rw - 20, 174, 0xFF090D19);
            fb.draw_rect_border(rx + 10, ry + 30, rw - 20, 174, 0xFF1E293B);
            fb.draw_text_centered("NO OPEN ROOMS FOUND YET", rx + rw / 2, ry + 74, 1, 0xFF94A3B8);
            fb.draw_text_centered("CREATE A ROOM TO GET A ROOM CARD,", rx + rw / 2, ry + 98, 1, 0xFF64748B);
            fb.draw_text_centered("OR ENTER/PASTE CODE OR CODE@IP:PORT", rx + rw / 2, ry + 112, 1, 0xFF64748B);
            fb.draw_text_centered("DROP-IN WORKS EVEN MID-GAME!", rx + rw / 2, ry + 134, 1, 0xFF4DE2FF);
        } else {
            for (i, card) in self.discovered.iter().take(4).enumerate() {
                let cy = ry + 24 + i as i32 * 47;
                let cx = rx + 8;
                let cw = rw - 16;
                let ch = 42;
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

                fb.fill_rect(cx + 6, cy + 6, 48, 14, 0xFF1E3A5F);
                fb.draw_text_centered(&card.code, cx + 30, cy + 9, 1, 0xFFFFE45C);

                fb.draw_text(&format!("HOST: {}", card.host_name), cx + 60, cy + 7, 1, 0xFFFFFFFF);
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
                    cx + 60,
                    cy + 18,
                    1,
                    state_col,
                );

                for (ai, p) in card.players.iter().take(4).enumerate() {
                    draw_avatar_mini_face(fb, cx + 6 + ai as i32 * 10, cy + 28, p.avatar);
                }
                let hint = if !joinable {
                    "ROOM FULL (4/4)"
                } else if card.in_game {
                    "TAP TO JOIN LIVE MISSION"
                } else {
                    "TAP TO JOIN ROOM"
                };
                fb.draw_text(hint, cx + 52, cy + 29, 1, 0xFF94A3B8);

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
        let by = 27;
        let bw = VIEW_W as i32 - 16;
        let bh = 38;
        fb.fill_rect(bx, by, bw, bh, 0xFF11172E);
        fb.draw_rect_border(bx, by, bw, bh, 0xFF4DE2FF);

        fb.fill_rect(bx + 8, by + 6, 134, 26, 0xFF090D19);
        fb.draw_rect_border(bx + 8, by + 6, 134, 26, 0xFFFFE45C);
        fb.draw_text("ROOM CODE", bx + 14, by + 9, 1, 0xFF67E8F9);
        fb.draw_text(&room.code, bx + 80, by + 10, 2, 0xFFFFE45C);

        let share_card = format_room_card_share(room, self.relay_url.as_deref());
        let share_lbl: String = format!("CARD: {}", share_card).chars().take(29).collect();
        fb.draw_text(&share_lbl, bx + 148, by + 8, 1, 0xFFCBD5E1);

        let count = room.player_count();
        let (diff_lbl, diff_col) = match count {
            0 | 1 => ("NEED 2-4 PLAYERS · DROP-IN OK", 0xFFF87171),
            2 => ("2P CO-OP · CHALLENGE UP", 0xFF4DE2FF),
            3 => ("3P CO-OP · HARDER ENEMIES", 0xFFFFE45C),
            _ => ("4P CO-OP · MAXIMUM CHALLENGE", 0xFFFF5D6C),
        };
        fb.draw_text(diff_lbl, bx + 148, by + 22, 1, diff_col);

        draw_small_btn(fb, buttons, bx + bw - 144, by + 6, 68, 14, "COPY CARD", UiAction::RoomUiAction(ACT_COPY_CARD));

        let ready_cnt = room.ready_count();
        let gate_col = if room.can_start() { 0xFF6EE7B7 } else { 0xFFFBBF24 };
        fb.draw_text(&format!("READY {}/{}", ready_cnt, count), bx + bw - 68, by + 15, 1, gate_col);

        // 2x2 Synced Player Roster Cards
        for slot in 0..4usize {
            let col = slot % 2;
            let row = slot / 2;
            let cx = 8 + col as i32 * 234;
            let cy = 70 + row as i32 * 60;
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

        // Bottom Personal Profile Customizer (visible & live synced on all screens)
        let py = 194;
        fb.fill_rect(8, py, VIEW_W as i32 - 16, 22, 0xFF101528);
        fb.draw_rect_border(8, py, VIEW_W as i32 - 16, 22, 0xFF2D3558);
        fb.draw_text("NAME:", 14, py + 7, 1, 0xFFCBD5E1);
        draw_text_box(
            fb,
            buttons,
            48,
            py + 3,
            106,
            15,
            &self.player_name,
            self.focus == Some(TextFieldFocus::Name),
            self.time,
            ACT_FOCUS_NAME,
        );
        fb.draw_text("AVATAR:", 164, py + 7, 1, 0xFFCBD5E1);
        draw_small_btn(fb, buttons, 212, py + 4, 20, 14, "◄", UiAction::RoomUiAction(ACT_AVATAR_PREV));
        fb.fill_rect(236, py + 3, 98, 15, 0xFF090D19);
        fb.draw_rect_border(236, py + 3, 98, 15, self.avatar.accent_color());
        draw_avatar_mini_face(fb, 241, py + 8, self.avatar);
        fb.draw_text(self.avatar.label(), 252, py + 7, 1, self.avatar.trim_color());
        draw_small_btn(fb, buttons, 338, py + 4, 20, 14, "►", UiAction::RoomUiAction(ACT_AVATAR_NEXT));
        draw_small_btn(fb, buttons, 366, py + 4, 98, 14, "LIVE SYNC", UiAction::RoomUiAction(ACT_TOGGLE_KEYPAD));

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
            if is_ready { "✓ READY (CLICK UNDO)" } else { "CLICK TO READY" },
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

    fn render_keypad(&self, fb: &mut FrameBuffer, buttons: &mut Vec<HitButton>) {
        let kx = 14;
        let ky = 108;
        let kw = VIEW_W as i32 - 28;
        let kh = 84;
        fb.fill_rect(kx, ky, kw, kh, 0xFF0E1326);
        fb.draw_rect_border(kx, ky, kw, kh, 0xFF4DE2FF);
        for (i, &ch) in KEYPAD_CHARS.iter().enumerate() {
            let col = i % 15;
            let row = i / 15;
            let bx = kx + 6 + col as i32 * 29;
            let by = ky + 6 + row as i32 * 18;
            let label = ch.to_string();
            draw_small_btn(fb, buttons, bx, by, 26, 15, &label, UiAction::RoomUiAction(ACT_CHAR_BASE + i as u8));
        }
        draw_small_btn(fb, buttons, kx + kw - 192, ky + 62, 58, 15, "PASTE", UiAction::RoomUiAction(ACT_PASTE_CODE));
        draw_small_btn(fb, buttons, kx + kw - 128, ky + 62, 58, 15, "BACK", UiAction::RoomUiAction(ACT_KEY_BACK));
        draw_small_btn(fb, buttons, kx + kw - 64, ky + 62, 58, 15, "DONE", UiAction::RoomUiAction(ACT_KEY_DONE));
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
) {
    let border = if focused { 0xFFFFE45C } else { 0xFF334155 };
    fb.fill_rect(x, y, w, h, 0xFF060914);
    fb.draw_rect_border(x, y, w, h, border);
    let max_chars = ((w - 8) / 6).max(4) as usize;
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
    fb.draw_text(&display, x + 4, y + (h - 7) / 2, 1, 0xFFFFFFFF);
    buttons.push(HitButton {
        x,
        y,
        w,
        h,
        action: UiAction::RoomUiAction(act),
    });
}
