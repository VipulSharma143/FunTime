use macroquad::prelude::*;
use funtime_core::{
    ControlKey, GameSession, Hotkey, NavKey, TouchElement, TouchVisualState, VIEW_H, VIEW_W,
};

#[derive(Default)]
pub struct AppInputState {
    pub fullscreen: bool,
    stick_touch_id: Option<u64>,
    editor_drag_elem: Option<TouchElement>,
    editor_drag_touch_id: Option<u64>,
    editor_drag_offset: (f32, f32),
    clicked_touch_ids: Vec<u64>,
}

fn dispatch_touch_tap(session: &mut GameSession, t: &Touch, vp: (f32, f32, f32, f32), state: &mut AppInputState) -> bool {
    let (vx, vy) = to_virtual(t.position.x, t.position.y, vp);
    match t.phase {
        TouchPhase::Started => {
            if !state.clicked_touch_ids.contains(&t.id) {
                state.clicked_touch_ids.push(t.id);
            }
            session.show_touch = true;
            session.click_virtual(vx, vy)
        }
        TouchPhase::Ended | TouchPhase::Cancelled => {
            let was_clicked = state.clicked_touch_ids.iter().position(|&id| id == t.id);
            if let Some(pos) = was_clicked {
                state.clicked_touch_ids.remove(pos);
                false
            } else {
                // Fast tap where Started+Ended arrived in the same frame before polling
                session.show_touch = true;
                t.phase == TouchPhase::Ended && session.click_virtual(vx, vy)
            }
        }
        _ => false,
    }
}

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

fn to_macroquad_key(key: ControlKey) -> Option<KeyCode> {
    Some(match key {
        ControlKey::A => KeyCode::A, ControlKey::B => KeyCode::B, ControlKey::C => KeyCode::C,
        ControlKey::D => KeyCode::D, ControlKey::E => KeyCode::E, ControlKey::F => KeyCode::F,
        ControlKey::G => KeyCode::G, ControlKey::H => KeyCode::H, ControlKey::I => KeyCode::I,
        ControlKey::J => KeyCode::J, ControlKey::K => KeyCode::K, ControlKey::L => KeyCode::L,
        ControlKey::M => KeyCode::M, ControlKey::N => KeyCode::N, ControlKey::O => KeyCode::O,
        ControlKey::P => KeyCode::P, ControlKey::Q => KeyCode::Q, ControlKey::R => KeyCode::R,
        ControlKey::S => KeyCode::S, ControlKey::T => KeyCode::T, ControlKey::U => KeyCode::U,
        ControlKey::V => KeyCode::V, ControlKey::W => KeyCode::W, ControlKey::X => KeyCode::X,
        ControlKey::Y => KeyCode::Y, ControlKey::Z => KeyCode::Z,
        ControlKey::Num0 => KeyCode::Key0, ControlKey::Num1 => KeyCode::Key1,
        ControlKey::Num2 => KeyCode::Key2, ControlKey::Num3 => KeyCode::Key3,
        ControlKey::Num4 => KeyCode::Key4, ControlKey::Num5 => KeyCode::Key5,
        ControlKey::Num6 => KeyCode::Key6, ControlKey::Num7 => KeyCode::Key7,
        ControlKey::Num8 => KeyCode::Key8, ControlKey::Num9 => KeyCode::Key9,
        ControlKey::Left => KeyCode::Left, ControlKey::Right => KeyCode::Right,
        ControlKey::Up => KeyCode::Up, ControlKey::Down => KeyCode::Down,
        ControlKey::Space => KeyCode::Space, ControlKey::Enter => KeyCode::Enter,
        ControlKey::LShift => KeyCode::LeftShift, ControlKey::RShift => KeyCode::RightShift,
        ControlKey::Ctrl => KeyCode::LeftControl, ControlKey::Tab => KeyCode::Tab,
        ControlKey::Backspace => KeyCode::Backspace, ControlKey::Comma => KeyCode::Comma,
        ControlKey::Period => KeyCode::Period, ControlKey::Slash => KeyCode::Slash,
        ControlKey::Semicolon => KeyCode::Semicolon, ControlKey::None => return None,
    })
}

const CAPTURE_CANDIDATES: &[ControlKey] = &[
    ControlKey::A, ControlKey::B, ControlKey::C, ControlKey::D, ControlKey::E, ControlKey::F,
    ControlKey::G, ControlKey::H, ControlKey::I, ControlKey::J, ControlKey::K, ControlKey::L,
    ControlKey::M, ControlKey::N, ControlKey::O, ControlKey::P, ControlKey::Q, ControlKey::R,
    ControlKey::S, ControlKey::T, ControlKey::U, ControlKey::V, ControlKey::W, ControlKey::X,
    ControlKey::Y, ControlKey::Z,
    ControlKey::Num0, ControlKey::Num1, ControlKey::Num2, ControlKey::Num3, ControlKey::Num4,
    ControlKey::Num5, ControlKey::Num6, ControlKey::Num7, ControlKey::Num8, ControlKey::Num9,
    ControlKey::Left, ControlKey::Right, ControlKey::Up, ControlKey::Down,
    ControlKey::Space, ControlKey::Enter, ControlKey::LShift, ControlKey::RShift,
    ControlKey::Ctrl, ControlKey::Comma, ControlKey::Period, ControlKey::Slash, ControlKey::Semicolon,
];

fn poll_captured_key() -> Option<ControlKey> {
    if is_key_pressed(KeyCode::Backspace) || is_key_pressed(KeyCode::Delete) {
        return Some(ControlKey::None);
    }
    for &cand in CAPTURE_CANDIDATES {
        if let Some(kc) = to_macroquad_key(cand) {
            if is_key_pressed(kc) {
                return Some(cand);
            }
        }
    }
    None
}

#[inline]
fn is_binding_down(primary: ControlKey, alt: ControlKey) -> bool {
    to_macroquad_key(primary).is_some_and(is_key_down)
        || to_macroquad_key(alt).is_some_and(is_key_down)
}

#[inline]
fn is_binding_pressed(primary: ControlKey, alt: ControlKey) -> bool {
    to_macroquad_key(primary).is_some_and(is_key_pressed)
        || to_macroquad_key(alt).is_some_and(is_key_pressed)
}

fn handle_touch_editor_input(
    session: &mut GameSession,
    vp: (f32, f32, f32, f32),
    touches_list: &[Touch],
    state: &mut AppInputState,
) {
    let (_, layout) = match session.editor_touch_layout() {
        Some(v) => v,
        None => return,
    };

    if !touches_list.is_empty() {
        session.show_touch = true;
        for t in touches_list {
            let (vx, vy) = to_virtual(t.position.x, t.position.y, vp);
            match t.phase {
                TouchPhase::Started => {
                    if session.click_virtual(vx, vy) {
                        state.editor_drag_elem = None;
                        state.editor_drag_touch_id = None;
                        continue;
                    }
                    for elem in [TouchElement::Fire, TouchElement::Jump, TouchElement::Stick] {
                        if layout.hit_test(vx, vy, elem, 10.0) {
                            let pad = layout.pad(elem);
                            session.select_touch_element(elem);
                            state.editor_drag_elem = Some(elem);
                            state.editor_drag_touch_id = Some(t.id);
                            state.editor_drag_offset = (pad.x - vx, pad.y - vy);
                            break;
                        }
                    }
                }
                TouchPhase::Moved => {
                    if let (Some(elem), Some(drag_id)) = (state.editor_drag_elem, state.editor_drag_touch_id) {
                        if drag_id == t.id {
                            session.move_touch_element(
                                elem,
                                vx + state.editor_drag_offset.0,
                                vy + state.editor_drag_offset.1,
                            );
                        }
                    }
                }
                TouchPhase::Ended | TouchPhase::Cancelled => {
                    if state.editor_drag_touch_id == Some(t.id) {
                        state.editor_drag_elem = None;
                        state.editor_drag_touch_id = None;
                        session.save();
                    }
                }
                TouchPhase::Stationary => {}
            }
        }
        return;
    }

    // Mouse dragging fallback for desktop / WebAssembly Touch Layout editor
    let (mx, my) = mouse_position();
    let (vx, vy) = to_virtual(mx, my, vp);
    if is_mouse_button_pressed(MouseButton::Left) {
        if session.click_virtual(vx, vy) {
            state.editor_drag_elem = None;
            state.editor_drag_touch_id = None;
            return;
        }
        for elem in [TouchElement::Fire, TouchElement::Jump, TouchElement::Stick] {
            if layout.hit_test(vx, vy, elem, 10.0) {
                let pad = layout.pad(elem);
                session.select_touch_element(elem);
                state.editor_drag_elem = Some(elem);
                state.editor_drag_touch_id = None;
                state.editor_drag_offset = (pad.x - vx, pad.y - vy);
                break;
            }
        }
    } else if is_mouse_button_down(MouseButton::Left) {
        if let Some(elem) = state.editor_drag_elem {
            if state.editor_drag_touch_id.is_none() {
                session.move_touch_element(
                    elem,
                    vx + state.editor_drag_offset.0,
                    vy + state.editor_drag_offset.1,
                );
            }
        }
    } else if is_mouse_button_released(MouseButton::Left) && state.editor_drag_elem.is_some() {
        state.editor_drag_elem = None;
        session.save();
    }

    let (_, wy) = mouse_wheel();
    if wy.abs() > 0.01 {
        session.on_nav(if wy > 0.0 { NavKey::Up } else { NavKey::Down });
    }
}

pub fn poll_app_input(session: &mut GameSession, vp: (f32, f32, f32, f32), state: &mut AppInputState) {
    let touches_list = touches();
    if !touches_list.is_empty() {
        session.show_touch = true;
    }

    // 1. Key Capture Mode inside Controls Settings
    if session.is_capturing_key() {
        if is_key_pressed(KeyCode::Escape) {
            session.cancel_key_capture();
            return;
        }
        if let Some(k) = poll_captured_key() {
            session.assign_captured_key(k);
        }
        session.input = Default::default();
        return;
    }

    // 2. Text input mode for Room Card Lobby (physical keyboard + full-panel touch keypad)
    if session.is_text_input_active() {
        let ctrl_or_cmd = is_key_down(KeyCode::LeftControl)
            || is_key_down(KeyCode::RightControl)
            || is_key_down(KeyCode::LeftSuper)
            || is_key_down(KeyCode::RightSuper);
        if ctrl_or_cmd && is_key_pressed(KeyCode::V) {
            if let Some(clip) = macroquad::miniquad::window::clipboard_get() {
                session.paste_text(&clip);
            }
        }
        while let Some(ch) = get_char_pressed() {
            if ch == '\x08' || ch == '\x7f' {
                session.on_text_backspace();
            } else if ch == '\r' || ch == '\n' {
                session.on_nav(NavKey::Confirm);
            } else if !ctrl_or_cmd {
                session.on_text_char(ch);
            }
        }
        if is_key_pressed(KeyCode::Backspace) {
            session.on_text_backspace();
        }
        if is_key_pressed(KeyCode::Escape) || is_key_pressed(KeyCode::Enter) {
            session.on_nav(NavKey::Confirm);
        }
        if is_mouse_button_pressed(MouseButton::Left) && touches_list.is_empty() {
            let (mx, my) = mouse_position();
            let (vx, vy) = to_virtual(mx, my, vp);
            session.click_virtual(vx, vy);
        }
        for t in &touches_list {
            dispatch_touch_tap(session, t, vp, state);
        }
        session.input = Default::default();
        return;
    }

    // 2b. Touch & Joystick Layout Drag/Resize Editor
    if session.is_touch_editor_open() {
        if is_key_pressed(KeyCode::Escape) {
            session.close_controls();
            return;
        }
        if is_key_pressed(KeyCode::Up) {
            session.on_nav(NavKey::Up);
        } else if is_key_pressed(KeyCode::Down) {
            session.on_nav(NavKey::Down);
        } else if is_key_pressed(KeyCode::Left) {
            session.on_nav(NavKey::Left);
        } else if is_key_pressed(KeyCode::Right) {
            session.on_nav(NavKey::Right);
        } else if is_key_pressed(KeyCode::Enter) {
            session.on_nav(NavKey::Confirm);
        }
        handle_touch_editor_input(session, vp, &touches_list, state);
        session.input = Default::default();
        return;
    }

    let active_kb = session.active_controls().keys;
    let playing = session.is_playing();

    // Global hotkeys (letter hotkeys step aside during gameplay if mapped to a custom control)
    if is_key_pressed(KeyCode::Escape)
        || (is_key_pressed(KeyCode::P) && !(playing && active_kb.uses_key(ControlKey::P)))
    {
        session.on_hotkey(Hotkey::BackOrPause);
    }
    if is_key_pressed(KeyCode::M) && !(playing && active_kb.uses_key(ControlKey::M)) {
        session.on_hotkey(Hotkey::ToggleMute);
    }
    if is_key_pressed(KeyCode::G) && !(playing && active_kb.uses_key(ControlKey::G)) {
        session.on_hotkey(Hotkey::ToggleGfx);
    }
    if is_key_pressed(KeyCode::T) && !(playing && active_kb.uses_key(ControlKey::T)) {
        session.show_touch = !session.show_touch;
    }
    if is_key_pressed(KeyCode::Tab)
        || (is_key_pressed(KeyCode::Backspace) && !session.is_controls_open())
    {
        session.on_hotkey(Hotkey::EjectDisc);
    }
    if is_key_pressed(KeyCode::F11) || (is_key_pressed(KeyCode::F) && !playing) {
        state.fullscreen = !state.fullscreen;
        set_fullscreen(state.fullscreen);
    }
    if is_key_pressed(KeyCode::R) && !playing {
        session.on_hotkey(Hotkey::Restart);
    }
    if is_key_pressed(KeyCode::C) && session.in_cd_player() && !session.is_controls_open() {
        session.open_controls();
    }
    if is_key_pressed(KeyCode::E) && playing && !active_kb.uses_key(ControlKey::E) {
        session.on_hotkey(Hotkey::CycleWeapon);
    }

    // Menu / CD Player / Controls navigation
    let was_playing = session.is_playing();
    if !was_playing {
        if is_key_pressed(KeyCode::Up) || is_key_pressed(KeyCode::W) {
            session.on_nav(NavKey::Up);
        }
        if is_key_pressed(KeyCode::Down) || is_key_pressed(KeyCode::S) {
            session.on_nav(NavKey::Down);
        }
        if is_key_pressed(KeyCode::Left) || is_key_pressed(KeyCode::A) {
            session.on_nav(NavKey::Left);
        }
        if is_key_pressed(KeyCode::Right) || is_key_pressed(KeyCode::D) {
            session.on_nav(NavKey::Right);
        }
        if is_key_pressed(KeyCode::Enter)
            || is_key_pressed(KeyCode::Space)
            || is_key_pressed(KeyCode::K)
        {
            session.on_nav(NavKey::Confirm);
        }
    }

    // Touch input (Android & touch displays): Analog Virtual Joystick + Movable/Scalable Buttons
    if !touches_list.is_empty() {
        session.show_touch = true;
    }

    let active_controls = session.active_controls();
    let touch_cfg = &active_controls.touch;
    let kb = &active_controls.keys;

    let mut touch_left = false;
    let mut touch_right = false;
    let mut touch_up = false;
    let mut touch_down = false;
    let mut touch_jump = false;
    let mut touch_fire = false;
    let mut stick_active = false;
    let mut stick_nx = 0.0f32;
    let mut stick_ny = 0.0f32;

    for t in &touches_list {
        let (vx, vy) = to_virtual(t.position.x, t.position.y, vp);
        if matches!(t.phase, TouchPhase::Started | TouchPhase::Ended | TouchPhase::Cancelled) {
            let hit = dispatch_touch_tap(session, t, vp, state);
            if hit && !session.is_playing() {
                continue;
            }
        }
        if !session.is_playing() {
            if matches!(t.phase, TouchPhase::Ended | TouchPhase::Cancelled)
                && state.stick_touch_id == Some(t.id)
            {
                state.stick_touch_id = None;
            }
            continue;
        }

        match t.phase {
            TouchPhase::Ended | TouchPhase::Cancelled => {
                if state.stick_touch_id == Some(t.id) {
                    state.stick_touch_id = None;
                }
            }
            TouchPhase::Started => {
                if touch_cfg.hit_test(vx, vy, TouchElement::Jump, 8.0) {
                    session.on_jump_press();
                    touch_jump = true;
                } else if touch_cfg.hit_test(vx, vy, TouchElement::Fire, 8.0) {
                    touch_fire = true;
                } else if state.stick_touch_id.is_none()
                    && touch_cfg.hit_test(vx, vy, TouchElement::Stick, 22.0)
                {
                    state.stick_touch_id = Some(t.id);
                }
            }
            TouchPhase::Moved | TouchPhase::Stationary => {
                if state.stick_touch_id != Some(t.id) {
                    if touch_cfg.hit_test(vx, vy, TouchElement::Jump, 8.0) {
                        touch_jump = true;
                    } else if touch_cfg.hit_test(vx, vy, TouchElement::Fire, 8.0) {
                        touch_fire = true;
                    } else if state.stick_touch_id.is_none()
                        && touch_cfg.hit_test(vx, vy, TouchElement::Stick, 16.0)
                    {
                        state.stick_touch_id = Some(t.id);
                    }
                }
            }
        }

        if state.stick_touch_id == Some(t.id)
            && matches!(t.phase, TouchPhase::Started | TouchPhase::Moved | TouchPhase::Stationary)
        {
            let r = touch_cfg.radius(TouchElement::Stick).max(1.0);
            let mut nx = (vx - touch_cfg.stick.x) / r;
            let mut ny = (vy - touch_cfg.stick.y) / r;
            let len = (nx * nx + ny * ny).sqrt();
            if len > 1.0 {
                nx /= len;
                ny /= len;
            }
            stick_active = true;
            stick_nx = nx;
            stick_ny = ny;
            let (sl, sr, su, sd) = touch_cfg.stick_directions(nx, ny);
            touch_left |= sl;
            touch_right |= sr;
            touch_up |= su;
            touch_down |= sd;
        }
    }

    session.set_touch_visual(TouchVisualState {
        stick_active,
        stick_nx,
        stick_ny,
        jump_held: touch_jump,
        fire_held: touch_fire,
    });

    // Desktop / Web mouse clicks
    if is_mouse_button_pressed(MouseButton::Left) && touches_list.is_empty() {
        let (mx, my) = mouse_position();
        let (vx, vy) = to_virtual(mx, my, vp);
        session.click_virtual(vx, vy);
    }

    // Per-game customizable keyboard bindings + multi-touch joystick
    if session.is_playing() {
        if is_binding_pressed(kb.jump, kb.jump_alt) {
            session.on_jump_press();
        }
        session.input.left = is_binding_down(kb.left, kb.left_alt) || touch_left;
        session.input.right = is_binding_down(kb.right, kb.right_alt) || touch_right;
        session.input.up = is_binding_down(kb.up, kb.up_alt) || touch_up;
        session.input.down = is_binding_down(kb.down, kb.down_alt) || touch_down;
        session.input.jump = is_binding_down(kb.jump, kb.jump_alt) || touch_jump;
        session.input.fire = is_binding_down(kb.fire, kb.fire_alt) || touch_fire;
    } else {
        state.stick_touch_id = None;
        session.input = Default::default();
    }
}
