use crate::constants::{BossKind, EnemyKind, PickupKind, WeaponKind};
pub use funtime_common::{
    AdaptiveDifficulty, AudioEvent, DifficultyProfile, DifficultyTier, GfxSettings, HudState,
    InputState, Mode, Preset, StageSummary, TimeMode, WeatherMode,
};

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
    pub unlocked_weapons: u8,
    pub weapon_fx_t: f32,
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
pub enum EnemyAnimState {
    Idle,
    Move,
    FastMove,
    Windup,
    Attack,
    Special,
    Hurt,
    Dead,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BossState {
    Enter,
    Move,
    Telegraph,
    AttackA,
    AttackB,
    Special,
    Recover,
    Dying,
    Dead,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EntityKind {
    Enemy(EnemyKind),
    Boss(BossKind),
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
    pub anim_state: EnemyAnimState,
    pub state_t: f32,
    pub ai_cd: f32,
    pub shielded: bool,
    pub enraged: bool,
    pub telegraph_active: bool,
    pub telegraph_x: f32,
    pub telegraph_y: f32,
    pub active: bool,
    pub hop_t: f32,
    pub hunter: bool,
    pub phase: i32,
    pub state: BossState,
    pub timer: f32,
    pub vulnerable: f32,
    pub slam_x: f32,
    pub slam_y: f32,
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
    Acid,
    Missile,
    Beam,
    Chakram,
    Shockwave,
    Mine,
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
    pub grazed: bool,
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
    pub max_life: f32,
    pub collected: bool,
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
