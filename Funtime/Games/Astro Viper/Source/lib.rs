#[path = "../Assets/mod.rs"]
pub mod assets;
#[path = "../Config/mod.rs"]
pub mod config;
pub mod game;

pub use config::DISC;
pub use game::{create, AstroViperCartridge};
