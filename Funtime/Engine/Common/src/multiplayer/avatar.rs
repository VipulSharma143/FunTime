use serde::{Deserialize, Serialize};

use crate::ui::icon_glyph;
use funtime_utilities::FrameBuffer;

/// Six selectable co-op hero avatars with distinct palette swaps across world sprites and HUD badges.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
#[repr(u8)]
pub enum PlayerAvatar {
    #[default]
    Striker = 0,
    Cobalt = 1,
    Viper = 2,
    Solar = 3,
    Phantom = 4,
    Blaze = 5,
}

impl PlayerAvatar {
    pub const ALL: [PlayerAvatar; 6] = [
        PlayerAvatar::Striker,
        PlayerAvatar::Cobalt,
        PlayerAvatar::Viper,
        PlayerAvatar::Solar,
        PlayerAvatar::Phantom,
        PlayerAvatar::Blaze,
    ];

    #[inline]
    pub fn from_index(idx: usize) -> Self {
        Self::ALL[idx % Self::ALL.len()]
    }

    #[inline]
    pub fn index(self) -> usize {
        self as usize
    }

    pub fn next(self) -> Self {
        Self::from_index(self.index() + 1)
    }

    pub fn prev(self) -> Self {
        let len = Self::ALL.len();
        Self::from_index((self.index() + len - 1) % len)
    }

    pub fn label(self) -> &'static str {
        match self {
            PlayerAvatar::Striker => "STRIKER",
            PlayerAvatar::Cobalt => "COBALT",
            PlayerAvatar::Viper => "VIPER",
            PlayerAvatar::Solar => "SOLAR",
            PlayerAvatar::Phantom => "PHANTOM",
            PlayerAvatar::Blaze => "BLAZE",
        }
    }

    pub fn accent_color(self) -> u32 {
        match self {
            PlayerAvatar::Striker => 0xFFE8453C,
            PlayerAvatar::Cobalt => 0xFF38BDF8,
            PlayerAvatar::Viper => 0xFF22C55E,
            PlayerAvatar::Solar => 0xFFFACC15,
            PlayerAvatar::Phantom => 0xFFC084FC,
            PlayerAvatar::Blaze => 0xFFFF4FA3,
        }
    }

    pub fn accent_dark(self) -> u32 {
        match self {
            PlayerAvatar::Striker => 0xFFA5282F,
            PlayerAvatar::Cobalt => 0xFF0284C7,
            PlayerAvatar::Viper => 0xFF15803D,
            PlayerAvatar::Solar => 0xFFCA8A04,
            PlayerAvatar::Phantom => 0xFF7E22CE,
            PlayerAvatar::Blaze => 0xFFBE185D,
        }
    }

    pub fn suit_color(self) -> u32 {
        match self {
            PlayerAvatar::Striker => 0xFF3E63CC,
            PlayerAvatar::Cobalt => 0xFF1E3A8A,
            PlayerAvatar::Viper => 0xFF166534,
            PlayerAvatar::Solar => 0xFFB45309,
            PlayerAvatar::Phantom => 0xFF312E81,
            PlayerAvatar::Blaze => 0xFF831843,
        }
    }

    pub fn suit_dark(self) -> u32 {
        match self {
            PlayerAvatar::Striker => 0xFF26397F,
            PlayerAvatar::Cobalt => 0xFF0F172A,
            PlayerAvatar::Viper => 0xFF052E16,
            PlayerAvatar::Solar => 0xFF78350F,
            PlayerAvatar::Phantom => 0xFF1E1B4B,
            PlayerAvatar::Blaze => 0xFF500724,
        }
    }

    pub fn trim_color(self) -> u32 {
        match self {
            PlayerAvatar::Striker => 0xFFFFD166,
            PlayerAvatar::Cobalt => 0xFFA5F3FC,
            PlayerAvatar::Viper => 0xFFA3E635,
            PlayerAvatar::Solar => 0xFFFEF08A,
            PlayerAvatar::Phantom => 0xFFE9D5FF,
            PlayerAvatar::Blaze => 0xFFFBCFE8,
        }
    }

    #[inline]
    pub fn remap_hero_rgba(self, px: [u8; 4]) -> [u8; 4] {
        if self == PlayerAvatar::Striker || px[3] == 0 {
            return px;
        }
        let target = match [px[0], px[1], px[2]] {
            [232, 69, 60] => self.accent_color(),
            [165, 40, 47] => self.accent_dark(),
            [62, 99, 204] => self.suit_color(),
            [38, 57, 127] => self.suit_dark(),
            [255, 209, 102] => self.trim_color(),
            _ => return px,
        };
        [
            ((target >> 16) & 0xFF) as u8,
            ((target >> 8) & 0xFF) as u8,
            (target & 0xFF) as u8,
            px[3],
        ]
    }
}

pub fn draw_avatar_mini_face(fb: &mut FrameBuffer, x: i32, y: i32, avatar: PlayerAvatar) {
    let band = avatar.accent_color();
    let trim = avatar.trim_color();
    for (ry, row) in crate::ui::HERO_FACE_ICON.iter().enumerate() {
        for (cx, ch) in row.chars().enumerate() {
            let col = match ch {
                'k' => 0xFF0E0B16,
                'r' => band,
                's' => 0xFFF6B183,
                'p' => 0xFF17111F,
                'w' => trim,
                _ => continue,
            };
            fb.fill_rect(x + cx as i32, y + ry as i32, 1, 1, col);
        }
    }
}

pub fn draw_avatar_portrait(fb: &mut FrameBuffer, x: i32, y: i32, scale: i32, avatar: PlayerAvatar) {
    let band = avatar.accent_color();
    let band_dark = avatar.accent_dark();
    let trim = avatar.trim_color();
    let s = scale.max(1);
    for (ry, row) in crate::ui::HERO_FACE_ICON.iter().enumerate() {
        for (cx, ch) in row.chars().enumerate() {
            let col = match ch {
                'k' => 0xFF0E0B16,
                'r' => if cx % 2 == 0 { band } else { band_dark },
                's' => 0xFFF6B183,
                'p' => 0xFF17111F,
                'w' => trim,
                _ => continue,
            };
            fb.fill_rect(x + cx as i32 * s, y + ry as i32 * s, s, s, col);
        }
    }
}

pub fn draw_mini_heart(fb: &mut FrameBuffer, x: i32, y: i32, full: bool, col: u32) {
    let glyph = icon_glyph("heart");
    fb.draw_bitmap_icon(glyph, x, y, 1, if full { col } else { 0xFF28233F });
}
