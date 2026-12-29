pub mod astro_viper;
pub mod pixel_raid;

use crate::arcade::{ArcadeGame, DiscInfo};
use crate::session::SaveData;

/// Registry entry linking a game disc's metadata to its constructor.
///
/// # How to add a new game to the CD Player
/// 1. Create `crates/core/src/games/<your_game>.rs` implementing [`ArcadeGame`].
/// 2. Define `pub const DISC: DiscInfo` and `pub fn create(seed: u64, save: &SaveData) -> Box<dyn ArcadeGame>`.
/// 3. Declare `pub mod <your_game>;` above and append `DiscEntry` to [`GAME_CATALOG`] below.
/// The CD Player UI will automatically list, preview, and launch your new game across Desktop, Web, Android, and TUI.
#[derive(Clone, Copy)]
pub struct DiscEntry {
    pub info: &'static DiscInfo,
    pub create: fn(seed: u64, save: &SaveData) -> Box<dyn ArcadeGame>,
}

pub const GAME_CATALOG: &[DiscEntry] = &[
    DiscEntry {
        info: &pixel_raid::DISC,
        create: pixel_raid::create,
    },
    DiscEntry {
        info: &astro_viper::DISC,
        create: astro_viper::create,
    },
];

pub fn create_disc(index: usize, seed: u64, save: &SaveData) -> Box<dyn ArcadeGame> {
    let entry = &GAME_CATALOG[index % GAME_CATALOG.len()];
    (entry.create)(seed, save)
}
