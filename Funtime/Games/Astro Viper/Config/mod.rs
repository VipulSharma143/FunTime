use funtime_common::DiscInfo;

pub const DISC: DiscInfo = DiscInfo {
    disc_number: 2,
    id: "astro-viper",
    title: "ASTRO VIPER",
    subtitle: "HYPERGALACTIC WAVE SHOOTER",
    genre: "ARCADE SHMUP",
    year: concat!("v", env!("CARGO_PKG_VERSION")),
    players: "1 PLAYER",
    controls_hint: "WASD/ARROWS: FLY  ·  J/Z/SPACE: FIRE  ·  P: PAUSE  ·  TAB: EJECT",
    summary: "DODGE ALIEN SWARMS, COLLECT TWIN LASERS & DEFEND SECTOR ORION.",
    disc_color: 0xFF1D6A9E,
    accent_color: 0xFF4DE2FF,
    trim_color: 0xFFFF8AD8,
};

pub const STAR_COUNT: usize = 56;
pub const START_HP: i32 = 4;
pub const PLAYER_START_OFFSET_Y: f32 = 38.0;
pub const PLAYER_SPEED_X: f32 = 185.0;
pub const PLAYER_SPEED_Y: f32 = 135.0;
pub const PLAYER_MIN_Y: f32 = 48.0;
pub const PLAYER_MARGIN_X: f32 = 16.0;
pub const PLAYER_MARGIN_BOTTOM: f32 = 24.0;
pub const INITIAL_SHIELD_SEC: f32 = 2.0;
pub const INITIAL_INVULN_SEC: f32 = 1.5;
pub const TWIN_LASER_DURATION_SEC: f32 = 7.0;
pub const TWIN_DROP_CHANCE: f32 = 0.14;
pub const RAPID_FIRE_COOLDOWN: f32 = 0.13;
pub const NORMAL_FIRE_COOLDOWN: f32 = 0.19;
pub const WAVE_CLEAR_BONUS: i32 = 500;
pub const WAVE_CLEAR_DELAY_SEC: f32 = 1.2;
