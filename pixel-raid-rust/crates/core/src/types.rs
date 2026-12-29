use serde::{Deserialize, Serialize};

use crate::constants::{EnemyKind, PickupKind, WeaponKind};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Mode {
    Title,
    Playing,
    Paused,
    Clear,
    GameOver,
}

#[derive(Debug, Clone, Copy, Default)]
pub struct InputState {
    pub left: bool,
    pub right: bool,
    pub up: bool,
    pub down: bool,
    pub jump: bool,
    pub fire: bool,
}

#[derive(Debug, Clone)]
pub struct PlayerState {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
    pub vx: f32,
    pub vy: f32,
    pub facing: i32,
    pub on_ground: bool,
    pub coyote: f32,
    pub jump_buf: f32,
    pub jump_cut: bool,
    pub jump_held: bool,
    pub drop_t: f32,
    pub prev_down: bool,
    pub aim_x: i8,
    pub aim_y: i8,
    pub hp: i32,
    pub invuln: f32,
    pub shield: bool,
    pub weapon: WeaponKind,
    pub rapid: bool,
    pub fire_cd: f32,
    pub anim_t: f32,
    pub muzzle: f32,
    pub dead: bool,
    pub dead_t: f32,
    pub spawn_x: f32,
    pub spawn_y: f32,
    pub has_cp: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BossState {
    Enter,
    Hover,
    Fan,
    Spread,
    Slam,
    Rise,
    Rain,
    Dying,
    Dead,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EntityKind {
    Enemy(EnemyKind),
    Boss,
}

#[derive(Debug, Clone)]
pub struct Enemy {
    pub id: u32,
    pub kind: EntityKind,
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
    pub vx: f32,
    pub vy: f32,
    pub hp: f32,
    pub max_hp: f32,
    pub t: f32,
    pub dir: i32,
    pub base_y: f32,
    pub home_x: f32,
    pub range: f32,
    pub on_ground: bool,
    pub hit_flash: f32,
    pub dead: bool,
    pub dead_t: f32,
    pub score: i32,
    pub shoot_t: f32,
    pub burst: f32,
    pub anim: usize,
    pub active: bool,
    pub hop_t: f32,
    pub hunter: bool,
    pub phase: i32,
    pub state: BossState,
    pub timer: f32,
    pub vulnerable: f32,
    pub slam_x: f32,
    pub shots: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BulletKind {
    Pulse,
    Spread,
    Laser,
    Enemy,
    Orb,
    Boss,
}

#[derive(Debug, Clone)]
pub struct Bullet {
    pub x: f32,
    pub y: f32,
    pub vx: f32,
    pub vy: f32,
    pub w: f32,
    pub h: f32,
    pub life: f32,
    pub dmg: f32,
    pub friendly: bool,
    pub kind: BulletKind,
    pub color: u32,
    pub core: u32,
    pub pierce: i32,
    pub hits: Vec<u32>,
    pub t: f32,
    pub grav: f32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ParticleShape {
    Sq,
    Shard,
    Ring,
    Plus,
}

#[derive(Debug, Clone)]
pub struct Particle {
    pub x: f32,
    pub y: f32,
    pub vx: f32,
    pub vy: f32,
    pub life: f32,
    pub max: f32,
    pub size: i32,
    pub color: u32,
    pub grav: f32,
    pub shape: ParticleShape,
}

#[derive(Debug, Clone)]
pub struct Floater {
    pub x: f32,
    pub y: f32,
    pub text: String,
    pub life: f32,
    pub color: u32,
}

#[derive(Debug, Clone)]
pub struct Pickup {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
    pub vx: f32,
    pub vy: f32,
    pub kind: PickupKind,
    pub t: f32,
    pub on_ground: bool,
    pub life: f32,
}

#[derive(Debug, Clone)]
pub struct LostPowerUp {
    pub x: f32,
    pub y: f32,
    pub vx: f32,
    pub vy: f32,
    pub kind: PickupKind,
    pub life: f32,
}

#[derive(Debug, Clone)]
pub struct Portal {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
    pub active: bool,
    pub t: f32,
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

#[derive(Debug, Clone)]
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

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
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
}
