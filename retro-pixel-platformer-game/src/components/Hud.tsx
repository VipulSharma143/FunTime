import { MAX_HP, WEAPON_INFO } from "../game/constants";
import { ICONS } from "../game/sprites";
import type { HudState } from "../game/types";

export function pad(n: number, len: number): string {
  return Math.max(0, Math.floor(n)).toString().padStart(len, "0");
}

export function fmtTime(sec: number): string {
  const s = Math.max(0, Math.floor(sec));
  const m = Math.floor(s / 60);
  return `${m.toString().padStart(2, "0")}:${(s % 60).toString().padStart(2, "0")}`;
}

/** Renders a 5x5-ish bitmap icon as crisp SVG rects. */
function PixelIcon({ rows, size, color }: { rows: string[]; size: number; color: string }) {
  const h = rows.length;
  const w = rows[0]?.length ?? 5;
  return (
    <svg viewBox={`0 0 ${w} ${h}`} width={size} height={size} shapeRendering="crispEdges" aria-hidden="true" className="shrink-0">
      {rows.flatMap((row, y) =>
        row.split("").map((c, x) =>
          c === "#" ? <rect key={`${x}-${y}`} x={x} y={y} width={1} height={1} fill={color} /> : null
        )
      )}
    </svg>
  );
}

const HEART = ICONS.heart;
const HERO_FACE = [".kkkk.", "krrrrk", "kssssk", "kspspk", "kssssk", "kwwwwk"];

function IconButton({
  onClick,
  label,
  children,
}: {
  onClick: () => void;
  label: string;
  children: React.ReactNode;
}) {
  return (
    <button
      type="button"
      aria-label={label}
      title={label}
      onPointerDown={(e) => {
        e.preventDefault();
        e.stopPropagation();
        onClick();
      }}
      className="pointer-events-auto flex h-7 w-7 items-center justify-center rounded-md border-2 border-[#08060f] bg-[#2b2450]/90 text-[#e9e6f7] shadow-[0_3px_0_#0b0816] transition active:translate-y-[2px] active:shadow-[0_1px_0_#0b0816] sm:h-8 sm:w-8"
    >
      {children}
    </button>
  );
}

export function Hud({
  hud,
  muted,
  onPause,
  onToggleMute,
}: {
  hud: HudState;
  muted: boolean;
  onPause: () => void;
  onToggleMute: () => void;
}) {
  const weapon = WEAPON_INFO[hud.weapon];
  const title = hud.mode === "title";
  const active = hud.mode === "playing" || hud.mode === "paused" || hud.mode === "clear";
  const bossPct = hud.bossActive ? Math.max(0, Math.min(1, hud.bossHp / Math.max(1, hud.bossMax))) : 0;

  return (
    <div className="pointer-events-none absolute inset-0 z-20 select-none font-pixel">
      {/* stage progress rail */}
      {title ? null : (
        <div className="absolute inset-x-0 top-0 h-[3px] bg-[#0b0814]/70">
          <div
            className="h-full bg-gradient-to-r from-cyan-400 via-cyan-300 to-white transition-[width] duration-300 ease-out"
            style={{ width: `${Math.round((active ? hud.progress : 0) * 100)}%` }}
          />
        </div>
      )}

      {/* top-left: score block */}
      {title ? null : (
      <div className="hud-text absolute left-2 top-2 flex flex-col gap-1 sm:left-3 sm:top-3">
        <div className="flex items-baseline gap-1.5">
          <span className="text-[7px] text-cyan-300 sm:text-[9px]">SCORE</span>
          <span className="text-[11px] leading-none text-white sm:text-base">{pad(hud.score, 6)}</span>
        </div>
        <div className="flex items-baseline gap-1.5">
          <span className="text-[7px] text-yellow-300/80 sm:text-[8px]">HI</span>
          <span className="text-[8px] leading-none text-yellow-200 sm:text-[10px]">{pad(hud.hi, 6)}</span>
        </div>
        <div className="mt-0.5 flex items-center gap-1">
          {Array.from({ length: Math.min(MAX_HP, hud.maxHp) }, (_, i) => i).map((i) => (
            <PixelIcon key={i} rows={HEART} size={11} color={i < hud.hp ? "#ff5d6c" : "#3a3355"} />
          ))}
          {hud.shield ? <span className="ml-1 text-[7px] text-emerald-300 sm:text-[8px]">SHIELD</span> : null}
        </div>
      </div>
      )}

      {/* top-right: lives + system buttons */}
      <div className="absolute right-2 top-2 flex flex-col items-end gap-1.5 sm:right-3 sm:top-3">
        <div className="flex items-center gap-2">
          {title ? null : (
            <div className="hud-text flex items-center gap-1">
              <PixelIcon rows={HERO_FACE} size={15} color="#ffb3a0" />
              <span className="text-[9px] text-white sm:text-[11px]">×{Math.max(0, hud.lives)}</span>
            </div>
          )}
          <div className="flex items-center gap-1.5">
            <IconButton onClick={onPause} label={hud.mode === "paused" ? "Resume" : "Pause"}>
              {hud.mode === "paused" ? (
                <svg viewBox="0 0 10 10" width="10" height="10" fill="currentColor" aria-hidden="true">
                  <path d="M2 1h2.4v8H2zM5.6 1H8v8H5.6z" />
                </svg>
              ) : (
                <svg viewBox="0 0 10 10" width="10" height="10" fill="currentColor" aria-hidden="true">
                  <path d="M2 1l6 4-6 4z" />
                </svg>
              )}
            </IconButton>
            <IconButton onClick={onToggleMute} label={muted ? "Unmute sound" : "Mute sound"}>
              <svg viewBox="0 0 12 12" width="12" height="12" fill="currentColor" aria-hidden="true">
                <path d="M1 4h2l3-2.6v9.2L3 8H1z" />
                {muted ? (
                  <path d="M8.2 3.6l.9-.9L11.5 5.1 10.6 6 8.2 3.6zM10.6 6l1.9 2.4-.9.9L8.2 6.6z" />
                ) : (
                  <path d="M7.6 3.2l.9-.7a4.4 4.4 0 010 6l-.9-.7a3.2 3.2 0 000-4.6zM9.4 1.6l.8-.8a7 7 0 010 9.4l-.8-.8a5.8 5.8 0 000-7.8z" />
                )}
              </svg>
            </IconButton>
          </div>
        </div>
        {title ? null : (
        <div className="hud-text flex items-center gap-1.5">
          <span
            className="rounded-sm border-2 border-[#08060f] px-1.5 py-0.5 text-[7px] leading-none sm:text-[8px]"
            style={{ color: "#08060f", background: weapon.color }}
          >
            {weapon.label}
          </span>
          {hud.rapid ? (
            <span className="rounded-sm border-2 border-[#08060f] bg-[#ff8ad8] px-1.5 py-0.5 text-[7px] leading-none text-[#2a0d24] sm:text-[8px]">
              RAPID
            </span>
          ) : null}
        </div>
        )}
      </div>

      {/* stage label, bottom-left of the HUD */}
      {title ? null : (
      <div className="hud-text absolute bottom-2 left-2 flex items-center gap-2 sm:bottom-3 sm:left-3">
        <span className="rounded-sm border-2 border-[#08060f] bg-[#161028]/85 px-1.5 py-0.5 text-[7px] text-cyan-200 sm:text-[9px]">
          STAGE {pad(hud.stage, 2)}
        </span>
        {hud.checkpoint ? <span className="text-[7px] text-emerald-300 sm:text-[8px]">✓ CHECKPOINT</span> : null}
      </div>
      )}

      {/* boss health bar */}
      {hud.bossActive ? (
        <div className="absolute left-1/2 top-[7%] w-[52%] -translate-x-1/2 sm:top-[8%]">
          <div className="hud-text mb-1 flex items-center justify-between text-[7px] text-red-300 sm:text-[9px]">
            <span>{hud.bossName}</span>
            <span className="text-yellow-200">BOSS</span>
          </div>
          <div className="border-[3px] border-[#08060f] bg-[#1a0f1c] p-[2px]">
            <div className="h-2 w-full bg-[#2a0f1a] sm:h-3">
              <div
                className="h-full transition-[width] duration-150 ease-out"
                style={{
                  width: `${bossPct * 100}%`,
                  background:
                    bossPct > 0.6
                      ? "linear-gradient(#ffe45c,#ff9a3c)"
                      : bossPct > 0.3
                        ? "linear-gradient(#ffb347,#ff5d3c)"
                        : "linear-gradient(#ff6b7a,#ff2e4d)",
                }}
              />
            </div>
          </div>
        </div>
      ) : null}
    </div>
  );
}
