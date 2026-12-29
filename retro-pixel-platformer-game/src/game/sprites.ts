// Hand-drawn pixel art. Every sprite is a matrix of characters + a palette so
// the art stays readable in source and can be baked to tiny offscreen canvases.

export interface SpriteDef {
  rows: string[];
  palette: Record<string, string>;
}

const HERO_PAL: Record<string, string> = {
  k: "#17111f",
  r: "#e8453c",
  d: "#a5282f",
  s: "#f6b183",
  o: "#c47b50",
  h: "#3b2418",
  w: "#eef2f8",
  g: "#aab4c8",
  b: "#3e63cc",
  n: "#26397f",
  t: "#7c4a2c",
  y: "#ffd166",
  p: "#17111f",
};

const HERO_HEAD = [
  "....kkkk....",
  "...krrrrk...",
  "..krrrrrrk..",
  "..khsssshk..",
  "..kspsspsk..",
  "..kksssskk..",
  "....kssk....",
  "..kwwwwwwk..",
];

const GRUNT_PAL: Record<string, string> = {
  k: "#101018",
  g: "#5f9a3c",
  l: "#a3d867",
  d: "#33582a",
  o: "#14210f",
  y: "#ffd84d",
};

const RUNNER_PAL: Record<string, string> = {
  k: "#120d18",
  r: "#e0457b",
  d: "#8c2350",
  w: "#f4eefa",
  y: "#ffe45c",
  t: "#3a1f45",
  l: "#ff8fb3",
};

const GUNNER_PAL: Record<string, string> = {
  k: "#0e1220",
  g: "#4a6fa8",
  l: "#8fb8e8",
  d: "#243a5c",
  o: "#131c2e",
  y: "#ffb347",
};

const HOPPER_PAL: Record<string, string> = {
  k: "#160e24",
  p: "#8a5cd6",
  q: "#5b3a94",
  w: "#c9a7ff",
  y: "#ffe45c",
};

const DRONE_PAL: Record<string, string> = {
  k: "#120f1c",
  p: "#7d5bd0",
  l: "#b79cff",
  d: "#4a3387",
  r: "#ff5d5d",
  y: "#ffe45c",
};

const SENTRY_PAL: Record<string, string> = {
  k: "#14111e",
  s: "#8b93a8",
  t: "#454c60",
  r: "#ff4d4d",
  y: "#ffe45c",
  o: "#2a2f42",
  l: "#c8d0e2",
};

const POD_PAL: Record<string, string> = {
  k: "#1a1424",
  y: "#ffd166",
  o: "#b8791f",
  w: "#fff3c4",
  c: "#4de2ff",
};

const BOSS_PAL: Record<string, string> = {
  k: "#130d1e",
  p: "#7a3fd0",
  l: "#b07cff",
  d: "#43217a",
  s: "#98a1b8",
  t: "#4e566d",
  r: "#ff4747",
  y: "#ffe45c",
  o: "#ff9a3c",
  w: "#ffffff",
  c: "#4de2ff",
};

function buildBossRows(): string[] {
  const W = 48;
  const H = 44;
  const g: string[][] = Array.from({ length: H }, () => Array<string>(W).fill("."));
  const rect = (x: number, y: number, w: number, h: number, c: string) => {
    for (let yy = Math.max(0, y); yy < Math.min(H, y + h); yy++) {
      for (let xx = Math.max(0, x); xx < Math.min(W, x + w); xx++) g[yy][xx] = c;
    }
  };
  const sym = (x: number, y: number, w: number, h: number, c: string) => {
    rect(x, y, w, h, c);
    rect(W - x - w, y, w, h, c);
  };

  // shoulder horns
  sym(3, 0, 8, 14, "k");
  sym(4, 2, 6, 11, "p");
  sym(5, 3, 2, 7, "l");
  sym(4, 10, 6, 2, "d");
  // shoulder pods
  sym(0, 11, 16, 12, "k");
  sym(1, 12, 14, 10, "p");
  sym(2, 13, 12, 3, "l");
  sym(3, 17, 3, 3, "d");
  sym(10, 17, 3, 3, "d");
  sym(1, 20, 14, 2, "d");
  sym(2, 22, 11, 1, "s");
  // head dome
  rect(16, 4, 16, 13, "k");
  rect(17, 5, 14, 11, "p");
  rect(18, 6, 12, 3, "l");
  rect(19, 9, 10, 1, "d");
  rect(17, 11, 14, 4, "d");
  rect(18, 11, 12, 4, "k");
  rect(19, 12, 4, 2, "r");
  rect(25, 12, 4, 2, "r");
  rect(20, 12, 1, 2, "y");
  rect(27, 12, 1, 2, "y");
  rect(19, 15, 10, 2, "p");
  // torso
  rect(11, 15, 26, 20, "k");
  rect(12, 16, 24, 18, "p");
  rect(13, 18, 22, 2, "l");
  rect(14, 22, 20, 12, "d");
  rect(16, 22, 16, 9, "p");
  rect(18, 24, 12, 2, "d");
  sym(13, 27, 4, 5, "d");
  // core
  rect(20, 26, 8, 8, "k");
  rect(21, 27, 6, 6, "o");
  rect(22, 28, 4, 4, "y");
  rect(23, 29, 2, 2, "w");
  // arm cannons
  sym(0, 22, 11, 18, "k");
  sym(1, 23, 9, 16, "s");
  sym(2, 26, 7, 3, "t");
  sym(3, 31, 5, 2, "t");
  sym(2, 36, 7, 2, "o");
  // hover skirt
  rect(10, 34, 28, 8, "k");
  rect(12, 35, 24, 5, "p");
  rect(14, 35, 20, 2, "l");
  sym(14, 40, 7, 4, "k");
  sym(15, 40, 5, 3, "c");
  sym(16, 40, 3, 2, "w");
  rect(22, 40, 4, 4, "k");
  rect(23, 40, 2, 3, "o");
  return g.map((r) => r.join(""));
}

// Extra animation frames are built from an existing frame plus new lower rows.
const mirrorRows = (rows: string[]) => rows.map((r) => [...r].reverse().join(""));

export const SPRITE_DEFS: Record<string, SpriteDef> = {
  // ---------------- hero ----------------
  heroIdle: {
    palette: HERO_PAL,
    rows: [
      ...HERO_HEAD,
      ".kswwwwwwsk.",
      ".kswwwwwwsk.",
      "..kgyyyygk..",
      "..kbbbbbbk..",
      "..kbbkkbbk..",
      "..kbbkkbbk..",
      "..kttkkttk..",
      ".ktttkktttk.",
    ],
  },
  heroRunA: {
    palette: HERO_PAL,
    rows: [
      ...HERO_HEAD,
      ".kswwwwwwsk.",
      ".kswwwwwwsk.",
      "..kgyyyygk..",
      "..kbbbbbbk..",
      ".kbbkkkbbk..",
      ".kbbk.kbbk..",
      ".kttk.kttk..",
      "ktttk.ktttk.",
    ],
  },
  heroRunB: {
    palette: HERO_PAL,
    rows: [
      ...HERO_HEAD,
      ".kswwwwwwsk.",
      ".kswwwwwwsk.",
      "..kgyyyygk..",
      "..kbbbbbbk..",
      "..kbbbbbbk..",
      "..kbbkkbbk..",
      "...kttttk...",
      "..kttkkttk..",
    ],
  },
  heroJump: {
    palette: HERO_PAL,
    rows: [
      ...HERO_HEAD.slice(0, 6),
      "....kssk....",
      "..kwwwwwwk..",
      "kkswwwwwwskk",
      "..kwwwwwwk..",
      "..kgyyyygk..",
      "..kbbbbbbk..",
      "..kbbkkbbk..",
      ".kbbk..kbbk.",
      ".kttk..kttk.",
      "kttk....kttk",
    ],
  },

  // ---------------- grunt ----------------
  gruntA: {
    palette: GRUNT_PAL,
    rows: [
      "....kkkkkk....",
      "...kllllllk...",
      "..kllllllllk..",
      "..kggggggggk..",
      "..kkooooookk..",
      "..kkyyyyookk..",
      "....kggggk....",
      "..kggllllggk..",
      "..kggggggggk..",
      "..kgdggggdgk..",
      "..kddddddddk..",
      "..kggggggggk..",
      "..kkggkkggkk..",
      "..kggkkkkggk..",
      "..kookkkkook..",
      "..koookkoook..",
    ],
  },
  gruntB: {
    palette: GRUNT_PAL,
    rows: [
      "....kkkkkk....",
      "...kllllllk...",
      "..kllllllllk..",
      "..kggggggggk..",
      "..kkooooookk..",
      "..kkyyyyookk..",
      "....kggggk....",
      "..kggllllggk..",
      "..kggggggggk..",
      "..kgdggggdgk..",
      "..kddddddddk..",
      "..kggggggggk..",
      "..kkggkkggkk..",
      ".kggk....kggk.",
      ".kook....kook.",
      ".koook..koook.",
    ],
  },

  // ---------------- runner ----------------
  runnerA: {
    palette: RUNNER_PAL,
    rows: [
      "....kkkkkk....",
      "...krrrrrrk...",
      "..krrrrrrrrk..",
      "..krddddddrk..",
      "..kwwwwwwwwk..",
      "..kkyywwyykk..",
      "....krrrrk....",
      "..krrrwwrrrk..",
      ".kkrrrrrrrrkk.",
      "..krdrrrrdrk..",
      "..kddddddddk..",
      "..krrrrrrrrk..",
      "..kkrrkkrrkk..",
      "..krrkkkkrrk..",
      "..kttkkkkttk..",
      "..ktttkktttk..",
    ],
  },
  runnerB: {
    palette: RUNNER_PAL,
    rows: [
      "....kkkkkk....",
      "...krrrrrrk...",
      "..krrrrrrrrk..",
      "..krddddddrk..",
      "..kwwwwwwwwk..",
      "..kkyywwyykk..",
      "....krrrrk....",
      "..krrrwwrrrk..",
      ".kkrrrrrrrrkk.",
      "..krdrrrrdrk..",
      "..kddddddddk..",
      "..krrrrrrrrk..",
      "..kkrrkkrrkk..",
      ".krrk....krrk.",
      ".kttk....kttk.",
      "kttk......kttk",
    ],
  },

  // ---------------- gunner ----------------
  gunner: {
    palette: GUNNER_PAL,
    rows: [
      "....kkkkkk....",
      "...kllllllk...",
      "..kllllllllk..",
      "..kggggggggk..",
      "..kkkkkkkkkk..",
      "..kyyooooook..",
      "....kggggk....",
      "..kggllllggk..",
      ".kggggggggggk.",
      "..kgglgglggk..",
      "..kddddddddk..",
      "..kggggggggk..",
      "..kkggkkggkk..",
      "..kggkkkkggk..",
      "..koookkoook..",
      "..koookkoook..",
    ],
  },

  // ---------------- hopper ----------------
  hopper: {
    palette: HOPPER_PAL,
    rows: [
      "....kkkkkk....",
      "...kwwwwwwk...",
      "..kppppppppk..",
      "..kpwwwwwwpk..",
      "..kpyyppyykp..",
      "..kppppppppk..",
      "..kqppppppqk..",
      "...kqqqqqqk...",
      "..kppppppppk..",
      "..kqqppppqqk..",
      ".kqqkkkkkkqqk.",
      ".kqqk....kqqk.",
      "kqqkk....kkqqk",
      "kkkk......kkkk",
    ],
  },

  // ---------------- drone ----------------
  droneA: {
    palette: DRONE_PAL,
    rows: [
      "..kkkk....kkkk..",
      "...kk......kk...",
      "....kkkkkkkk....",
      "..kkppppppppkk..",
      ".kppppllllppppk.",
      ".kpprryyyyrrppk.",
      ".kppppppppppppk.",
      "..kkppppppppkk..",
      "....kppppppk....",
      ".....kkkkkk.....",
      "....kddkkddk....",
      ".....kk..kk.....",
    ],
  },
  droneB: {
    palette: DRONE_PAL,
    rows: [
      "...kkkk..kkkk...",
      "..kk......kk....",
      "....kkkkkkkk....",
      "..kkppppppppkk..",
      ".kppppllllppppk.",
      ".kpprryyyyrrppk.",
      ".kppppppppppppk.",
      "..kkppppppppkk..",
      "....kppppppk....",
      ".....kkkkkk.....",
      "....kddkkddk....",
      ".....kk..kk.....",
    ],
  },

  // ---------------- sentry ----------------
  sentry: {
    palette: SENTRY_PAL,
    rows: [
      "....kkkkkkkk....",
      "..kksssssssskk..",
      ".kssllllllllssk.",
      ".kssssssssssssk.",
      ".kssskkkkkksssk.",
      ".ksskryyyyrkssk.",
      ".kssskkkkkksssk.",
      ".kssssssssssssk.",
      ".kssssssssssssk.",
      "..kkkkkkkkkkkk..",
      "..kttttttttttk..",
      "..ktoooooooootk.",
      "..kttttttttttk..",
      "..kkkkkkkkkkkk..",
      "...kk......kk...",
      "..kkkk....kkkk..",
    ],
  },

  // ---------------- supply pod ----------------
  pod: {
    palette: POD_PAL,
    rows: [
      "....kkkkkkkk....",
      "..kkyyyyyyyykk..",
      ".kyywwwwwwwwyyk.",
      ".kywoooooooowyk.",
      ".kyowccwwccwoyk.",
      ".kyowcwyywcwoyk.",
      ".kyowccwwccwoyk.",
      ".kywoooooooowyk.",
      ".kyywwwwwwwwyyk.",
      "..kkyyyyyyyykk..",
      "....kkoooook....",
      ".....koyyok.....",
      "......kook......",
      ".......kk.......",
    ],
  },

  // ---------------- boss ----------------
  boss: {
    palette: BOSS_PAL,
    rows: buildBossRows(),
  },
};

const extend = (name: string, keep: number, legs: string[], lead: string[] = []): SpriteDef => ({
  palette: SPRITE_DEFS[name].palette,
  rows: [...lead, ...SPRITE_DEFS[name].rows.slice(0, keep), ...legs],
});

Object.assign(SPRITE_DEFS, {
  // second half of the run cycle: the other leg leads
  heroRunC: extend("heroRunA", 12, mirrorRows(SPRITE_DEFS.heroRunA.rows.slice(12))),
  heroRunD: extend("heroRunB", 12, mirrorRows(SPRITE_DEFS.heroRunB.rows.slice(12))),
  // breathing: the upper body settles by one pixel
  heroBreathe: extend("heroIdle", 13, SPRITE_DEFS.heroIdle.rows.slice(14), ["............"]),
  gruntC: extend("gruntA", 12, ["..kkggkkggkk..", "...kggkkggk...", "...kookkook...", "...kook.koook."]),
  gruntD: extend("gruntA", 12, ["..kkggkkggkk..", "...kggkkggk...", "...kookkook...", ".koook.kook..."]),
  runnerC: extend("runnerA", 12, ["..kkrrkkrrkk..", "...krrkkrrk...", "...kttkkttk...", "...kttk.ktttk."]),
  runnerD: extend("runnerA", 12, ["..kkrrkkrrkk..", "...krrkkrrk...", "...kttkkttk...", ".ktttk.kttk..."]),
  gunnerStep: extend("gunner", 13, [".kggk....kggk.", ".koook..koook.", ".koook..koook."]),
  hopperJump: extend("hopper", 10, ["..kqqk..kqqk..", "..kqqk..kqqk..", "..kqk....kqk..", "..kkk....kkk.."]),
});

// Small 5x5 glyphs used inside pickup gems.
export const ICONS: Record<string, string[]> = {
  plus: [".###.", "#####", "#####", "#####", ".###."],
  S: ["####.", "#....", "####.", "....#", "####."],
  L: ["#....", "#....", "#....", "#....", "#####"],
  R: ["####.", "#...#", "####.", "#.#..", "#..#."],
  shield: ["#####", "#...#", "#...#", ".#.#.", "..#.."],
  heart: [".#.#.", "#####", "#####", ".###.", "..#.."],
};

// ---------------- baking ----------------
const cache = new Map<string, HTMLCanvasElement>();

export function resolveRows(def: SpriteDef): string[] {
  const width = def.rows.reduce((m, r) => Math.max(m, r.length), 0);
  return def.rows.map((r) => r.padEnd(width, "."));
}

function bake(rows: string[], palette: Record<string, string>): HTMLCanvasElement {
  const w = rows[0]?.length ?? 0;
  const h = rows.length;
  const cv = document.createElement("canvas");
  cv.width = Math.max(1, w);
  cv.height = Math.max(1, h);
  const ctx = cv.getContext("2d")!;
  for (let y = 0; y < h; y++) {
    const row = rows[y];
    for (let x = 0; x < row.length; x++) {
      const c = row[x];
      if (c === "." || c === " ") continue;
      const col = palette[c];
      if (!col) continue;
      ctx.fillStyle = col;
      ctx.fillRect(x, y, 1, 1);
    }
  }
  return cv;
}

export function getSprite(name: string): HTMLCanvasElement {
  const hit = cache.get(name);
  if (hit) return hit;
  const def = SPRITE_DEFS[name];
  if (!def) throw new Error(`Unknown sprite: ${name}`);
  const cv = bake(resolveRows(def), def.palette);
  cache.set(name, cv);
  return cv;
}

/** Solid-white silhouette used for hit flashes. */
export function getSpriteFlash(name: string): HTMLCanvasElement {
  const key = `${name}#flash`;
  const hit = cache.get(key);
  if (hit) return hit;
  const src = getSprite(name);
  const cv = document.createElement("canvas");
  cv.width = src.width;
  cv.height = src.height;
  const ctx = cv.getContext("2d")!;
  ctx.drawImage(src, 0, 0);
  ctx.globalCompositeOperation = "source-atop";
  ctx.fillStyle = "#ffffff";
  ctx.fillRect(0, 0, cv.width, cv.height);
  ctx.globalCompositeOperation = "source-over";
  cache.set(key, cv);
  return cv;
}

export const SPAWN_SPRITES: Record<string, string[]> = {
  grunt: ["gruntA", "gruntB"],
  runner: ["runnerA", "runnerB"],
  gunner: ["gunner"],
  hopper: ["hopper"],
  drone: ["droneA", "droneB"],
  sentry: ["sentry"],
  pod: ["pod"],
  boss: ["boss"],
};
