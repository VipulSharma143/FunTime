use serde::{Deserialize, Serialize};

pub const VIEW_W: usize = 480;
pub const VIEW_H: usize = 270;
pub const VIEW_W_F: f32 = 480.0;
pub const VIEW_H_F: f32 = 270.0;
pub const TILE: i32 = 16;
pub const TILE_F: f32 = 16.0;
pub const GROUND_Y: f32 = 240.0;

pub const GRAVITY: f32 = 1500.0;
pub const MAX_FALL: f32 = 560.0;
pub const RUN_SPEED: f32 = 140.0;
pub const JUMP_V: f32 = 540.0;
pub const JUMP_CUT: f32 = 190.0;
pub const PLAYER_W: f32 = 12.0;
pub const PLAYER_H: f32 = 16.0;
pub const STEP: f32 = 1.0 / 60.0;

pub const PLAT_Y: [f32; 5] = [160.0, 128.0, 96.0, 192.0, 64.0];

pub const MAX_HP: i32 = 5;
pub const SPAWN_FIRST_DELAY: f32 = 1.0;
pub const LEVEL_CLEAR_TIME: f32 = 2.2;
pub const ROWS: usize = 17;
pub const GROUND_ROW: i32 = 15;
pub const PLAT_ROWS: [i32; 5] = [10, 8, 6, 12, 4];

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum EnemyKind {
    Grunt,
    Runner,
    Gunner,
    Hopper,
    Sentry,
    Drone,
    Pod,
}

impl EnemyKind {
    pub fn key(self) -> &'static str {
        match self {
            EnemyKind::Grunt => "grunt",
            EnemyKind::Runner => "runner",
            EnemyKind::Gunner => "gunner",
            EnemyKind::Hopper => "hopper",
            EnemyKind::Sentry => "sentry",
            EnemyKind::Drone => "drone",
            EnemyKind::Pod => "pod",
        }
    }

    pub fn info(self) -> EnemyInfo {
        match self {
            EnemyKind::Grunt => EnemyInfo { w: 14.0, h: 16.0, hp: 2.0, score: 100, name: "GRUNT", color: 0xFFA3D867, chunk_color: 0xFF5F9A3C },
            EnemyKind::Runner => EnemyInfo { w: 14.0, h: 16.0, hp: 2.0, score: 150, name: "STRIKER", color: 0xFFFF8FB3, chunk_color: 0xFFE0457B },
            EnemyKind::Gunner => EnemyInfo { w: 14.0, h: 16.0, hp: 4.0, score: 250, name: "GUNNER", color: 0xFF8FB8E8, chunk_color: 0xFF4A6FA8 },
            EnemyKind::Hopper => EnemyInfo { w: 14.0, h: 14.0, hp: 3.0, score: 200, name: "HOPPER", color: 0xFFC9A7FF, chunk_color: 0xFF8A5CD6 },
            EnemyKind::Sentry => EnemyInfo { w: 16.0, h: 16.0, hp: 6.0, score: 300, name: "SENTRY", color: 0xFFC8D0E2, chunk_color: 0xFF8B93A8 },
            EnemyKind::Drone => EnemyInfo { w: 16.0, h: 12.0, hp: 3.0, score: 200, name: "DRONE", color: 0xFFB79CFF, chunk_color: 0xFF7D5BD0 },
            EnemyKind::Pod => EnemyInfo { w: 16.0, h: 14.0, hp: 1.0, score: 50, name: "POD", color: 0xFFFFE45C, chunk_color: 0xFFFFD166 },
        }
    }

    pub fn is_flying(self) -> bool {
        matches!(self, EnemyKind::Drone | EnemyKind::Pod)
    }

    pub fn is_stompable(self) -> bool {
        matches!(self, EnemyKind::Grunt | EnemyKind::Runner | EnemyKind::Hopper | EnemyKind::Drone)
    }
}

#[derive(Debug, Clone, Copy)]
pub struct EnemyInfo {
    pub w: f32,
    pub h: f32,
    pub hp: f32,
    pub score: i32,
    pub name: &'static str,
    pub color: u32,
    pub chunk_color: u32,
}

pub const BOSS_W: f32 = 48.0;
pub const BOSS_H: f32 = 44.0;
pub const BOSS_NAME: &str = "MECH WARDEN";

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
            WeaponKind::Pulse => WeaponInfo { label: "PULSE", rate: 0.185, dmg: 1.0, speed: 330.0, color: 0xFFFFE45C, core: 0xFFFFFBE0 },
            WeaponKind::Spread => WeaponInfo { label: "SPREAD", rate: 0.30, dmg: 1.0, speed: 280.0, color: 0xFFFF9A3C, core: 0xFFFFE45C },
            WeaponKind::Laser => WeaponInfo { label: "LASER", rate: 0.25, dmg: 2.0, speed: 470.0, color: 0xFF4DE2FF, core: 0xFFE8FDFF },
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum PickupKind {
    Health,
    Spread,
    Laser,
    Rapid,
    Shield,
    Life,
}

#[derive(Debug, Clone, Copy)]
pub struct PickupInfo {
    pub label: &'static str,
    pub color: u32,
    pub icon: &'static str,
    pub desc: &'static str,
}

impl PickupKind {
    pub fn info(self) -> PickupInfo {
        match self {
            PickupKind::Health => PickupInfo { label: "MEDKIT", color: 0xFFFF5D6C, icon: "plus", desc: "+1 ARMOR" },
            PickupKind::Spread => PickupInfo { label: "SPREAD", color: 0xFFFFB347, icon: "S", desc: "SPREAD SHOT" },
            PickupKind::Laser => PickupInfo { label: "LASER", color: 0xFF4DE2FF, icon: "L", desc: "PIERCING LASER" },
            PickupKind::Rapid => PickupInfo { label: "RAPID", color: 0xFFFF8AD8, icon: "R", desc: "RAPID FIRE" },
            PickupKind::Shield => PickupInfo { label: "SHIELD", color: 0xFF7CFF9B, icon: "shield", desc: "SHIELD" },
            PickupKind::Life => PickupInfo { label: "1 UP", color: 0xFF9BE564, icon: "heart", desc: "EXTRA LIFE" },
        }
    }
}

pub fn spawn_interval(stage: i32) -> f32 {
    (0.8 - (stage - 1) as f32 * 0.06).max(0.5)
}

pub fn spawn_cap(stage: i32) -> usize {
    (8 + ((stage - 1).max(0) / 2) as usize).min(12)
}
