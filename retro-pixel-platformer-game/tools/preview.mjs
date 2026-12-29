// Dev-only helper: renders the sprite matrices to a PNG sheet so the art can be
// eyeballed without opening the game. Run: node tools/preview.mjs
import { deflateSync } from "node:zlib";
import { writeFileSync } from "node:fs";
import { pathToFileURL } from "node:url";

const mod = await import(pathToFileURL(process.argv[2] ?? "/tmp/sprites.mjs").href);
const SCALE = 6;
const PAD = 8;
const MAXW = 960;

const items = Object.entries(mod.SPRITE_DEFS).map(([name, def]) => {
  const rows = mod.resolveRows(def);
  return { name, rows, palette: def.palette, w: rows[0].length, h: rows.length };
});

let x = PAD;
let y = PAD;
let rowH = 0;
for (const it of items) {
  const w = it.w * SCALE;
  const h = it.h * SCALE;
  if (x + w + PAD > MAXW) {
    x = PAD;
    y += rowH + PAD;
    rowH = 0;
  }
  it.px = x;
  it.py = y;
  x += w + PAD;
  rowH = Math.max(rowH, h);
}
const W = MAXW;
const H = y + rowH + PAD;
const buf = Buffer.alloc(W * H * 4);
for (let i = 0; i < W * H; i++) {
  buf[i * 4] = 28;
  buf[i * 4 + 1] = 24;
  buf[i * 4 + 2] = 44;
  buf[i * 4 + 3] = 255;
}
const put = (px, py, r, g, b) => {
  if (px < 0 || py < 0 || px >= W || py >= H) return;
  const i = (py * W + px) * 4;
  buf[i] = r;
  buf[i + 1] = g;
  buf[i + 2] = b;
  buf[i + 3] = 255;
};
const hex = (c) => [parseInt(c.slice(1, 3), 16), parseInt(c.slice(3, 5), 16), parseInt(c.slice(5, 7), 16)];
for (const it of items) {
  for (let ry = 0; ry < it.h; ry++) {
    for (let rx = 0; rx < it.w; rx++) {
      const ch = it.rows[ry][rx];
      if (ch === "." || ch === " ") continue;
      const col = it.palette[ch];
      if (!col) {
        console.error(`missing palette char '${ch}' in ${it.name}`);
        continue;
      }
      const [r, g, b] = hex(col);
      for (let sy = 0; sy < SCALE; sy++)
        for (let sx = 0; sx < SCALE; sx++) put(it.px + rx * SCALE + sx, it.py + ry * SCALE + sy, r, g, b);
    }
  }
}

// ---- minimal PNG encoder ----
const table = new Uint32Array(256);
for (let n = 0; n < 256; n++) {
  let c = n;
  for (let k = 0; k < 8; k++) c = c & 1 ? 0xedb88320 ^ (c >>> 1) : c >>> 1;
  table[n] = c >>> 0;
}
const crc = (b) => {
  let c = 0xffffffff;
  for (let i = 0; i < b.length; i++) c = table[(c ^ b[i]) & 0xff] ^ (c >>> 8);
  return (c ^ 0xffffffff) >>> 0;
};
const chunk = (type, data) => {
  const len = Buffer.alloc(4);
  len.writeUInt32BE(data.length);
  const td = Buffer.concat([Buffer.from(type, "ascii"), data]);
  const c = Buffer.alloc(4);
  c.writeUInt32BE(crc(td));
  return Buffer.concat([len, td, c]);
};
const ihdr = Buffer.alloc(13);
ihdr.writeUInt32BE(W, 0);
ihdr.writeUInt32BE(H, 4);
ihdr[8] = 8;
ihdr[9] = 6;
const raw = Buffer.alloc((W * 4 + 1) * H);
for (let yy = 0; yy < H; yy++) {
  raw[yy * (W * 4 + 1)] = 0;
  buf.copy(raw, yy * (W * 4 + 1) + 1, yy * W * 4, (yy + 1) * W * 4);
}
const png = Buffer.concat([
  Buffer.from([137, 80, 78, 71, 13, 10, 26, 10]),
  chunk("IHDR", ihdr),
  chunk("IDAT", deflateSync(raw, { level: 9 })),
  chunk("IEND", Buffer.alloc(0)),
]);
const out = process.argv[3] ?? "tools/sprites-preview.png";
writeFileSync(out, png);
let missing = 0;
for (const it of items) {
  const lens = new Set(it.rows.map((r) => r.length));
  if (lens.size > 1) console.log(`row width mismatch in ${it.name}: ${[...lens].join(",")}}`);
  for (const r of it.rows) for (const ch of r) if (ch !== "." && ch !== " " && !it.palette[ch]) missing++;
}
console.log(`wrote ${out} (${W}x${H}); sprites: ${items.map((i) => `${i.name} ${i.w}x${i.h}`).join(", ")}`);
if (missing) console.log(`missing palette chars: ${missing}`);
