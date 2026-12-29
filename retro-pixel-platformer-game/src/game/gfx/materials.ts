// Hand-authored surface data: height and roughness for every tile type, height
// per palette colour for every sprite, plus grime and cracks. Normal maps are
// computed from those heights once and cached.

import { GROUND_ROW, TILE } from "../constants";
import { SPRITE_DEFS, resolveRows } from "../sprites";
import { T_BLOCK, T_BRICK, T_GROUND, T_METAL, T_PLAT, tileAt, type LevelData } from "../level";

const ROWS = 17;

const hash = (a: number, b: number) => {
  let h = (a * 374761393 + b * 668265263) | 0;
  h = (h ^ (h >>> 13)) * 1274126177;
  return ((h ^ (h >>> 16)) >>> 0) / 4294967296;
};

function canvas(w: number, h: number): [HTMLCanvasElement, CanvasRenderingContext2D] {
  const cv = document.createElement("canvas");
  cv.width = w;
  cv.height = h;
  return [cv, cv.getContext("2d")!];
}

/** Turns a height field into normal-map pixels; empty cells stay transparent. */
function normalMap(height: Float32Array, solid: Uint8Array, w: number, h: number, strength: number): HTMLCanvasElement {
  const [cv, ctx] = canvas(w, h);
  const img = ctx.createImageData?.(w, h);
  if (!img?.data) return cv; // headless stubs
  const at = (x: number, y: number) => (x < 0 || y < 0 || x >= w || y >= h || !solid[y * w + x] ? 0 : height[y * w + x]);
  for (let y = 0; y < h; y++) {
    for (let x = 0; x < w; x++) {
      if (!solid[y * w + x]) continue;
      const nx = (at(x - 1, y) - at(x + 1, y)) * strength;
      const ny = (at(x, y - 1) - at(x, y + 1)) * strength;
      const len = Math.hypot(nx, ny, 1);
      const i = (y * w + x) * 4;
      img.data[i] = ((nx / len) * 0.5 + 0.5) * 255;
      img.data[i + 1] = ((ny / len) * 0.5 + 0.5) * 255;
      img.data[i + 2] = ((1 / len) * 0.5 + 0.5) * 255;
      img.data[i + 3] = 255;
    }
  }
  ctx.putImageData(img, 0, 0);
  return cv;
}

// ------------------------------------------------------------ tiles
interface Surface {
  height: (x: number, y: number, col: number, row: number) => number;
  rough: number;
  metal: number;
  crack: number; // chance a tile is cracked
}

const bevel = (x: number, y: number) => Math.min(1, Math.min(x, y, TILE - 1 - x, TILE - 1 - y) / 2);

const SURFACES: Record<number, Surface> = {
  // packed soil with embedded pebbles
  [T_GROUND]: { height: (x, y, c, r) => 0.45 + hash((c * TILE + x) >> 1, (r * TILE + y) >> 1) * 0.35, rough: 0.5, metal: 0, crack: 0.12 },
  // recessed mortar lines
  [T_BRICK]: { height: (x, y) => (y === 7 || y === 12 || (x === 7 && y < 7) ? 0.1 : 0.7 * bevel(x, y) + 0.1), rough: 0.75, metal: 0, crack: 0.3 },
  // cast block
  [T_BLOCK]: { height: (x, y, c, r) => 0.6 * bevel(x, y) + hash(c * TILE + x, r * TILE + y) * 0.12, rough: 0.35, metal: 0.7, crack: 0.2 },
  // plate with raised panel and rivets
  [T_METAL]: {
    height: (x, y) => ((x === 2 || x === 13) && (y === 2 || y === 13) ? 1 : x > 3 && x < 12 && y > 3 && y < 12 ? 0.75 : 0.55 * bevel(x, y)),
    rough: 0.15,
    metal: 0.95,
    crack: 0.08,
  },
  // planks with grain running along them
  [T_PLAT]: { height: (x, y, c) => (y > 7 ? 0 : 0.6 + Math.sin((c * TILE + x) * 0.5 + y * 2.4) * 0.12), rough: 0.65, metal: 0.25, crack: 0.15 },
};

export interface TileMaps {
  grime: HTMLCanvasElement;
  normal: HTMLCanvasElement;
  material: HTMLCanvasElement;
}

/**
 * material: r = gloss (1 - roughness), g = pixels below the surface,
 * b = metalness. r and b both full marks water.
 */
export function buildTileMaps(level: LevelData): TileMaps {
  const w = level.width;
  const h = ROWS * TILE;
  const height = new Float32Array(w * h);
  const solid = new Uint8Array(w * h);
  const [grime, g] = canvas(w, h);
  const [material, m] = canvas(w, h);
  const px = (ctx: CanvasRenderingContext2D, x: number, y: number, color: string) => {
    ctx.fillStyle = color;
    ctx.fillRect(x, y, 1, 1);
  };

  for (let col = 0; col < level.cols; col++) {
    let depth = 0;
    for (let row = 0; row < ROWS; row++) {
      const tile = tileAt(level, col, row);
      const s = SURFACES[tile];
      if (!s) {
        depth = 0;
        continue;
      }
      const x0 = col * TILE;
      const y0 = row * TILE;
      const thick = tile === T_PLAT ? 8 : TILE;
      for (let y = 0; y < thick; y++, depth++) {
        for (let x = 0; x < TILE; x++) {
          const i = (y0 + y) * w + x0 + x;
          height[i] = s.height(x, y, col, row);
          solid[i] = 1;
          const rough = s.rough + (hash((x0 + x) >> 2, (y0 + y) >> 2) - 0.5) * 0.3;
          px(m, x0 + x, y0 + y, `rgb(${Math.round((1 - rough) * 255)},${Math.min(255, depth * 8)},${Math.round(s.metal * 255)})`);
        }
      }
      // grime: damp stains and speckled dirt
      for (let k = 0; k < 5; k++) {
        const x = Math.floor(hash(col * 7 + k, row * 3) * (TILE - 3));
        const y = Math.floor(hash(col + k * 11, row * 13) * (thick - 2));
        g.fillStyle = `rgba(20,12,6,${0.12 + hash(k, col + row) * 0.18})`;
        g.fillRect(x0 + x, y0 + y, k ? 1 : 3, k ? 1 : 2);
      }
      // cracks wander downwards and are cut into the height map
      if (hash(col + 31, row + 57) < s.crack) {
        let x = 3 + Math.floor(hash(col, row + 71) * 10);
        for (let y = 1; y < thick - 2; y++) {
          x = Math.max(1, Math.min(TILE - 2, x + Math.floor(hash(col * 5 + y, row) * 3) - 1));
          height[(y0 + y) * w + x0 + x] = 0;
          px(g, x0 + x, y0 + y, "rgba(8,5,10,0.55)");
          px(g, x0 + x + 1, y0 + y, "rgba(255,255,255,0.14)");
        }
      }
    }
    // bottomless pits get water (falling in still costs a life)
    if (tileAt(level, col, GROUND_ROW) === 0 && tileAt(level, col, GROUND_ROW + 1) === 0) {
      for (let y = GROUND_ROW * TILE + 5; y < h; y++) {
        m.fillStyle = `rgb(255,${Math.min(255, (y - GROUND_ROW * TILE - 5) * 8)},255)`;
        m.fillRect(col * TILE, y, TILE, 1);
      }
    }
  }
  return { grime, material, normal: normalMap(height, solid, w, h, 2.2) };
}

// ------------------------------------------------------------ sprites
// Height of each palette colour, 0 (recessed) to 1 (sticks out furthest).
const DEPTH: Record<string, Record<string, number>> = {
  hero: { k: 0, r: 0.8, d: 0.6, s: 0.75, o: 0.5, h: 0.45, w: 0.7, g: 0.5, b: 0.55, n: 0.35, t: 0.5, y: 0.85, p: 0.3 },
  grunt: { k: 0, g: 0.6, l: 0.9, d: 0.35, o: 0.15, y: 0.5 },
  runner: { k: 0, r: 0.65, d: 0.4, w: 0.8, y: 0.45, t: 0.5, l: 0.9 },
  gunner: { k: 0, g: 0.6, l: 0.9, d: 0.35, o: 0.15, y: 0.7 },
  hopper: { k: 0, p: 0.6, q: 0.35, w: 0.9, y: 0.75 },
  drone: { k: 0, p: 0.6, l: 0.95, d: 0.3, r: 0.8, y: 0.9 },
  sentry: { k: 0, s: 0.6, t: 0.35, r: 0.85, y: 0.95, o: 0.2, l: 0.9 },
  pod: { k: 0, y: 0.65, o: 0.35, w: 0.9, c: 0.8 },
  boss: { k: 0, p: 0.6, l: 0.9, d: 0.3, s: 0.65, t: 0.3, r: 0.85, y: 0.95, o: 0.7, w: 1, c: 0.8 },
};

const spriteCache = new Map<string, HTMLCanvasElement>();

export function spriteNormal(name: string, flip: boolean): HTMLCanvasElement {
  const key = `${name}|${flip}`;
  let cv = spriteCache.get(key);
  if (cv) return cv;
  const depth = DEPTH[Object.keys(DEPTH).find((k) => name.startsWith(k))!];
  let rows = resolveRows(SPRITE_DEFS[name]);
  if (flip) rows = rows.map((r) => [...r].reverse().join(""));
  const w = rows[0].length;
  const h = rows.length;
  const height = new Float32Array(w * h);
  const solid = new Uint8Array(w * h);
  const empty = (x: number, y: number) => y < 0 || y >= h || x < 0 || x >= w || rows[y][x] === ".";
  for (let y = 0; y < h; y++) {
    for (let x = 0; x < w; x++) {
      if (empty(x, y)) continue;
      // round the silhouette off, then add the colour's own relief
      let edge = 1;
      while (edge < 3 && !empty(x - edge, y) && !empty(x + edge, y) && !empty(x, y - edge) && !empty(x, y + edge)) edge++;
      height[y * w + x] = (depth[rows[y][x]] ?? 0.5) * 0.55 + (edge / 3) * 0.45;
      solid[y * w + x] = 1;
    }
  }
  cv = normalMap(height, solid, w, h, 1.6);
  spriteCache.set(key, cv);
  return cv;
}
