// Headless smoke test for the game engine. Uses a stubbed canvas/audio layer so
// the simulation can run in Node without a browser. Usage:
//   npx esbuild src/game/engine.ts --bundle --format=esm --outfile=/tmp/engine.mjs
//   node tools/simtest.mjs /tmp/engine.mjs

import { writeSync } from "node:fs";
const log = (...a) => writeSync(1, a.join(" ") + "\n");

const stubCtx = new Proxy(
  {},
  {
    get(t, p) {
      if (p in t) return t[p];
      return () => ({ addColorStop() {}, width: 10, height: 10 });
    },
    set(t, p, v) {
      t[p] = v;
      return true;
    },
  }
);
const makeCanvas = () => ({ width: 0, height: 0, getContext: () => stubCtx });

globalThis.document = {
  createElement: () => makeCanvas(),
  addEventListener() {},
  removeEventListener() {},
  hidden: false,
  fullscreenElement: null,
  activeElement: null,
};
globalThis.window = { setInterval: () => 0, clearInterval() {}, addEventListener() {}, removeEventListener() {} };
globalThis.localStorage = { getItem: () => null, setItem() {} };

let now = 0;
let queue = [];
globalThis.requestAnimationFrame = (cb) => {
  queue.push(cb);
  return queue.length;
};
globalThis.cancelAnimationFrame = () => {};

const { Game } = await import(process.argv[2] ?? "/tmp/engine.mjs");

const events = [];
const game = new Game(makeCanvas(), {
  onHud() {},
  onStageClear: (s) => events.push(`clear:${s.stage}:score${s.score}`),
  onGameOver: (sc, st) => events.push(`over:${sc}:st${st}`),
  onStageStart: (st) => events.push(`start:${st}`),
});
game.mount();

const frame = (n = 1) => {
  for (let i = 0; i < n; i++) {
    now += 1000 / 60;
    const q = queue;
    queue = [];
    for (const cb of q) cb(now);
  }
};
const st = () =>
  `mode=${game.mode} stage=${game.stage} score=${game.score} lives=${game.lives} hp=${game.player?.hp} x=${Math.round(game.player?.x ?? 0)} y=${Math.round(game.player?.y ?? 0)} en=${game.enemies.length} bl=${game.bullets.length} fx=${game.particles.length}`;
const clearInput = () => Object.assign(game.input, { left: false, right: false, up: false, down: false, jump: false, fire: false });

// ---------------------------------------------------------------- 1. title + autoplay
frame(30);
log("1. title mode:", game.mode);
game.startGame();
for (let i = 0; i < 60 * 15; i++) {
  game.input.right = true;
  game.input.fire = true;
  game.input.jump = i % 44 < 16;
  if (game.mode === "gameover" && game.canAdvance()) game.retryStage();
  if (game.mode === "clear" && game.canAdvance()) game.nextStage();
  frame(1);
}
log("   autoplay 15s:", st());
clearInput();

// ---------------------------------------------------------------- 2. stage 1 -> portal -> clear -> next
game.startGame();
frame(2);
{
  const portal = game.portal;
  game.player.x = portal.x - 64;
  game.player.y = 224;
  game.player.vy = 0;
  game.camX = Math.max(0, Math.min(game.level.width - 480, portal.x - 300));
  game.input.right = true;
  for (let i = 0; i < 60 * 6 && game.mode === "playing"; i++) {
    game.player.hp = 5;
    game.player.dead = false;
    game.player.invuln = 5;
    frame(1);
  }
}
clearInput();
log("2. walked into portal ->", st());
frame(200);
log("   after banner ->", st(), "events:", events.slice(-2).join(","));
if (game.mode === "clear") game.nextStage();
frame(3);
log("   nextStage ->", st(), "theme:", game.level.theme, "hasBoss:", game.level.hasBoss);

// ---------------------------------------------------------------- 3. boss stage (stage 3)
game.startGame();
game.stage = 3;
game.loadStage(3);
game.mode = "playing";
game.arenaLocked = false;
events.length = 0;
frame(2);
log("3. forced stage", game.stage, "hasBoss:", game.level.hasBoss, "arenaX:", game.arenaX, "width:", game.level.width);
game.player.x = game.arenaX + 40;
game.player.y = 224;
for (let i = 0; i < 60 * 12 && !game.boss; i++) {
  game.player.invuln = 5;
  game.player.hp = 5;
  game.input.right = true;
  frame(1);
}
clearInput();
log("   boss spawned:", !!game.boss, "intro:", game.bossIntro.toFixed(2), "arenaLocked:", game.arenaLocked);

{
  const platX = game.level.arenaX + 5 * 16;
  const seen = new Set(["enter"]);
  let f = 0;
  let nextLog = 0;
  while (game.boss && !game.boss.dead && f < 60 * 150) {
    const b = game.boss;
    const p = game.player;
    const dx = b.x + b.w / 2 - (p.x + p.w / 2);
    // pin the hero to the left platform, face the boss, hold fire
    p.dead = false;
    p.deadT = 0;
    p.x = platX;
    p.y = 144;
    p.vx = 0;
    p.vy = 0;
    p.onGround = true;
    p.hp = 5;
    p.invuln = 1;
    p.facing = dx > 0 ? 1 : -1;
    game.player.input = undefined;
    Object.assign(game.input, { left: false, right: false, jump: false, down: false, up: false, fire: true });
    seen.add(b.state);
    frame(1);
    f++;
    if (f >= nextLog) {
      nextLog += 600;
      log(`   t=${(f / 60).toFixed(0)}s bossHp=${b.hp.toFixed(1)}/${b.maxHp} state=${b.state} x=${Math.round(b.x)} y=${Math.round(b.y)} playerBullets=${game.bullets.filter((q) => q.friendly).length} lives=${game.lives}`);
    }
  }
  log(`   boss dead=${game.boss?.dead} after ${(f / 60).toFixed(1)}s, states: ${[...seen].join(",")}`);
  log("   portal active:", game.portal?.active, "score:", game.score, "events:", events.join(","));
}
clearInput();
// walk into the now-open portal
{
  game.player.dead = false;
  game.player.hp = 5;
  game.player.invuln = 5;
  game.player.x = game.portal.x - 70;
  game.player.y = 224;
  game.player.vy = 0;
  game.player.facing = 1;
  game.camX = game.arenaX;
  game.input.right = true;
  for (let i = 0; i < 60 * 6 && game.mode === "playing"; i++) {
    game.player.dead = false;
    game.player.hp = 5;
    game.player.invuln = 5;
    game.player.y = Math.min(game.player.y, 224);
    frame(1);
  }
}
clearInput();
frame(200);
log("   after boss portal ->", st(), "events:", events.slice(-2).join(","));
if (game.mode === "clear") game.nextStage();
frame(3);
log("   next stage ->", st());

// ---------------------------------------------------------------- 4. long random-input stability run (stage 1 & 4)
let rngState = 1234567;
const rnd = () => {
  rngState = (rngState * 1103515245 + 12345) & 0x7fffffff;
  return rngState / 0x7fffffff;
};
for (const stage of [1, 4]) {
  game.startGame();
  game.stage = stage;
  game.loadStage(stage);
  game.mode = "playing";
  game.lives = 99;
  let deaths = 0;
  let prevLives = game.lives;
  for (let i = 0; i < 60 * 45; i++) {
    if (i % 12 === 0) {
      game.input.right = rnd() < 0.62;
      game.input.left = !game.input.right && rnd() < 0.4;
      game.input.fire = rnd() < 0.8;
      game.input.down = rnd() < 0.06;
    }
    if (rnd() < 0.045) game.pressJump();
    if (i % 9 === 0) game.input.jump = rnd() < 0.5;
    if (game.mode === "gameover" && game.canAdvance()) game.retryStage();
    if (game.mode === "clear" && game.canAdvance()) game.nextStage();
    frame(1);
    if (game.lives < prevLives) deaths++;
    prevLives = game.lives;
    game.lives = Math.max(game.lives, 5);
  }
  log(`4. random run stage ${stage}: ${st()} deaths~${deaths} maxX=${Math.round(game.camX + 200)}`);
  clearInput();
}

// ---------------------------------------------------------------- 5. pause / resume / quit / retry
game.startGame();
frame(30);
game.pause();
frame(30);
const pausedX = game.player.x;
game.resume();
frame(30);
game.togglePause();
game.retryStage();
frame(10);
game.toTitle();
frame(20);
log("5. pause/resume/retry/title ->", st(), "pausedX:", Math.round(pausedX));
log("ALL DONE; events:", events.join(","));
