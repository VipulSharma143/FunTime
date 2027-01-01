pub mod arcade;
pub mod constants;
pub mod controls;
pub mod difficulty;
pub mod multiplayer;
pub mod perf;
pub mod synth;
pub mod types;
pub mod ui;

pub use arcade::{ArcadeGame, DiscEntry, DiscInfo, Hotkey, NavKey, StepOutcome};
pub use constants::{
    WeaponInfo, WeaponKind, DROPPED_ITEM_LIFE_SEC, MAX_HP, MAX_LIVES, START_HP, START_LIVES,
    STEP, VIEW_H, VIEW_H_F, VIEW_W, VIEW_W_F,
};
pub use controls::*;
pub use difficulty::{AdaptiveDifficulty, DifficultyProfile, DifficultyTier, PerformanceMetrics};
pub use perf::PerformanceGovernor;
pub use multiplayer::{
    draw_avatar_mini_face, draw_avatar_portrait, draw_mini_heart, generate_room_code,
    sanitize_player_name, sanitize_room_code, ClientNetMsg, EphemeralMatchConfig,
    LanBeaconPacket, PlayerAvatar, RoomCardInfo, RoomPlayerMeta, ServerNetMsg,
    DEFAULT_RELAY_PORT, LAN_DISCOVERY_PORT, MAX_PLAYER_NAME_LEN, MAX_ROOM_PLAYERS,
    MIN_ROOM_PLAYERS,
};
pub use synth::SoundBank;
pub use types::{
    AudioEvent, CreatureCategory, GfxSettings, HudState, InputState, Mode, Preset, SaveData,
    StageSummary, TimeMode, WeatherMode,
};
pub use ui::{
    draw_pixel_btn, draw_small_btn, draw_touch_overlay, icon_glyph, HitButton, HudVfx, UiAction,
    HERO_FACE_ICON, VIPER_SHIP_ICON,
};
