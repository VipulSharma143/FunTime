// Core tuning values. All gameplay happens in a 480x270 "virtual" pixel space
// that gets scaled up (nearest-neighbour) to fill the arcade cabinet on screen.
export const VIEW_W = 480;
export const VIEW_H = 270;
export const TILE = 16;
export const GROUND_Y = 240;

export const GRAVITY = 1500;
export const MAX_FALL = 560;
export const RUN_SPEED = 140;
export const JUMP_V = 540;
export const JUMP_CUT = 190;
export const PLAYER_W = 12;
export const PLAYER_H = 16;
export const STEP = 1 / 60;

// Heights (top edge) of the three tiers of one-way platforms.
export const PLAT_Y = [160, 128, 96] as const;

export type EnemyKind = "grunt" | "runner" | "gunner" | "hopper" | "sentry" | "drone" | "pod";
export type WeaponKind = "pulse" | "spread" | "laser";
export type PickupKind = "health" | "spread" | "laser" | "rapid" | "shield" | "life";

export const ENEMY_INFO: Record<EnemyKind, { w: number; h: number; hp: number; score: number; name: string }> = {
  grunt: { w: 14, h: 16, hp: 2, score: 100, name: "GRUNT" },
  runner: { w: 14, h: 16, hp: 2, score: 150, name: "STRIKER" },
  gunner: { w: 14, h: 16, hp: 4, score: 250, name: "GUNNER" },
  hopper: { w: 14, h: 14, hp: 3, score: 200, name: "HOPPER" },
  sentry: { w: 16, h: 16, hp: 6, score: 300, name: "SENTRY" },
  drone: { w: 16, h: 12, hp: 3, score: 200, name: "DRONE" },
  pod: { w: 16, h: 14, hp: 1, score: 50, name: "POD" },
};

export const BOSS_INFO = { w: 48, h: 44, hitW: 40, hitH: 38, name: "MECH WARDEN" };

export const WEAPON_INFO: Record<WeaponKind, { label: string; rate: number; dmg: number; speed: number; color: string; core: string }> = {
  pulse: { label: "PULSE", rate: 0.185, dmg: 1, speed: 330, color: "#ffe45c", core: "#fffbe0" },
  spread: { label: "SPREAD", rate: 0.3, dmg: 1, speed: 280, color: "#ff9a3c", core: "#ffe45c" },
  laser: { label: "LASER", rate: 0.25, dmg: 2, speed: 470, color: "#4de2ff", core: "#e8fdff" },
};

export const PICKUP_INFO: Record<PickupKind, { label: string; color: string; icon: string; desc: string }> = {
  health: { label: "MEDKIT", color: "#ff5d6c", icon: "plus", desc: "+1 ARMOR" },
  spread: { label: "SPREAD", color: "#ffb347", icon: "S", desc: "SPREAD SHOT" },
  laser: { label: "LASER", color: "#4de2ff", icon: "L", desc: "PIERCING LASER" },
  rapid: { label: "RAPID", color: "#ff8ad8", icon: "R", desc: "RAPID FIRE" },
  shield: { label: "SHIELD", color: "#7cff9b", icon: "shield", desc: "SHIELD" },
  life: { label: "1 UP", color: "#9be564", icon: "heart", desc: "EXTRA LIFE" },
};

export const MAX_HP = 5;

// Reinforcements that keep arriving while you push through a stage.
export const SPAWN_FIRST_DELAY = 1;
export const spawnInterval = (stage: number) => Math.max(0.5, 0.8 - (stage - 1) * 0.06);
export const spawnCap = (stage: number) => Math.min(12, 8 + Math.floor((stage - 1) / 2));
export const LEVEL_CLEAR_TIME = 2.2;
export const ROWS = 17;
export const GROUND_ROW = 15;
export const PLAT_ROWS = [10, 8, 6] as const;
