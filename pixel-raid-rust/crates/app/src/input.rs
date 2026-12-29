use macroquad::prelude::*;
use pixel_raid_core::{GameSession, Hotkey, NavKey, VIEW_H, VIEW_W};

pub fn viewport_rect() -> (f32, f32, f32, f32) {
    let sw = screen_width().max(1.0);
    let sh = screen_height().max(1.0);
    let target_aspect = VIEW_W as f32 / VIEW_H as f32;
    let screen_aspect = sw / sh;
    if screen_aspect > target_aspect {
        let h = sh;
        let w = h * target_aspect;
        ((sw - w) * 0.5, 0.0, w, h)
    } else {
        let w = sw;
        let h = w / target_aspect;
        (0.0, (sh - h) * 0.5, w, h)
    }
}

#[inline]
fn to_virtual(sx: f32, sy: f32, vp: (f32, f32, f32, f32)) -> (f32, f32) {
    (((sx - vp.0) / vp.2) * VIEW_W as f32, ((sy - vp.1) / vp.3) * VIEW_H as f32)
}

#[inline]
fn in_box(vx: f32, vy: f32, x: f32, y: f32, w: f32, h: f32) -> bool {
    vx >= x && vx <= x + w && vy >= y && vy <= y + h
}

pub fn poll_app_input(session: &mut GameSession, vp: (f32, f32, f32, f32), fullscreen: &mut bool) {
    // Global hotkeys
    if is_key_pressed(KeyCode::Escape) || is_key_pressed(KeyCode::P) {
        session.on_hotkey(Hotkey::BackOrPause);
    }
    if is_key_pressed(KeyCode::M) {
        session.on_hotkey(Hotkey::ToggleMute);
    }
    if is_key_pressed(KeyCode::G) {
        session.on_hotkey(Hotkey::ToggleGfx);
    }
    if is_key_pressed(KeyCode::T) {
        session.show_touch = !session.show_touch;
    }
    if is_key_pressed(KeyCode::Tab) || is_key_pressed(KeyCode::Backspace) {
        session.on_hotkey(Hotkey::EjectDisc);
    }
    if is_key_pressed(KeyCode::F11) || is_key_pressed(KeyCode::F) {
        *fullscreen = !*fullscreen;
        set_fullscreen(*fullscreen);
    }
    if is_key_pressed(KeyCode::R) {
        session.on_hotkey(Hotkey::Restart);
    }

    // Boot / CD Player / GFX / Overlay navigation
    let was_playing = session.is_playing();
    if is_key_pressed(KeyCode::Up) || is_key_pressed(KeyCode::W) {
        if !was_playing {
            session.on_nav(NavKey::Up);
        }
    }
    if is_key_pressed(KeyCode::Down) || is_key_pressed(KeyCode::S) {
        if !was_playing {
            session.on_nav(NavKey::Down);
        }
    }
    if is_key_pressed(KeyCode::Left) || is_key_pressed(KeyCode::A) {
        if !was_playing {
            session.on_nav(NavKey::Left);
        }
    }
    if is_key_pressed(KeyCode::Right) || is_key_pressed(KeyCode::D) {
        if !was_playing {
            session.on_nav(NavKey::Right);
        }
    }

    let confirm_tap = is_key_pressed(KeyCode::Enter)
        || is_key_pressed(KeyCode::Space)
        || is_key_pressed(KeyCode::K);
    let jump_tap = confirm_tap;

    if was_playing {
        if jump_tap {
            session.on_jump_press();
        }
    } else if confirm_tap {
        session.on_nav(NavKey::Confirm);
    }

    // Touch input (Android / touch screens)
    let touches_list = touches();
    if !touches_list.is_empty() {
        session.show_touch = true;
    }

    let mut touch_left = false;
    let mut touch_right = false;
    let mut touch_up = false;
    let mut touch_down = false;
    let mut touch_jump = false;
    let mut touch_fire = false;

    for t in &touches_list {
        let (vx, vy) = to_virtual(t.position.x, t.position.y, vp);
        if t.phase == TouchPhase::Started {
            let hit = session.click_virtual(vx, vy);
            if hit && !session.is_playing() {
                continue;
            }
        }
        if matches!(t.phase, TouchPhase::Started | TouchPhase::Moved | TouchPhase::Stationary)
            && session.is_playing()
        {
            if in_box(vx, vy, 6.0, 218.0, 44.0, 48.0) {
                touch_left = true;
            }
            if in_box(vx, vy, 50.0, 218.0, 44.0, 48.0) {
                touch_right = true;
            }
            if in_box(vx, vy, 94.0, 210.0, 34.0, 28.0) {
                touch_up = true;
            }
            if in_box(vx, vy, 94.0, 238.0, 34.0, 28.0) {
                touch_down = true;
            }
            if in_box(vx, vy, 378.0, 218.0, 46.0, 48.0) {
                if t.phase == TouchPhase::Started {
                    session.on_jump_press();
                }
                touch_jump = true;
            }
            if in_box(vx, vy, 428.0, 218.0, 46.0, 48.0) {
                touch_fire = true;
            }
        }
    }

    // Desktop / Web mouse clicks
    if is_mouse_button_pressed(MouseButton::Left) && touches_list.is_empty() {
        let (mx, my) = mouse_position();
        let (vx, vy) = to_virtual(mx, my, vp);
        session.click_virtual(vx, vy);
    }

    // Held gameplay movement & fire state (Up/W and Down/S aim; Space/K jump)
    if session.is_playing() {
        session.input.left = is_key_down(KeyCode::Left) || is_key_down(KeyCode::A) || touch_left;
        session.input.right = is_key_down(KeyCode::Right) || is_key_down(KeyCode::D) || touch_right;
        session.input.up = is_key_down(KeyCode::Up) || is_key_down(KeyCode::W) || touch_up;
        session.input.down = is_key_down(KeyCode::Down) || is_key_down(KeyCode::S) || touch_down;
        session.input.jump = is_key_down(KeyCode::Space)
            || is_key_down(KeyCode::K)
            || touch_jump;
        session.input.fire = is_key_down(KeyCode::J)
            || is_key_down(KeyCode::Z)
            || is_key_down(KeyCode::X)
            || is_key_down(KeyCode::LeftShift)
            || is_key_down(KeyCode::RightShift)
            || touch_fire;
    } else {
        session.input = Default::default();
    }
}
