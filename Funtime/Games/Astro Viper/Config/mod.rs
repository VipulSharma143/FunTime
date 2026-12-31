use funtime_common::{CreatureCategory, DiscInfo, DROPPED_ITEM_LIFE_SEC};
pub use funtime_common::{MAX_HP, MAX_LIVES, START_HP, START_LIVES};

pub const DISC: DiscInfo = DiscInfo {
    disc_number: 2,
    id: "astro-viper",
    title: "ASTRO VIPER",
    subtitle: "HYPERGALACTIC WAVE SHOOTER",
    genre: "ARCADE SHMUP",
    year: concat!("v", env!("CARGO_PKG_VERSION")),
    players: "1 PLAYER",
    controls_hint: "WASD/ARROWS: FLY  ·  J/Z/SPACE: FIRE  ·  P: PAUSE  ·  TAB: EJECT",
    summary: "10 ALIEN/MONSTER/MECH/MUTANT/CORSAIR FOES, POWERUPS & 4 BOSS WARSHIPS.",
    disc_color: 0xFF1D6A9E,
    accent_color: 0xFF4DE2FF,
    trim_color: 0xFFFF8AD8,
};

pub const STAR_COUNT: usize = 64;
pub const PLAYER_START_OFFSET_Y: f32 = 34.0;
pub const PLAYER_SPEED_X: f32 = 195.0;
pub const PLAYER_SPEED_Y: f32 = 148.0;
pub const PLAYER_MIN_Y: f32 = 54.0;
pub const PLAYER_MARGIN_X: f32 = 16.0;
pub const PLAYER_MARGIN_BOTTOM: f32 = 22.0;
pub const INITIAL_SHIELD_SEC: f32 = 2.0;
pub const INITIAL_INVULN_SEC: f32 = 1.4;
pub const WEAPON_UPGRADE_SEC: f32 = 11.0;
pub const OVERDRIVE_SEC: f32 = 7.5;
pub const PICKUP_LIFETIME_SEC: f32 = DROPPED_ITEM_LIFE_SEC;
pub const WAVE_CLEAR_BONUS: i32 = 600;
pub const WAVE_CLEAR_DELAY_SEC: f32 = 1.35;

pub fn expected_wave_time(wave: i32) -> f32 {
    22.0 + (wave.max(1) as f32) * 3.0 + if SpaceBossKind::for_wave(wave).is_some() { 18.0 } else { 0.0 }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SpaceWeapon {
    Pulse,
    Twin,
    Spread,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SpacePickupKind {
    TwinLaser,
    SpreadCannon,
    ShieldCell,
    ExtraLife,
    Overdrive,
}

impl SpacePickupKind {
    pub fn label(self) -> &'static str {
        match self {
            SpacePickupKind::TwinLaser => "TWIN LASER",
            SpacePickupKind::SpreadCannon => "SPREAD",
            SpacePickupKind::ShieldCell => "SHIELD",
            SpacePickupKind::ExtraLife => "1 UP",
            SpacePickupKind::Overdrive => "OVERDRIVE",
        }
    }

    pub fn color(self) -> u32 {
        match self {
            SpacePickupKind::TwinLaser => 0xFF4DE2FF,
            SpacePickupKind::SpreadCannon => 0xFFFF9A3C,
            SpacePickupKind::ShieldCell => 0xFF7CFF9B,
            SpacePickupKind::ExtraLife => 0xFF9BE564,
            SpacePickupKind::Overdrive => 0xFFFFE45C,
        }
    }

    pub fn icon(self) -> &'static str {
        match self {
            SpacePickupKind::TwinLaser => "L",
            SpacePickupKind::SpreadCannon => "S",
            SpacePickupKind::ShieldCell => "shield",
            SpacePickupKind::ExtraLife => "heart",
            SpacePickupKind::Overdrive => "R",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SpaceEnemyKind {
    // Alien
    XenoScout,
    VoidWeaver,
    NebulaJelly,
    // Monster
    StarLeech,
    GorgonEye,
    // Mutant
    BlightPod,
    BioMite,
    // Humanoid
    CorsairAce,
    // Mechanical
    AegisDrone,
    RailTurret,
}

#[derive(Debug, Clone, Copy)]
pub struct SpaceEnemySpec {
    pub w: f32,
    pub h: f32,
    pub hp: i32,
    pub score: i32,
    pub color: u32,
    pub name: &'static str,
    pub category: CreatureCategory,
}

impl SpaceEnemyKind {
    pub fn spec(self) -> SpaceEnemySpec {
        match self {
            SpaceEnemyKind::XenoScout => SpaceEnemySpec {
                w: 16.0, h: 12.0, hp: 2, score: 110, color: 0xFFA3E635,
                name: "XENO SCOUT", category: CreatureCategory::Alien,
            },
            SpaceEnemyKind::VoidWeaver => SpaceEnemySpec {
                w: 16.0, h: 16.0, hp: 3, score: 220, color: 0xFFC084FC,
                name: "VOID WEAVER", category: CreatureCategory::Alien,
            },
            SpaceEnemyKind::NebulaJelly => SpaceEnemySpec {
                w: 16.0, h: 14.0, hp: 3, score: 190, color: 0xFF38BDF8,
                name: "NEBULA JELLY", category: CreatureCategory::Alien,
            },
            SpaceEnemyKind::StarLeech => SpaceEnemySpec {
                w: 14.0, h: 16.0, hp: 2, score: 160, color: 0xFFFB7185,
                name: "STAR LEECH", category: CreatureCategory::Monster,
            },
            SpaceEnemyKind::GorgonEye => SpaceEnemySpec {
                w: 18.0, h: 16.0, hp: 5, score: 260, color: 0xFFF43F5E,
                name: "GORGON EYE", category: CreatureCategory::Monster,
            },
            SpaceEnemyKind::BlightPod => SpaceEnemySpec {
                w: 16.0, h: 16.0, hp: 4, score: 210, color: 0xFF84CC16,
                name: "BLIGHT POD", category: CreatureCategory::Mutant,
            },
            SpaceEnemyKind::BioMite => SpaceEnemySpec {
                w: 12.0, h: 10.0, hp: 1, score: 90, color: 0xFFBEF264,
                name: "BIO MITE", category: CreatureCategory::Mutant,
            },
            SpaceEnemyKind::CorsairAce => SpaceEnemySpec {
                w: 16.0, h: 14.0, hp: 3, score: 240, color: 0xFFFF4FA3,
                name: "CORSAIR ACE", category: CreatureCategory::Humanoid,
            },
            SpaceEnemyKind::AegisDrone => SpaceEnemySpec {
                w: 16.0, h: 14.0, hp: 4, score: 230, color: 0xFF67E8F9,
                name: "AEGIS DRONE", category: CreatureCategory::Mechanical,
            },
            SpaceEnemyKind::RailTurret => SpaceEnemySpec {
                w: 16.0, h: 16.0, hp: 4, score: 250, color: 0xFFFFB347,
                name: "RAIL PROBE", category: CreatureCategory::Mechanical,
            },
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SpaceBossKind {
    Dreadnought,
    LeviathanHydra,
    AstralOvermind,
    ValkyriePrime,
}

impl SpaceBossKind {
    pub fn for_wave(wave: i32) -> Option<Self> {
        if wave <= 0 || wave % 3 != 0 {
            return None;
        }
        let tier = ((wave - 1) / 3) % 4;
        Some(match tier {
            0 => SpaceBossKind::Dreadnought,
            1 => SpaceBossKind::LeviathanHydra,
            2 => SpaceBossKind::AstralOvermind,
            _ => SpaceBossKind::ValkyriePrime,
        })
    }

    pub fn name(self) -> &'static str {
        match self {
            SpaceBossKind::Dreadnought => "DREADNOUGHT MK-IX",
            SpaceBossKind::LeviathanHydra => "LEVIATHAN HYDRA",
            SpaceBossKind::AstralOvermind => "ASTRAL OVERMIND",
            SpaceBossKind::ValkyriePrime => "VALKYRIE PRIME",
        }
    }

    pub fn subtitle(self) -> &'static str {
        match self {
            SpaceBossKind::Dreadnought => "HEAVY SIEGE FLAGSHIP",
            SpaceBossKind::LeviathanHydra => "COSMIC VOID MONSTER",
            SpaceBossKind::AstralOvermind => "PSIONIC ALIEN ENTITY",
            SpaceBossKind::ValkyriePrime => "CYBER-ACE DREADSUIT",
        }
    }

    pub fn category(self) -> CreatureCategory {
        match self {
            SpaceBossKind::Dreadnought => CreatureCategory::Mechanical,
            SpaceBossKind::LeviathanHydra => CreatureCategory::Monster,
            SpaceBossKind::AstralOvermind => CreatureCategory::Alien,
            SpaceBossKind::ValkyriePrime => CreatureCategory::Humanoid,
        }
    }

    pub fn size(self) -> (f32, f32) {
        match self {
            SpaceBossKind::Dreadnought => (60.0, 38.0),
            SpaceBossKind::LeviathanHydra => (62.0, 42.0),
            SpaceBossKind::AstralOvermind => (54.0, 46.0),
            SpaceBossKind::ValkyriePrime => (44.0, 40.0),
        }
    }

    pub fn color(self) -> u32 {
        match self {
            SpaceBossKind::Dreadnought => 0xFF4DE2FF,
            SpaceBossKind::LeviathanHydra => 0xFFF43F5E,
            SpaceBossKind::AstralOvermind => 0xFFC084FC,
            SpaceBossKind::ValkyriePrime => 0xFFFF4FA3,
        }
    }
}

pub fn sector_title_for_wave(wave: i32) -> &'static str {
    match wave {
        1 => "SECTOR ORION: SCOUT VANGUARD",
        2 => "ASTEROID BELT: SWARM BREACH",
        3 => "BOSS ALERT: DREADNOUGHT MK-IX",
        4 => "NEBULA RIFT: PSYCHIC AMBUSH",
        5 => "IRON CONVOY: RAIL BLOCKADE",
        6 => "BOSS ALERT: LEVIATHAN HYDRA",
        7 => "MUTATION CORE: HIVE STORM",
        8 => "CORSAIR CITADEL: ACE SQUADRON",
        9 => "BOSS ALERT: ASTRAL OVERMIND",
        10 => "OMEGA SECTOR: DEEP STRIKE",
        11 => "OMEGA SECTOR: VANGUARD ELITE",
        12 => "BOSS ALERT: VALKYRIE PRIME",
        _ if wave % 3 == 0 => "SECTOR BOSS INTERCEPT",
        _ => "OMEGA SECTOR: ENDLESS ASSAULT",
    }
}
