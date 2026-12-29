// Game engine: fixed-timestep simulation, tile collision, enemy AI, the boss
// fight and the stage flow. Runs entirely outside React; App just subscribes.

import { audio } from "./audio";
import {
  BOSS_INFO,
  ENEMY_INFO,
  GRAVITY,
  JUMP_CUT,
  JUMP_V,
  LEVEL_CLEAR_TIME,
  MAX_FALL,
  MAX_HP,
  PICKUP_INFO,
  PLAYER_H,
  PLAYER_W,
  RUN_SPEED,
  SPAWN_FIRST_DELAY,
  spawnCap,
  spawnInterval,
  STEP,
  TILE,
  VIEW_H,
  VIEW_W,
  WEAPON_INFO,
  type EnemyKind,
  type PickupKind,
  type WeaponKind,
} from "./constants";
import { GROUND_ROW } from "./constants";
import { isHazard, isOneWay, isSolid, tileAt, T_SPIKE, type LevelData, generateLevel } from "./level";
import { Renderer } from "./renderer";
import { gfx } from "./gfx/settings";
import type {
  Bullet,
  Enemy,
  Floater,
  HudState,
  InputState,
  LostPowerUp,
  Mode,
  Particle,
  Pickup,
  PlayerState,
  Portal,
  RenderState,
  StageSummary,
} from "./types";

interface Body {
  x: number;
  y: number;
  w: number;
  h: number;
  vx: number;
  vy: number;
  onGround: boolean;
}

export interface GameCallbacks {
  onHud: (h: HudState) => void;
  onStageClear: (s: StageSummary) => void;
  onGameOver: (score: number, stage: number) => void;
  onStageStart: (stage: number) => void;
}

const clamp = (v: number, a: number, b: number) => (v < a ? a : v > b ? b : v);
const lerp = (a: number, b: number, t: number) => a + (b - a) * t;
const approach = (v: number, target: number, delta: number) => (v < target ? Math.min(target, v + delta) : Math.max(target, v - delta));
const overlaps = (a: { x: number; y: number; w: number; h: number }, b: { x: number; y: number; w: number; h: number }) =>
  a.x < b.x + b.w && a.x + a.w > b.x && a.y < b.y + b.h && a.y + a.h > b.y;

const FLYING: EnemyKind[] = ["drone", "pod"];

export class Game {
  input: InputState = { left: false, right: false, up: false, down: false, jump: false, fire: false };

  mode: Mode = "title";
  stage = 1;
  score = 0;
  hi = 0;
  lives = 3;

  private cb: GameCallbacks;
  private renderer: Renderer;
  private level!: LevelData;
  private seed = (Date.now() % 90000) + 1;

  private player!: PlayerState;
  private enemies: Enemy[] = [];
  private bullets: Bullet[] = [];
  private particles: Particle[] = [];
  private floaters: Floater[] = [];
  private pickups: Pickup[] = [];
  private lost: LostPowerUp[] = [];
  private spawnT = SPAWN_FIRST_DELAY;
  private spawnIndex = 0;
  private portal: Portal | null = null;
  private boss: Enemy | null = null;

  private camX = 0;
  private time = 0;
  private stageTime = 0;
  private demoT = 0;
  private shake = 0;
  private flash = 0;
  private bossIntro = 0;
  private arenaLocked = false;
  private arenaX = -1;
  private stageClearT = 0;
  private clearReported = false;
  private nextLifeAt = 6000;
  private gameOverT = 0;
  private prevJump = false;
  private jumpQueued = false;
  private hudSig = "";
  private nextId = 1;

  private raf = 0;
  private lastDraw = 0;
  private last = 0;
  private acc = 0;
  private running = false;

  constructor(canvas: HTMLCanvasElement, cb: GameCallbacks) {
    this.cb = cb;
    this.renderer = new Renderer(canvas);
    try {
      this.hi = Number(localStorage.getItem("pixelraid.hi") ?? "0") || 0;
    } catch {
      this.hi = 0;
    }
    this.loadStage(1);
    this.mode = "title";
  }

  // ------------------------------------------------------------ lifecycle
  mount(): void {
    if (this.running) return;
    this.running = true;
    this.last = performance.now();
    this.acc = 0;
    this.raf = requestAnimationFrame(this.frame);
  }

  destroy(): void {
    this.running = false;
    cancelAnimationFrame(this.raf);
    audio.stopMusic();
  }

  private frame = (now: number): void => {
    if (!this.running) return;
    this.raf = requestAnimationFrame(this.frame);
    const dtRaw = Math.min(0.08, Math.max(0, (now - this.last) / 1000));
    this.last = now;
    this.acc += dtRaw;
    let guard = 0;
    while (this.acc >= STEP && guard++ < 5) {
      this.tick(STEP);
      this.acc -= STEP;
    }
    if (guard >= 5) this.acc = 0;
    // optional frame cap: the simulation keeps its own fixed step
    if (gfx.fpsLimit && now - this.lastDraw < 1000 / gfx.fpsLimit - 2) return;
    this.lastDraw = now;
    this.renderer.draw(this.buildRenderState());
  };

  graphicsChanged(): void {
    this.renderer.settingsChanged();
  }

  // ------------------------------------------------------------ public controls
  startGame(): void {
    audio.unlock();
    this.stage = 1;
    this.score = 0;
    this.lives = 3;
    this.nextLifeAt = 6000;
    // fresh layout for every new run (a stage retry keeps the same seed)
    this.seed = (Date.now() % 90000) + 1;
    this.loadStage(1);
    this.mode = "playing";
    this.clearReported = false;
    audio.start();
    audio.startMusic();
    this.cb.onStageStart(1);
    this.pushHud(true);
  }

  nextStage(): void {
    if (this.mode !== "clear") return;
    this.stage += 1;
    const { weapon, rapid, shield } = this.player;
    this.loadStage(this.stage);
    Object.assign(this.player, { weapon, rapid, shield });
    this.mode = "playing";
    this.clearReported = false;
    audio.startMusic();
    this.cb.onStageStart(this.stage);
    this.pushHud(true);
  }

  retryStage(): void {
    // continue: same stage, score kept, three fresh lives
    this.lives = 3;
    this.loadStage(this.stage);
    this.mode = "playing";
    this.clearReported = false;
    audio.startMusic();
    this.cb.onStageStart(this.stage);
    this.pushHud(true);
  }

  pause(): void {
    if (this.mode !== "playing") return;
    this.mode = "paused";
    audio.stopMusic();
    this.pushHud(true);
  }

  resume(): void {
    if (this.mode !== "paused") return;
    this.mode = "playing";
    audio.startMusic();
    this.pushHud(true);
  }

  togglePause(): void {
    if (this.mode === "playing") this.pause();
    else if (this.mode === "paused") this.resume();
  }

  toTitle(): void {
    if (this.score > this.hi) {
      this.hi = this.score;
      try {
        localStorage.setItem("pixelraid.hi", String(this.hi));
      } catch {
        /* ignore */
      }
    }
    this.mode = "title";
    this.loadStage(1);
    this.mode = "title";
    audio.stopMusic();
    this.cb.onStageStart(0);
    this.pushHud(true);
  }

  /** Push the current state to the HUD (used right after mounting). */
  syncHud(): void {
    this.pushHud(true);
  }

  /** True once the stage-clear banner / game-over screen is ready for a keypress. */
  canAdvance(): boolean {
    if (this.mode === "clear") return this.clearReported;
    if (this.mode === "gameover") return this.gameOverT <= 0;
    return false;
  }

  pressJump(): void {
    // latch the press so even a sub-frame tap is never dropped
    this.input.jump = true;
    this.jumpQueued = true;
  }

  // ------------------------------------------------------------ stage loading
  private loadStage(stage: number): void {
    this.level = generateLevel(stage, this.seed);
    this.arenaX = this.level.arenaX;
    this.arenaLocked = false;
    this.boss = null;
    this.bossIntro = 0;
    this.enemies = [];
    this.bullets = [];
    this.particles = [];
    this.floaters = [];
    this.pickups = [];
    this.lost = [];
    this.spawnT = SPAWN_FIRST_DELAY;
    this.spawnIndex = 0;
    this.camX = 0;
    this.stageTime = 0;
    this.stageClearT = 0;
    this.clearReported = false;
    this.gameOverT = 0;
    this.nextId = 1;
    this.jumpQueued = false;
    this.prevJump = false;
    this.player = this.makePlayer(this.level.spawn.x, this.level.spawn.y);
    this.portal = {
      x: this.level.portal.x,
      y: this.level.portal.y,
      w: this.level.portal.w,
      h: this.level.portal.h,
      active: !this.level.hasBoss,
      t: 0,
    };
    for (const s of this.level.enemies) {
      this.enemies.push(this.makeEnemy(s.kind, s.x, s.y, s.row));
    }
  }

  private makePlayer(x: number, y: number): PlayerState {
    return {
      x,
      y,
      w: PLAYER_W,
      h: PLAYER_H,
      vx: 0,
      vy: 0,
      facing: 1,
      onGround: true,
      coyote: 0,
      jumpBuf: 0,
      jumpCut: false,
      jumpHeld: false,
      hp: MAX_HP,
      invuln: 0,
      shield: false,
      weapon: "pulse",
      rapid: false,
      fireCd: 0,
      animT: 0,
      muzzle: 0,
      dead: false,
      deadT: 0,
      spawnX: x,
      spawnY: y,
      hasCp: false,
    };
  }

  private makeEnemy(kind: EnemyKind | "boss", cx: number, topY: number, row = GROUND_ROW): Enemy {
    const isBoss = kind === "boss";
    const info = isBoss ? { w: BOSS_INFO.w, h: BOSS_INFO.h, hp: 0, score: 0 } : ENEMY_INFO[kind as EnemyKind];
    const w = info.w;
    const h = info.h;
    const flying = !isBoss && FLYING.includes(kind as EnemyKind);
    const x = cx - w / 2;
    const y = flying ? topY : row * TILE - h;
    const hpScale = isBoss ? 0 : Math.max(0, Math.floor((this.stage - 1) / 3));
    const hp = isBoss ? 26 + this.stage * 6 : info.hp + (kind === "sentry" || kind === "gunner" ? hpScale : 0);
    return {
      id: this.nextId++,
      kind,
      x,
      y,
      w,
      h,
      vx: 0,
      vy: 0,
      hp,
      maxHp: hp,
      t: Math.random() * 3,
      dir: -1,
      baseY: y,
      homeX: cx,
      range: kind === "sentry" || flying || isBoss ? 0 : row === GROUND_ROW ? 46 : 22,
      onGround: false,
      hitFlash: 0,
      dead: false,
      deadT: 0,
      score: info.score,
      shootT: 1 + Math.random() * 1.2,
      burst: 0,
      anim: 0,
      active: false,
      hopT: 0.6 + Math.random(),
      hunter: false,
      phase: 1,
      state: isBoss ? "enter" : "hover",
      timer: 0,
      vulnerable: 0,
      slamX: 0,
      shots: 0,
    };
  }

  // ------------------------------------------------------------ tick
  private tick(dt: number): void {
    this.time += dt;
    if (this.mode === "paused") return;
    if (this.mode === "title") {
      this.demoT += dt;
      return;
    }
    if (this.mode === "playing") {
      this.updatePlaying(dt);
      return;
    }
    // clear / gameover: cosmetic updates only
    this.updateParticles(dt);
    this.updateFloaters(dt);
    this.shake = Math.max(0, this.shake - dt * 32);
    this.flash = Math.max(0, this.flash - dt * 2.4);
    if (this.mode === "clear") {
      this.stageClearT -= dt;
      this.portal && (this.portal.t += dt);
      if (this.player && !this.player.dead) {
        // let the hero settle onto the ground
        this.player.vy = Math.min(MAX_FALL, this.player.vy + GRAVITY * dt);
        this.moveBody(this.player, dt, true, false);
      }
      if (this.stageClearT <= 0 && !this.clearReported) {
        this.clearReported = true;
        this.reportStageClear();
      }
    } else if (this.mode === "gameover") {
      this.gameOverT -= dt;
    }
  }

  private reportStageClear(): void {
    const nextStage = this.stage + 1;
    this.cb.onStageClear({
      stage: this.stage,
      score: this.score,
      hp: this.player.hp,
      lives: this.lives,
      time: this.stageTime,
      nextStage,
      hasNext: true,
    });
  }

  private updatePlaying(dt: number): void {
    this.stageTime += dt;
    if (this.bossIntro > 0) this.bossIntro -= dt;
    this.updatePlayer(dt);
    this.updateSpawner(dt);
    this.updateEnemies(dt);
    this.updateLost(dt);
    if (this.boss) this.updateBoss(this.boss, dt);
    this.updateBullets(dt);
    this.updatePickups(dt);
    this.updateParticles(dt);
    this.updateFloaters(dt);
    this.resolvePlayerHits();
    this.checkCheckpoints();
    this.checkPortal();
    this.updateCamera(dt);
    this.shake = Math.max(0, this.shake - dt * 32);
    this.flash = Math.max(0, this.flash - dt * 2.4);
    if (this.portal) this.portal.t += dt;
    // remove dead stuff
    this.enemies = this.enemies.filter((e) => !(e.dead && e.deadT > 0.45));
    this.bullets = this.bullets.filter((b) => b.life > 0 && b.x > this.camX - 80 && b.x < this.camX + VIEW_W + 80 && b.y > -60 && b.y < VIEW_H + 40);
    if (this.particles.length > 420) this.particles.splice(0, this.particles.length - 420);
    this.pushHud();
  }

  // ------------------------------------------------------------ player
  private updatePlayer(dt: number): void {
    const p = this.player;
    const input = this.input;
    const jumpPressed = input.jump && !this.prevJump;
    this.prevJump = input.jump;
    if (jumpPressed || this.jumpQueued) {
      p.jumpBuf = 0.13;
      this.jumpQueued = false;
    }

    p.invuln = Math.max(0, p.invuln - dt);
    p.fireCd = Math.max(0, p.fireCd - dt);
    p.muzzle = Math.max(0, p.muzzle - dt);

    if (p.dead) {
      p.deadT += dt;
      p.vy = Math.min(MAX_FALL, p.vy + GRAVITY * dt);
      p.x += p.vx * dt;
      p.y += p.vy * dt;
      if (p.deadT > 1.25) this.afterDeath();
      return;
    }

    // horizontal movement
    const dir = (input.right ? 1 : 0) - (input.left ? 1 : 0);
    if (dir !== 0) {
      p.facing = dir > 0 ? 1 : -1;
      p.vx = approach(p.vx, dir * RUN_SPEED, 1500 * dt);
      p.animT += dt;
    } else {
      p.vx = approach(p.vx, 0, 1500 * dt);
    }

    // jumping
    p.jumpBuf = Math.max(0, p.jumpBuf - dt);
    p.coyote = p.onGround ? 0.09 : Math.max(0, p.coyote - dt);
    if (p.jumpBuf > 0 && p.coyote > 0) {
      p.vy = -JUMP_V;
      p.onGround = false;
      p.coyote = 0;
      p.jumpBuf = 0;
      p.jumpCut = false;
      audio.jump();
      this.puff(p.x + p.w / 2, p.y + p.h, "#ffffff", 5);
    }
    if (p.vy < 0 && !input.jump && !p.jumpCut) {
      p.vy = Math.max(p.vy, -JUMP_CUT);
      p.jumpCut = true;
    }
    if (input.jump) p.jumpCut = p.jumpCut && p.vy > 0;

    // gravity + collision
    p.vy = Math.min(MAX_FALL, p.vy + GRAVITY * dt);
    this.moveBody(p, dt, true, input.down);

    // world limits
    if (this.arenaLocked) {
      p.x = clamp(p.x, this.arenaX + 8, this.level.width - 12 - p.w);
    } else {
      p.x = clamp(p.x, 2, this.level.width - 4 - p.w);
    }
    if (p.y > VIEW_H + 40) this.killPlayer(true);

    // shooting
    if (input.fire && p.fireCd <= 0) this.playerShoot();

    // hazard tiles (spikes) and the bottomless pits
    if (p.invuln <= 0) {
      const x0 = Math.floor((p.x + 2) / TILE);
      const x1 = Math.floor((p.x + p.w - 2) / TILE);
      const y0 = Math.floor((p.y + 4) / TILE);
      const y1 = Math.floor((p.y + p.h - 1) / TILE);
      for (let c = x0; c <= x1; c++) {
        for (let r = y0; r <= y1; r++) {
          if (isHazard(tileAt(this.level, c, r))) {
            this.hurtPlayer(1, p.x + p.w / 2 + (p.facing > 0 ? -40 : 40), false);
            c = x1 + 1;
            break;
          }
        }
      }
    }
  }

  private playerShoot(): void {
    const p = this.player;
    const info = WEAPON_INFO[p.weapon];
    const rate = info.rate * (p.rapid ? 0.55 : 1);
    p.fireCd = rate;
    p.muzzle = 0.09;
    const dir = p.facing;
    const mx = dir > 0 ? p.x + p.w + 2 : p.x - 6;
    const my = p.y + 7;
    audio.shoot(p.weapon);
    if (p.weapon === "spread") {
      for (const ang of [-0.28, 0, 0.28]) {
        const vx = Math.cos(ang) * info.speed * dir;
        const vy = Math.sin(ang) * info.speed;
        this.addBullet(mx, my, vx, vy, 6, 5, info.dmg, "spread", info.color, info.core);
      }
    } else if (p.weapon === "laser") {
      this.addBullet(mx, my, info.speed * dir, 0, 22, 4, info.dmg, "laser", info.color, info.core, 2);
    } else {
      this.addBullet(mx, my, info.speed * dir, 0, 9, 4, info.dmg, "pulse", info.color, info.core);
    }
  }

  private addBullet(
    cx: number,
    cy: number,
    vx: number,
    vy: number,
    w: number,
    h: number,
    dmg: number,
    kind: Bullet["kind"],
    color: string,
    core: string,
    pierce = 0,
    grav = 0,
    life = 2.2
  ): void {
    this.bullets.push({
      x: cx - w / 2,
      y: cy - h / 2,
      vx,
      vy,
      w,
      h,
      life,
      dmg,
      friendly: kind === "pulse" || kind === "spread" || kind === "laser",
      kind,
      color,
      core,
      pierce,
      hits: [],
      t: 0,
      grav,
    });
  }

  private hurtPlayer(amount: number, fromX: number, byEnemy = true): void {
    const p = this.player;
    if (p.dead || p.invuln > 0 || this.mode !== "playing") return;
    const shielded = p.shield;
    // only enemy contact and enemy fire knock power-ups off
    if (byEnemy) this.dropPowerUps();
    if (shielded) {
      // the shield soaks the damage
      p.invuln = 1.1;
      this.shake = Math.max(this.shake, 5);
      this.flash = Math.max(this.flash, 0.25);
      this.burst(p.x + p.w / 2, p.y + p.h / 2, "#7cff9b", 14, 150, "sq");
      audio.hit();
      this.pushHud(true);
      return;
    }
    p.hp -= amount;
    p.invuln = 1.5;
    p.vx = (p.x + p.w / 2 < fromX ? -1 : 1) * 150;
    p.vy = -240;
    p.onGround = false;
    p.jumpCut = true;
    this.shake = Math.max(this.shake, 7);
    this.flash = Math.max(this.flash, 0.3);
    this.burst(p.x + p.w / 2, p.y + p.h / 2, "#ff5d6c", 12, 170, "shard");
    audio.hurt();
    if (p.hp <= 0) this.killPlayer(false);
    this.pushHud(true);
  }

  private dropPowerUps(): void {
    const p = this.player;
    const held: PickupKind[] = [];
    if (p.weapon !== "pulse") held.push(p.weapon);
    if (p.rapid) held.push("rapid");
    if (p.shield) held.push("shield");
    if (!held.length) return;
    p.weapon = "pulse";
    p.rapid = false;
    p.shield = false;
    held.forEach((kind, i) => {
      this.lost.push({ x: p.x, y: p.y, vx: (i - (held.length - 1) / 2) * 90 - p.facing * 25, vy: -260, kind, life: 1.4 });
    });
    this.addFloater(p.x + p.w / 2, p.y - 14, "POWER LOST", "#ff5d6c");
  }

  private updateLost(dt: number): void {
    for (const l of this.lost) {
      l.life -= dt;
      l.vy += 700 * dt;
      l.x += l.vx * dt;
      l.y += l.vy * dt;
    }
    this.lost = this.lost.filter((l) => l.life > 0);
  }

  private killPlayer(pit: boolean): void {
    const p = this.player;
    if (p.dead || this.mode !== "playing") return;
    p.dead = true;
    p.deadT = 0;
    p.hp = 0;
    p.invuln = 0;
    if (pit) {
      p.vy = 0;
      p.vx = 0;
      p.deadT = 0.65;
    } else {
      p.vy = -330;
      p.vx = 0;
    }
    this.lives = Math.max(0, this.lives - 1);
    this.shake = Math.max(this.shake, 10);
    this.flash = Math.max(this.flash, 0.4);
    if (!pit) {
      this.burst(p.x + p.w / 2, p.y + p.h / 2, "#4de2ff", 18, 200, "sq");
      this.burst(p.x + p.w / 2, p.y + p.h / 2, "#ffffff", 10, 150, "sq");
    }
    audio.death();
    this.pushHud(true);
  }

  private afterDeath(): void {
    if (this.mode !== "playing") return;
    if (this.lives <= 0) {
      this.mode = "gameover";
      this.gameOverT = 1.2;
      audio.stopMusic();
      audio.gameOver();
      if (this.score > this.hi) {
        this.hi = this.score;
        try {
          localStorage.setItem("pixelraid.hi", String(this.hi));
        } catch {
          /* ignore */
        }
      }
      this.cb.onGameOver(this.score, this.stage);
      this.pushHud(true);
      return;
    }
    // respawn
    const p = this.player;
    const fightingBoss = this.arenaLocked && !!this.boss && !this.boss.dead;
    const spawn = fightingBoss
      ? { x: this.arenaX + 28, y: GROUND_ROW * TILE - PLAYER_H }
      : p.hasCp
        ? { x: p.spawnX, y: p.spawnY }
        : this.level.spawn;
    const fresh = this.makePlayer(spawn.x, spawn.y);
    fresh.invuln = 2.2;
    // still held here means no enemy knocked them off (pit or spike death)
    fresh.weapon = p.weapon;
    fresh.rapid = p.rapid;
    fresh.shield = p.shield;
    fresh.hasCp = p.hasCp;
    fresh.spawnX = p.spawnX;
    fresh.spawnY = p.spawnY;
    this.player = fresh;
    this.bullets = this.bullets.filter((b) => b.friendly);
    // clear the chasers so the respawn isn't an ambush
    this.enemies = this.enemies.filter((e) => !e.hunter);
    this.spawnT = SPAWN_FIRST_DELAY;
    if (this.boss && !this.boss.dead) {
      // give the player a fair restart: boss returns to hover
      this.boss.state = "hover";
      this.boss.timer = 1.6;
      this.boss.active = true;
    }
    this.pushHud(true);
  }

  private checkCheckpoints(): void {
    const p = this.player;
    if (p.dead) return;
    for (const cp of this.level.checkpoints) {
      if (Math.abs(p.x + p.w / 2 - cp.x) < 12 && Math.abs(p.y + p.h - cp.y) < 40) {
        const isNew = !p.hasCp || Math.abs(p.spawnX + p.w / 2 - cp.x) > 4;
        p.hasCp = true;
        if (isNew) {
          p.spawnX = cp.x - p.w / 2;
          p.spawnY = cp.y - p.h;
          this.addFloater(cp.x, cp.y - 52, "CHECKPOINT", "#7cff9b");
          this.burst(cp.x, cp.y - 38, "#7cff9b", 14, 140, "plus");
          this.score += 150;
          audio.pickup();
          this.pushHud(true);
        }
      }
    }
  }

  private checkPortal(): void {
    const p = this.player;
    const portal = this.portal;
    if (!portal || !portal.active || p.dead) return;
    if (this.mode !== "playing") return;
    const r = { x: portal.x + 2, y: portal.y + 2, w: portal.w - 4, h: portal.h - 4 };
    if (!overlaps(p, r)) return;
    // stage clear!
    this.mode = "clear";
    this.stageClearT = LEVEL_CLEAR_TIME;
    this.clearReported = false;
    p.vx = 0;
    p.invuln = 99;
    const bonus = 800 + this.stage * 250 + p.hp * 200;
    this.score += bonus;
    this.addFloater(p.x + p.w / 2, p.y - 12, `BONUS +${bonus}`, "#ffe45c");
    this.flash = 0.7;
    this.confetti();
    audio.stageClear();
    audio.stopMusic();
    this.pushHud(true);
  }

  // ------------------------------------------------------------ movement helpers
  private solidBounds(x: number, y: number, w: number, h: number): { minC: number; maxC: number; minR: number; maxR: number } | null {
    const c0 = Math.floor((x + 0.01) / TILE);
    const c1 = Math.floor((x + w - 0.01) / TILE);
    const r0 = Math.floor((y + 0.01) / TILE);
    const r1 = Math.floor((y + h - 0.01) / TILE);
    let minC = Infinity;
    let maxC = -Infinity;
    let minR = Infinity;
    let maxR = -Infinity;
    for (let r = r0; r <= r1; r++) {
      for (let c = c0; c <= c1; c++) {
        if (isSolid(tileAt(this.level, c, r))) {
          if (c < minC) minC = c;
          if (c > maxC) maxC = c;
          if (r < minR) minR = r;
          if (r > maxR) maxR = r;
        }
      }
    }
    if (minC === Infinity) return null;
    return { minC, maxC, minR, maxR };
  }

  private moveBody(b: Body, dt: number, useOneWay: boolean, dropThrough: boolean): { hitWall: boolean; landed: boolean; head: boolean } {
    const res = { hitWall: false, landed: false, head: false };
    // ---- X axis
    b.x += b.vx * dt;
    const bx = this.solidBounds(b.x, b.y, b.w, b.h);
    if (bx) {
      if (b.vx > 0) b.x = bx.minC * TILE - b.w;
      else if (b.vx < 0) b.x = (bx.maxC + 1) * TILE;
      else b.x = b.x + b.w / 2 < (bx.minC + bx.maxC + 1) * 0.5 * TILE ? bx.minC * TILE - b.w : (bx.maxC + 1) * TILE;
      b.vx = 0;
      res.hitWall = true;
    }
    // ---- Y axis
    const prevBottom = b.y + b.h;
    b.y += b.vy * dt;
    b.onGround = false;
    const cols0 = Math.floor((b.x + 1) / TILE);
    const cols1 = Math.floor((b.x + b.w - 1) / TILE);
    if (b.vy >= 0) {
      const by = this.solidBounds(b.x, b.y, b.w, b.h);
      if (by) {
        b.y = by.minR * TILE - b.h;
        b.vy = 0;
        b.onGround = true;
        res.landed = true;
      } else if (useOneWay && !dropThrough) {
        const newBottom = b.y + b.h;
        const r0 = Math.floor(prevBottom / TILE);
        const r1 = Math.floor(newBottom / TILE);
        let landedRow = -1;
        for (let r = r0; r <= r1 && landedRow < 0; r++) {
          for (let c = cols0; c <= cols1; c++) {
            const t = tileAt(this.level, c, r);
            if (isOneWay(t) && prevBottom <= r * TILE + 2 && newBottom >= r * TILE) {
              landedRow = r;
              break;
            }
          }
        }
        if (landedRow >= 0) {
          b.y = landedRow * TILE - b.h;
          b.vy = 0;
          b.onGround = true;
          res.landed = true;
        }
      }
    } else {
      const by = this.solidBounds(b.x, b.y, b.w, b.h);
      if (by) {
        b.y = (by.maxR + 1) * TILE;
        b.vy = 0;
        res.head = true;
      }
    }
    return res;
  }

  private groundAhead(e: Enemy, dir: number): boolean {
    const px = e.x + e.w / 2 + dir * (e.w / 2 + 3);
    const py = e.y + e.h + 3;
    const t = tileAt(this.level, Math.floor(px / TILE), Math.floor(py / TILE));
    return isSolid(t) || isOneWay(t) || t === T_SPIKE;
  }

  // ------------------------------------------------------------ reinforcements
  private updateSpawner(dt: number): void {
    const p = this.player;
    if (p.dead) return;
    // quiet near the exit portal and around the boss arena
    const limit = this.level.hasBoss ? this.arenaX - VIEW_W / 2 : this.level.width - 240;
    if (this.arenaLocked || p.x > limit) return;

    this.spawnT -= dt;
    if (this.spawnT > 0) return;
    const alive = this.enemies.filter((e) => e.hunter && !e.dead).length;
    if (alive >= spawnCap(this.stage)) return;
    this.spawnT = spawnInterval(this.stage);

    const pattern = ["front", "back", "front", "drop", "back", "air"] as const;
    const i = this.spawnIndex++;
    const side = pattern[i % pattern.length];
    if (side === "air") {
      // flyers alternate between the two screen edges
      const fromLeft = Math.floor(i / pattern.length) % 2 === 0 && this.camX > 0;
      this.addHunter("drone", fromLeft ? this.camX - 16 : this.camX + VIEW_W + 16, 130);
    } else if (side === "drop") {
      const off = 70 + Math.random() * 60;
      const first = Math.random() < 0.5 ? -1 : 1;
      const x = [first, -first].map((d) => p.x + d * off).find((v) => this.clearGround(v));
      if (x !== undefined) this.addHunter(this.stage > 1 ? "hopper" : "runner", x, -20);
    } else {
      // nothing can come from behind at the level's left edge, so send it from the front
      const x = this.edgeX(side) ?? this.edgeX("front");
      if (x === null) return;
      this.addHunter(i % 2 ? "runner" : "grunt", x);
      // soldiers arrive in pairs
      const second = x + (x < p.x ? -22 : 22);
      if (alive + 1 < spawnCap(this.stage) && this.clearGround(second)) this.addHunter("runner", second);
    }
  }

  /** Ground under foot and headroom above it. */
  private clearGround(x: number): boolean {
    if (x < 16 || x > this.level.width - 80) return false;
    const c = Math.floor(x / TILE);
    return isSolid(tileAt(this.level, c, GROUND_ROW)) && tileAt(this.level, c, GROUND_ROW - 1) === 0;
  }

  /** First safe column just off screen on the given side. */
  private edgeX(side: "back" | "front"): number | null {
    const d = side === "back" ? -1 : 1;
    const start = side === "back" ? this.camX - 16 : this.camX + VIEW_W + 16;
    for (let i = 0; i < 8; i++) {
      const x = start + d * i * TILE;
      if (this.clearGround(x)) return x;
    }
    return null;
  }

  /** Without a topY the enemy starts standing on the ground. */
  private addHunter(kind: EnemyKind, x: number, topY?: number): void {
    const e = this.makeEnemy(kind, x, topY ?? 0);
    if (topY !== undefined) {
      e.y = topY;
      e.baseY = topY;
    }
    e.hunter = true;
    e.active = true;
    e.dir = this.player.x > x ? 1 : -1;
    this.enemies.push(e);
  }

  private huntEnemy(e: Enemy, dt: number): void {
    const p = this.player;
    // anyone still off the left edge sprints so they can catch a running player
    const speed = e.x + e.w < this.camX ? 180 : e.kind === "runner" ? 100 + this.stage * 4 : 70 + this.stage * 3;
    const dx = p.x + p.w / 2 - (e.x + e.w / 2);
    // only turn while grounded and not on top of the player, so they don't jitter
    if (e.onGround && !p.dead && Math.abs(dx) > 28) e.dir = dx > 0 ? 1 : -1;
    const aheadC = Math.floor((e.x + e.w / 2 + e.dir * (e.w / 2 + 6)) / TILE);
    const wall = isSolid(tileAt(this.level, aheadC, Math.floor((e.y + e.h / 2) / TILE)));
    if (e.onGround && (wall || !this.groundAhead(e, e.dir))) {
      e.vy = -430;
      e.onGround = false;
    }
    e.vy = Math.min(MAX_FALL, e.vy + GRAVITY * dt);
    e.vx = e.dir * (e.onGround ? speed : Math.max(speed, 120));
    this.moveBody(e, dt, true, false);
    e.anim = e.onGround ? Math.floor(e.t * 11) % 2 : 0;
  }

  // ------------------------------------------------------------ enemies
  private updateEnemies(dt: number): void {
    for (const e of this.enemies) {
      if (e.dead) {
        e.deadT += dt;
        continue;
      }
      if (!e.active) {
        if (e.x > this.camX - 60 && e.x < this.camX + VIEW_W + 70) e.active = true;
        else continue;
      }
      const margin = e.hunter ? 140 : 260;
      if (e.x < this.camX - margin || e.x > this.camX + VIEW_W + margin) {
        // left-behind reinforcements are removed so fresh ones can arrive
        if (e.hunter) {
          e.dead = true;
          e.deadT = 1;
        }
        e.active = false;
        continue;
      }
      e.t += dt;
      e.hitFlash = Math.max(0, e.hitFlash - dt);
      e.shootT -= dt;
      if (e.hunter && (e.kind === "grunt" || e.kind === "runner")) {
        this.huntEnemy(e, dt);
        if (e.y > VIEW_H + 40) {
          e.dead = true;
          e.deadT = 1;
        }
        continue;
      }
      // other reinforcements reuse their normal AI with a home that follows you
      if (e.hunter) e.homeX = e.kind === "drone" ? approach(e.homeX, this.player.x, 55 * dt) : e.x + e.w / 2;
      switch (e.kind) {
        case "grunt":
          this.walkEnemy(e, dt, 28 + this.stage * 3);
          break;
        case "runner":
          this.walkEnemy(e, dt, 64 + this.stage * 4);
          break;
        case "hopper":
          this.updateHopper(e, dt);
          break;
        case "gunner":
          this.updateGunner(e, dt);
          break;
        case "sentry":
          this.updateSentry(e, dt);
          break;
        case "drone":
          this.updateDrone(e, dt);
          break;
        case "pod":
          e.y = e.baseY + Math.sin(e.t * 2.4) * 5;
          e.anim = 0;
          break;
        default:
          break;
      }
      // fell out of the world
      if (e.y > VIEW_H + 40) {
        e.dead = true;
        e.deadT = 1;
      }
    }
  }

  private walkEnemy(e: Enemy, dt: number, speed: number): void {
    e.vy = Math.min(MAX_FALL, e.vy + GRAVITY * dt);
    e.vx = e.dir * speed;
    const r = this.moveBody(e, dt, true, false);
    if (r.hitWall) e.dir = (e.dir * -1) as 1 | -1;
    else if (e.onGround && !this.groundAhead(e, e.dir)) e.dir = (e.dir * -1) as 1 | -1;
    const cx = e.x + e.w / 2;
    if (cx < e.homeX - e.range) e.dir = 1;
    if (cx > e.homeX + e.range) e.dir = -1;
    e.anim = e.onGround ? Math.floor(e.t * (speed > 45 ? 11 : 7)) % 2 : 0;
  }

  private updateHopper(e: Enemy, dt: number): void {
    const p = this.player;
    e.vy = Math.min(MAX_FALL, e.vy + GRAVITY * dt);
    if (e.onGround) {
      e.vx = approach(e.vx, 0, 600 * dt);
      e.hopT -= dt;
      if (e.hopT <= 0 && !p.dead) {
        e.dir = p.x + p.w / 2 > e.x + e.w / 2 ? 1 : -1;
        e.vy = -430;
        e.vx = e.dir * (46 + this.stage * 3);
        e.onGround = false;
        e.hopT = Math.max(0.62, 1.15 - this.stage * 0.05);
      }
    }
    const r = this.moveBody(e, dt, true, false);
    if (r.hitWall) e.vx = -e.vx;
    if (r.landed) {
      this.puff(e.x + e.w / 2, e.y + e.h, "#c9a7ff", 3);
    }
    const cx = e.x + e.w / 2;
    if (cx < e.homeX - 96) { e.x = e.homeX - 96; e.vx = Math.abs(e.vx); }
    if (cx > e.homeX + 96) { e.x = e.homeX + 96 - e.w; e.vx = -Math.abs(e.vx); }
  }

  private updateGunner(e: Enemy, dt: number): void {
    const p = this.player;
    const speed = 30 + this.stage * 2;
    const dx = p.x + p.w / 2 - (e.x + e.w / 2);
    const dy = p.y + p.h / 2 - (e.y + e.h / 2);
    const dist = Math.abs(dx);
    if (!p.dead && dist > 20) e.dir = dx > 0 ? 1 : -1;
    // keep mid range
    let moving = true;
    if (p.dead) moving = false;
    else if (dist < 90) moving = false;
    else if (dist > 230) moving = true;
    else moving = false;
    e.vy = Math.min(MAX_FALL, e.vy + GRAVITY * dt);
    e.vx = moving ? e.dir * speed : 0;
    const r = this.moveBody(e, dt, true, false);
    if (r.hitWall) e.dir = (e.dir * -1) as 1 | -1;
    if (e.onGround && moving && !this.groundAhead(e, e.dir)) {
      e.vx = 0;
      e.dir = (e.dir * -1) as 1 | -1;
    }
    if (!p.dead && e.shootT <= 0 && dist < 250 && Math.abs(dy) < 120 && e.y < p.y + 80) {
      e.shootT = Math.max(0.85, 1.7 - this.stage * 0.07) + Math.random() * 0.3;
      e.burst = 0.25;
      const sp = 105 + Math.min(60, this.stage * 6);
      const len = Math.hypot(dx, dy) || 1;
      this.addBullet(e.x + e.w / 2 + e.dir * 6, e.y + 7, (dx / len) * sp, (dy / len) * sp, 6, 6, 1, "enemy", "#ff4d6a", "#ffffff", 0, 0, 3.2);
      this.puff(e.x + e.w / 2 + e.dir * 8, e.y + 7, "#ff4d6a", 2);
      audio.shoot("enemy");
    }
    e.anim = 0;
  }

  private updateSentry(e: Enemy, dt: number): void {
    const p = this.player;
    e.vy = Math.min(MAX_FALL, e.vy + GRAVITY * dt);
    e.vx = 0;
    this.moveBody(e, dt, true, false);
    const dx = p.x + p.w / 2 - (e.x + e.w / 2);
    const dy = p.y + p.h / 2 - (e.y + e.h / 2);
    const dist = Math.hypot(dx, dy);
    if (!p.dead && e.shootT <= 0 && dist < 270) {
      e.shootT = Math.max(0.95, 1.75 - this.stage * 0.08);
      e.burst = 3;
      e.anim = 1;
    }
    if (e.burst > 0) {
      e.anim = 1;
      e.timer -= dt;
      if (e.timer <= 0) {
        e.timer = 0.16;
        e.burst -= 1;
        const sp = 110 + Math.min(70, this.stage * 7);
        const len = dist || 1;
        this.addBullet(e.x + e.w / 2, e.y + 6, (dx / len) * sp, (dy / len) * sp, 6, 6, 1, "enemy", "#ffb347", "#ffffff", 0, 0, 3.2);
        audio.shoot("enemy");
      }
    } else {
      e.anim = 0;
    }
  }

  private updateDrone(e: Enemy, dt: number): void {
    const p = this.player;
    e.y = e.baseY + Math.sin(e.t * 2.2 + e.homeX * 0.01) * 9;
    const dx = p.x + p.w / 2 - (e.x + e.w / 2);
    const target = clamp(p.x + p.w / 2 - e.w / 2, e.homeX - 70, e.homeX + 70);
    e.x += clamp(target - e.x, -26 * dt, 26 * dt);
    e.dir = dx > 0 ? 1 : -1;
    e.anim = Math.floor(e.t * 9) % 2;
    if (!p.dead && e.shootT <= 0 && Math.abs(dx) < 240 && Math.abs(e.y - p.y) < 200) {
      e.shootT = Math.max(1.2, 2.1 - this.stage * 0.08) + Math.random() * 0.4;
      const dy = p.y + p.h / 2 - (e.y + e.h / 2);
      const len = Math.hypot(dx, dy) || 1;
      const sp = 120 + Math.min(50, this.stage * 5);
      this.addBullet(e.x + e.w / 2, e.y + e.h - 2, (dx / len) * sp, (dy / len) * sp, 6, 6, 1, "enemy", "#ff4d6a", "#ffffff", 0, 0, 3.2);
      audio.shoot("enemy");
    }
  }

  private damageEnemy(e: Enemy, dmg: number, _fromPlayer: boolean): void {
    if (e.dead) return;
    e.hp -= dmg;
    e.hitFlash = 0.1;
    if (e.hp <= 0) this.killEnemy(e);
    else {
      audio.hit();
      this.burst(e.x + e.w / 2, e.y + e.h / 2, "#ffffff", 4, 90, "sq");
    }
  }

  private killEnemy(e: Enemy): void {
    if (e.dead) return;
    const cx = e.x + e.w / 2;
    const cy = e.y + e.h / 2;
    if (e.kind === "boss") {
      // the boss stays "alive" while its death sequence plays out
      e.state = "dying";
      e.hp = 0;
      e.timer = 1.5;
      e.deadT = 0;
      e.hitFlash = 0;
      return;
    }
    e.dead = true;
    e.deadT = 0;
    const palette: Record<string, string> = {
      grunt: "#a3d867",
      runner: "#ff8fb3",
      gunner: "#8fb8e8",
      hopper: "#c9a7ff",
      sentry: "#c8d0e2",
      drone: "#b79cff",
      pod: "#ffe45c",
    };
    const col = palette[e.kind] ?? "#ffffff";
    this.burst(cx, cy, col, 12, 180, "shard");
    this.burst(cx, cy, "#ffffff", 5, 120, "sq");
    this.particles.push({ x: cx, y: cy, vx: 0, vy: 0, life: 0.24, max: 0.24, size: 7, color: "#ffe45c", grav: 0, shape: "ring" });
    this.shake = Math.max(this.shake, 3);
    audio.explode(false);
    this.addScore(e.score, cx, cy);
    if (e.kind === "pod") {
      this.spawnPickup(cx, cy);
      audio.podBreak();
    }
  }

  private addScore(n: number, x: number, y: number): void {
    this.score += n;
    this.addFloater(x, y, `+${n}`, "#ffe45c");
    while (this.score >= this.nextLifeAt) {
      this.nextLifeAt += 6000;
      this.lives += 1;
      audio.oneUp();
      this.addFloater(this.player.x + this.player.w / 2, this.player.y - 14, "1 UP", "#9be564");
    }
    if (this.score > this.hi) this.hi = this.score;
  }

  // ------------------------------------------------------------ boss
  private spawnBoss(): void {
    if (this.boss) return;
    const arenaX = this.arenaX;
    const b = this.makeEnemy("boss", arenaX + VIEW_W / 2, -60);
    b.x = arenaX + VIEW_W - 150;
    b.y = -70;
    b.baseY = 150;
    b.active = true;
    b.state = "enter";
    b.timer = 0;
    b.shots = 0;
    this.boss = b;
    this.bossIntro = 2.5;
    audio.warning();
  }

  private updateBoss(b: Enemy, dt: number): void {
    if (b.dead) return;
    const p = this.player;
    b.t += dt;
    b.hitFlash = Math.max(0, b.hitFlash - dt);
    b.vulnerable = Math.max(0, b.vulnerable - dt);
    const ratio = b.hp / b.maxHp;
    const phase = ratio > 0.66 ? 1 : ratio > 0.33 ? 2 : 3;

    let arenaStart = this.arenaX;
    if (arenaStart < 0) arenaStart = 0;
    const minX = arenaStart + 16;
    const maxX = this.level.width - b.w - 12;
    const hoverBaseY = 140;

    if (b.state === "enter") {
      b.x = lerp(b.x, arenaStart + VIEW_W / 2 - b.w / 2, 1 - Math.exp(-dt * 2.2));
      b.y = lerp(b.y, hoverBaseY, 1 - Math.exp(-dt * 2.4));
      b.timer += dt;
      if (b.timer > 1.9) {
        b.state = "hover";
        b.timer = 0.9;
        b.shots = 0;
      }
      return;
    }
    if (b.state === "dying") {
      b.timer -= dt;
      b.y += 22 * dt;
      if (Math.random() < dt * 30) {
        this.burst(b.x + Math.random() * b.w, b.y + Math.random() * b.h, Math.random() < 0.5 ? "#ffe45c" : "#ff6b3a", 6, 200, "sq");
      }
      if (b.timer <= 0) {
        // final explosion
        for (let i = 0; i < 4; i++) {
          this.burst(b.x + (i % 2) * b.w, b.y + Math.floor(i / 2) * b.h, i % 2 ? "#ff9a3c" : "#ffe45c", 16, 300, "shard");
        }
        this.particles.push({ x: b.x + b.w / 2, y: b.y + b.h / 2, vx: 0, vy: 0, life: 0.7, max: 0.7, size: 26, color: "#ffffff", grav: 0, shape: "ring" });
        this.shake = 16;
        this.flash = 0.9;
        audio.explode(true);
        this.addScore(4000 + this.stage * 500, b.x + b.w / 2, b.y + 10);
        b.dead = true;
        b.deadT = 0;
        this.bullets = this.bullets.filter((x) => x.friendly);
        if (this.portal) {
          this.portal.active = true;
          this.addFloater(this.portal.x + 10, this.portal.y - 16, "PORTAL OPEN", "#4de2ff");
        }
      }
      return;
    }

    // attack pattern selection
    b.timer -= dt;
    switch (b.state) {
      case "hover": {
        // weave around the player at platform height so the flank is exposed
        const weave = Math.sin(b.t * 1.3) * 56;
        const targetX = clamp(p.x + p.w / 2 - b.w / 2 + weave, minX + 6, maxX);
        const speed = 58 + phase * 24;
        b.x += clamp(targetX - b.x, -speed * dt, speed * dt);
        const targetY = hoverBaseY + Math.sin(b.t * 1.7) * 6;
        b.y = lerp(b.y, targetY, 1 - Math.exp(-dt * 2.2));
        b.x = clamp(b.x, minX, maxX);
        if (b.timer <= 0) {
          const patterns: Record<number, string[]> = {
            1: ["fan", "slam"],
            2: ["fan", "slam", "spread"],
            3: ["spread", "fan", "slam", "rain"],
          };
          const list = patterns[phase] ?? patterns[1];
          const next = list[b.shots % list.length];
          b.shots += 1;
          b.state = next as Enemy["state"];
          b.timer = next === "slam" ? 0.7 : next === "rain" ? 1.9 : 0.25;
          b.vulnerable = 0;
          b.burst = 0;
          b.slamX = p.x + p.w / 2 - b.w / 2;
        }
        break;
      }
      case "fan": {
        b.vulnerable = 0;
        // slides out to the flank to line up its cannon
        const side = b.shots % 2 === 0 ? 1 : -1;
        const tX = clamp(p.x + p.w / 2 - b.w / 2 + side * 92, minX + 6, maxX);
        b.x += clamp(tX - b.x, -150 * dt, 150 * dt);
        b.y = lerp(b.y, hoverBaseY + Math.sin(b.t * 2) * 5, 1 - Math.exp(-dt * 3));
        if (b.timer <= 0) {
          const volleys = 2 + Math.min(2, phase);
          const aim = Math.atan2(p.y + p.h / 2 - (b.y + b.h * 0.55), p.x + p.w / 2 - (b.x + b.w / 2));
          const n = 3 + phase;
          const spread = 0.2 + phase * 0.03;
          const sp = 108 + Math.min(50, this.stage * 6);
          for (let i = 0; i < n; i++) {
            const a = aim + (i - (n - 1) / 2) * spread;
            this.addBullet(b.x + b.w / 2 + Math.cos(a) * 12, b.y + b.h * 0.55 + Math.sin(a) * 12, Math.cos(a) * sp, Math.sin(a) * sp, 7, 7, 1, "boss", "#ff9a3c", "#ffe45c", 0, 0, 4);
          }
          audio.shoot("enemy");
          this.puff(b.x + b.w / 2, b.y + b.h * 0.55, "#ffb347", 5);
          b.burst += 1;
          b.timer = Math.max(0.34, 0.62 - (phase - 1) * 0.1);
          if (b.burst >= volleys) {
            b.state = "hover";
            b.timer = 1.0 - (phase - 1) * 0.12;
            b.shots += 1;
            b.burst = 0;
          }
        }
        break;
      }
      case "spread": {
        b.vulnerable = 0;
        const side2 = b.shots % 2 === 0 ? -1 : 1;
        const tX2 = clamp(p.x + p.w / 2 - b.w / 2 + side2 * 84, minX + 6, maxX);
        b.x += clamp(tX2 - b.x, -150 * dt, 150 * dt);
        b.y = lerp(b.y, hoverBaseY - 8, 1 - Math.exp(-dt * 3));
        if (b.timer <= 0) {
          const n = 10 + phase * 2;
          const sp = 82 + Math.min(30, this.stage * 4);
          const off = b.t * 0.8;
          for (let i = 0; i < n; i++) {
            const a = off + (i / n) * Math.PI * 2;
            this.addBullet(b.x + b.w / 2 + Math.cos(a) * 16, b.y + b.h * 0.5 + Math.sin(a) * 16, Math.cos(a) * sp, Math.sin(a) * sp, 7, 7, 1, "boss", "#ff5d6c", "#ffe45c", 0, 0, 4);
          }
          audio.shoot("enemy");
          this.particles.push({ x: b.x + b.w / 2, y: b.y + b.h / 2, vx: 0, vy: 0, life: 0.3, max: 0.3, size: 18, color: "#ff5d6c", grav: 0, shape: "ring" });
          b.burst += 1;
          b.timer = 0.62;
          if (b.burst >= 2) {
            b.state = "hover";
            b.timer = 1.05 - (phase - 1) * 0.12;
            b.shots += 1;
            b.burst = 0;
          }
        }
        break;
      }
      case "slam": {
        // rise briefly then smash down on the player's position
        b.vulnerable = 0;
        if (b.timer > 0) {
          // track the player while rising
          const tx = clamp(p.x + p.w / 2 - b.w / 2, minX + 10, Math.min(maxX, arenaStart + VIEW_W - b.w - 20));
          b.x = lerp(b.x, tx, 1 - Math.exp(-dt * 3.2));
          b.y = lerp(b.y, 34, 1 - Math.exp(-dt * 4));
          b.slamX = b.x;
        } else {
          b.x = b.slamX;
          b.vy = 620;
          b.y += b.vy * dt;
          const floor = GROUND_ROW * TILE - b.h;
          if (b.y >= floor) {
            b.y = floor;
            b.vy = 0;
            this.shake = 13;
            this.flash = Math.max(this.flash, 0.35);
            audio.explode(true);
            this.burst(b.x + b.w / 2, b.y + b.h, "#ffd166", 26, 260, "shard");
            this.particles.push({ x: b.x + b.w / 2, y: b.y + b.h - 4, vx: 0, vy: 0, life: 0.4, max: 0.4, size: 26, color: "#ffd166", grav: 0, shape: "ring" });
            // ground shockwaves both directions
            for (const d of [-1, 1]) {
              for (let i = 0; i < 3; i++) {
                this.addBullet(b.x + b.w / 2 + d * (20 + i * 6), GROUND_ROW * TILE - 10, d * (150 + i * 22), 0, 8, 12, 1, "boss", "#ffd166", "#ffffff", 0, 0, 2.3);
              }
            }
            // flying debris so platform campers have to move too
            for (const ang of [-2.2, -1.9, -1.57, -1.25, -0.95]) {
              const sp = 150 + (phase - 1) * 18;
              this.addBullet(b.x + b.w / 2, b.y + b.h - 8, Math.cos(ang) * sp, Math.sin(ang) * sp, 7, 7, 1, "boss", "#ffd166", "#ffe45c", 0, 0, 2.6);
            }
            b.state = "hover";
            b.timer = 1.75;
            b.vulnerable = 1.75;
            b.shots += 1;
          }
        }
        break;
      }
      case "rain": {
        b.vulnerable = 0;
        const tx = clamp(p.x + p.w / 2 - b.w / 2 + Math.sin(b.t * 1.7) * 30, minX + 10, Math.min(maxX, arenaStart + VIEW_W - b.w - 20));
        b.x = lerp(b.x, tx, 1 - Math.exp(-dt * 2.2));
        b.y = lerp(b.y, 30, 1 - Math.exp(-dt * 3));
        if (b.timer <= 0) {
          b.state = "hover";
          b.timer = 1.1 - (phase - 1) * 0.12;
          b.shots += 1;
          b.burst = 0;
          break;
        }
        b.burst -= dt;
        if (b.burst <= 0) {
          b.burst = 0.38;
          this.addBullet(b.x + b.w / 2 + (Math.random() - 0.5) * 28, b.y + b.h - 4, (Math.random() - 0.5) * 30, 60, 12, 12, 1, "orb", "#ff6b3a", "#ffe45c", 0, 420, 3);
          audio.shoot("enemy");
        }
        break;
      }
      default:
        b.state = "hover";
        b.timer = 1;
    }
  }

  // ------------------------------------------------------------ bullets
  private updateBullets(dt: number): void {
    const p = this.player;
    for (const b of this.bullets) {
      b.life -= dt;
      b.t += dt;
      b.x += b.vx * dt;
      b.y += b.vy * dt;
      if (b.grav) b.vy = Math.min(600, b.vy + b.grav * dt);
      if (b.kind === "orb" && (b.y > GROUND_ROW * TILE - 24 || b.life < 1.2)) {
        // burst into a downward fan
        const n = 5;
        for (let i = 0; i < n; i++) {
          const a = Math.PI * (0.18 + (i / (n - 1)) * 0.64);
          const sp = 120;
          this.addBullet(b.x + b.w / 2, b.y + b.h / 2, Math.cos(a) * sp, Math.sin(a) * sp, 7, 7, 1, "boss", "#ff9a3c", "#ffe45c", 0, 0, 3);
        }
        this.puff(b.x + b.w / 2, b.y + b.h / 2, "#ffb347", 6);
        audio.hit();
        b.life = 0;
        continue;
      }
      if (!b.friendly) {
        if (overlaps(b, p) && !p.dead) {
          this.hurtPlayer(b.dmg, b.x + b.w / 2);
          this.puff(b.x + b.w / 2, b.y + b.h / 2, b.color, 4);
          b.life = 0;
        }
        continue;
      }
      // friendly vs enemies
      if (p.dead) continue;
      for (const e of this.enemies) {
        if (e.dead || !e.active || b.hits.includes(e.id)) continue;
        if (!overlaps(b, e)) continue;
        this.damageEnemy(e, b.dmg, true);
        this.puff(b.x + b.w / 2, b.y + b.h / 2, b.color, 3);
        if (b.pierce > 0) {
          b.pierce -= 1;
          b.hits.push(e.id);
        } else {
          b.life = 0;
          break;
        }
      }
      if (b.life <= 0) continue;
      const boss = this.boss;
      if (boss && !boss.dead && boss.state !== "enter" && boss.state !== "dying" && !b.hits.includes(boss.id)) {
        const hb = { x: boss.x + 5, y: boss.y + 4, w: boss.w - 10, h: boss.h - 8 };
        if (overlaps(b, hb)) {
          const mult = boss.state === "hover" && boss.vulnerable <= 0 ? 1 : 1.35;
          b.hits.push(boss.id);
          boss.hp -= b.dmg * mult;
          boss.hitFlash = 0.08;
          this.puff(b.x + b.w / 2, b.y + b.h / 2, "#ffe45c", 4);
          audio.bossHit();
          if (boss.hp <= 0) {
            boss.hp = 0;
            audio.stopMusic();
            this.killEnemy(boss);
            this.flash = 0.5;
            this.shake = 10;
            this.bullets = this.bullets.filter((q) => q.friendly);
          }
          if (b.pierce > 0) b.pierce -= 1;
          else b.life = 0;
        }
      }
    }
  }

  // ------------------------------------------------------------ pickups & particles
  private updatePickups(dt: number): void {
    const p = this.player;
    for (const k of this.pickups) {
      k.t += dt;
      if (!k.onGround) {
        k.vy = Math.min(MAX_FALL, k.vy + GRAVITY * dt);
        k.vx = approach(k.vx, 0, 90 * dt);
        const r = this.moveBody(k, dt, true, false);
        if (r.landed) {
          k.onGround = true;
          k.vx = 0;
        }
      }
      if (!p.dead && overlaps(k, p)) {
        this.applyPickup(k.kind);
        k.life = 0;
      }
      if (k.y > VIEW_H + 30) k.life = 0;
    }
    this.pickups = this.pickups.filter((k) => k.life > 0);
  }

  private spawnPickup(x: number, y: number, forced?: PickupKind): void {
    const p = this.player;
    let kind: PickupKind = forced ?? "health";
    if (!forced) {
      const table: [PickupKind, number][] = [
        ["health", p.hp < MAX_HP - 1 ? 0.3 : 0.12],
        ["spread", p.weapon === "spread" ? 0.08 : 0.22],
        ["laser", p.weapon === "laser" ? 0.06 : 0.19],
        ["rapid", 0.17],
        ["shield", 0.15],
        ["life", 0.05],
      ];
      const total = table.reduce((s, t) => s + t[1], 0);
      let roll = Math.random() * total;
      for (const [k, w] of table) {
        roll -= w;
        if (roll <= 0) {
          kind = k;
          break;
        }
      }
    }
    this.pickups.push({ x: x - 6, y: y - 6, w: 12, h: 12, vx: (Math.random() - 0.5) * 50, vy: -120, kind, t: 0, onGround: false, life: 30 });
  }

  private applyPickup(kind: PickupKind): void {
    const p = this.player;
    const info = PICKUP_INFO[kind];
    let text = info.label;
    switch (kind) {
      case "health":
        p.hp = Math.min(MAX_HP, p.hp + 1);
        text = "+1 ARMOR";
        break;
      case "spread":
      case "laser":
        p.weapon = kind as WeaponKind;
        text = info.label;
        break;
      case "rapid":
        p.rapid = true;
        text = "RAPID FIRE";
        break;
      case "shield":
        p.shield = true;
        text = "SHIELD";
        break;
      case "life":
        this.lives += 1;
        audio.oneUp();
        break;
      default:
        break;
    }
    if (kind !== "life") audio.pickup();
    this.addFloater(p.x + p.w / 2, p.y - 12, text, info.color);
    this.burst(p.x + p.w / 2, p.y + p.h / 2, info.color, 12, 140, "plus");
    this.pushHud(true);
  }

  private updateParticles(dt: number): void {
    for (const q of this.particles) {
      q.life -= dt;
      q.x += q.vx * dt;
      q.y += q.vy * dt;
      q.vy += q.grav * dt;
      q.vx *= 1 - Math.min(0.9, dt * 2.2);
    }
    this.particles = this.particles.filter((q) => q.life > 0);
  }

  private updateFloaters(dt: number): void {
    for (const f of this.floaters) f.life -= dt;
    this.floaters = this.floaters.filter((f) => f.life > 0);
  }

  private addFloater(x: number, y: number, text: string, color: string): void {
    this.floaters.push({ x, y, text, life: 0.95, color });
    if (this.floaters.length > 24) this.floaters.shift();
  }

  private burst(x: number, y: number, color: string, count: number, speed: number, shape: Particle["shape"]): void {
    for (let i = 0; i < count; i++) {
      const a = Math.random() * Math.PI * 2;
      const sp = speed * (0.35 + Math.random() * 0.8);
      this.particles.push({
        x,
        y,
        vx: Math.cos(a) * sp,
        vy: Math.sin(a) * sp - speed * 0.2,
        life: 0.28 + Math.random() * 0.35,
        max: 0.6,
        size: 1 + Math.floor(Math.random() * 3),
        color,
        grav: 420,
        shape,
      });
    }
  }

  private puff(x: number, y: number, color: string, count: number): void {
    for (let i = 0; i < count; i++) {
      this.particles.push({
        x: x + (Math.random() - 0.5) * 6,
        y: y + (Math.random() - 0.5) * 6,
        vx: (Math.random() - 0.5) * 60,
        vy: -Math.random() * 50,
        life: 0.22 + Math.random() * 0.18,
        max: 0.4,
        size: 1 + Math.floor(Math.random() * 2),
        color,
        grav: 60,
        shape: "sq",
      });
    }
  }

  private confetti(): void {
    const colors = ["#ffe45c", "#4de2ff", "#ff5d6c", "#7cff9b", "#ff8ad8", "#ffffff"];
    for (let i = 0; i < 70; i++) {
      this.particles.push({
        x: this.camX + Math.random() * VIEW_W,
        y: -10 - Math.random() * 60,
        vx: (Math.random() - 0.5) * 60,
        vy: 40 + Math.random() * 90,
        life: 2 + Math.random() * 1.5,
        max: 3.5,
        size: 1 + Math.floor(Math.random() * 3),
        color: colors[Math.floor(Math.random() * colors.length)],
        grav: 60,
        shape: "sq",
      });
    }
  }

  // ------------------------------------------------------------ collisions
  private resolvePlayerHits(): void {
    const p = this.player;
    if (p.dead) return;
    // boss contact + arena trigger
    const boss = this.boss;
    if (boss && !boss.dead && boss.state !== "enter" && boss.state !== "dying") {
      const hb = { x: boss.x + 10, y: boss.y + 10, w: boss.w - 20, h: boss.h - 20 };
      // hovering is safe to stand under, but slamming or jumping into it hurts
      if (overlaps(p, hb) && (boss.state === "slam" || !p.onGround)) this.hurtPlayer(1, boss.x + boss.w / 2);
    }
    for (const e of this.enemies) {
      if (e.dead || !e.active) continue;
      if (!overlaps(p, e)) continue;
      const stompable = e.kind === "grunt" || e.kind === "runner" || e.kind === "hopper" || e.kind === "drone";
      const feet = p.y + p.h;
      if (stompable && p.vy > 40 && feet - e.y < 12) {
        // Mario-style stomp
        p.vy = -330;
        p.jumpCut = true;
        p.onGround = false;
        // lift clear, or a surviving enemy would hurt us on the next frame
        p.y = e.y - p.h;
        this.damageEnemy(e, 1, true);
        this.puff(p.x + p.w / 2, e.y, "#ffffff", 5);
        audio.hit();
        continue;
      }
      this.hurtPlayer(1, e.x + e.w / 2);
    }
  }

  // ------------------------------------------------------------ camera & HUD
  private updateCamera(dt: number): void {
    const p = this.player;
    let target: number;
    if (this.arenaLocked && this.arenaX >= 0) target = this.arenaX;
    else target = clamp(p.x + p.w / 2 - VIEW_W * 0.42, 0, Math.max(0, this.level.width - VIEW_W));
    if (this.level.width <= VIEW_W) target = 0;
    this.camX = lerp(this.camX, target, 1 - Math.exp(-dt * 7));
    if (Math.abs(this.camX - target) < 0.4) this.camX = target;
    // boss arena trigger
    if (this.level.hasBoss && !this.arenaLocked && !this.player.dead && this.player.x > this.arenaX + 64) {
      this.arenaLocked = true;
      this.bossIntro = 2.5;
      this.spawnBoss();
    }
  }

  private pushHud(force = false): void {
    const p = this.player;
    if (!p) return;
    const boss = this.boss;
    const sig = [
      this.mode,
      this.score,
      this.hi,
      this.stage,
      this.lives,
      p.hp,
      p.weapon,
      p.rapid ? 1 : 0,
      p.shield ? 1 : 0,
      p.hasCp ? 1 : 0,
      boss && !boss.dead ? Math.ceil(boss.hp * 4) : -1,
      Math.round(((this.camX + VIEW_W * 0.42) / Math.max(1, this.level.width)) * 200),
    ].join("|");
    if (!force && sig === this.hudSig) return;
    this.hudSig = sig;
    this.cb.onHud({
      mode: this.mode,
      score: this.score,
      hi: this.hi,
      stage: this.stage,
      hp: Math.max(0, p.hp),
      maxHp: MAX_HP,
      lives: this.lives,
      weapon: p.weapon,
      rapid: p.rapid,
      shield: p.shield,
      bossActive: !!boss && !boss.dead && this.arenaLocked,
      bossHp: boss ? Math.max(0, boss.hp) : 0,
      bossMax: boss ? boss.maxHp : 1,
      bossName: BOSS_INFO.name,
      progress: clamp(p.x / Math.max(1, this.level.width), 0, 1),
      muted: audio.muted,
      checkpoint: p.hasCp,
    });
  }

  private buildRenderState(): RenderState {
    const title = this.mode === "title";
    const p = this.player;
    return {
      mode: this.mode,
      stage: this.stage,
      theme: this.level.theme,
      time: this.time,
      camX: title ? 46 + Math.sin(this.demoT * 0.22) * 44 : this.camX,
      level: this.level,
      player: title || !p ? this.makeIdleDemonstration() : p,
      enemies: this.enemies,
      bullets: this.bullets,
      particles: this.particles,
      floaters: this.floaters,
      pickups: this.pickups,
      lost: this.lost,
      portal: this.portal,
      boss: this.boss,
      bossIntro: title ? 0 : this.bossIntro,
      shake: this.shake,
      flash: this.flash,
      stageClearT: this.mode === "clear" ? this.stageClearT : 0,
      demoX: this.demoT,
      introT: this.stageTime,
    };
  }

  private idleDemo: PlayerState | null = null;
  private makeIdleDemonstration(): PlayerState {
    if (!this.idleDemo || this.idleDemo.x !== this.level.spawn.x) {
      const d = this.makePlayer(this.level.spawn.x + 34, this.level.spawn.y);
      d.animT = 0;
      this.idleDemo = d;
    }
    return this.idleDemo;
  }
}
