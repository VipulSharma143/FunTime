import { useCallback, useState } from "react";
import type { InputState } from "../game/types";

type HoldKey = "left" | "right" | "jump" | "fire";

interface PadProps {
  input: InputState;
  onJump: () => void;
}

function Chevron({ dir }: { dir: "left" | "right" }) {
  return (
    <svg viewBox="0 0 12 12" width="22" height="22" fill="currentColor" aria-hidden="true" className="drop-shadow-[0_2px_0_rgba(0,0,0,0.45)]">
      {dir === "left" ? <path d="M8.5 1.5L3 6l5.5 4.5V8.2L5.9 6l2.6-2.2z" /> : <path d="M3.5 1.5L9 6l-5.5 4.5V8.2L6.1 6 3.5 3.8z" />}
    </svg>
  );
}

export function TouchControls({ input, onJump }: PadProps) {
  const [pressed, setPressed] = useState<Record<HoldKey, boolean>>({ left: false, right: false, jump: false, fire: false });

  const release = useCallback(
    (key: HoldKey) => {
      input[key] = false;
      setPressed((p) => (p[key] ? { ...p, [key]: false } : p));
    },
    [input]
  );

  const hold = useCallback(
    (key: HoldKey) => (e: React.PointerEvent<HTMLButtonElement>) => {
      e.preventDefault();
      e.stopPropagation();
      const el = e.currentTarget;
      try {
        el.setPointerCapture(e.pointerId);
      } catch {
        /* older browsers */
      }
      input[key] = true;
      if (key === "jump") onJump();
      setPressed((p) => ({ ...p, [key]: true }));
    },
    [input, onJump]
  );

  const bind = (key: HoldKey) => ({
    onPointerDown: hold(key),
    onPointerUp: () => release(key),
    onPointerCancel: () => release(key),
    onLostPointerCapture: () => release(key),
    onContextMenu: (e: React.MouseEvent) => e.preventDefault(),
    onDragStart: (e: React.DragEvent) => e.preventDefault(),
  });

  return (
    <div className="touch-controls mt-3 flex w-full max-w-[1180px] select-none items-center justify-between gap-3 sm:mt-4">
      {/* movement pad */}
      <div className="flex items-center gap-2 sm:gap-3">
        <button type="button" aria-label="Move left" className={`pad-btn h-16 w-[4.5rem] sm:h-[4.75rem] sm:w-24 ${pressed.left ? "pressed" : ""}`} {...bind("left")}>
          <Chevron dir="left" />
        </button>
        <button type="button" aria-label="Move right" className={`pad-btn h-16 w-[4.5rem] sm:h-[4.75rem] sm:w-24 ${pressed.right ? "pressed" : ""}`} {...bind("right")}>
          <Chevron dir="right" />
        </button>
      </div>

      <div className="play-hint hidden flex-col items-center gap-1 font-pixel text-[8px] leading-[1.7] text-white/35 lg:flex">
        <span>TOUCH CONTROLS</span>
        <span className="text-white/20">HOLD TO MOVE · TAP TO JUMP</span>
      </div>

      {/* action buttons */}
      <div className="flex items-end gap-2 sm:gap-3">
        <button type="button" aria-label="Jump" className={`pad-btn pad-jump h-16 w-20 flex-col gap-1 sm:h-[4.75rem] sm:w-24 ${pressed.jump ? "pressed" : ""}`} {...bind("jump")}>
          <svg viewBox="0 0 12 12" width="18" height="18" fill="currentColor" aria-hidden="true">
            <path d="M6 1l4.5 5H8v5H4V6H1.5z" />
          </svg>
          <span className="font-pixel text-[7px] sm:text-[8px]">JUMP</span>
        </button>
        <button type="button" aria-label="Fire" className={`pad-btn pad-fire h-16 w-16 flex-col gap-1 sm:h-[4.75rem] sm:w-[4.75rem] ${pressed.fire ? "pressed" : ""}`} {...bind("fire")}>
          <svg viewBox="0 0 12 12" width="18" height="18" fill="currentColor" aria-hidden="true">
            <circle cx="6" cy="6" r="3.2" />
            <path d="M6 0h1v3H6zM6 9h1v3H6zM0 5.5h3v1H0zM9 5.5h3v1H9z" />
          </svg>
          <span className="font-pixel text-[7px] sm:text-[8px]">FIRE</span>
        </button>
      </div>
    </div>
  );
}
