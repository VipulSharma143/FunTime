use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::constants::WeaponKind;
use crate::controls::GameControls;
use crate::ui::HudVfx;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Mode {
    Title,
    Playing,
    Paused,
    Clear,
    GameOver,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct InputState {
    pub left: bool,
    pub right: bool,
    pub up: bool,
    pub down: bool,
    pub jump: bool,
    pub fire: bool,
}

#[derive(Debug, Clone)]
pub struct HudState {
    pub mode: Mode,
    pub score: i32,
    pub hi: i32,
    pub stage: i32,
    pub hp: i32,
    pub max_hp: i32,
    pub lives: i32,
    pub vfx: HudVfx,
    pub weapon: WeaponKind,
    pub rapid: bool,
    pub shield: bool,
    pub boss_active: bool,
    pub boss_hp: f32,
    pub boss_max: f32,
    pub boss_name: &'static str,
    pub progress: f32,
    pub muted: bool,
    pub checkpoint: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StageSummary {
    pub stage: i32,
    pub score: i32,
    pub hp: i32,
    pub lives: i32,
    pub time: f32,
    pub next_stage: i32,
    pub has_next: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Preset {
    Low,
    Medium,
    High,
    Ultra,
    Cinematic,
    Custom,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TimeMode {
    Auto,
    Day,
    Sunset,
    Night,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum WeatherMode {
    Auto,
    Clear,
    Rain,
    Snow,
    Fog,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GfxSettings {
    pub preset: Preset,
    pub lights: usize,
    pub shadows: bool,
    pub gi: bool,
    pub ao: bool,
    pub reflections: bool,
    pub water: bool,
    pub fog: bool,
    pub particles: f32,
    pub bloom: bool,
    pub vignette: bool,
    pub grain: bool,
    pub scanlines: bool,
    pub post: bool,
    pub brightness: f32,
    pub contrast: f32,
    pub time: TimeMode,
    pub weather: WeatherMode,
}

impl Default for GfxSettings {
    fn default() -> Self {
        Self {
            preset: Preset::High,
            lights: 16,
            shadows: true,
            gi: true,
            ao: true,
            reflections: true,
            water: true,
            fog: true,
            particles: 0.7,
            bloom: true,
            vignette: true,
            grain: false,
            scanlines: true,
            post: true,
            brightness: 0.0,
            contrast: 1.0,
            time: TimeMode::Auto,
            weather: WeatherMode::Auto,
        }
    }
}

impl GfxSettings {
    pub fn apply_preset(&mut self, preset: Preset) {
        let time = self.time;
        let weather = self.weather;
        let brightness = self.brightness;
        let contrast = self.contrast;
        *self = Self::default();
        self.preset = preset;
        match preset {
            Preset::Low => {
                self.lights = 0;
                self.shadows = false;
                self.gi = false;
                self.ao = false;
                self.reflections = false;
                self.water = false;
                self.fog = false;
                self.particles = 0.25;
                self.bloom = false;
            }
            Preset::Medium => {
                self.lights = 8;
                self.shadows = false;
                self.ao = false;
                self.particles = 0.5;
            }
            Preset::High => {}
            Preset::Ultra => {
                self.lights = 24;
                self.shadows = true;
                self.particles = 1.0;
            }
            Preset::Cinematic => {
                self.lights = 24;
                self.shadows = true;
                self.particles = 1.0;
                self.grain = true;
            }
            Preset::Custom => {}
        }
        self.time = time;
        self.weather = weather;
        self.brightness = brightness;
        self.contrast = contrast;
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum CreatureCategory {
    Monster,
    Alien,
    Humanoid,
    Mechanical,
    Mutant,
}

impl CreatureCategory {
    pub fn label(self) -> &'static str {
        match self {
            CreatureCategory::Monster => "MONSTER",
            CreatureCategory::Alien => "ALIEN",
            CreatureCategory::Humanoid => "HUMANOID",
            CreatureCategory::Mechanical => "MECH",
            CreatureCategory::Mutant => "MUTANT",
        }
    }

    pub fn blood_color(self) -> u32 {
        match self {
            CreatureCategory::Monster => 0xFFFF6B3A,
            CreatureCategory::Alien => 0xFF4DE2FF,
            CreatureCategory::Humanoid => 0xFFFF5D6C,
            CreatureCategory::Mechanical => 0xFFFFE45C,
            CreatureCategory::Mutant => 0xFF9BE564,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum AudioEvent {
    Start,
    Jump,
    Shoot(WeaponKind),
    EnemyShoot,
    Hit,
    BossHit,
    Explode { big: bool },
    PodBreak,
    Hurt,
    Death,
    Pickup,
    OneUp,
    Warning,
    StageClear,
    GameOver,
    StartMusic,
    StopMusic,
    SetMuted(bool),
    Dash,
    ShieldBlock,
    Charge,
    BeamFire,
    BossRoar,
}

/// Persistent player profile and per-game control settings shared across all consoles/hosts.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct SaveData {
    pub hi: i32,
    pub muted: bool,
    pub gfx: GfxSettings,
    #[serde(default)]
    pub last_disc: usize,
    #[serde(default)]
    pub controls: BTreeMap<String, GameControls>,
    #[serde(default)]
    pub relay_url: Option<String>,
}

impl SaveData {
    pub fn controls_for_disc(&self, disc_id: &str) -> GameControls {
        self.controls
            .get(disc_id)
            .cloned()
            .unwrap_or_else(|| GameControls::default_for_disc(disc_id))
    }

    pub fn controls_for_disc_mut(&mut self, disc_id: &str) -> &mut GameControls {
        self.controls
            .entry(disc_id.to_string())
            .or_insert_with(|| GameControls::default_for_disc(disc_id))
    }
}
