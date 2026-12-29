use std::io;
use std::time::Duration;

use crossterm::event::{
    self, Event, KeyCode, KeyEventKind, KeyModifiers, MouseButton, MouseEventKind,
};
use pixel_raid_core::{GameSession, Hotkey, InputState, NavKey, VIEW_H, VIEW_W};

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

                if is_press {
                    match k.code {
                        KeyCode::Char('q') | KeyCode::Char('Q') => {
                            session.save();
                            return Ok(PollOutcome::Quit);
                        }
                        KeyCode::Esc | KeyCode::Char('p') | KeyCode::Char('P') => {
                            session.on_hotkey(Hotkey::BackOrPause);
                            if !session.is_gfx_open() {
                                hold.clear();
                            }
                        }
                        KeyCode::Char('m') | KeyCode::Char('M') => {
                            session.on_hotkey(Hotkey::ToggleMute);
                        }
                        KeyCode::Char('c') | KeyCode::Char('C') => {
                            hold.auto_fire = !hold.auto_fire;
                        }
                        KeyCode::Char('g') | KeyCode::Char('G') => {
                            session.on_hotkey(Hotkey::ToggleGfx);
                        }
                        KeyCode::Tab | KeyCode::Backspace => {
                            session.on_hotkey(Hotkey::EjectDisc);
                            hold.clear();
                        }
                        KeyCode::Char('r') | KeyCode::Char('R') => {
                            if session.on_hotkey(Hotkey::Restart) {
                                hold.clear();
                            }
                        }
                        _ => {}
                    }
                }

                // Menu / Boot / CD Player / GFX / Overlay navigation when not actively in gameplay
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

                let is_jump_key = matches!(
                    k.code,
                    KeyCode::Char(' ') | KeyCode::Char('k') | KeyCode::Char('K')
                );

                match k.code {
                    KeyCode::Left | KeyCode::Char('a') | KeyCode::Char('A') => {
                        if is_release {
                            hold.left_held = false;
                        } else {
                            hold.left_held = true;
                            hold.right_held = false;
                            hold.right_ttl = 0.0;
                            hold.left_ttl = ttl_val;
                        }
                    }
                    KeyCode::Right | KeyCode::Char('d') | KeyCode::Char('D') => {
                        if is_release {
                            hold.right_held = false;
                        } else {
                            hold.right_held = true;
                            hold.left_held = false;
                            hold.left_ttl = 0.0;
                            hold.right_ttl = ttl_val;
                        }
                    }
                    KeyCode::Up | KeyCode::Char('w') | KeyCode::Char('W') => {
                        if is_release {
                            hold.up_held = false;
                        } else {
                            hold.up_held = true;
                            hold.down_held = false;
                            hold.down_ttl = 0.0;
                            hold.up_ttl = ttl_val;
                        }
                    }
                    KeyCode::Down | KeyCode::Char('s') | KeyCode::Char('S') => {
                        if is_release {
                            hold.down_held = false;
                        } else {
                            hold.down_held = true;
                            hold.up_held = false;
                            hold.up_ttl = 0.0;
                            hold.down_ttl = ttl_val;
                        }
                    }
                    _ if is_jump_key => {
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
                    KeyCode::Char('j')
                    | KeyCode::Char('J')
                    | KeyCode::Char('z')
                    | KeyCode::Char('Z')
                    | KeyCode::Char('x')
                    | KeyCode::Char('X')
                    | KeyCode::Char('f')
                    | KeyCode::Char('F') => {
                        if is_release {
                            hold.fire_held = false;
                        } else {
                            hold.fire_held = true;
                            hold.fire_ttl = ttl_val;
                        }
                    }
                    _ => {}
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
