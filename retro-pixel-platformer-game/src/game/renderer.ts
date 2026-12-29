// Canvas renderer. Works in a fixed 480x270 buffer that CSS scales up with
// nearest-neighbour sampling, so every rect lands on a crisp pixel.

import { BOSS_INFO, PICKUP_INFO, TILE, VIEW_H, VIEW_W } from "./constants";
import { ICONS, SPAWN_SPRITES, getSprite, getSpriteFlash } from "./sprites";
import { T_BLOCK, T_BRICK, T_GROUND, T_METAL, T_PLAT, T_SPIKE, isSolid, tileAt, type LevelData } from "./level";
import type { Bullet, Enemy, Pickup, RenderState } from "./types";
import { Atmosphere, type Sky } from "./gfx/atmosphere";
import { Pipeline, type Layers, type Light } from "./gfx/pipeline";
import { gfx } from "./gfx/settings";
import { SceneFx } from "./gfx/sceneFx";
import { buildTileMaps, spriteNormal, type TileMaps } from "./gfx/materials";

interface Theme {
  name: string;
  sky: [string, string, string];
  sun: string;
  sunGlow: string;
  stars: boolean;
  cloud: string;
  cloud2: string;
  far: string;
  far2: string;
  near: string;
  near2: string;
  tileTop: string;
  tileTopHi: string;
  tileBody: string;
  tileBodyDark: string;
  tileSpeck: string;
  plat: string;
  platHi: string;
  platDark: string;
  accent: string;
  fog: string;
}

export const THEMES: Theme[] = [
  {
    name: "SUNNY HILLS",
    sky: ["#1d3a8a", "#3f77d6", "#9fd3f2"],
    sun: "#fff3b0",
    sunGlow: "#ffe680",
    stars: false,
    cloud: "#ffffff",
    cloud2: "#d6e9ff",
    far: "#2c4a8f",
    far2: "#3a5ca8",
    near: "#2b7a4b",
    near2: "#1f5c38",
    tileTop: "#4fae3f",
    tileTopHi: "#8fe05a",
    tileBody: "#8a5a34",
    tileBodyDark: "#5e3a22",
    tileSpeck: "#a06b40",
    plat: "#c9a227",
    platHi: "#f0d264",
    platDark: "#7a5c12",
    accent: "#ffd166",
    fog: "#9fd3f2",
  },
  {
    name: "NEON CITY",
    sky: ["#06061c", "#1b1450", "#4a1f78"],
    sun: "#ff7ad9",
    sunGlow: "#a03cff",
    stars: true,
    cloud: "#3a2170",
    cloud2: "#241349",
    far: "#1a1240",
    far2: "#2a1b5c",
    near: "#120d2e",
    near2: "#0a0820",
    tileTop: "#7a4fe0",
    tileTopHi: "#b79cff",
    tileBody: "#2a1a52",
    tileBodyDark: "#170e30",
    tileSpeck: "#3d2a70",
    plat: "#ff4fa3",
    platHi: "#ffa1cd",
    platDark: "#2a1b5c",
    accent: "#4de2ff",
    fog: "#3a1d6b",
  },
  {
    name: "DESERT RUN",
    sky: ["#3a1c5c", "#b83a5c", "#ffb066"],
    sun: "#fff0a0",
    sunGlow: "#ffb14d",
    stars: false,
    cloud: "#ff9f7a",
    cloud2: "#d96b6b",
    far: "#6b2f5c",
    far2: "#8c3f5e",
    near: "#b06a3c",
    near2: "#7a4426",
    tileTop: "#d9a04c",
    tileTopHi: "#ffd27a",
    tileBody: "#8c5a30",
    tileBodyDark: "#5c3a1e",
    tileSpeck: "#a8703c",
    plat: "#c98a3c",
    platHi: "#ffc46b",
    platDark: "#6e4520",
    accent: "#ffd166",
    fog: "#ffb066",
  },
  {
    name: "FROST PEAKS",
    sky: ["#0b1e3c", "#1f5488", "#7fc4e8"],
    sun: "#e8fbff",
    sunGlow: "#9fe4ff",
    stars: true,
    cloud: "#cfe9ff",
    cloud2: "#8fb8dd",
    far: "#2b5c85",
    far2: "#3f7aa8",
    near: "#4f89ad",
    near2: "#2f5f80",
    tileTop: "#e8f6ff",
    tileTopHi: "#ffffff",
    tileBody: "#5f8fb5",
    tileBodyDark: "#3a5f80",
    tileSpeck: "#7aa8c8",
    plat: "#bfe8ff",
    platHi: "#ffffff",
    platDark: "#4f7fa0",
    accent: "#7cf0ff",
    fog: "#cfe9ff",
  },
  {
    name: "MAGMA CORE",
    sky: ["#1a0508", "#5c0f14", "#c23a1e"],
    sun: "#ff8a4a",
    sunGlow: "#ff3a1e",
    stars: false,
    cloud: "#5c1a14",
    cloud2: "#241049",
    far: "#3a0f12",
    far2: "#57161a",
    near: "#2a0c10",
    near2: "#1a0608",
    tileTop: "#a03a2a",
    tileTopHi: "#ff6b3a",
    tileBody: "#3a1a1e",
    tileBodyDark: "#1e0c10",
    tileSpeck: "#5c2a2a",
    plat: "#ff8a3a",
    platHi: "#ffc46b",
    platDark: "#7a2a14",
    accent: "#ff8a3a",
    fog: "#c23a1e",
  },
];

const BRICK = { base: "#b5652f", hi: "#e0a05c", dark: "#6e3517" };
const METAL = { base: "#8a93a8", hi: "#ccd4e6", dark: "#454c60" };

function hash2(a: number, b: number): number {
  let h = (a * 374761393 + b * 668265263) | 0;
  h = (h ^ (h >>> 13)) * 1274126177;
  return ((h ^ (h >>> 16)) >>> 0) / 4294967296;
}

function makeCanvas(w: number, h: number): { cv: HTMLCanvasElement; ctx: CanvasRenderingContext2D } {
  const cv = document.createElement("canvas");
  cv.width = Math.max(1, Math.ceil(w));
  cv.height = Math.max(1, Math.ceil(h));
  const ctx = cv.getContext("2d")!;
  ctx.imageSmoothingEnabled = false;
  return { cv, ctx };
}

interface BgLayers {
  key: string;
  sky: HTMLCanvasElement;
  clouds: HTMLCanvasElement;
  cloudSpan: number;
  ridges: { cv: HTMLCanvasElement; span: number }[];
  hills: { cv: HTMLCanvasElement; span: number }[];
}

export class Renderer {
  private ctx: CanvasRenderingContext2D;
  private bg: BgLayers | null = null;
  private levelBake: { level: LevelData; theme: string; cv: HTMLCanvasElement } | null = null;
  private pipeline: Pipeline | null;
  private screen: CanvasRenderingContext2D | null = null;
  private layers: Layers;
  private ctxs: Record<keyof Layers, CanvasRenderingContext2D>;
  private atmosphere = new Atmosphere();
  private sceneFx = new SceneFx();
  private lastCam = 0;
  private normalCtx: CanvasRenderingContext2D | null = null;
  private tileMaps: { level: LevelData; maps: TileMaps } | null = null;
  private heroAir = false;
  private landT = -1;
  private zoom = 1;

  constructor(canvas: HTMLCanvasElement) {
    canvas.width = VIEW_W;
    canvas.height = VIEW_H;
    this.pipeline = Pipeline.create(canvas);
    if (!this.pipeline) {
      // no WebGL2: plain 2D compositing of the same layers
      const screen = canvas.getContext("2d", { alpha: false });
      if (!screen) throw new Error("2d context unavailable");
      screen.imageSmoothingEnabled = false;
      this.screen = screen;
    }
    this.layers = {} as Layers;
    this.ctxs = {} as Record<keyof Layers, CanvasRenderingContext2D>;
    for (const k of ["bg", "world", "mat", "norm", "emis", "ui"] as const) {
      const { cv, ctx } = makeCanvas(VIEW_W, VIEW_H);
      this.layers[k] = cv;
      this.ctxs[k] = ctx;
    }
    this.ctx = this.ctxs.bg;
  }

  settingsChanged(): void {
    this.pipeline?.resetAdaptive();
  }

  /** Temporarily redirect drawing into a baked offscreen surface. */
  private withCtx(ctx: CanvasRenderingContext2D, fn: () => void): void {
    const prev = this.ctx;
    this.ctx = ctx;
    try {
      fn();
    } finally {
      this.ctx = prev;
    }
  }

  /** Draw a full frame: paint the layers, then let the compositor light them. */
  draw(s: RenderState): void {
    const theme = THEMES[((s.theme % THEMES.length) + THEMES.length) % THEMES.length];
    const shake = s.shake > 0.2 ? Math.round((Math.random() - 0.5) * s.shake * 2) : 0;
    const shakeY = s.shake > 0.2 ? Math.round((Math.random() - 0.5) * s.shake) : 0;
    const camI = Math.round(s.camX);
    const sky = this.atmosphere.update(s.time, s.theme);
    const level = s.level;
    this.sceneFx.update(s, sky);

    const { bg, world, mat, norm, emis, ui } = this.ctxs;
    for (const c of [world, mat, norm, emis, ui]) c.clearRect(0, 0, VIEW_W, VIEW_H);

    this.withCtx(bg, () => {
      this.drawBackground(s, theme, shakeY);
      this.sceneFx.drawScenery(bg, s, sky);
    });

    const inWorld = (ctx: CanvasRenderingContext2D, fn: () => void) =>
      this.withCtx(ctx, () => {
        ctx.save();
        ctx.translate(-camI + shake, shakeY);
        fn();
        ctx.restore();
      });

    if (level) {
      if (this.tileMaps?.level !== level) this.tileMaps = { level, maps: buildTileMaps(level) };
      const { material, normal } = this.tileMaps.maps;
      inWorld(mat, () => this.drawWindow(mat, material, level, camI));
      inWorld(norm, () => this.drawWindow(norm, normal, level, camI));
    }
    norm.save();
    norm.translate(-camI + shake, shakeY);
    this.normalCtx = norm;
    inWorld(world, () => {
      if (level) {
        this.sceneFx.drawDecor(world, level, camI, s, sky);
        this.drawLevel(level, theme, camI);
        this.drawCheckpoints(s, level);
      }
      for (const p of s.pickups) this.drawPickup(p, s.time);
      for (const e of s.enemies) this.drawShadow(e, level);
      if (s.player && !s.player.dead) this.drawShadow(s.player, level);
      for (const e of s.enemies) this.drawEnemy(e, s.time);
      if (s.boss) this.drawEnemy(s.boss, s.time);
      if (s.player) this.drawPlayer(s);
      this.sceneFx.drawEffects(world);
      this.drawLost(s);
    });
    this.normalCtx = null;
    norm.restore();
    // lit windows sit behind everything in the play layer
    this.sceneFx.drawWindows(emis, s, sky);
    emis.globalCompositeOperation = "destination-out";
    emis.drawImage(this.layers.world, 0, 0);
    emis.globalCompositeOperation = "source-over";
    inWorld(emis, () => {
      if (s.portal) this.drawPortal(s.portal, s.time);
      if (level) this.sceneFx.drawGlows(emis, level, camI, sky);
      for (const b of s.bullets) this.drawBullet(b);
      this.drawParticles(s);
    });
    inWorld(ui, () => this.drawFloaters(s));
    this.withCtx(ui, () => {
      if (s.mode === "playing" && s.introT < 2.1 && s.bossIntro <= 0) this.drawStageIntro(s);
      if (s.bossIntro > 0) this.drawWarning(s.bossIntro, s.time);
      if (s.stageClearT > 0) this.drawStageBanner(s.stageClearT);
      if (s.flash > 0) {
        ui.globalAlpha = Math.min(1, s.flash);
        ui.fillStyle = "#ffffff";
        ui.fillRect(0, 0, VIEW_W, VIEW_H);
        ui.globalAlpha = 1;
      }
    });

    this.present(s, sky, camI - shake, shakeY);
  }

  /** Copy the on-screen slice of a level-sized bake. */
  private drawWindow(ctx: CanvasRenderingContext2D, src: HTMLCanvasElement, level: LevelData, camI: number): void {
    const sx = Math.max(0, Math.min(level.width - VIEW_W, camI));
    ctx.drawImage(src, sx, 0, VIEW_W, 17 * TILE, sx, 0, VIEW_W, 17 * TILE);
  }

  private present(s: RenderState, sky: Sky, camI: number, shakeY: number): void {
    const camSpeed = Math.max(-6, Math.min(6, s.camX - this.lastCam));
    this.lastCam = s.camX;
    // ease in a little on the boss warning and on stage clear
    const target = s.bossIntro > 0 || s.stageClearT > 0 ? 1.08 : 1;
    this.zoom += (target - this.zoom) * 0.05;

    if (this.pipeline) {
      const p = s.player;
      const focus: [number, number] = p ? [p.x + p.w / 2 - camI, p.y + shakeY] : [VIEW_W / 2, VIEW_H / 2];
      const lights: Light[] = gfx.lights ? this.sceneFx.lights(s, camI, shakeY) : [];
      this.pipeline.render(this.layers, { sky, lights, time: s.time, camX: camI, camSpeed, zoom: this.zoom, focus });
      return;
    }
    const screen = this.screen!;
    for (const k of ["bg", "world", "emis", "ui"] as const) screen.drawImage(this.layers[k], 0, 0);
  }

  // ------------------------------------------------------------ background
  private ensureBackground(theme: Theme): BgLayers {
    const key = theme.name;
    if (this.bg && this.bg.key === key) return this.bg;
    const layers = {} as BgLayers;
    layers.key = key;

    // ---- sky: gradient + sun + glow + haze (fully static)
    {
      const { cv, ctx } = makeCanvas(VIEW_W, VIEW_H);
      this.withCtx(ctx, () => {
        const grad = ctx.createLinearGradient(0, 0, 0, VIEW_H);
        grad.addColorStop(0, theme.sky[0]);
        grad.addColorStop(0.55, theme.sky[1]);
        grad.addColorStop(1, theme.sky[2]);
        ctx.fillStyle = grad;
        ctx.fillRect(0, 0, VIEW_W, VIEW_H);
        const sx = 372;
        const sy = 58;
        ctx.globalAlpha = 0.16;
        ctx.fillStyle = theme.sunGlow;
        this.circle(sx, sy, 46);
        ctx.globalAlpha = 0.28;
        this.circle(sx, sy, 32);
        ctx.globalAlpha = 1;
        ctx.fillStyle = theme.sun;
        this.circle(sx, sy, 20);
        const haze = ctx.createLinearGradient(0, VIEW_H - 90, 0, VIEW_H);
        haze.addColorStop(0, "rgba(0,0,0,0)");
        haze.addColorStop(1, "rgba(0,0,0,0.35)");
        ctx.fillStyle = haze;
        ctx.fillRect(0, VIEW_H - 90, VIEW_W, 90);
      });
      layers.sky = cv;
    }

    // ---- cloud strip
    {
      const span = 760;
      const { cv, ctx } = makeCanvas(span, 130);
      this.withCtx(ctx, () => {
        for (let i = 0; i < 7; i++) {
          const cx = hash2(i, 3) * span;
          const cy = 26 + hash2(i, 7) * 80;
          this.drawCloud(cx - 30, cy, 1 + Math.floor(hash2(i, 5) * 2), theme, i % 2 === 0 ? theme.cloud : theme.cloud2);
        }
      });
      layers.clouds = cv;
      layers.cloudSpan = span;
    }

    // ---- tileable mountain ridges
    layers.ridges = [];
    const ridgeDefs: [number, number, string, number, number][] = [
      [0, 198, theme.far, 74, 150],
      [0, 212, theme.far2, 58, 112],
    ];
    ridgeDefs.forEach(([, baseY, color, height, span], idx) => {
      const count = Math.ceil((VIEW_W + span) / span) + 1;
      const stripW = count * span;
      const { cv, ctx } = makeCanvas(stripW, VIEW_H);
      this.withCtx(ctx, () => {
        this.ctx.fillStyle = color;
        const steps = 12;
        const seed = idx === 0 ? 31 : 57;
        for (let i = 0; i < count; i++) {
          const x = i * span;
          const peak = height + hash2(i, seed) * height * 0.6;
          const w = span * 0.7;
          for (let st = 0; st < steps; st++) {
            const t0 = st / steps;
            const t1 = (st + 1) / steps;
            const tm = (t0 + t1) / 2;
            const rowW = Math.max(2, Math.round(w * (1 - tm) * 0.5) * 2);
            const yTop = Math.round(baseY - peak * t1);
            const yBot = Math.round(baseY - peak * t0);
            this.ctx.fillRect(Math.round(x + w / 2 - rowW / 2), yTop, rowW, yBot - yTop + 1);
          }
        }
      });
      layers.ridges.push({ cv, span: stripW });
    });

    // ---- two rounded hill passes
    layers.hills = [];
    const hillDefs: [string, number, number][] = [
      [theme.near, 58, 190],
      [theme.near2, 46, 190],
    ];
    hillDefs.forEach(([color, baseH, span], pass) => {
      const count = Math.ceil((VIEW_W + span) / span) + 1;
      const stripW = count * span;
      const { cv, ctx } = makeCanvas(stripW, VIEW_H);
      this.withCtx(ctx, () => {
        this.ctx.fillStyle = color;
        const steps = 10;
        for (let i = 0; i < count; i++) {
          const x = i * span;
          // second pass uses a different seed so the two layers don't line up
          const h = baseH + hash2(i + pass * 13, 71) * 30 + (pass === 0 ? 12 : 0);
          const w = span * (pass === 0 ? 1.15 : 0.92);
          const baseY = 250;
          for (let st = 0; st < steps; st++) {
            const t0 = st / steps;
            const t1 = (st + 1) / steps;
            const tm = (t0 + t1) / 2;
            const rowW = Math.max(2, Math.round(w * Math.sqrt(Math.max(0, 1 - tm * tm)) * 0.5) * 2);
            const yTop = Math.round(baseY - h * t1);
            const yBot = Math.round(baseY - h * t0);
            this.ctx.fillRect(Math.round(x + w / 2 - rowW / 2), yTop, rowW, yBot - yTop + 1);
          }
        }
      });
      layers.hills.push({ cv, span: stripW });
    });

    this.bg = layers;
    return layers;
  }

  private drawBackground(s: RenderState, theme: Theme, shakeY: number): void {
    const ctx = this.ctx;
    const bg = this.ensureBackground(theme);
    const cam = s.camX;

    // baked sky (sun + glow + haze)
    ctx.drawImage(bg.sky, 0, Math.round(shakeY * 0.3));

    // twinkling stars
    if (theme.stars) {
      const span = VIEW_W * 1.6;
      for (let i = 0; i < 70; i++) {
        const sx = hash2(i, 11) * span - ((cam * 0.06) % span);
        const px = sx < 0 ? sx + span : sx;
        if (px > VIEW_W) continue;
        const sy = Math.floor(hash2(i, 23) * 150);
        const tw = hash2(i, Math.floor(s.time * 2.5) % 4);
        if (tw < 0.25) continue;
        ctx.fillStyle = tw > 0.8 ? "#ffffff" : "#b9c8ff";
        ctx.globalAlpha = 0.5 + tw * 0.5;
        ctx.fillRect(Math.floor(px), sy, 1 + (tw > 0.9 ? 1 : 0), 1);
      }
      ctx.globalAlpha = 1;
    }

    // drifting cloud strip
    {
      const span = bg.cloudSpan;
      let ox = -(((cam * 0.16 + s.time * 3) % span) + span) % span;
      for (let pass = 0; pass < 2; pass++) {
        ctx.drawImage(bg.clouds, Math.round(ox + pass * span), 0);
      }
    }

    // parallax ridges + hills
    const blitStrip = (cv: HTMLCanvasElement, span: number, offset: number): void => {
      let ox = -(((offset % span) + span) % span);
      for (let pass = 0; pass < 2; pass++) {
        ctx.drawImage(cv, Math.round(ox + pass * span), 0);
      }
    };
    blitStrip(bg.ridges[0].cv, bg.ridges[0].span, cam * 0.24);
    blitStrip(bg.ridges[1].cv, bg.ridges[1].span, cam * 0.36 + 60);
    blitStrip(bg.hills[0].cv, bg.hills[0].span, cam * 0.47);
    blitStrip(bg.hills[1].cv, bg.hills[1].span, cam * 0.55 + 46);
  }

  private circle(cx: number, cy: number, r: number): void {
    const ctx = this.ctx;
    for (let dy = -r; dy <= r; dy++) {
      const half = Math.round(Math.sqrt(Math.max(0, r * r - dy * dy)));
      ctx.fillRect(Math.round(cx) - half, Math.round(cy) + dy, half * 2 + 1, 1);
    }
  }

  private drawCloud(x: number, y: number, scale: number, theme: Theme, color: string): void {
    const ctx = this.ctx;
    const u = 4 * scale;
    ctx.fillStyle = color;
    ctx.globalAlpha = 0.92;
    ctx.fillRect(x, y + u, u * 10, u * 2);
    ctx.fillRect(x + u * 2, y, u * 5, u * 2);
    ctx.fillRect(x + u, y + u * 0.5, u * 8, u * 2);
    ctx.globalAlpha = 0.75;
    ctx.fillStyle = theme.cloud2;
    ctx.fillRect(x + u * 2, y + u * 2, u * 7, u);
    ctx.globalAlpha = 1;
  }

  // ------------------------------------------------------------ tiles
  /** The tile grid never changes during a stage, so it is baked once per stage. */
  private drawLevel(level: LevelData, theme: Theme, camI: number): void {
    if (!this.levelBake || this.levelBake.level !== level || this.levelBake.theme !== theme.name) {
      const { cv, ctx } = makeCanvas(level.width, 17 * TILE);
      this.withCtx(ctx, () => this.drawTiles(level, theme, 0, level.cols - 1, 0));
      const grime = this.tileMaps?.level === level ? this.tileMaps.maps.grime : null;
      if (grime) ctx.drawImage(grime, 0, 0);
      this.levelBake = { level, theme: theme.name, cv };
    }
    const sx = Math.max(0, Math.min(level.width - VIEW_W, camI));
    const w = Math.min(VIEW_W, level.width);
    this.ctx.drawImage(this.levelBake.cv, sx, 0, w, 17 * TILE, sx, 0, w, 17 * TILE);
  }

  private drawTiles(level: LevelData, theme: Theme, c0: number, c1: number, time: number): void {
    const ctx = this.ctx;
    for (let col = c0; col <= c1; col++) {
      const px = col * TILE;
      for (let row = 0; row < 17; row++) {
        const t = tileAt(level, col, row);
        if (t === 0) continue;
        const py = row * TILE;
        if (t === T_GROUND) {
          const above = tileAt(level, col, row - 1);
          const top = !isSolid(above);
          ctx.fillStyle = theme.tileBody;
          ctx.fillRect(px, py, TILE, TILE);
          ctx.fillStyle = theme.tileBodyDark;
          ctx.fillRect(px, py + TILE - 5, TILE, 5);
          // speckles
          if (hash2(col, row) > 0.4) {
            ctx.fillStyle = theme.tileSpeck;
            const sx = Math.floor(hash2(col, row + 3) * 12);
            const sy = 8 + Math.floor(hash2(col + 5, row) * 4);
            ctx.fillRect(px + sx, py + sy, 2, 2);
          }
          if (hash2(col + 17, row + 9) > 0.62) {
            ctx.fillStyle = theme.tileSpeck;
            ctx.fillRect(px + 10, py + 6, 3, 2);
          }
          if (top) {
            ctx.fillStyle = theme.tileTop;
            ctx.fillRect(px, py, TILE, 5);
            ctx.fillStyle = theme.tileTopHi;
            ctx.fillRect(px, py, TILE, 2);
            // uneven grass lip
            const lip = hash2(col, 99);
            if (lip > 0.5) ctx.fillRect(px + Math.floor(lip * 10), py + 5, 3, 1);
          } else {
            ctx.fillStyle = "rgba(0,0,0,0.16)";
            ctx.fillRect(px, py, TILE, 2);
          }
        } else if (t === T_PLAT) {
          ctx.fillStyle = theme.platDark;
          ctx.fillRect(px, py + 5, TILE, 3);
          ctx.fillStyle = theme.plat;
          ctx.fillRect(px, py, TILE, 5);
          ctx.fillStyle = theme.platHi;
          ctx.fillRect(px, py, TILE, 2);
          ctx.fillStyle = theme.platDark;
          ctx.fillRect(px + 3, py + 2, 2, 2);
          ctx.fillRect(px + 11, py + 2, 2, 2);
          const leftOpen = tileAt(level, col - 1, row) !== T_PLAT;
          const rightOpen = tileAt(level, col + 1, row) !== T_PLAT;
          if (leftOpen) ctx.fillRect(px, py - 1, 2, 3);
          if (rightOpen) ctx.fillRect(px + TILE - 2, py - 1, 2, 3);
        } else if (t === T_SPIKE) {
          ctx.fillStyle = "#2a2f3e";
          ctx.fillRect(px, py + TILE - 4, TILE, 4);
          for (let i = 0; i < 4; i++) {
            const sx = px + i * 4;
            const h = 8 + ((i + col) % 2) * 4;
            ctx.fillStyle = "#c8d0e2";
            ctx.fillRect(sx + 1, py + TILE - 4 - h, 2, h);
            ctx.fillStyle = "#6e7688";
            ctx.fillRect(sx + 2, py + TILE - 4 - h + 2, 2, h - 2);
            ctx.fillStyle = "#ffffff";
            ctx.fillRect(sx + 1, py + TILE - 4 - h, 1, 3);
          }
        } else if (t === T_METAL) {
          ctx.fillStyle = METAL.base;
          ctx.fillRect(px, py, TILE, TILE);
          ctx.fillStyle = METAL.hi;
          ctx.fillRect(px, py, TILE, 2);
          ctx.fillRect(px, py, 2, TILE);
          ctx.fillStyle = METAL.dark;
          ctx.fillRect(px, py + TILE - 3, TILE, 3);
          ctx.fillRect(px + TILE - 3, py, 3, TILE);
          // rivets + panel
          ctx.fillStyle = METAL.dark;
          ctx.fillRect(px + 4, py + 4, 8, 8);
          ctx.fillStyle = METAL.hi;
          ctx.fillRect(px + 5, py + 5, 6, 1);
          ctx.fillRect(px + 5, py + 5, 1, 6);
          ctx.fillStyle = theme.accent;
          ctx.fillRect(px + 6, py + 10, 4, 2);
        } else if (t === T_BRICK || t === T_BLOCK) {
          const pal = t === T_BRICK ? BRICK : METAL;
          ctx.fillStyle = pal.base;
          ctx.fillRect(px, py, TILE, TILE);
          ctx.fillStyle = pal.hi;
          ctx.fillRect(px, py, TILE, 2);
          ctx.fillRect(px, py, 2, TILE);
          ctx.fillStyle = pal.dark;
          ctx.fillRect(px, py + TILE - 2, TILE, 2);
          ctx.fillRect(px + TILE - 2, py, 2, TILE);
          // brick seams
          ctx.fillStyle = pal.dark;
          ctx.fillRect(px + 2, py + 7, 12, 1);
          ctx.fillRect(px + 2, py + 12, 12, 1);
          ctx.fillRect(px + (row % 2 === 0 ? 7 : 4), py + 2, 1, 5);
          ctx.fillRect(px + (row % 2 === 0 ? 4 : 9), py + 8, 1, 4);
        }
      }
      void time;
    }
  }

  // ------------------------------------------------------------ world objects
  private drawCheckpoints(s: RenderState, level: LevelData): void {
    const ctx = this.ctx;
    for (const cp of level.checkpoints) {
      const x = Math.round(cp.x);
      const baseY = Math.round(cp.y);
      const active = s.player ? s.player.hasCp && Math.abs(s.player.spawnX - cp.x) < 4 : false;
      ctx.fillStyle = "#20242f";
      ctx.fillRect(x - 1, baseY - 42, 2, 42);
      ctx.fillStyle = "#3a4052";
      ctx.fillRect(x - 3, baseY - 2, 6, 2);
      const wave = Math.round(Math.sin(s.time * 4 + x) * 1.5);
      ctx.fillStyle = active ? "#7cff9b" : "#8a93a8";
      ctx.fillRect(x + 1, baseY - 42, 12, 9);
      ctx.fillRect(x + 1 + (wave < 0 ? -1 : 0), baseY - 40 + (wave > 0 ? 1 : 0), 10, 3);
      ctx.fillStyle = active ? "#ffffff" : "#c8d0e2";
      ctx.fillRect(x + 3, baseY - 39, 4, 3);
      ctx.fillStyle = active ? "#7cff9b" : "#8a93a8";
      ctx.fillRect(x + 1, baseY - 34, 9, 2);
    }
  }

  private drawPortal(p: { x: number; y: number; w: number; h: number; active: boolean; t: number }, time: number): void {
    const ctx = this.ctx;
    const cx = Math.round(p.x + p.w / 2);
    const cy = Math.round(p.y + p.h / 2);
    const rx = 11;
    const ry = 15;
    if (!p.active) {
      ctx.globalAlpha = 0.35;
      ctx.fillStyle = "#8a93a8";
      ctx.fillRect(cx - 9, cy - 14, 18, 28);
      ctx.fillStyle = "#2a2f3e";
      ctx.fillRect(cx - 5, cy - 10, 10, 20);
      ctx.globalAlpha = 1;
      return;
    }
    // glow
    const pulse = 0.6 + Math.sin(time * 6) * 0.25;
    ctx.globalAlpha = 0.25 * pulse;
    ctx.fillStyle = "#4de2ff";
    this.circle(cx, cy, 20);
    ctx.globalAlpha = 1;
    // rings
    for (let i = 0; i < 14; i++) {
      const a = time * 2.4 + (i / 14) * Math.PI * 2;
      const px = Math.round(cx + Math.cos(a) * rx * (0.7 + 0.3 * Math.sin(time * 3 + i)));
      const py = Math.round(cy + Math.sin(a) * ry);
      ctx.fillStyle = i % 2 === 0 ? "#4de2ff" : "#b6f4ff";
      ctx.fillRect(px, py, 2, 2);
    }
    ctx.fillStyle = "#123a4a";
    this.ellipse(cx, cy, 9, 13);
    ctx.fillStyle = "#1d6a80";
    this.ellipse(cx, cy, 7, 11);
    for (let i = 0; i < 5; i++) {
      const t = ((time * 0.8 + i / 5) % 1);
      const rr = 2 + t * 5;
      ctx.globalAlpha = 1 - t;
      ctx.fillStyle = "#e8fdff";
      this.ellipse(cx, cy, rr, rr * 1.5);
    }
    ctx.globalAlpha = 1;
  }

  private ellipse(cx: number, cy: number, rx: number, ry: number): void {
    const ctx = this.ctx;
    for (let dy = -ry; dy <= ry; dy++) {
      const half = Math.round(rx * Math.sqrt(Math.max(0, 1 - (dy * dy) / (ry * ry))));
      if (half <= 0) continue;
      ctx.fillRect(Math.round(cx) - half, Math.round(cy) + dy, half * 2, 1);
    }
  }

  private drawPickup(p: Pickup, time: number): void {
    const ctx = this.ctx;
    const info = PICKUP_INFO[p.kind];
    const bob = Math.round(Math.sin(time * 4 + p.x * 0.05) * 2);
    const x = Math.round(p.x);
    const y = Math.round(p.y) + bob;
    ctx.globalAlpha = 0.35;
    ctx.fillStyle = info.color;
    this.circle(x + p.w / 2, y + p.h / 2, 9);
    ctx.globalAlpha = 1;
    // frame
    ctx.fillStyle = "#0e0b16";
    ctx.fillRect(x - 1, y - 1, 14, 14);
    ctx.fillStyle = info.color;
    ctx.fillRect(x, y, 12, 12);
    ctx.fillStyle = "#0e0b16";
    ctx.fillRect(x + 1, y + 1, 10, 10);
    ctx.fillStyle = info.color;
    ctx.fillRect(x + 2, y + 2, 8, 8);
    // icon
    const icon = ICONS[info.icon] ?? ICONS.plus;
    ctx.fillStyle = "#0e0b16";
    for (let ry = 0; ry < icon.length; ry++) {
      for (let rx = 0; rx < icon[ry].length; rx++) {
        if (icon[ry][rx] === "#") ctx.fillRect(x + 3 + rx, y + 3 + ry, 1, 1);
      }
    }
  }

  /** Soft blob on whatever surface is below, so jumps and drop-ins read clearly. */
  private drawShadow(b: { x: number; y: number; w: number; h: number; dead: boolean }, level: LevelData | null): void {
    if (!level || b.dead) return;
    const col = Math.floor((b.x + b.w / 2) / TILE);
    for (let row = Math.max(0, Math.floor((b.y + b.h - 1) / TILE)); row < 17; row++) {
      const t = tileAt(level, col, row);
      if (!isSolid(t) && t !== T_PLAT) continue;
      const height = row * TILE - (b.y + b.h);
      if (height < -2) continue;
      const w = Math.round(Math.max(4, b.w - height / 10));
      this.ctx.globalAlpha = Math.max(0.12, 0.4 - height / 400);
      this.ctx.fillStyle = "#06040e";
      this.ctx.fillRect(Math.round(b.x + (b.w - w) / 2), row * TILE, w, 2);
      this.ctx.globalAlpha = 1;
      return;
    }
  }

  /** Knocked-off power-ups tumble away, flickering faster as they vanish. */
  private drawLost(s: RenderState): void {
    for (const l of s.lost) {
      if (Math.floor(l.life * (l.life < 0.5 ? 30 : 16)) % 2 === 0) continue;
      this.drawPickup({ x: l.x, y: l.y, w: 12, h: 12, vx: 0, vy: 0, kind: l.kind, t: 0, onGround: false, life: 1 }, s.time);
    }
  }

  private drawEnemy(e: Enemy, time: number): void {
    if (e.dead) return;
    const ctx = this.ctx;
    const names = SPAWN_SPRITES[e.kind] ?? [];
    if (!names.length) return;
    // cull off-screen
    // (camera transform means culling by world x isn't available here, so we draw everything; counts are small)
    let name = names[e.anim % names.length];
    if ((e.kind === "grunt" || e.kind === "runner") && e.onGround) {
      name = `${e.kind}${"ACBD"[Math.floor(e.t * (e.kind === "runner" ? 14 : 9)) % 4]}`;
    } else if (e.kind === "gunner" && Math.abs(e.vx) > 1) name = Math.floor(e.t * 6) % 2 ? "gunnerStep" : "gunner";
    else if (e.kind === "hopper" && !e.onGround) name = "hopperJump";
    const spr = e.hitFlash > 0 ? getSpriteFlash(name) : getSprite(name);
    const flip = e.dir < 0;
    const x = Math.round(e.x + (e.w - spr.width) / 2);
    const y = Math.round(e.y + e.h - spr.height);
    if (e.kind === "boss") {
      const jitter = e.state === "dying" ? Math.round((Math.random() - 0.5) * 3) : 0;
      if (e.state === "dying") {
        ctx.globalAlpha = 0.5 + 0.5 * Math.sin(time * 40);
      }
      this.blit(spr, x + jitter, y, false, name);
      ctx.globalAlpha = 1;
      // glowing core
      if (e.state !== "dying") {
        const pulse = 3 + Math.round(Math.sin(time * 8) * 1.5);
        ctx.globalAlpha = 0.5;
        ctx.fillStyle = e.phase === 3 ? "#ff4747" : e.phase === 2 ? "#ff9a3c" : "#ffe45c";
        this.circle(x + 24, y + 30, pulse + 4);
        ctx.globalAlpha = 1;
      }
      // thruster flame
      ctx.fillStyle = "#4de2ff";
      const fl = 3 + Math.round(Math.sin(time * 30) * 2);
      ctx.globalAlpha = 0.8;
      ctx.fillRect(x + 15, y + 44, 5, fl);
      ctx.fillRect(x + 28, y + 44, 5, fl);
      ctx.fillRect(x + 22, y + 44, 4, fl - 1);
      ctx.globalAlpha = 1;
      return;
    }
    this.blit(spr, x, y, flip, name);
    // HP pips for tougher enemies
    if (e.maxHp > 1 && e.hp < e.maxHp && e.kind !== "pod") {
      const bw = Math.min(20, e.w + 4);
      const bx = Math.round(e.x + e.w / 2 - bw / 2);
      const by = Math.round(e.y - 6);
      ctx.fillStyle = "#0e0b16";
      ctx.fillRect(bx - 1, by - 1, bw + 2, 4);
      ctx.fillStyle = "#ff4d6a";
      ctx.fillRect(bx, by, Math.max(0, Math.round((bw * e.hp) / e.maxHp)), 2);
    }
    if (e.kind === "pod") {
      const bob = Math.round(Math.sin(time * 5 + e.x * 0.05) * 2);
      ctx.globalAlpha = 0.35;
      ctx.fillStyle = "#ffe45c";
      this.circle(x + 8, y + 6 + bob, 9);
      ctx.globalAlpha = 1;
    }
  }

  private blit(spr: HTMLCanvasElement, x: number, y: number, flip: boolean, normalName?: string, squash = 0): void {
    const ctx = this.ctx;
    const h = spr.height - squash;
    const top = y + squash;
    if (flip) {
      ctx.save();
      ctx.translate(x + spr.width, top);
      ctx.scale(-1, 1);
      ctx.drawImage(spr, 0, 0, spr.width, h);
      ctx.restore();
    } else {
      ctx.drawImage(spr, x, top, spr.width, h);
    }
    // flipped normals are baked separately, so they are never mirrored here
    if (normalName) this.normalCtx?.drawImage(spriteNormal(normalName, flip), x, top, spr.width, h);
  }

  private drawBullet(b: Bullet): void {
    const ctx = this.ctx;
    const cx = b.x + b.w / 2;
    const cy = b.y + b.h / 2;
    if (b.kind === "laser") {
      const dir = b.vx < 0 ? -1 : 1;
      ctx.fillStyle = b.color;
      ctx.fillRect(Math.round(cx - 10), Math.round(cy - 2), 20, 4);
      ctx.fillStyle = b.core;
      ctx.fillRect(Math.round(cx - 11), Math.round(cy - 1), 22, 2);
      ctx.globalAlpha = 0.4;
      ctx.fillStyle = b.color;
      ctx.fillRect(Math.round(cx - 14 * dir - 4), Math.round(cy - 1), 10, 2);
      ctx.globalAlpha = 1;
      return;
    }
    if (b.kind === "pulse" || b.kind === "spread") {
      ctx.fillStyle = b.color;
      const len = b.kind === "spread" ? 5 : 8;
      ctx.fillRect(Math.round(cx - len / 2), Math.round(cy - 2), len, 4);
      ctx.fillStyle = b.core;
      ctx.fillRect(Math.round(cx - len / 2 + 1), Math.round(cy - 1), len - 2, 2);
      ctx.globalAlpha = 0.35;
      ctx.fillStyle = b.color;
      ctx.fillRect(Math.round(cx - (b.vx > 0 ? len + 3 : 1)), Math.round(cy - 1), len + 4, 2);
      ctx.globalAlpha = 1;
      return;
    }
    if (b.kind === "orb") {
      ctx.globalAlpha = 0.35;
      ctx.fillStyle = "#ff9a3c";
      this.circle(cx, cy, 8);
      ctx.globalAlpha = 1;
      ctx.fillStyle = "#ff6b3a";
      this.circle(cx, cy, 5);
      ctx.fillStyle = "#ffe45c";
      this.circle(cx, cy, 2);
      return;
    }
    // enemy bullets
    const r = b.kind === "boss" ? 4 : 3;
    ctx.globalAlpha = 0.3;
    ctx.fillStyle = b.color;
    this.circle(cx, cy, r + 2);
    ctx.globalAlpha = 1;
    ctx.fillStyle = b.color;
    this.circle(cx, cy, r);
    ctx.fillStyle = b.core;
    this.circle(cx, cy, Math.max(1, r - 2));
  }

  private drawPlayer(s: RenderState): void {
    const p = s.player;
    if (!p) return;
    const ctx = this.ctx;
    if (p.dead) {
      // death hop: spin in 90 degree steps
      const spr = getSprite("heroJump");
      const step = Math.floor(p.deadT * 10) % 4;
      ctx.save();
      ctx.translate(Math.round(p.x + p.w / 2), Math.round(p.y + p.h / 2));
      ctx.rotate((step * Math.PI) / 2);
      ctx.drawImage(spr, -spr.width / 2, -spr.height / 2);
      ctx.restore();
      return;
    }
    if (p.invuln > 0 && !p.shield && Math.floor(p.invuln * 30) % 2 === 0) return;
    let name = Math.floor(s.time * 1.8) % 2 ? "heroBreathe" : "heroIdle";
    if (!p.onGround) name = "heroJump";
    else if (Math.abs(p.vx) > 8) name = `heroRun${"ABCD"[Math.floor(p.animT * 13) % 4]}`;
    if (p.onGround && this.heroAir) this.landT = s.time;
    this.heroAir = !p.onGround;
    const squash = p.onGround && s.time - this.landT < 0.09 ? 2 : 0;
    const spr = getSprite(name);
    // speed afterimages while rapid fire is held
    if (p.rapid && Math.abs(p.vx) > 8) {
      for (let i = 2; i >= 1; i--) {
        ctx.globalAlpha = 0.3 / i;
        this.blit(spr, Math.round(p.x - p.facing * i * 6), Math.round(p.y), p.facing < 0);
      }
      ctx.globalAlpha = 1;
    }
    this.blit(spr, Math.round(p.x), Math.round(p.y), p.facing < 0, name, squash);

    // muzzle flash
    if (p.muzzle > 0) {
      const dir = p.facing;
      const mx = Math.round(dir > 0 ? p.x + p.w + 1 : p.x - 5);
      const my = Math.round(p.y + 8);
      const info = p.weapon === "laser" ? "#4de2ff" : p.weapon === "spread" ? "#ff9a3c" : "#ffe45c";
      ctx.fillStyle = info;
      ctx.globalAlpha = Math.min(1, p.muzzle * 25);
      ctx.fillRect(mx, my - 1, 4, 3);
      ctx.fillRect(mx + (dir > 0 ? 3 : -2), my, 2, 1);
      ctx.globalAlpha = 1;
    }

    // shield bubble
    if (p.shield) {
      const cy = Math.round(p.y + p.h / 2);
      const cx = Math.round(p.x + p.w / 2);
      ctx.globalAlpha = 0.5;
      ctx.fillStyle = "#7cff9b";
      for (let i = 0; i < 16; i++) {
        const a = (i / 16) * Math.PI * 2 + s.time * 1.6;
        ctx.fillRect(Math.round(cx + Math.cos(a) * 13), Math.round(cy + Math.sin(a) * 15), 2, 2);
      }
      ctx.globalAlpha = 1;
    }

    // invulnerability sparkles
    if (p.invuln > 0 && !p.shield) {
      const cy = Math.round(p.y + p.h / 2);
      const cx = Math.round(p.x + p.w / 2);
      ctx.fillStyle = "#ffffff";
      for (let i = 0; i < 4; i++) {
        const a = s.time * 9 + (i / 4) * Math.PI * 2;
        ctx.fillRect(Math.round(cx + Math.cos(a) * 12), Math.round(cy + Math.sin(a) * 13), 1, 1);
      }
    }
  }

  private drawParticles(s: RenderState): void {
    const ctx = this.ctx;
    for (const p of s.particles) {
      const k = Math.max(0, Math.min(1, p.life / p.max));
      const x = Math.round(p.x);
      const y = Math.round(p.y);
      const size = Math.max(1, Math.round(p.size * (p.shape === "ring" ? 1 + (1 - k) * 2 : k + 0.35)));
      ctx.globalAlpha = p.shape === "ring" ? k * 0.8 : Math.min(1, k * 1.6);
      ctx.fillStyle = p.color;
      if (p.shape === "ring") {
        ctx.fillRect(x - size, y - size, size * 2, 1);
        ctx.fillRect(x - size, y + size, size * 2, 1);
        ctx.fillRect(x - size, y - size, 1, size * 2);
        ctx.fillRect(x + size, y - size, 1, size * 2);
      } else if (p.shape === "plus") {
        ctx.fillRect(x - size, y, size * 2 + 1, 1);
        ctx.fillRect(x, y - size, 1, size * 2 + 1);
      } else {
        ctx.fillRect(x, y, size, size);
      }
    }
    ctx.globalAlpha = 1;
  }

  private drawFloaters(s: RenderState): void {
    const ctx = this.ctx;
    ctx.textAlign = "center";
    ctx.textBaseline = "middle";
    for (const f of s.floaters) {
      const k = Math.max(0, Math.min(1, f.life / 0.9));
      const size = f.text.length > 7 ? 7 : 8;
      ctx.font = `${size}px "Press Start 2P", monospace`;
      ctx.globalAlpha = Math.min(1, k * 2);
      const x = Math.round(f.x);
      const y = Math.round(f.y - (1 - k) * 14);
      ctx.fillStyle = "#0e0b16";
      ctx.fillText(f.text, x + 1, y + 1);
      ctx.fillText(f.text, x - 1, y + 1);
      ctx.fillText(f.text, x + 1, y - 1);
      ctx.fillText(f.text, x - 1, y - 1);
      ctx.fillStyle = f.color;
      ctx.fillText(f.text, x, y);
    }
    ctx.globalAlpha = 1;
    ctx.textAlign = "left";
    ctx.textBaseline = "alphabetic";
  }

  private drawStageIntro(s: RenderState): void {
    const ctx = this.ctx;
    const t = s.introT;
    const a = Math.min(1, Math.min(t * 4, (2.1 - t) * 3));
    if (a <= 0) return;
    const theme = THEMES[((s.theme % THEMES.length) + THEMES.length) % THEMES.length];
    const y = 92;
    ctx.globalAlpha = Math.min(0.7, a);
    ctx.fillStyle = "#08060f";
    ctx.fillRect(0, y, VIEW_W, 54);
    ctx.globalAlpha = a;
    ctx.fillStyle = "#4de2ff";
    ctx.fillRect(0, y, VIEW_W, 1);
    ctx.fillRect(0, y + 53, VIEW_W, 1);
    ctx.textAlign = "center";
    ctx.textBaseline = "middle";
    ctx.font = '16px "Press Start 2P", monospace';
    const title = `STAGE ${String(s.stage).padStart(2, "0")}`;
    ctx.fillStyle = "#0e0b16";
    ctx.fillText(title, VIEW_W / 2 + 2, y + 24);
    ctx.fillStyle = "#ffe45c";
    ctx.fillText(title, VIEW_W / 2, y + 22);
    ctx.font = '8px "Press Start 2P", monospace';
    ctx.fillStyle = "#b6f4ff";
    ctx.fillText(theme.name, VIEW_W / 2, y + 42);
    ctx.globalAlpha = 1;
    ctx.textAlign = "left";
    ctx.textBaseline = "alphabetic";
  }

  private drawWarning(t: number, time: number): void {
    const ctx = this.ctx;
    const blink = Math.floor(time * 8) % 2 === 0;
    const bandH = 46;
    const y = 96;
    ctx.globalAlpha = 0.72;
    ctx.fillStyle = "#0e0b16";
    ctx.fillRect(0, y, VIEW_W, bandH);
    ctx.globalAlpha = 1;
    ctx.fillStyle = blink ? "#ff2e4d" : "#7a0f22";
    ctx.fillRect(0, y, VIEW_W, 2);
    ctx.fillRect(0, y + bandH - 2, VIEW_W, 2);
    // hazard stripes
    ctx.globalAlpha = 0.5;
    for (let i = 0; i < 40; i++) {
      const sx = ((i * 24 + Math.floor(time * 40)) % (VIEW_W + 24)) - 24;
      ctx.fillStyle = blink ? "#ffd166" : "#7a5a12";
      ctx.fillRect(sx, y + 4, 10, 4);
      ctx.fillRect(sx + 12, y + bandH - 8, 10, 4);
    }
    ctx.globalAlpha = 1;
    ctx.textAlign = "center";
    ctx.textBaseline = "middle";
    ctx.font = '16px "Press Start 2P", monospace';
    ctx.fillStyle = "#0e0b16";
    ctx.fillText("WARNING", VIEW_W / 2 + 2, y + bandH / 2 + 2);
    ctx.fillStyle = blink ? "#ffe45c" : "#ff5d6c";
    ctx.fillText("WARNING", VIEW_W / 2, y + bandH / 2);
    ctx.font = '8px "Press Start 2P", monospace';
    ctx.fillStyle = "#ffffff";
    ctx.fillText("BOSS APPROACHING", VIEW_W / 2, y + bandH + 14);
    ctx.textAlign = "left";
    ctx.textBaseline = "alphabetic";
    void t;
  }

  private drawStageBanner(t: number): void {
    const ctx = this.ctx;
    const k = Math.min(1, t * 2);
    ctx.globalAlpha = 0.55 * k;
    ctx.fillStyle = "#0e0b16";
    ctx.fillRect(0, 108, VIEW_W, 44);
    ctx.globalAlpha = 1;
    ctx.textAlign = "center";
    ctx.textBaseline = "middle";
    ctx.font = '16px "Press Start 2P", monospace';
    const txt = t > 1.1 ? "STAGE CLEAR!" : "PORTAL ENTERED";
    ctx.fillStyle = "#0e0b16";
    ctx.fillText(txt, VIEW_W / 2 + 2, 132);
    ctx.fillStyle = t > 1.1 ? (Math.floor(t * 8) % 2 === 0 ? "#ffe45c" : "#ffffff") : "#4de2ff";
    ctx.fillText(txt, VIEW_W / 2, 130);
    ctx.textAlign = "left";
    ctx.textBaseline = "alphabetic";
  }
}

export function bossSpriteSize(): { w: number; h: number } {
  return { w: BOSS_INFO.w, h: BOSS_INFO.h };
}
