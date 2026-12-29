import { useCallback, useEffect, useRef, useState } from "react";
import { Hud, pad } from "./components/Hud";
import { ClearOverlay, GameOverOverlay, PauseOverlay, TitleOverlay } from "./components/Overlays";
import { TouchControls } from "./components/TouchControls";
import { GraphicsMenu } from "./components/GraphicsMenu";
import { audio } from "./game/audio";
import { MAX_HP } from "./game/constants";
import { Game } from "./game/engine";
import type { HudState, InputState, StageSummary } from "./game/types";

const INITIAL_HUD: HudState = {
  mode: "title",
  score: 0,
  hi: 0,
  stage: 1,
  hp: MAX_HP,
  maxHp: MAX_HP,
  lives: 3,
  weapon: "pulse",
  rapid: false,
  shield: false,
  bossActive: false,
  bossHp: 0,
  bossMax: 1,
  bossName: "MECH WARDEN",
  progress: 0,
  muted: false,
  checkpoint: false,
};

const TIPS: { k: string; v: string }[] = [
  { k: "RUN + JUMP", v: "← → or A / D to run, SPACE / ↑ / K to jump. Hold jump for a higher arc." },
  { k: "FIRE", v: "J / Z / SHIFT or the red FIRE pad. Gold pods drop spread, laser, rapid, shields and armor. Power-ups last until an enemy hits you." },
  { k: "STOMP + DROP", v: "Land on grunts, strikers, hoppers and drones to squash them. Hold ↓ / S to fall through platforms." },
  { k: "STAGE FLOW", v: "Reach the portal to clear a stage. Flags are checkpoints. Every third stage ends with a boss." },
];

const LEFT_KEYS = ["ArrowLeft", "KeyA"];
const RIGHT_KEYS = ["ArrowRight", "KeyD"];
const DOWN_KEYS = ["ArrowDown", "KeyS"];
const JUMP_KEYS = ["ArrowUp", "KeyW", "Space", "KeyK"];
const FIRE_KEYS = ["KeyJ", "KeyZ", "KeyX", "ShiftLeft", "ShiftRight"];

export default function App() {
  const canvasRef = useRef<HTMLCanvasElement | null>(null);
  const gameRef = useRef<Game | null>(null);
  const inputRef = useRef<InputState>({ left: false, right: false, up: false, down: false, jump: false, fire: false });

  const [hud, setHud] = useState<HudState>(INITIAL_HUD);
  const [summary, setSummary] = useState<StageSummary | null>(null);
  const [over, setOver] = useState<{ score: number; stage: number } | null>(null);
  const [muted, setMuted] = useState<boolean>(() => audio.muted);
  const [isFull, setIsFull] = useState(false);
  const [gfxOpen, setGfxOpen] = useState(false);
  const gfxOpenRef = useRef(false);
  gfxOpenRef.current = gfxOpen;

  // ---------------------------------------------------------- boot the engine
  useEffect(() => {
    const canvas = canvasRef.current;
    if (!canvas) return;
    const game = new Game(canvas, {
      onHud: (h) => setHud(h),
      onStageClear: (s) => setSummary(s),
      onGameOver: (score, stage) => setOver({ score, stage }),
      onStageStart: () => {
        setSummary(null);
        setOver(null);
        const i = inputRef.current;
        i.left = i.right = i.up = i.down = i.jump = i.fire = false;
        const el = document.activeElement;
        if (el instanceof HTMLElement) el.blur();
      },
    });
    game.input = inputRef.current;
    gameRef.current = game;
    // debug / automation handle (also handy in the console)
    (window as unknown as { pixelRaid?: Game }).pixelRaid = game;
    game.syncHud();
    game.mount();
    return () => {
      game.destroy();
      gameRef.current = null;
    };
  }, []);

  const start = useCallback(() => gameRef.current?.startGame(), []);
  const next = useCallback(() => gameRef.current?.nextStage(), []);
  const retry = useCallback(() => gameRef.current?.retryStage(), []);
  const resume = useCallback(() => gameRef.current?.resume(), []);
  const quit = useCallback(() => gameRef.current?.toTitle(), []);
  const jump = useCallback(() => gameRef.current?.pressJump(), []);
  const togglePause = useCallback(() => gameRef.current?.togglePause(), []);
  const toggleMute = useCallback(() => setMuted(audio.toggleMute()), []);

  const resetInput = useCallback(() => {
    const i = inputRef.current;
    i.left = false;
    i.right = false;
    i.up = false;
    i.down = false;
    i.jump = false;
    i.fire = false;
  }, []);

  // ---------------------------------------------------------- fullscreen
  const toggleFullscreen = useCallback(async () => {
    try {
      if (document.fullscreenElement) await document.exitFullscreen();
      else await document.documentElement.requestFullscreen();
    } catch {
      /* not supported / blocked */
    }
  }, []);

  useEffect(() => {
    const onChange = () => setIsFull(!!document.fullscreenElement);
    document.addEventListener("fullscreenchange", onChange);
    return () => document.removeEventListener("fullscreenchange", onChange);
  }, []);

  // ---------------------------------------------------------- keyboard
  useEffect(() => {
    const input = inputRef.current;

    const onKeyDown = (e: KeyboardEvent) => {
      const g = gameRef.current;
      if (!g || e.metaKey || e.ctrlKey || e.altKey) return;
      if (gfxOpenRef.current) {
        if (e.code === "Escape") setGfxOpen(false);
        return;
      }
      const code = e.code;

      if (LEFT_KEYS.includes(code) || RIGHT_KEYS.includes(code) || DOWN_KEYS.includes(code)) {
        e.preventDefault();
        if (code === "ArrowLeft" || code === "KeyA") input.left = true;
        else if (code === "ArrowRight" || code === "KeyD") input.right = true;
        else input.down = true;
        return;
      }
      if (JUMP_KEYS.includes(code)) {
        e.preventDefault();
        if (e.repeat) return;
        // contextual confirm on the overlay screens
        if (g.mode === "title") return void g.startGame();
        if (g.mode === "paused") return void g.resume();
        if (g.mode === "clear" && g.canAdvance()) return void g.nextStage();
        if (g.mode === "gameover" && g.canAdvance()) return void g.retryStage();
        input.jump = true;
        g.pressJump();
        return;
      }
      if (FIRE_KEYS.includes(code)) {
        e.preventDefault();
        input.fire = true;
        return;
      }
      if (e.repeat) return;
      switch (code) {
        case "Enter":
          e.preventDefault();
          if (g.mode === "title") g.startGame();
          else if (g.mode === "paused") g.resume();
          else if (g.mode === "clear" && g.canAdvance()) g.nextStage();
          else if (g.mode === "gameover" && g.canAdvance()) g.retryStage();
          break;
        case "Escape":
        case "KeyP":
          e.preventDefault();
          g.togglePause();
          break;
        case "KeyM":
          setMuted(audio.toggleMute());
          break;
        case "KeyR":
          if (g.mode === "playing" || g.mode === "paused") g.retryStage();
          break;
        case "KeyF":
          void toggleFullscreen();
          break;
        default:
          break;
      }
    };

    const onKeyUp = (e: KeyboardEvent) => {
      const code = e.code;
      if (code === "ArrowLeft" || code === "KeyA") input.left = false;
      else if (code === "ArrowRight" || code === "KeyD") input.right = false;
      else if (code === "ArrowDown" || code === "KeyS") input.down = false;
      else if (JUMP_KEYS.includes(code)) input.jump = false;
      else if (FIRE_KEYS.includes(code)) input.fire = false;
    };

    const onBlur = () => {
      resetInput();
      const g = gameRef.current;
      if (g && g.mode === "playing") g.pause();
    };

    const onVisibility = () => {
      if (document.hidden) onBlur();
    };

    window.addEventListener("keydown", onKeyDown);
    window.addEventListener("keyup", onKeyUp);
    window.addEventListener("blur", onBlur);
    document.addEventListener("visibilitychange", onVisibility);
    return () => {
      window.removeEventListener("keydown", onKeyDown);
      window.removeEventListener("keyup", onKeyUp);
      window.removeEventListener("blur", onBlur);
      document.removeEventListener("visibilitychange", onVisibility);
    };
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [resetInput]);

  const playing = hud.mode === "playing";
  const paused = hud.mode === "paused";

  return (
    <div className="arcade-bg relative min-h-screen w-full overflow-x-hidden">
      <main className="arcade-shell relative mx-auto flex min-h-screen w-full max-w-[1220px] flex-col items-center px-3 py-3 sm:px-6 sm:py-6">
        {/* ------------------------------------------------ header */}
        <header className="arcade-header mb-3 flex w-full max-w-[1180px] items-center justify-between gap-3 sm:mb-4">
          <div className="flex items-center gap-2 sm:gap-3">
            <div className="flex h-9 w-9 shrink-0 items-center justify-center rounded-md border-[3px] border-[#08060f] bg-gradient-to-b from-[#ffe45c] to-[#ff9a3c] shadow-[0_3px_0_#7a3f10] sm:h-10 sm:w-10">
              <svg viewBox="0 0 8 8" width="22" height="22" aria-hidden="true" shapeRendering="crispEdges">
                <rect x="1" y="0" width="6" height="2" fill="#c0281f" />
                <rect x="0" y="2" width="8" height="3" fill="#f6b183" />
                <rect x="2" y="3" width="1" height="1" fill="#17111f" />
                <rect x="5" y="3" width="1" height="1" fill="#17111f" />
                <rect x="1" y="5" width="6" height="3" fill="#3e63cc" />
                <rect x="3" y="5" width="2" height="3" fill="#eef2f8" />
              </svg>
            </div>
            <div>
              <h1 className="logo-text whitespace-nowrap text-[11px] leading-none sm:text-lg">PIXEL RAID</h1>
              <p className="mt-2 whitespace-nowrap text-[5px] tracking-[0.18em] text-cyan-300/70 sm:mt-2 sm:text-[8px] sm:tracking-[0.22em]">RUN &amp; GUN ARCADE</p>
            </div>
          </div>
          <div className="flex items-center gap-2">
            <button
              type="button"
              onClick={() => {
                gameRef.current?.pause();
                resetInput();
                setGfxOpen(true);
              }}
              className="shrink-0 whitespace-nowrap rounded-md border-2 border-[#08060f] bg-[#2b2450] px-2 py-1.5 text-[6px] text-[#e9e6f7] shadow-[0_3px_0_#0b0816] sm:px-2.5 sm:text-[8px]"
            >
              <span className="sm:hidden">GFX</span>
              <span className="hidden sm:inline">GRAPHICS</span>
            </button>
            <div className="hidden rounded border-2 border-[#08060f] bg-[#161028] px-2.5 py-1.5 text-[8px] text-yellow-200 sm:block sm:text-[9px]">
              HI {pad(hud.hi, 6)}
            </div>
            <button
              type="button"
              onClick={() => void toggleFullscreen()}
              className="shrink-0 whitespace-nowrap rounded-md border-2 border-[#08060f] bg-[#2b2450] px-2 py-1.5 text-[6px] text-[#e9e6f7] shadow-[0_3px_0_#0b0816] transition active:translate-y-[2px] active:shadow-[0_1px_0_#0b0816] sm:px-2.5 sm:text-[8px]"
            >
              <span className="sm:hidden">{isFull ? "EXIT" : "FULL"}</span>
              <span className="hidden sm:inline">{isFull ? "EXIT FULLSCREEN" : "FULLSCREEN"}</span>
            </button>
            <button
              type="button"
              onClick={toggleMute}
              aria-pressed={muted}
              className="shrink-0 whitespace-nowrap rounded-md border-2 border-[#08060f] bg-[#2b2450] px-2 py-1.5 text-[6px] text-[#e9e6f7] shadow-[0_3px_0_#0b0816] transition active:translate-y-[2px] active:shadow-[0_1px_0_#0b0816] sm:px-2.5 sm:text-[8px]"
            >
              <span className="sm:hidden">{muted ? "MUTE" : "SOUND"}</span>
              <span className="hidden sm:inline">{muted ? "SOUND OFF" : "SOUND ON"}</span>
            </button>
          </div>
        </header>

        {/* ------------------------------------------------ cabinet */}
        <div
          className="cabinet glow-frame relative w-full rounded-2xl border-[6px] border-[#1b1433] bg-[#0b0814] p-1.5 shadow-[0_0_0_2px_#06040e] sm:p-2"
          style={{ maxWidth: "min(1120px, 124dvh)" }}
        >
          <div className="crt-scan relative aspect-video w-full overflow-hidden rounded-lg bg-black">
            <canvas ref={canvasRef} className="pixelated absolute inset-0 h-full w-full" aria-label="Pixel Raid game screen" />
            <Hud hud={hud} muted={muted} onPause={togglePause} onToggleMute={toggleMute} />

            {hud.mode === "title" ? <TitleOverlay hi={hud.hi} onStart={start} /> : null}
            {paused ? <PauseOverlay stage={hud.stage} onResume={resume} onRestart={retry} onQuit={quit} /> : null}
            {hud.mode === "clear" && summary ? <ClearOverlay summary={summary} onNext={next} /> : null}
            {hud.mode === "gameover" && over ? (
              <GameOverOverlay
                score={over.score}
                hi={Math.max(hud.hi, over.score)}
                stage={over.stage}
                unlocked={over.score > 0}
                onContinue={retry}
                onMenu={quit}
              />
            ) : null}
          </div>
          {/* cabinet status strip */}
          <div className="status-strip flex items-center justify-between px-1.5 pt-1.5 sm:px-2 sm:pt-2">
            <div className="flex items-center gap-1.5">
              <span className={`h-1.5 w-1.5 rounded-full ${playing ? "bg-emerald-400 shadow-[0_0_6px_#34d399]" : paused ? "bg-amber-400" : "bg-red-500"}`} />
              <span className="text-[6px] tracking-[0.2em] text-white/35 sm:text-[7px]">
                {playing ? "PLAYER 1 — IN COMBAT" : paused ? "PAUSED" : hud.mode === "clear" ? "STAGE CLEAR" : hud.mode === "gameover" ? "GAME OVER" : "INSERT COIN"}
              </span>
            </div>
            <span className="hidden text-[7px] tracking-[0.18em] text-white/25 sm:block">60 FPS · FIXED TIMESTEP · PROCEDURAL STAGES</span>
          </div>
        </div>

        {gfxOpen ? <GraphicsMenu onChange={() => gameRef.current?.graphicsChanged()} onClose={() => setGfxOpen(false)} /> : null}

        {/* ------------------------------------------------ touch controls */}
        <TouchControls input={inputRef.current} onJump={jump} />

        {/* ------------------------------------------------ tips */}
        <div className="tips-grid mt-4 grid w-full max-w-[1180px] grid-cols-2 gap-2 sm:mt-5 sm:gap-3 lg:grid-cols-4">
          {TIPS.map((t) => (
            <div key={t.k} className="rounded-lg border-2 border-[#1b1433] bg-[#0e0b1c]/80 p-2.5 sm:p-3">
              <div className="mb-1.5 text-[7px] text-yellow-300 sm:mb-2 sm:text-[8px]">{t.k}</div>
              <div className="text-[7px] leading-[1.9] text-white/55 sm:text-[8px]">{t.v}</div>
            </div>
          ))}
        </div>

        <p className="page-footer mt-4 max-w-[70ch] pb-2 text-center text-[6px] leading-[2] text-white/25 sm:mt-5 sm:text-[8px]">
          PIXEL RAID · Built with React + Canvas. All pixel art, chiptune music, sound effects and stages are generated in code — no image or
          audio files are loaded.
        </p>
      </main>
    </div>
  );
}
