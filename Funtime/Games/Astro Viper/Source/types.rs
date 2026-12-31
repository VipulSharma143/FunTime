use crate::config::{SpaceBossKind, SpaceEnemyKind, SpacePickupKind};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SpaceAnimState {
    Idle,
    Move,
    Windup,
    Attack,
    Special,
    Dead,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SpaceBossState {
    Enter,
    Move,
    Telegraph,
    AttackA,
    AttackB,
    Special,
    Recover,
    Dying,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BoltKind {
    PlayerPulse,
    PlayerTwin,
    PlayerSpread,
    EnemyDart,
    EnemyAimed,
    EnemyBeam,
    EnemyAcid,
    EnemyMine,
}

pub struct Star {
    pub x: f32,
    pub y: f32,
    pub speed: f32,
    pub color: u32,
}

pub struct SpaceBolt {
    pub x: f32,
    pub y: f32,
    pub vx: f32,
    pub vy: f32,
    pub w: f32,
    pub h: f32,
    pub friendly: bool,
    pub pierce: bool,
    pub kind: BoltKind,
    pub color: u32,
    pub life: f32,
    pub t: f32,
    pub grazed: bool,
}

pub struct SpaceEnemy {
    pub id: u32,
    pub kind: SpaceEnemyKind,
    pub x: f32,
    pub y: f32,
    pub home_x: f32,
    pub base_y: f32,
    pub vx: f32,
    pub vy: f32,
    pub hp: i32,
    pub max_hp: i32,
    pub t: f32,
    pub state_t: f32,
    pub anim_state: SpaceAnimState,
    pub ai_cd: f32,
    pub fire_cd: f32,
    pub hit_flash: f32,
    pub dead: bool,
    pub dead_t: f32,
    pub shielded: bool,
    pub telegraph_active: bool,
    pub telegraph_x: f32,
    pub telegraph_y: f32,
    pub spawned_add: bool,
}

pub struct SpaceBoss {
    pub kind: SpaceBossKind,
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
    pub vx: f32,
    pub vy: f32,
    pub hp: i32,
    pub max_hp: i32,
    pub phase: i32,
    pub t: f32,
    pub state: SpaceBossState,
    pub timer: f32,
    pub burst: f32,
    pub shots: usize,
    pub hit_flash: f32,
    pub shielded: bool,
    pub vulnerable: f32,
    pub telegraph_active: bool,
    pub telegraph_x: f32,
    pub telegraph_y: f32,
    pub target_x: f32,
    pub target_y: f32,
    pub dead: bool,
}

pub struct SpacePickup {
    pub x: f32,
    pub y: f32,
    pub vy: f32,
    pub kind: SpacePickupKind,
    pub t: f32,
    pub life: f32,
    pub max_life: f32,
    pub pickup_grace: f32,
    pub collected: bool,
}

pub struct Spark {
    pub x: f32,
    pub y: f32,
    pub vx: f32,
    pub vy: f32,
    pub life: f32,
    pub max: f32,
    pub color: u32,
}

pub struct SpaceFloater {
    pub x: f32,
    pub y: f32,
    pub text: String,
    pub life: f32,
    pub color: u32,
}
