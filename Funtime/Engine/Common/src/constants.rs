use serde::{Deserialize, Serialize};

pub use funtime_utilities::{VIEW_H, VIEW_H_F, VIEW_W, VIEW_W_F};

pub const STEP: f32 = 1.0 / 60.0;
pub const START_HP: i32 = 3;
pub const MAX_HP: i32 = 3;
pub const START_LIVES: i32 = 2;
pub const MAX_LIVES: i32 = 4;
pub const DROPPED_ITEM_LIFE_SEC: f32 = 3.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum WeaponKind {
    Pulse,
    Spread,
    Laser,
}

#[derive(Debug, Clone, Copy)]
pub struct WeaponInfo {
    pub label: &'static str,
    pub rate: f32,
    pub dmg: f32,
    pub speed: f32,
    pub color: u32,
    pub core: u32,
}

impl WeaponKind {
    pub fn info(self) -> WeaponInfo {
        match self {
            WeaponKind::Pulse => WeaponInfo {
                label: "PULSE",
                rate: 0.185,
                dmg: 1.0,
                speed: 330.0,
                color: 0xFFFFE45C,
                core: 0xFFFFFBE0,
            },
            WeaponKind::Spread => WeaponInfo {
                label: "SPREAD",
                rate: 0.30,
                dmg: 1.0,
                speed: 280.0,
                color: 0xFFFF9A3C,
                core: 0xFFFFE45C,
            },
            WeaponKind::Laser => WeaponInfo {
                label: "LASER",
                rate: 0.25,
                dmg: 2.0,
                speed: 470.0,
                color: 0xFF4DE2FF,
                core: 0xFFE8FDFF,
            },
        }
    }
}
