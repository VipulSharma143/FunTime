import type { EnemyKind, PickupKind, WeaponKind } from "./constants";
import type { LevelData } from "./level";

export type Mode = "title" | "playing" | "paused" | "clear" | "gameover";

export interface InputState {
  left: boolean;
  right: boolean;
  up: boolean;
  down: boolean;
  jump: boolean;
  fire: boolean;
}

/** Edge-triggered actions (a tap), consumed by the engine. */
export interface InputPulse {
  jump: boolean;
  any: boolean;
}

export interface PlayerState {
  x: number;
  y: number;
  w: number;
  h: number;
  vx: number;
  vy: number;
  facing: 1 | -1;
  onGround: boolean;
  coyote: number;
  jumpBuf: number;
  jumpCut: boolean;
  jumpHeld: boolean;
  hp: number;
  invuln: number;
  shield: boolean;
  weapon: WeaponKind;
  rapid: boolean;
  fireCd: number;
  animT: number;
  muzzle: number;
  dead: boolean;
  deadT: number;
  spawnX: number;
  spawnY: number;
  hasCp: boolean;
}

export type BossState = "enter" | "hover" | "fan" | "spread" | "slam" | "rise" | "rain" | "dying" | "dead";

export interface Enemy {
  id: number;
  kind: EnemyKind | "boss";
  x: number;
  y: number;
  w: number;
  h: number;
  vx: number;
  vy: number;
  hp: number;
  maxHp: number;
  t: number;
  dir: 1 | -1;
  baseY: number;
  homeX: number;
  range: number;
  onGround: boolean;
  hitFlash: number;
  dead: boolean;
  deadT: number;
  score: number;
  shootT: number;
  burst: number;
  anim: number;
  active: boolean;
  hopT: number;
  /** Spawned reinforcement that chases the player instead of patrolling. */
  hunter: boolean;
  // boss only
  phase: number;
  state: BossState;
  timer: number;
  vulnerable: number;
  slamX: number;
  shots: number;
}

export interface Bullet {
  x: number;
  y: number;
  vx: number;
  vy: number;
  w: number;
  h: number;
  life: number;
  dmg: number;
  friendly: boolean;
  kind: "pulse" | "spread" | "laser" | "enemy" | "orb" | "boss";
  color: string;
  core: string;
  pierce: number;
  hits: number[];
  t: number;
  grav: number;
}

export interface Particle {
  x: number;
  y: number;
  vx: number;
  vy: number;
  life: number;
  max: number;
  size: number;
  color: string;
  grav: number;
  shape: "sq" | "shard" | "ring" | "plus";
}

export interface Floater {
  x: number;
  y: number;
  text: string;
  life: number;
  color: string;
}

export interface Pickup {
  x: number;
  y: number;
  w: number;
  h: number;
  vx: number;
  vy: number;
  kind: PickupKind;
  t: number;
  onGround: boolean;
  life: number;
}

/** A power-up knocked off the player: purely visual, cannot be collected. */
export interface LostPowerUp {
  x: number;
  y: number;
  vx: number;
  vy: number;
  kind: PickupKind;
  life: number;
}

export interface Portal {
  x: number;
  y: number;
  w: number;
  h: number;
  active: boolean;
  t: number;
}

export interface HudState {
  mode: Mode;
  score: number;
  hi: number;
  stage: number;
  hp: number;
  maxHp: number;
  lives: number;
  weapon: WeaponKind;
  rapid: boolean;
  shield: boolean;
  bossActive: boolean;
  bossHp: number;
  bossMax: number;
  bossName: string;
  progress: number;
  muted: boolean;
  checkpoint: boolean;
}

export interface StageSummary {
  stage: number;
  score: number;
  hp: number;
  lives: number;
  time: number;
  nextStage: number;
  hasNext: boolean;
}

/** Everything the renderer needs for one frame. */
export interface RenderState {
  mode: Mode;
  stage: number;
  theme: number;
  time: number;
  camX: number;
  level: LevelData | null;
  player: PlayerState | null;
  enemies: Enemy[];
  bullets: Bullet[];
  particles: Particle[];
  floaters: Floater[];
  pickups: Pickup[];
  lost: LostPowerUp[];
  portal: Portal | null;
  boss: Enemy | null;
  bossIntro: number;
  shake: number;
  flash: number;
  stageClearT: number;
  demoX: number;
  introT: number;
}
