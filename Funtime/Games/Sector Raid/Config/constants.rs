use serde::{Deserialize, Serialize};

pub use funtime_common::{
    CreatureCategory, WeaponInfo, WeaponKind, MAX_HP, STEP, VIEW_H, VIEW_H_F, VIEW_W, VIEW_W_F,
};

pub const GFX_ROW_COUNT: usize = 10;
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

pub const PLAT_Y: [f32; 5] = [160.0, 128.0, 96.0, 192.0, 64.0];
pub const SPAWN_FIRST_DELAY: f32 = 1.8;
pub const PICKUP_LIFETIME_SEC: f32 = 3.0;
pub const LEVEL_CLEAR_TIME: f32 = 2.2;
pub const ROWS: usize = 17;
pub const GROUND_ROW: i32 = 15;
pub const PLAT_ROWS: [i32; 5] = [10, 8, 6, 12, 4];

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum EnemyKind {
    // Humanoid
    Trooper,
    Assassin,
    Pyro,
    // Monster
    Crawler,
    Stalker,
    // Alien
    Skitter,
    PsyEye,
    // Mechanical
    Sentry,
    Drone,
    // Mutant
    SporeHulk,
    Vespoid,
    // Support capsule
    Pod,
}

impl EnemyKind {
    pub fn key(self) -> &'static str {
        match self {
            EnemyKind::Trooper => "trooper",
            EnemyKind::Assassin => "assassin",
            EnemyKind::Pyro => "pyro",
            EnemyKind::Crawler => "crawler",
            EnemyKind::Stalker => "stalker",
            EnemyKind::Skitter => "skitter",
            EnemyKind::PsyEye => "psy_eye",
            EnemyKind::Sentry => "sentry",
            EnemyKind::Drone => "drone",
            EnemyKind::SporeHulk => "spore_hulk",
            EnemyKind::Vespoid => "vespoid",
            EnemyKind::Pod => "pod",
        }
    }

    pub fn category(self) -> CreatureCategory {
        match self {
            EnemyKind::Trooper | EnemyKind::Assassin | EnemyKind::Pyro => CreatureCategory::Humanoid,
            EnemyKind::Crawler | EnemyKind::Stalker => CreatureCategory::Monster,
            EnemyKind::Skitter | EnemyKind::PsyEye => CreatureCategory::Alien,
            EnemyKind::Sentry | EnemyKind::Drone | EnemyKind::Pod => CreatureCategory::Mechanical,
            EnemyKind::SporeHulk | EnemyKind::Vespoid => CreatureCategory::Mutant,
        }
    }

    pub fn info(self) -> EnemyInfo {
        match self {
            EnemyKind::Trooper => EnemyInfo {
                w: 14.0, h: 16.0, hp: 3.0, score: 120,
                name: "SHOCK TROOPER", color: 0xFF60A5FA, chunk_color: 0xFF2563EB,
            },
            EnemyKind::Assassin => EnemyInfo {
                w: 14.0, h: 16.0, hp: 2.0, score: 220,
                name: "SHADOW BLADE", color: 0xFFFF4FA3, chunk_color: 0xFF9D174D,
            },
            EnemyKind::Pyro => EnemyInfo {
                w: 16.0, h: 18.0, hp: 5.0, score: 260,
                name: "PYRO HEAVY", color: 0xFFFF9A3C, chunk_color: 0xFFC2410C,
            },
            EnemyKind::Crawler => EnemyInfo {
                w: 16.0, h: 11.0, hp: 2.0, score: 140,
                name: "TUNNEL HOUND", color: 0xFFFB7185, chunk_color: 0xFF9F1239,
            },
            EnemyKind::Stalker => EnemyInfo {
                w: 16.0, h: 20.0, hp: 5.0, score: 300,
                name: "ABYSSAL STALKER", color: 0xFFF43F5E, chunk_color: 0xFF881337,
            },
            EnemyKind::Skitter => EnemyInfo {
                w: 14.0, h: 12.0, hp: 2.0, score: 150,
                name: "VOID MITE", color: 0xFF38BDF8, chunk_color: 0xFF0369A1,
            },
            EnemyKind::PsyEye => EnemyInfo {
                w: 16.0, h: 16.0, hp: 4.0, score: 280,
                name: "ASTRAL WATCHER", color: 0xFFC084FC, chunk_color: 0xFF6B21A8,
            },
            EnemyKind::Sentry => EnemyInfo {
                w: 16.0, h: 16.0, hp: 6.0, score: 320,
                name: "AEGIS TURRET", color: 0xFFC8D0E2, chunk_color: 0xFF64748B,
            },
            EnemyKind::Drone => EnemyInfo {
                w: 16.0, h: 12.0, hp: 3.0, score: 210,
                name: "HUNTER DRONE", color: 0xFF67E8F9, chunk_color: 0xFF0E7490,
            },
            EnemyKind::SporeHulk => EnemyInfo {
                w: 20.0, h: 20.0, hp: 7.0, score: 350,
                name: "BLIGHT HULK", color: 0xFF84CC16, chunk_color: 0xFF3F6212,
            },
            EnemyKind::Vespoid => EnemyInfo {
                w: 16.0, h: 14.0, hp: 3.0, score: 230,
                name: "CHIMERA WASP", color: 0xFFA3E635, chunk_color: 0xFF4D7C0F,
            },
            EnemyKind::Pod => EnemyInfo {
                w: 16.0, h: 14.0, hp: 1.0, score: 50,
                name: "SUPPLY POD", color: 0xFFFFE45C, chunk_color: 0xFFFFD166,
            },
        }
    }

    pub fn is_flying(self) -> bool {
        matches!(self, EnemyKind::Drone | EnemyKind::PsyEye | EnemyKind::Vespoid | EnemyKind::Pod)
    }

    pub fn is_stompable(self) -> bool {
        matches!(
            self,
            EnemyKind::Trooper
                | EnemyKind::Crawler
                | EnemyKind::Skitter
                | EnemyKind::Drone
                | EnemyKind::Vespoid
        )
    }

    pub fn is_heavy(self) -> bool {
        matches!(self, EnemyKind::Pyro | EnemyKind::Stalker | EnemyKind::Sentry | EnemyKind::SporeHulk)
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

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum BossKind {
    IronColossus,
    GorgonMaw,
    VoidArchitect,
    CrimsonCommander,
}

impl BossKind {
    pub fn for_stage(stage: i32) -> Self {
        let tier = ((stage.max(3) - 1) / 3) % 4;
        match tier {
            0 => BossKind::IronColossus,
            1 => BossKind::GorgonMaw,
            2 => BossKind::VoidArchitect,
            _ => BossKind::CrimsonCommander,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            BossKind::IronColossus => "IRON COLOSSUS",
            BossKind::GorgonMaw => "GORGON MAW",
            BossKind::VoidArchitect => "VOID ARCHITECT",
            BossKind::CrimsonCommander => "CRIMSON COMMANDER",
        }
    }

    pub fn subtitle(self) -> &'static str {
        match self {
            BossKind::IronColossus => "ORBITAL SIEGE TITAN",
            BossKind::GorgonMaw => "ABYSSAL BIO-LEVIATHAN",
            BossKind::VoidArchitect => "ELDRITCH PSIONIC ENTITY",
            BossKind::CrimsonCommander => "APEX CYBER-WARLORD",
        }
    }

    pub fn category(self) -> CreatureCategory {
        match self {
            BossKind::IronColossus => CreatureCategory::Mechanical,
            BossKind::GorgonMaw => CreatureCategory::Monster,
            BossKind::VoidArchitect => CreatureCategory::Alien,
            BossKind::CrimsonCommander => CreatureCategory::Humanoid,
        }
    }

    pub fn size(self) -> (f32, f32) {
        match self {
            BossKind::IronColossus => (52.0, 46.0),
            BossKind::GorgonMaw => (54.0, 46.0),
            BossKind::VoidArchitect => (48.0, 48.0),
            BossKind::CrimsonCommander => (34.0, 40.0),
        }
    }

    pub fn core_color(self) -> u32 {
        match self {
            BossKind::IronColossus => 0xFF4DE2FF,
            BossKind::GorgonMaw => 0xFF9BE564,
            BossKind::VoidArchitect => 0xFFC084FC,
            BossKind::CrimsonCommander => 0xFFFF4FA3,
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
    (2.55 - (stage - 1).max(0) as f32 * 0.25).max(0.95)
}

pub fn spawn_cap(stage: i32) -> usize {
    (3 + ((stage - 1).max(0) / 2) as usize).min(8)
}

pub fn active_screen_cap(stage: i32, profile: &funtime_common::DifficultyProfile) -> usize {
    let base = (4 + ((stage - 1).max(0) / 2) as usize).min(9) as f32;
    (base * profile.spawn_cap_mul).round().clamp(2.0, 12.0) as usize
}
