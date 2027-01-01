use std::io;
use std::time::Duration;

use crossterm::event::{
    self, Event, KeyCode, KeyEventKind, KeyModifiers, MouseButton, MouseEventKind,
};
use funtime_core::{ControlKey, GameSession, Hotkey, InputState, NavKey, VIEW_H, VIEW_W};

#[derive(Default)]
pub struct HoldState {
    pub has_release: bool,
    pub left_held: bool,
    pub right_held: bool,
    pub up_held: bool,
    pub down_held: bool,
    pub jump_held: bool,
    pub fire_held: bool,
    pub left_ttl: f32,
    pub right_ttl: f32,
    pub up_ttl: f32,
    pub down_ttl: f32,
    pub jump_ttl: f32,
    pub fire_ttl: f32,
    pub auto_fire: bool,
}

impl HoldState {
    pub fn decay(&mut self, dt: f32) {
        self.left_ttl = (self.left_ttl - dt).max(0.0);
        self.right_ttl = (self.right_ttl - dt).max(0.0);
        self.up_ttl = (self.up_ttl - dt).max(0.0);
        self.down_ttl = (self.down_ttl - dt).max(0.0);
        self.jump_ttl = (self.jump_ttl - dt).max(0.0);
        self.fire_ttl = (self.fire_ttl - dt).max(0.0);
    }

    pub fn clear(&mut self) {
        self.left_held = false;
        self.right_held = false;
        self.up_held = false;
        self.down_held = false;
        self.jump_held = false;
        self.fire_held = false;
        self.left_ttl = 0.0;
        self.right_ttl = 0.0;
        self.up_ttl = 0.0;
        self.down_ttl = 0.0;
        self.jump_ttl = 0.0;
        self.fire_ttl = 0.0;
    }

    pub fn apply_to_input(&self, input: &mut InputState) {
        if self.has_release {
            input.left = self.left_held;
            input.right = self.right_held;
            input.up = self.up_held;
            input.down = self.down_held;
            input.jump = self.jump_held;
            input.fire = self.fire_held || self.auto_fire;
        } else {
            input.left = self.left_ttl > 0.0;
            input.right = self.right_ttl > 0.0;
            input.up = self.up_ttl > 0.0;
            input.down = self.down_ttl > 0.0;
            input.jump = self.jump_ttl > 0.0;
            input.fire = self.fire_ttl > 0.0 || self.auto_fire;
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PollOutcome {
    Continue,
    Quit,
    Resized(u16, u16),
}

fn crossterm_to_control_key(code: KeyCode, mods: KeyModifiers) -> Option<ControlKey> {
    if mods.contains(KeyModifiers::CONTROL) && !matches!(code, KeyCode::Char(_)) {
        return Some(ControlKey::Ctrl);
    }
    Some(match code {
        KeyCode::Char(c) => match c.to_ascii_uppercase() {
            'A' => ControlKey::A, 'B' => ControlKey::B, 'C' => ControlKey::C, 'D' => ControlKey::D,
            'E' => ControlKey::E, 'F' => ControlKey::F, 'G' => ControlKey::G, 'H' => ControlKey::H,
            'I' => ControlKey::I, 'J' => ControlKey::J, 'K' => ControlKey::K, 'L' => ControlKey::L,
            'M' => ControlKey::M, 'N' => ControlKey::N, 'O' => ControlKey::O, 'P' => ControlKey::P,
            'Q' => ControlKey::Q, 'R' => ControlKey::R, 'S' => ControlKey::S, 'T' => ControlKey::T,
            'U' => ControlKey::U, 'V' => ControlKey::V, 'W' => ControlKey::W, 'X' => ControlKey::X,
            'Y' => ControlKey::Y, 'Z' => ControlKey::Z,
            '0' => ControlKey::Num0, '1' => ControlKey::Num1, '2' => ControlKey::Num2,
            '3' => ControlKey::Num3, '4' => ControlKey::Num4, '5' => ControlKey::Num5,
            '6' => ControlKey::Num6, '7' => ControlKey::Num7, '8' => ControlKey::Num8,
            '9' => ControlKey::Num9,
            ' ' => ControlKey::Space,
            ',' => ControlKey::Comma,
            '.' => ControlKey::Period,
            '/' => ControlKey::Slash,
            ';' => ControlKey::Semicolon,
            _ => return None,
        },
        KeyCode::Left => ControlKey::Left,
        KeyCode::Right => ControlKey::Right,
        KeyCode::Up => ControlKey::Up,
        KeyCode::Down => ControlKey::Down,
        KeyCode::Enter => ControlKey::Enter,
        KeyCode::Tab => ControlKey::Tab,
        KeyCode::Backspace => ControlKey::Backspace,
        _ => return None,
    })
}

pub fn poll_tui_events(
    session: &mut GameSession,
    hold: &mut HoldState,
    layout: (u16, u16, u16, u16),
) -> io::Result<PollOutcome> {
    let mut resized: Option<(u16, u16)> = None;

    while event::poll(Duration::from_millis(0))? {
        match event::read()? {
            Event::Key(k) => {
                if k.code == KeyCode::Char('c') && k.modifiers.contains(KeyModifiers::CONTROL) {
                    session.save();
                    return Ok(PollOutcome::Quit);
                }
                let is_release = k.kind == KeyEventKind::Release;
                let is_press = k.kind == KeyEventKind::Press;
                if is_release {
                    hold.has_release = true;
                }
                let ttl_val = if is_press { 0.38 } else { 0.18 };

                if session.is_capturing_key() {
                    if is_press {
                        if k.code == KeyCode::Esc {
                            session.cancel_key_capture();
                        } else if matches!(k.code, KeyCode::Backspace | KeyCode::Delete) {
                            session.assign_captured_key(ControlKey::None);
                        } else if let Some(ck) = crossterm_to_control_key(k.code, k.modifiers) {
                            session.assign_captured_key(ck);
                        }
                    }
                    continue;
                }

                if session.is_text_input_active() {
                    if is_press {
                        match k.code {
                            KeyCode::Esc | KeyCode::Enter => {
                                session.on_nav(NavKey::Confirm);
                            }
                            KeyCode::Backspace => session.on_text_backspace(),
                            KeyCode::Char(c) => session.on_text_char(c),
                            _ => {}
                        }
                    }
                    continue;
                }

                if is_press {
                    match k.code {
                        KeyCode::Char('q') | KeyCode::Char('Q') if !session.is_controls_open() => {
                            session.save();
                            return Ok(PollOutcome::Quit);
                        }
                        KeyCode::Esc => {
                            session.on_hotkey(Hotkey::BackOrPause);
                            if !session.is_gfx_open() {
                                hold.clear();
                            }
                            continue;
                        }
                        KeyCode::Char('p') | KeyCode::Char('P')
                            if !session.is_controls_open()
                                && !(session.is_playing()
                                    && session.active_controls().keys.uses_key(ControlKey::P)) =>
                        {
                            session.on_hotkey(Hotkey::BackOrPause);
                            if !session.is_gfx_open() {
                                hold.clear();
                            }
                        }
                        KeyCode::Char('m') | KeyCode::Char('M') if !session.is_playing() => {
                            session.on_hotkey(Hotkey::ToggleMute);
                        }
                        KeyCode::Char('c') | KeyCode::Char('C') => {
                            if session.in_cd_player() && !session.is_controls_open() {
                                session.open_controls();
                                continue;
                            } else if session.is_playing() {
                                hold.auto_fire = !hold.auto_fire;
                            }
                        }
                        KeyCode::Char('g') | KeyCode::Char('G') if !session.is_playing() => {
                            session.on_hotkey(Hotkey::ToggleGfx);
                        }
                        KeyCode::Tab | KeyCode::Backspace if !session.is_controls_open() => {
                            session.on_hotkey(Hotkey::EjectDisc);
                            hold.clear();
                        }
                        KeyCode::Char('r') | KeyCode::Char('R') if !session.is_playing() => {
                            if session.on_hotkey(Hotkey::Restart) {
                                hold.clear();
                            }
                        }
                        KeyCode::Char('e') | KeyCode::Char('E')
                            if session.is_playing()
                                && !session.active_controls().keys.uses_key(ControlKey::E) =>
                        {
                            session.on_hotkey(Hotkey::CycleWeapon);
                        }
                        _ => {}
                    }
                }

                // Menu / CD Player / GFX / Controls / Overlay navigation
                if !session.is_playing() {
                    if is_press {
                        let nav = match k.code {
                            KeyCode::Left | KeyCode::Char('a') | KeyCode::Char('A') => Some(NavKey::Left),
                            KeyCode::Right | KeyCode::Char('d') | KeyCode::Char('D') => Some(NavKey::Right),
                            KeyCode::Up | KeyCode::Char('w') | KeyCode::Char('W') => Some(NavKey::Up),
                            KeyCode::Down | KeyCode::Char('s') | KeyCode::Char('S') => Some(NavKey::Down),
                            KeyCode::Enter | KeyCode::Char(' ') | KeyCode::Char('k') | KeyCode::Char('K') => Some(NavKey::Confirm),
                            _ => None,
                        };
                        if let Some(n) = nav {
                            if session.on_nav(n) {
                                hold.clear();
                            }
                        }
                    }
                    continue;
                }

                // Gameplay uses the active disc's saved KeyBindings!
                let Some(ck) = crossterm_to_control_key(k.code, k.modifiers) else {
                    continue;
                };
                let kb = session.active_controls().keys;

                if ck == kb.left || ck == kb.left_alt {
                    if is_release {
                        hold.left_held = false;
                    } else {
                        hold.left_held = true;
                        hold.right_held = false;
                        hold.right_ttl = 0.0;
                        hold.left_ttl = ttl_val;
                    }
                }
                if ck == kb.right || ck == kb.right_alt {
                    if is_release {
                        hold.right_held = false;
                    } else {
                        hold.right_held = true;
                        hold.left_held = false;
                        hold.left_ttl = 0.0;
                        hold.right_ttl = ttl_val;
                    }
                }
                if ck == kb.up || ck == kb.up_alt {
                    if is_release {
                        hold.up_held = false;
                    } else {
                        hold.up_held = true;
                        hold.down_held = false;
                        hold.down_ttl = 0.0;
                        hold.up_ttl = ttl_val;
                    }
                }
                if ck == kb.down || ck == kb.down_alt {
                    if is_release {
                        hold.down_held = false;
                    } else {
                        hold.down_held = true;
                        hold.up_held = false;
                        hold.up_ttl = 0.0;
                        hold.down_ttl = ttl_val;
                    }
                }
                if ck == kb.jump || ck == kb.jump_alt {
                    if is_release {
                        hold.jump_held = false;
                    } else {
                        if is_press {
                            session.on_jump_press();
                        }
                        hold.jump_held = true;
                        hold.jump_ttl = 0.22;
                    }
                }
                if ck == kb.fire || ck == kb.fire_alt {
                    if is_release {
                        hold.fire_held = false;
                    } else {
                        hold.fire_held = true;
                        hold.fire_ttl = ttl_val;
                    }
                }
            }
            Event::Mouse(m) => {
                if let MouseEventKind::Down(MouseButton::Left) = m.kind {
                    let (ox, oy, dw, ch) = layout;
                    if dw > 0 && ch > 0 {
                        let vx = ((m.column as f32 - ox as f32) / dw as f32) * VIEW_W as f32;
                        let vy = ((m.row as f32 - oy as f32) / ch as f32) * VIEW_H as f32;
                        session.click_virtual(vx, vy);
                    }
                }
            }
            Event::Resize(w, h) => {
                resized = Some((w, h));
            }
            _ => {}
        }
    }

    if let Some((w, h)) = resized {
        Ok(PollOutcome::Resized(w, h))
    } else {
        Ok(PollOutcome::Continue)
    }
}
