use serde::{Deserialize, Serialize};

use crate::constants::{VIEW_H_F, VIEW_W_F};

/// Platform-independent key identifier shared across Desktop GUI, WebAssembly, and Terminal TUI.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ControlKey {
    A, B, C, D, E, F, G, H, I, J, K, L, M,
    N, O, P, Q, R, S, T, U, V, W, X, Y, Z,
    Num0, Num1, Num2, Num3, Num4, Num5, Num6, Num7, Num8, Num9,
    Left,
    Right,
    Up,
    Down,
    Space,
    Enter,
    LShift,
    RShift,
    Ctrl,
    Tab,
    Backspace,
    Comma,
    Period,
    Slash,
    Semicolon,
    None,
}

impl ControlKey {
    pub fn label(self) -> &'static str {
        match self {
            Self::A => "A", Self::B => "B", Self::C => "C", Self::D => "D",
            Self::E => "E", Self::F => "F", Self::G => "G", Self::H => "H",
            Self::I => "I", Self::J => "J", Self::K => "K", Self::L => "L",
            Self::M => "M", Self::N => "N", Self::O => "O", Self::P => "P",
            Self::Q => "Q", Self::R => "R", Self::S => "S", Self::T => "T",
            Self::U => "U", Self::V => "V", Self::W => "W", Self::X => "X",
            Self::Y => "Y", Self::Z => "Z",
            Self::Num0 => "0", Self::Num1 => "1", Self::Num2 => "2", Self::Num3 => "3",
            Self::Num4 => "4", Self::Num5 => "5", Self::Num6 => "6", Self::Num7 => "7",
            Self::Num8 => "8", Self::Num9 => "9",
            Self::Left => "←",
            Self::Right => "→",
            Self::Up => "↑",
            Self::Down => "↓",
            Self::Space => "SPACE",
            Self::Enter => "ENTER",
            Self::LShift => "L-SHIFT",
            Self::RShift => "R-SHIFT",
            Self::Ctrl => "CTRL",
            Self::Tab => "TAB",
            Self::Backspace => "BKSP",
            Self::Comma => ",",
            Self::Period => ".",
            Self::Slash => "/",
            Self::Semicolon => ";",
            Self::None => "NONE",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BindAction {
    MoveLeft,
    MoveRight,
    AimUp,
    AimDown,
    Jump,
    Fire,
}

impl BindAction {
    pub const ALL: [BindAction; 6] = [
        Self::MoveLeft,
        Self::MoveRight,
        Self::AimUp,
        Self::AimDown,
        Self::Jump,
        Self::Fire,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::MoveLeft => "MOVE LEFT",
            Self::MoveRight => "MOVE RIGHT",
            Self::AimUp => "AIM / UP",
            Self::AimDown => "AIM / DOWN",
            Self::Jump => "JUMP / ACT",
            Self::Fire => "FIRE WEAPON",
        }
    }
}

/// Customizable keyboard bindings for a single game disc.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct KeyBindings {
    pub left: ControlKey,
    pub left_alt: ControlKey,
    pub right: ControlKey,
    pub right_alt: ControlKey,
    pub up: ControlKey,
    pub up_alt: ControlKey,
    pub down: ControlKey,
    pub down_alt: ControlKey,
    pub jump: ControlKey,
    pub jump_alt: ControlKey,
    pub fire: ControlKey,
    pub fire_alt: ControlKey,
}

impl Default for KeyBindings {
    fn default() -> Self {
        Self {
            left: ControlKey::A,
            left_alt: ControlKey::Left,
            right: ControlKey::D,
            right_alt: ControlKey::Right,
            up: ControlKey::W,
            up_alt: ControlKey::Up,
            down: ControlKey::S,
            down_alt: ControlKey::Down,
            jump: ControlKey::Space,
            jump_alt: ControlKey::K,
            fire: ControlKey::J,
            fire_alt: ControlKey::Z,
        }
    }
}

impl KeyBindings {
    pub fn get(&self, action: BindAction, alt: bool) -> ControlKey {
        match (action, alt) {
            (BindAction::MoveLeft, false) => self.left,
            (BindAction::MoveLeft, true) => self.left_alt,
            (BindAction::MoveRight, false) => self.right,
            (BindAction::MoveRight, true) => self.right_alt,
            (BindAction::AimUp, false) => self.up,
            (BindAction::AimUp, true) => self.up_alt,
            (BindAction::AimDown, false) => self.down,
            (BindAction::AimDown, true) => self.down_alt,
            (BindAction::Jump, false) => self.jump,
            (BindAction::Jump, true) => self.jump_alt,
            (BindAction::Fire, false) => self.fire,
            (BindAction::Fire, true) => self.fire_alt,
        }
    }

    pub fn set(&mut self, action: BindAction, alt: bool, key: ControlKey) {
        match (action, alt) {
            (BindAction::MoveLeft, false) => self.left = key,
            (BindAction::MoveLeft, true) => self.left_alt = key,
            (BindAction::MoveRight, false) => self.right = key,
            (BindAction::MoveRight, true) => self.right_alt = key,
            (BindAction::AimUp, false) => self.up = key,
            (BindAction::AimUp, true) => self.up_alt = key,
            (BindAction::AimDown, false) => self.down = key,
            (BindAction::AimDown, true) => self.down_alt = key,
            (BindAction::Jump, false) => self.jump = key,
            (BindAction::Jump, true) => self.jump_alt = key,
            (BindAction::Fire, false) => self.fire = key,
            (BindAction::Fire, true) => self.fire_alt = key,
        }
    }

    pub fn swap_left_right(&mut self) {
        std::mem::swap(&mut self.left, &mut self.right);
        std::mem::swap(&mut self.left_alt, &mut self.right_alt);
    }

    pub fn uses_key(&self, key: ControlKey) -> bool {
        key != ControlKey::None
            && [
                self.left, self.left_alt, self.right, self.right_alt,
                self.up, self.up_alt, self.down, self.down_alt,
                self.jump, self.jump_alt, self.fire, self.fire_alt,
            ]
            .contains(&key)
    }

    pub fn for_disc(disc_id: &str) -> Self {
        let mut d = Self::default();
        if disc_id == "astro-viper" {
            // In Astro Viper, Space also comfortably fires alongside J/Z by default.
            d.fire_alt = ControlKey::Space;
        }
        d
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TouchElement {
    Stick,
    Jump,
    Fire,
}

impl TouchElement {
    pub fn label(self) -> &'static str {
        match self {
            Self::Stick => "JOYSTICK",
            Self::Jump => "JUMP BTN",
            Self::Fire => "FIRE BTN",
        }
    }
}

/// Center position and scale multiplier in virtual `480x270` coordinates.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct TouchPadPos {
    pub x: f32,
    pub y: f32,
    pub scale: f32,
}

impl Default for TouchPadPos {
    fn default() -> Self {
        Self { x: 64.0, y: 214.0, scale: 1.0 }
    }
}

pub const BASE_STICK_RADIUS: f32 = 30.0;
pub const BASE_BTN_RADIUS: f32 = 20.0;
pub const TOUCH_MIN_SCALE: f32 = 0.55;
pub const TOUCH_MAX_SCALE: f32 = 1.65;
pub const STICK_DEADZONE: f32 = 0.26;
/// sin(22.5 deg) splits a circle into 8 equal 45-degree directional sectors.
const OCTANT_SIN: f32 = 0.38268343;

/// Per-game customizable Android/Touch layout: virtual 8-way joystick + movable/scalable action pads.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct TouchLayout {
    pub stick: TouchPadPos,
    pub jump: TouchPadPos,
    pub fire: TouchPadPos,
    pub invert_x: bool,
    pub invert_y: bool,
}

impl Default for TouchLayout {
    fn default() -> Self {
        Self {
            stick: TouchPadPos { x: 64.0, y: 216.0, scale: 1.0 },
            jump: TouchPadPos { x: 382.0, y: 226.0, scale: 1.0 },
            fire: TouchPadPos { x: 434.0, y: 204.0, scale: 1.0 },
            invert_x: false,
            invert_y: false,
        }
    }
}

impl TouchLayout {
    pub fn for_disc(disc_id: &str) -> Self {
        let mut l = Self::default();
        if disc_id == "astro-viper" {
            // Pull fire comfortably inward on ship shooter layout by default.
            l.fire = TouchPadPos { x: 424.0, y: 214.0, scale: 1.1 };
            l.jump = TouchPadPos { x: 368.0, y: 228.0, scale: 0.9 };
        }
        l.clamp_all();
        l
    }

    pub fn radius(&self, elem: TouchElement) -> f32 {
        match elem {
            TouchElement::Stick => BASE_STICK_RADIUS * self.stick.scale,
            TouchElement::Jump => BASE_BTN_RADIUS * self.jump.scale,
            TouchElement::Fire => (BASE_BTN_RADIUS + 2.0) * self.fire.scale,
        }
    }

    pub fn pad(&self, elem: TouchElement) -> TouchPadPos {
        match elem {
            TouchElement::Stick => self.stick,
            TouchElement::Jump => self.jump,
            TouchElement::Fire => self.fire,
        }
    }

    pub fn pad_mut(&mut self, elem: TouchElement) -> &mut TouchPadPos {
        match elem {
            TouchElement::Stick => &mut self.stick,
            TouchElement::Jump => &mut self.jump,
            TouchElement::Fire => &mut self.fire,
        }
    }

    pub fn clamp_all(&mut self) {
        for elem in [TouchElement::Stick, TouchElement::Jump, TouchElement::Fire] {
            self.pad_mut(elem).scale = self.pad(elem).scale.clamp(TOUCH_MIN_SCALE, TOUCH_MAX_SCALE);
            let r = self.radius(elem);
            let pad = self.pad_mut(elem);
            pad.x = pad.x.clamp(r + 4.0, VIEW_W_F - r - 4.0);
            pad.y = pad.y.clamp(r + 22.0, VIEW_H_F - r - 4.0);
        }
    }

    pub fn move_element(&mut self, elem: TouchElement, x: f32, y: f32) {
        let pad = self.pad_mut(elem);
        pad.x = x;
        pad.y = y;
        self.clamp_all();
    }

    pub fn adjust_scale(&mut self, elem: TouchElement, delta: f32) {
        let pad = self.pad_mut(elem);
        pad.scale = (pad.scale + delta).clamp(TOUCH_MIN_SCALE, TOUCH_MAX_SCALE);
        self.clamp_all();
    }

    pub fn adjust_all_scales(&mut self, delta: f32) {
        for elem in [TouchElement::Stick, TouchElement::Jump, TouchElement::Fire] {
            self.pad_mut(elem).scale = (self.pad(elem).scale + delta).clamp(TOUCH_MIN_SCALE, TOUCH_MAX_SCALE);
        }
        self.clamp_all();
    }

    /// Mirrors controls horizontally across the screen (Left-handed <-> Right-handed layout).
    pub fn swap_left_right_sides(&mut self) {
        self.stick.x = VIEW_W_F - self.stick.x;
        self.jump.x = VIEW_W_F - self.jump.x;
        self.fire.x = VIEW_W_F - self.fire.x;
        self.clamp_all();
    }

    /// Swaps JUMP and FIRE positions cleanly.
    pub fn swap_jump_fire(&mut self) {
        std::mem::swap(&mut self.jump.x, &mut self.fire.x);
        std::mem::swap(&mut self.jump.y, &mut self.fire.y);
        self.clamp_all();
    }

    /// Hits a control pad centered around its radius (expanded by `extra_margin`).
    pub fn hit_test(&self, vx: f32, vy: f32, elem: TouchElement, extra_margin: f32) -> bool {
        let p = self.pad(elem);
        let r = self.radius(elem) + extra_margin;
        let dx = vx - p.x;
        let dy = vy - p.y;
        dx * dx + dy * dy <= r * r
    }

    /// Converts normalized joystick displacement `(nx, ny)` in `[-1.0..1.0]` into `(left, right, up, down)`.
    pub fn stick_directions(&self, nx_raw: f32, ny_raw: f32) -> (bool, bool, bool, bool) {
        let nx = if self.invert_x { -nx_raw } else { nx_raw };
        let ny = if self.invert_y { -ny_raw } else { ny_raw };
        let dist_sq = nx * nx + ny * ny;
        if dist_sq < STICK_DEADZONE * STICK_DEADZONE {
            return (false, false, false, false);
        }
        let inv = dist_sq.sqrt().recip();
        let ux = nx * inv;
        let uy = ny * inv;
        let left = ux <= -OCTANT_SIN;
        let right = ux >= OCTANT_SIN;
        let up = uy <= -OCTANT_SIN;
        let down = uy >= OCTANT_SIN;
        (left, right, up, down)
    }
}

/// Complete per-game controls profile saved independently for every disc ID.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct GameControls {
    pub keys: KeyBindings,
    pub touch: TouchLayout,
}

impl GameControls {
    pub fn default_for_disc(disc_id: &str) -> Self {
        Self {
            keys: KeyBindings::for_disc(disc_id),
            touch: TouchLayout::for_disc(disc_id),
        }
    }
}

/// Transient live visual state for rendering thumb stick displacement & held touch pads.
#[derive(Debug, Clone, Copy, Default)]
pub struct TouchVisualState {
    pub stick_active: bool,
    pub stick_nx: f32,
    pub stick_ny: f32,
    pub jump_held: bool,
    pub fire_held: bool,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn joystick_eight_way_octant_directions() {
        let l = TouchLayout::default();
        // Inside deadzone -> neutral
        assert_eq!(l.stick_directions(0.1, -0.1), (false, false, false, false));
        // Cardinal Right, Up, Left, Down
        assert_eq!(l.stick_directions(0.9, 0.0), (false, true, false, false));
        assert_eq!(l.stick_directions(0.0, -0.9), (false, false, true, false));
        assert_eq!(l.stick_directions(-0.9, 0.0), (true, false, false, false));
        assert_eq!(l.stick_directions(0.0, 0.9), (false, false, false, true));
        // 45-degree diagonals
        assert_eq!(l.stick_directions(0.7, -0.7), (false, true, true, false));
        assert_eq!(l.stick_directions(-0.7, 0.7), (true, false, false, true));

        // Invert X swaps Left and Right cleanly
        let mut inv = TouchLayout::default();
        inv.invert_x = true;
        assert_eq!(inv.stick_directions(0.9, 0.0), (true, false, false, false));
    }

    #[test]
    fn touch_layout_swap_and_resize_clamping() {
        let mut l = TouchLayout::default();
        let orig_sx = l.stick.x;
        let orig_fx = l.fire.x;
        l.swap_left_right_sides();
        assert!((l.stick.x - (VIEW_W_F - orig_sx)).abs() < 0.01);
        assert!((l.fire.x - (VIEW_W_F - orig_fx)).abs() < 0.01);

        l.adjust_scale(TouchElement::Stick, 10.0);
        assert!((l.stick.scale - TOUCH_MAX_SCALE).abs() < 0.001);
        l.adjust_scale(TouchElement::Stick, -10.0);
        assert!((l.stick.scale - TOUCH_MIN_SCALE).abs() < 0.001);
    }
}
