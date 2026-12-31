pub mod constants;
pub mod types;

use funtime_common::DiscInfo;

pub const DISC: DiscInfo = DiscInfo {
    disc_number: 1,
    id: "pixel-raid",
    title: "SECTOR RAID",
    subtitle: "CONTRA-STYLE RUN & GUN",
    genre: "ACTION PLATFORMER",
    year: concat!("v", env!("CARGO_PKG_VERSION")),
    players: "1 PLAYER",
    controls_hint: "A/D: RUN  ·  W/S/↑/↓: 8-WAY AIM  ·  SPACE: JUMP  ·  J/Z: FIRE",
    summary: "MULTI-TIER BRIDGES, DIVERSE CREATURES, POWER PODS & 4 UNIQUE BOSSES.",
    disc_color: 0xFFD13A2A,
    accent_color: 0xFFFFE45C,
    trim_color: 0xFF4DE2FF,
};
