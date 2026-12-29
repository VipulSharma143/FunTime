// Scene dressing and light sources layered around the existing art: lamps,
// foliage, trees, material map, footstep dust. Reads game state, never writes it.

import { GROUND_ROW, PICKUP_INFO, TILE, VIEW_W } from "../constants";
import { T_GROUND, isSolid, tileAt, type LevelData } from "../level";
import type { RenderState } from "../types";
import type { RGB, Sky } from "./atmosphere";
import type { Light } from "./pipeline";
import { gfx } from "./settings";

const LAMP_EVERY = 17; // tiles
const GROUND_Y = GROUND_ROW * TILE;

const VENT_EVERY = 29; // tiles

interface Puff {
  kind: "smoke" | "steam" | "debris";
  x: number;
  y: number;
  vx: number;
  vy: number;
  life: number;
  color: string;
}

const CHUNK_COLORS: Record<string, string> = {
  grunt: "#5f9a3c", runner: "#e0457b", gunner: "#4a6fa8", hopper: "#8a5cd6", drone: "#7d5bd0", sentry: "#8b93a8", pod: "#ffd166", boss: "#7a3fd0",
};

interface Dust {
  x: number;
  y: number;
  vx: number;
  vy: number;
  life: number;
}

function rgb(hex: string): RGB {
  const n = parseInt(hex.slice(1), 16);
  return [(n >> 16) / 255, ((n >> 8) & 255) / 255, (n & 255) / 255];
}

export class SceneFx {
  private dust: Dust[] = Array.from({ length: 80 }, () => ({ x: 0, y: 0, vx: 0, vy: 0, life: 0 }));
  private next = 0;
  private wasAir = false;
  private stepT = 0;
  private last = 0;
  private puffs: Puff[] = Array.from({ length: 200 }, () => ({ kind: "smoke", x: 0, y: 0, vx: 0, vy: 0, life: 0, color: "" }) as Puff);
  private nextPuff = 0;
  private wrecked = new WeakSet<object>();
  private ventT = 0;

  update(s: RenderState, sky: Sky): void {
    const dt = Math.min(0.05, Math.max(0, s.time - this.last));
    this.last = s.time;
    for (const d of this.dust) {
      if (d.life <= 0) continue;
      d.life -= dt;
      d.vy += 120 * dt;
      d.x += (d.vx + sky.wind * 0.15) * dt;
      d.y = Math.min(d.y + d.vy * dt, d.y + 2);
    }
    this.updatePuffs(s, sky, dt);
    const p = s.player;
    if (!p || p.dead || s.mode !== "playing") return;
    const feet = p.y + p.h;
    this.stepT -= dt;
    if (p.onGround && this.wasAir) this.kick(p.x + p.w / 2, feet, 8);
    else if (p.onGround && Math.abs(p.vx) > 60 && this.stepT <= 0) {
      this.kick(p.x + p.w / 2 - p.facing * 5, feet, 2);
      this.stepT = 0.14;
    }
    this.wasAir = !p.onGround;
  }

  /** Fixed pool: the oldest particle is recycled. */
  private kick(x: number, y: number, n: number): void {
    for (let i = 0; i < Math.round(n * gfx.particles); i++) {
      const d = this.dust[this.next++ % this.dust.length];
      d.x = x + (Math.random() - 0.5) * 8;
      d.y = y - 1;
      d.vx = (Math.random() - 0.5) * 50;
      d.vy = -15 - Math.random() * 30;
      d.life = 0.25 + Math.random() * 0.25;
    }
  }

  private emit(kind: Puff["kind"], x: number, y: number, vx: number, vy: number, life: number, color: string): void {
    Object.assign(this.puffs[this.nextPuff++ % this.puffs.length], { kind, x, y, vx, vy, life, color });
  }

  private updatePuffs(s: RenderState, sky: Sky, dt: number): void {
    const level = s.level;
    for (const q of this.puffs) {
      if (q.life <= 0) continue;
      q.life -= dt;
      if (q.kind === "debris") {
        q.vy += 600 * dt;
        const ny = q.y + q.vy * dt;
        if (level && q.vy > 0 && isSolid(tileAt(level, Math.floor(q.x / TILE), Math.floor(ny / TILE)))) {
          q.vy *= -0.4;
          q.vx *= 0.6;
        } else q.y = ny;
        q.x += q.vx * dt;
      } else {
        q.x += (q.vx + sky.wind * 0.3) * dt;
        q.y += q.vy * dt;
      }
    }
    if (s.mode !== "playing") return;
    // wreckage for enemies destroyed this frame (not ones merely left behind)
    for (const e of s.boss ? [...s.enemies, s.boss] : s.enemies) {
      if (!e.dead || e.deadT >= 0.9 || this.wrecked.has(e)) continue;
      this.wrecked.add(e);
      const x = e.x + e.w / 2;
      const y = e.y + e.h / 2;
      for (let i = 0; i < Math.round((e.kind === "boss" ? 30 : 7) * gfx.particles); i++) {
        this.emit("debris", x, y, (Math.random() - 0.5) * 170, -80 - Math.random() * 150, 0.8 + Math.random() * 0.5, CHUNK_COLORS[e.kind]);
      }
      for (let i = 0; i < Math.round(5 * gfx.particles); i++) {
        this.emit("smoke", x + (Math.random() - 0.5) * 8, y, (Math.random() - 0.5) * 12, -14 - Math.random() * 14, 0.7 + Math.random() * 0.6, "#4a4652");
      }
    }
    this.ventT -= dt;
    if (level && this.ventT <= 0) {
      this.ventT = 0.12 / Math.max(0.25, gfx.particles);
      // vents hiss in bursts
      if (s.time % 4 < 2.2) for (const x of this.ventColumns(level, s.camX)) this.emit("steam", x + (Math.random() - 0.5) * 5, GROUND_Y - 3, 0, -30 - Math.random() * 20, 0.9, "#e8eef8");
    }
  }

  private ventColumns(level: LevelData, camX: number): number[] {
    const out: number[] = [];
    for (let col = 19; col < level.cols; col += VENT_EVERY) {
      const x = col * TILE + 8;
      if (x > camX - 20 && x < camX + VIEW_W + 20 && tileAt(level, col, GROUND_ROW) === T_GROUND && tileAt(level, col, GROUND_ROW - 1) === 0) out.push(x);
    }
    return out;
  }

  drawEffects(ctx: CanvasRenderingContext2D): void {
    for (const q of this.puffs) {
      if (q.life <= 0) continue;
      const size = q.kind === "debris" ? 2 : 2 + Math.round((1 - Math.min(1, q.life)) * 5);
      ctx.globalAlpha = q.kind === "debris" ? Math.min(1, q.life * 3) : Math.min(0.4, q.life * 0.5);
      ctx.fillStyle = q.color;
      ctx.fillRect(Math.round(q.x - size / 2), Math.round(q.y - size / 2), size, size);
    }
    ctx.globalAlpha = 1;
    this.drawDust(ctx);
  }

  /** Buildings on their own parallax plane: towers in the city, huts elsewhere. */
  private buildings(s: RenderState): { x: number; y: number; w: number; h: number; i: number }[] {
    const city = s.theme % 5 === 1;
    const gap = city ? 74 : 310;
    const scroll = s.camX * 0.6;
    const out = [];
    for (let i = Math.floor(scroll / gap) - 1; i * gap - scroll < VIEW_W + gap; i++) {
      const k = Math.abs(i * 7 + 3);
      const w = city ? 34 + (k % 4) * 6 : 46;
      const h = city ? 70 + (k % 6) * 18 : 30;
      out.push({ x: Math.round(i * gap - scroll), y: GROUND_Y - h, w, h, i: k });
    }
    return out;
  }

  /** Window panes of one building, with whether each is occupied. */
  private panes(b: { x: number; y: number; w: number; h: number; i: number }, fn: (x: number, y: number, lit: boolean) => void): void {
    for (let row = 0, y = b.y + 7; y < b.y + b.h - 10; y += 11, row++) {
      for (let col = 0, x = b.x + 5; x < b.x + b.w - 7; x += 9, col++) fn(x, y, (b.i * 31 + row * 17 + col * 13) % 7 < 4);
    }
  }

  drawWindows(ctx: CanvasRenderingContext2D, s: RenderState, sky: Sky): void {
    if (sky.night < 0.15) return;
    for (const b of this.buildings(s)) {
      this.panes(b, (x, y, lit) => {
        if (!lit) return;
        const flicker = (b.i + x + y) % 23 === 0 && Math.floor(s.time * 7) % 5 === 0;
        ctx.globalAlpha = Math.min(0.55, sky.night) * (flicker ? 0.3 : 1);
        ctx.fillStyle = (x + y + b.i) % 5 === 0 ? "#9fd8ff" : "#ffcf7a";
        ctx.fillRect(x, y, 4, 5);
      });
    }
    ctx.globalAlpha = 1;
  }

  private drawBuildings(ctx: CanvasRenderingContext2D, s: RenderState, sky: Sky): void {
    const body = ["#2f4a46", "#191338", "#6e4038", "#355a76", "#2a1014"][s.theme % 5];
    for (const b of this.buildings(s)) {
      ctx.fillStyle = body;
      ctx.fillRect(b.x, b.y, b.w, b.h);
      if (s.theme % 5 !== 1) {
        // pitched roof and a smoking chimney
        for (let r = 0; r < 8; r++) ctx.fillRect(b.x - 4 + r * 3, b.y - r * 2, b.w + 8 - r * 6, 2);
        ctx.fillRect(b.x + 33, b.y - 20, 6, 16);
        ctx.fillStyle = "#b9bccb";
        for (let i = 0; i < 6; i++) {
          const t = (s.time * 0.35 + i / 6) % 1;
          ctx.globalAlpha = (1 - t) * 0.35;
          const size = 3 + Math.round(t * 7);
          ctx.fillRect(Math.round(b.x + 36 + t * sky.wind * 0.5 - size / 2), Math.round(b.y - 22 - t * 34), size, size);
        }
        ctx.globalAlpha = 1;
      }
      ctx.fillStyle = "rgba(160,190,230,0.22)";
      this.panes(b, (x, y) => ctx.fillRect(x, y, 4, 5));
    }
  }

  drawDust(ctx: CanvasRenderingContext2D): void {
    ctx.fillStyle = "#d9c7a8";
    for (const d of this.dust) {
      if (d.life <= 0) continue;
      ctx.globalAlpha = Math.min(0.7, d.life * 2);
      ctx.fillRect(Math.round(d.x), Math.round(d.y), 2, 2);
    }
    ctx.globalAlpha = 1;
  }

  /** Far trees, drifting motes and leaves behind the play layer. */
  drawScenery(ctx: CanvasRenderingContext2D, s: RenderState, sky: Sky): void {
    this.drawBuildings(ctx, s, sky);
    const theme = s.theme % 5;
    const wrap = (v: number, m: number) => ((v % m) + m) % m;
    if (theme === 0 || theme === 3) {
      ctx.fillStyle = theme === 0 ? "#174a33" : "#2c587a";
      for (let i = 0; i < 9; i++) {
        const x = Math.round(wrap(i * 71 + (i % 3) * 23 - s.camX * 0.7, VIEW_W + 60) - 30);
        const h = 34 + ((i * 13) % 22);
        const sway = Math.sin(s.time * 1.4 + i) * (sky.wind / -40);
        ctx.fillRect(x - 1, 240 - 14, 3, 14);
        for (let row = 0; row < 5; row++) {
          const w = 5 + row * 4;
          const off = Math.round(sway * (1 - row / 5));
          ctx.fillRect(x - w / 2 + off, 240 - h + row * ((h - 12) / 5), w, (h - 12) / 5 + 1);
        }
      }
    }
    // leaves, neon motes, sand, or embers depending on the stage
    const [color, vx, vy] = (
      [["#d8e86a", 1, 20], ["#7fdcff", 0.3, -6], ["#ffe0a8", 3, 6], ["#ffffff", 0.3, 10], ["#ffb347", -0.2, -30]] as const
    )[theme];
    ctx.fillStyle = color;
    ctx.globalAlpha = 0.6;
    const n = Math.round(36 * gfx.particles);
    for (let i = 0; i < n; i++) {
      const x = wrap(i * 97.3 + s.time * sky.wind * vx - s.camX * 0.8, VIEW_W);
      const y = wrap(i * 53.9 + s.time * vy * (1 + (i % 3) * 0.4) + Math.sin(s.time + i) * 6, 240);
      ctx.fillRect(Math.round(x), Math.round(y), 2, i % 2 ? 1 : 2);
    }
    ctx.globalAlpha = 1;
  }

  private lampColumns(level: LevelData, camI: number): number[] {
    const out: number[] = [];
    const first = Math.floor((camI - 80) / TILE / LAMP_EVERY);
    for (let k = Math.max(0, first); k * LAMP_EVERY * TILE < camI + VIEW_W + 80; k++) {
      const col = k * LAMP_EVERY + 6;
      if (col < level.cols && tileAt(level, col, GROUND_ROW) === T_GROUND && !isSolid(tileAt(level, col, GROUND_ROW - 1))) out.push(col * TILE + 8);
    }
    return out;
  }

  /** Lamp posts and swaying grass. Decoration only: no collision. */
  drawDecor(ctx: CanvasRenderingContext2D, level: LevelData, camI: number, s: RenderState, sky: Sky): void {
    for (const x of this.lampColumns(level, camI)) {
      ctx.fillStyle = "#2a2f3e";
      ctx.fillRect(x - 1, GROUND_Y - 46, 2, 46);
      ctx.fillRect(x - 3, GROUND_Y - 2, 6, 2);
      ctx.fillRect(x - 1, GROUND_Y - 46, 9, 2);
      ctx.fillRect(x + 4, GROUND_Y - 44, 7, 2);
    }
    ctx.fillStyle = "#1d212c";
    for (const x of this.ventColumns(level, s.camX)) {
      ctx.fillRect(x - 6, GROUND_Y - 2, 12, 2);
      ctx.fillRect(x - 4, GROUND_Y - 3, 2, 1);
      ctx.fillRect(x + 2, GROUND_Y - 3, 2, 1);
    }
    if (s.theme % 5 !== 0) return;
    ctx.fillStyle = "#5fbf45";
    for (let col = Math.max(0, Math.floor(camI / TILE) - 1); col <= (camI + VIEW_W) / TILE + 1; col++) {
      if (tileAt(level, col, GROUND_ROW) !== T_GROUND || tileAt(level, col, GROUND_ROW - 1) !== 0) continue;
      for (let i = 0; i < 3; i++) {
        const x = col * TILE + 2 + i * 5 + ((col * 7 + i) % 3);
        const h = 3 + ((col * 13 + i * 5) % 4);
        const bend = Math.round(Math.sin(s.time * 2.2 + x * 0.05) * 1.2 + sky.wind / 70);
        ctx.fillRect(x, GROUND_Y - Math.ceil(h / 2), 1, Math.ceil(h / 2));
        ctx.fillRect(x + bend, GROUND_Y - h, 1, Math.floor(h / 2) + 1);
      }
    }
  }

  drawGlows(ctx: CanvasRenderingContext2D, level: LevelData, camI: number, sky: Sky): void {
    if (sky.night < 0.15) return;
    ctx.fillStyle = "#ffd98a";
    ctx.globalAlpha = Math.min(1, sky.night * 1.5);
    for (const x of this.lampColumns(level, camI)) ctx.fillRect(x + 5, GROUND_Y - 42, 5, 3);
    ctx.globalAlpha = 1;
  }

  /** Every glowing thing becomes a light, in screen coordinates. */
  lights(s: RenderState, camI: number, shakeY: number): Light[] {
    const out: Light[] = [];
    const add = (x: number, y: number, r: number, color: RGB, power: number) => out.push({ x: x - camI, y: y + shakeY, r, color, power });
    if (s.level) for (const x of this.lampColumns(s.level, camI)) add(x + 7, GROUND_Y - 40, 78, [1, 0.78, 0.45], 1.1);
    const p = s.player;
    if (p && !p.dead) {
      if (p.muzzle > 0) add(p.x + p.w / 2 + p.facing * 10, p.y + 8, 60, [1, 0.85, 0.4], p.muzzle * 14);
      add(p.x + p.w / 2, p.y + 4, 34, [0.8, 0.85, 1], 0.35);
    }
    for (const b of s.bullets) add(b.x + b.w / 2, b.y + b.h / 2, b.kind === "orb" ? 54 : 34, rgb(b.color), 0.9);
    for (const k of s.pickups) add(k.x + 6, k.y + 6, 40, rgb(PICKUP_INFO[k.kind].color), 0.8);
    if (s.portal?.active) add(s.portal.x + 11, s.portal.y + 15, 80, [0.3, 0.88, 1], 1.3);
    if (s.boss && !s.boss.dead) add(s.boss.x + 24, s.boss.y + 30, 90, [1, 0.55, 0.2], 1.1);
    for (const q of s.particles) if (q.shape === "ring") add(q.x, q.y, q.size * 7, rgb(q.color), (q.life / q.max) * 2);
    return out;
  }
}
