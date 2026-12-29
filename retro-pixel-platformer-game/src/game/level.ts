// Procedural level construction. Stages are stitched together from hand-authored
// chunks (so every screen is readable and fair) and the pool of chunks, enemy
// counts and hazards grow as the stage number climbs.

import { GROUND_ROW, PLAT_ROWS, ROWS, TILE, type EnemyKind } from "./constants";

export const T_EMPTY = 0;
export const T_GROUND = 1;
export const T_BLOCK = 2;
export const T_BRICK = 3;
export const T_METAL = 4;
export const T_PLAT = 5;
export const T_SPIKE = 6;

export interface EnemySpawn {
  kind: EnemyKind;
  x: number;
  y: number;
  row: number;
}

export interface LevelData {
  stage: number;
  theme: number;
  cols: number;
  width: number;
  grid: Uint8Array;
  spawn: { x: number; y: number };
  enemies: EnemySpawn[];
  checkpoints: { x: number; y: number }[];
  portal: { x: number; y: number; w: number; h: number };
  arenaX: number;
  hasBoss: boolean;
}

interface ChunkDef {
  id: string;
  w: number;
  ground: string;
  plats?: [tier: number, col: number, len: number][];
  blocks?: [col: number, row: number, len: number, h: number, kind: "x" | "B" | "M"][];
  ents?: [EnemyKind, col: number, row: number][];
  cp?: [col: number, row: number];
  minStage?: number;
  weight?: number;
}

const CHUNKS: ChunkDef[] = [
  { id: "start", w: 10, ground: "##########", weight: 0 },
  { id: "flat", w: 10, ground: "##########", ents: [["grunt", 5, 15]], weight: 1.1 },
  {
    id: "bumps",
    w: 10,
    ground: "##########",
    blocks: [[4, 13, 2, 2, "x"]],
    ents: [
      ["grunt", 1, 15],
      ["grunt", 8, 15],
    ],
    weight: 1,
  },
  {
    id: "platformIntro",
    w: 12,
    ground: "############",
    plats: [
      [0, 2, 3],
      [1, 7, 3],
    ],
    ents: [["grunt", 3, 10]],
    weight: 1,
  },
  {
    id: "gapSmall",
    w: 12,
    ground: "#####..#####",
    ents: [["grunt", 9, 15]],
    weight: 1,
  },
  {
    id: "gapWide",
    w: 12,
    ground: "####...#####",
    plats: [[1, 5, 2]],
    ents: [["grunt", 10, 15]],
    minStage: 2,
    weight: 0.9,
  },
  {
    id: "stairs",
    w: 12,
    ground: "############",
    plats: [
      [0, 1, 3],
      [1, 5, 3],
      [2, 9, 3],
    ],
    weight: 0.9,
  },
  {
    id: "turret",
    w: 12,
    ground: "############",
    blocks: [[2, 13, 2, 2, "x"]],
    ents: [["sentry", 7, 15]],
    minStage: 2,
    weight: 1,
  },
  {
    id: "gauntlet",
    w: 14,
    ground: "###..###..####",
    plats: [[0, 6, 2]],
    ents: [
      ["runner", 4, 15],
      ["grunt", 10, 15],
    ],
    minStage: 2,
    weight: 0.9,
  },
  { id: "spikes", w: 10, ground: "###^##^###", weight: 0.7 },
  {
    id: "pods",
    w: 10,
    ground: "##########",
    ents: [
      ["pod", 4, 12],
      ["grunt", 8, 15],
    ],
    weight: 1,
  },
  {
    id: "drones",
    w: 12,
    ground: "############",
    plats: [[0, 3, 4]],
    ents: [
      ["drone", 5, 8],
      ["drone", 9, 7],
    ],
    minStage: 2,
    weight: 1,
  },
  {
    id: "hoppers",
    w: 12,
    ground: "############",
    plats: [[1, 5, 3]],
    ents: [
      ["hopper", 2, 15],
      ["hopper", 9, 15],
    ],
    minStage: 2,
    weight: 0.9,
  },
  {
    id: "skyRoad",
    w: 12,
    ground: "####..######",
    plats: [[0, 5, 3]],
    ents: [
      ["drone", 8, 6],
      ["gunner", 9, 15],
    ],
    minStage: 3,
    weight: 0.9,
  },
  {
    id: "dense",
    w: 12,
    ground: "#####..#####",
    blocks: [[7, 13, 2, 2, "x"]],
    ents: [
      ["gunner", 3, 15],
      ["gunner", 8, 15],
    ],
    minStage: 3,
    weight: 1,
  },
  {
    id: "bridge",
    w: 12,
    ground: "###......###",
    plats: [[0, 4, 5]],
    minStage: 3,
    weight: 0.85,
  },
  {
    id: "checkpoint",
    w: 8,
    ground: "########",
    cp: [4, 15],
    weight: 0,
  },
  { id: "finish", w: 10, ground: "##########", weight: 0 },
  {
    id: "arena",
    w: 30,
    ground: "##############################",
    plats: [
      [0, 3, 4],
      [0, 22, 4],
      [1, 9, 3],
      [1, 17, 3],
    ],
    weight: 0,
  },
];

const CHUNK_MAP = new Map(CHUNKS.map((c) => [c.id, c]));

export function themeForStage(stage: number): number {
  return (Math.max(1, stage) - 1) % 5;
}

export function hasBoss(stage: number): boolean {
  return stage % 3 === 0;
}

function mulberry32(seed: number): () => number {
  let a = seed >>> 0;
  return () => {
    a = (a + 0x6d2b79f5) >>> 0;
    let t = a;
    t = Math.imul(t ^ (t >>> 15), t | 1);
    t ^= t + Math.imul(t ^ (t >>> 7), t | 61);
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
  };
}

export function generateLevel(stage: number, seed = Date.now()): LevelData {
  const rng = mulberry32(seed + stage * 7919);
  const bossStage = hasBoss(stage);
  const baseTarget = Math.min(420, 310 + (stage - 1) * 20);
  const targetCols = baseTarget - (bossStage ? 36 : 0);

  const plan: ChunkDef[] = [];
  let used = 0;
  const push = (c: ChunkDef) => {
    plan.push(c);
    used += c.w;
  };
  if (bossStage) plan.push(CHUNK_MAP.get("start")!);
  else plan.push(CHUNK_MAP.get("start")!);
  used = CHUNK_MAP.get("start")!.w;
  push(CHUNK_MAP.get("flat")!);

  const pool = CHUNKS.filter((c) => c.id !== "start" && c.id !== "flat" && c.id !== "checkpoint" && c.id !== "finish" && c.id !== "arena" && (c.minStage ?? 1) <= stage);
  const gapChunks = new Set(["gapSmall", "gapWide", "gauntlet", "bridge", "skyRoad"]);

  let nextCpAt = 42;
  let sincePods = 0;
  let lastId = "flat";
  let lastWasGap = false;
  let guard = 0;

  while (used < targetCols && guard++ < 200) {
    if (used >= nextCpAt && used < targetCols - 16) {
      push(CHUNK_MAP.get("checkpoint")!);
      nextCpAt = used + 46;
      lastId = "checkpoint";
      lastWasGap = false;
      continue;
    }
    if (sincePods >= 34) {
      push(CHUNK_MAP.get("pods")!);
      sincePods = 0;
      lastId = "pods";
      lastWasGap = false;
      continue;
    }
    // weighted pick
    let total = 0;
    const weights = pool.map((c) => {
      let w = c.weight ?? 1;
      // later stages lean toward the nastier chunks
      if ((c.minStage ?? 1) >= 3) w *= 1 + Math.min(0.7, (stage - 3) * 0.14);
      if (c.id === lastId) w *= 0.15;
      if (lastWasGap && gapChunks.has(c.id)) w = 0;
      total += w;
      return w;
    });
    let roll = rng() * total;
    let pick = pool[0];
    for (let i = 0; i < pool.length; i++) {
      roll -= weights[i];
      if (roll <= 0) {
        pick = pool[i];
        break;
      }
    }
    push(pick);
    if (pick.id === "pods") sincePods = 0;
    else sincePods += pick.w;
    lastId = pick.id;
    lastWasGap = gapChunks.has(pick.id);
  }

  if (bossStage) push(CHUNK_MAP.get("arena")!);
  else push(CHUNK_MAP.get("finish")!);

  const cols = used;
  const grid = new Uint8Array(cols * ROWS);
  const enemies: EnemySpawn[] = [];
  const checkpoints: { x: number; y: number }[] = [];
  const set = (col: number, row: number, val: number) => {
    if (col < 0 || col >= cols || row < 0 || row >= ROWS) return;
    grid[row * cols + col] = val;
  };

  let base = 0;
  for (const ch of plan) {
    if (ch.ground.length !== ch.w) console.warn(`chunk ${ch.id} ground width mismatch`);
    for (let i = 0; i < ch.w; i++) {
      const g = ch.ground[i] ?? ".";
      if (g === "#") {
        set(base + i, GROUND_ROW, T_GROUND);
        set(base + i, GROUND_ROW + 1, T_GROUND);
      } else if (g === "^") {
        set(base + i, GROUND_ROW, T_GROUND);
        set(base + i, GROUND_ROW + 1, T_GROUND);
        set(base + i, GROUND_ROW - 1, T_SPIKE);
      }
    }
    for (const [tier, col, len] of ch.plats ?? []) {
      const row = PLAT_ROWS[Math.max(0, Math.min(2, tier))];
      for (let i = 0; i < len; i++) {
        const c = base + col + i;
        if (grid[row * cols + c] === T_EMPTY) set(c, row, T_PLAT);
      }
    }
    for (const [col, row, len, h, kind] of ch.blocks ?? []) {
      const tile = kind === "x" ? T_METAL : kind === "B" ? T_BRICK : T_BLOCK;
      for (let i = 0; i < len; i++) {
        for (let j = 0; j < h; j++) set(base + col + i, row + j, tile);
      }
    }
    for (const [kind, col, row] of ch.ents ?? []) {
      enemies.push({ kind, x: (base + col) * TILE + TILE / 2, y: row * TILE, row });
    }
    if (ch.cp) {
      checkpoints.push({ x: (base + ch.cp[0]) * TILE + TILE / 2, y: ch.cp[1] * TILE });
    }
    base += ch.w;
  }

  const width = cols * TILE;
  const spawn = { x: 40, y: GROUND_ROW * TILE - 16 };
  const portalW = 22;
  const portalH = 30;
  const portal = { x: width - 52, y: GROUND_ROW * TILE - portalH, w: portalW, h: portalH };
  const arenaX = bossStage ? width - CHUNK_MAP.get("arena")!.w * TILE : -1;

  return {
    stage,
    theme: themeForStage(stage),
    cols,
    width,
    grid,
    spawn,
    enemies,
    checkpoints,
    portal,
    arenaX,
    hasBoss: bossStage,
  };
}

export function tileAt(level: LevelData, col: number, row: number): number {
  if (col < 0 || col >= level.cols) return T_GROUND; // walls at the level edges
  if (row < 0 || row >= ROWS) return T_EMPTY;
  return level.grid[row * level.cols + col];
}

export function isSolid(t: number): boolean {
  return t === T_GROUND || t === T_BLOCK || t === T_BRICK || t === T_METAL;
}

export function isOneWay(t: number): boolean {
  return t === T_PLAT;
}

export function isHazard(t: number): boolean {
  return t === T_SPIKE;
}

/** Solid test in world pixels (used by collision routines). */
export function solidAtPx(level: LevelData, px: number, py: number): boolean {
  return isSolid(tileAt(level, Math.floor(px / TILE), Math.floor(py / TILE)));
}
