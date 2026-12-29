import { MAX_HP } from "../game/constants";
import type { StageSummary } from "../game/types";
import { fmtTime, pad } from "./Hud";

function Shell({ children, onClick }: { children: React.ReactNode; onClick?: () => void }) {
  return (
    <div
      className="absolute inset-0 z-30 flex select-none flex-col items-center justify-center gap-2.5 overflow-hidden bg-[#06040e]/82 px-3 py-3 text-center font-pixel sm:gap-4 sm:px-6"
      onClick={onClick}
    >
      {children}
    </div>
  );
}

function KeyHint({ children }: { children: React.ReactNode }) {
  return (
    <div className="ov-keys hidden flex-wrap items-center justify-center gap-x-3 gap-y-1 text-[7px] leading-[1.8] text-white/40 sm:flex sm:text-[8px]">
      {children}
    </div>
  );
}

export function TitleOverlay({ hi, onStart }: { hi: number; onStart: () => void }) {
  return (
    <Shell onClick={onStart}>
      <div className="pointer-events-none flex flex-col items-center gap-2 sm:gap-3">
        <div className="logo-text logo-hero text-[clamp(22px,5.6vw,56px)] leading-none">PIXEL RAID</div>
        <div className="text-[7px] tracking-[0.34em] text-cyan-300 sm:text-[10px]">RUN · GUN · SURVIVE</div>
      </div>
      <p className="ov-desc hidden max-w-[52ch] text-[8px] leading-[2] text-white/60 md:block">
        Endless stages of 16-bit mayhem. Blast through grunts, hoppers and turrets, grab pods for new weapons, stomp what you can and
        dive into the portal. Every stage is longer, faster and meaner — and every third stage hides a boss.
      </p>
      <button
        type="button"
        className="btn-pixel px-5 py-3 text-[10px] sm:px-7 sm:py-4 sm:text-[13px]"
        onClick={(e) => {
          e.stopPropagation();
          onStart();
        }}
      >
        ▶ START GAME
      </button>
      <div className="blink text-[8px] text-yellow-200 sm:text-[10px]">PRESS ENTER OR TAP TO PLAY</div>
      <div className="ov-keys text-[7px] text-white/45 sm:text-[9px]">HI-SCORE {pad(hi, 6)}</div>
      <KeyHint>
        <span>MOVE ← → / A D</span>
        <span>JUMP SPACE / ↑</span>
        <span>FIRE J / Z / SHIFT</span>
        <span>DROP ↓</span>
        <span>PAUSE ESC</span>
      </KeyHint>
    </Shell>
  );
}

export function PauseOverlay({
  stage,
  onResume,
  onRestart,
  onQuit,
}: {
  stage: number;
  onResume: () => void;
  onRestart: () => void;
  onQuit: () => void;
}) {
  return (
    <Shell>
      <div className="logo-text logo-hero text-[clamp(20px,4.6vw,42px)]">PAUSED</div>
      <div className="text-[8px] text-white/55 sm:text-[10px]">STAGE {pad(stage, 2)} — TAKE A BREATH</div>
      <div className="mt-1 flex flex-col items-stretch gap-2.5 sm:flex-row sm:items-center sm:gap-3">
        <button type="button" className="btn-pixel px-4 py-3 text-[9px] sm:text-[11px]" onClick={onResume}>
          ▶ RESUME
        </button>
        <button type="button" className="btn-pixel btn-ghost px-4 py-3 text-[9px] sm:text-[11px]" onClick={onRestart}>
          RESTART STAGE
        </button>
        <button type="button" className="btn-pixel btn-danger px-4 py-3 text-[9px] sm:text-[11px]" onClick={onQuit}>
          QUIT
        </button>
      </div>
      <KeyHint>
        <span>ESC / P — RESUME</span>
        <span>M — SOUND</span>
      </KeyHint>
    </Shell>
  );
}

export function ClearOverlay({ summary, onNext }: { summary: StageSummary; onNext: () => void }) {
  const { stage, score, hp, lives, time, nextStage } = summary;
  return (
    <Shell>
      <div className="text-[8px] tracking-[0.3em] text-cyan-300 sm:text-[10px]">STAGE {pad(stage, 2)} COMPLETE</div>
      <div className="logo-text logo-hero text-[clamp(20px,4.8vw,44px)]">STAGE CLEAR!</div>
      <div className="ov-stats grid grid-cols-2 gap-x-6 gap-y-2 text-left text-[8px] text-white/60 sm:gap-x-10 sm:text-[10px]">
        <span>SCORE</span>
        <span className="text-right text-yellow-200">{pad(score, 6)}</span>
        <span>TIME</span>
        <span className="text-right text-cyan-200">{fmtTime(time)}</span>
        <span>ARMOR</span>
        <span className="text-right text-pink-300">
          {Math.max(0, hp)} / {MAX_HP}
        </span>
        <span>LIVES</span>
        <span className="text-right text-emerald-300">×{lives}</span>
      </div>
      <div className="ov-next text-[7px] text-white/55 sm:text-[9px]">NEXT: STAGE {pad(nextStage, 2)} — LONGER · FASTER · MEANER</div>
      <button type="button" className="btn-pixel px-5 py-3 text-[10px] sm:px-7 sm:py-4 sm:text-[13px]" onClick={onNext}>
        NEXT STAGE ▶
      </button>
      <div className="ov-keys blink hidden text-[8px] text-yellow-200 sm:block">PRESS ENTER TO CONTINUE</div>
    </Shell>
  );
}

export function GameOverOverlay({
  score,
  hi,
  stage,
  unlocked,
  onContinue,
  onMenu,
}: {
  score: number;
  hi: number;
  stage: number;
  unlocked: boolean;
  onContinue: () => void;
  onMenu: () => void;
}) {
  const isRecord = score > 0 && score >= hi;
  return (
    <Shell>
      <div className="text-[8px] tracking-[0.3em] text-red-400 sm:text-[10px]">STAGE {pad(stage, 2)} — MISSION FAILED</div>
      <div className="logo-text logo-hero text-[clamp(22px,5.4vw,50px)]">GAME OVER</div>
      <div className="ov-stats grid grid-cols-2 gap-x-6 gap-y-2 text-left text-[8px] text-white/60 sm:gap-x-10 sm:text-[10px]">
        <span>SCORE</span>
        <span className="text-right text-yellow-200">{pad(score, 6)}</span>
        <span>HI-SCORE</span>
        <span className="text-right text-cyan-200">{pad(hi, 6)}</span>
      </div>
      {isRecord ? <div className="blink text-[8px] text-yellow-200 sm:text-[10px]">★ NEW RECORD ★</div> : null}
      <div className="mt-1 flex flex-col items-stretch gap-2.5 sm:flex-row sm:items-center sm:gap-3">
        <button
          type="button"
          className={`btn-pixel px-5 py-3 text-[10px] sm:text-[12px] ${unlocked ? "" : "opacity-60"}`}
          onClick={onContinue}
        >
          ↻ CONTINUE
        </button>
        <button type="button" className="btn-pixel btn-ghost px-5 py-3 text-[10px] sm:text-[12px]" onClick={onMenu}>
          MAIN MENU
        </button>
      </div>
      <KeyHint>
        <span>ENTER — CONTINUE (SCORE KEPT, 3 LIVES)</span>
      </KeyHint>
    </Shell>
  );
}
