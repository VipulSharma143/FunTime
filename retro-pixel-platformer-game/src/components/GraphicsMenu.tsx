import { useState } from "react";
import { applyPreset, gfx, updateSettings, type GfxSettings, type Preset } from "../game/gfx/settings";

type Key = keyof GfxSettings;
type Row =
  | { key: Key; label: string; choices: [string, string | number][] }
  | { key: Key; label: string; range: [number, number] }
  | { key: Key; label: string; toggle: true };

const ROWS: Row[] = [
  { key: "scale", label: "Render resolution", choices: [["480×270", 1], ["960×540", 2], ["1440×810", 3]] },
  { key: "lights", label: "Lighting quality", choices: [["Off", 0], ["Low", 8], ["High", 16], ["Max", 24]] },
  { key: "shadows", label: "Shadow quality", choices: [["Off", 0], ["Medium", 16], ["High", 28], ["Max", 32]] },
  { key: "softness", label: "Shadow softness", range: [0, 1] },
  { key: "particles", label: "Particle quality", choices: [["Low", 0.25], ["Medium", 0.5], ["High", 0.7], ["Max", 1]] },
  { key: "fpsLimit", label: "Frame-rate limit", choices: [["Display", 0], ["60", 60], ["30", 30]] },
  { key: "time", label: "Time of day", choices: [["Cycle", "auto"], ["Day", "day"], ["Sunset", "sunset"], ["Night", "night"]] },
  { key: "weather", label: "Weather", choices: [["By stage", "auto"], ["Clear", "clear"], ["Rain", "rain"], ["Snow", "snow"], ["Fog", "fog"]] },
  { key: "gi", label: "Bounce light (GI)", toggle: true },
  { key: "ao", label: "Ambient occlusion", toggle: true },
  { key: "materials", label: "Surface detail", toggle: true },
  { key: "reflections", label: "Reflections", toggle: true },
  { key: "water", label: "Water", toggle: true },
  { key: "fog", label: "Volumetric fog", toggle: true },
  { key: "post", label: "Post-processing", toggle: true },
  { key: "hdr", label: "HDR", toggle: true },
  { key: "bloom", label: "Bloom", toggle: true },
  { key: "dof", label: "Depth of field", toggle: true },
  { key: "motionBlur", label: "Motion blur", toggle: true },
  { key: "shafts", label: "Light shafts", toggle: true },
  { key: "flare", label: "Lens flare", toggle: true },
  { key: "vignette", label: "Vignette", toggle: true },
  { key: "grain", label: "Film grain", toggle: true },
  { key: "chroma", label: "Chromatic aberration", toggle: true },
  { key: "sharpen", label: "Sharpening", toggle: true },
  { key: "aa", label: "Anti-aliasing", toggle: true },
  { key: "scanlines", label: "Scanlines", toggle: true },
  { key: "dynamicRes", label: "Auto resolution", toggle: true },
  { key: "exposure", label: "Exposure", range: [0.6, 1.5] },
  { key: "brightness", label: "Brightness", range: [-0.2, 0.2] },
  { key: "contrast", label: "Contrast", range: [0.7, 1.4] },
  { key: "gamma", label: "Gamma", range: [0.7, 1.5] },
];

const PRESET_NAMES: Preset[] = ["low", "medium", "high", "ultra", "cinematic"];
const KEEP_PRESET: Key[] = ["time", "weather", "fpsLimit", "exposure", "brightness", "contrast", "gamma"];

export function GraphicsMenu({ onChange, onClose }: { onChange: () => void; onClose: () => void }) {
  const [s, setS] = useState<GfxSettings>({ ...gfx });

  const commit = (next: GfxSettings) => {
    updateSettings(next);
    setS(next);
    onChange();
  };
  const set = (key: Key, value: string | number | boolean) =>
    commit({ ...s, [key]: value, preset: KEEP_PRESET.includes(key) ? s.preset : "custom" });

  return (
    <div className="fixed inset-0 z-50 flex items-center justify-center bg-[#06040e]/80 p-3 font-pixel" role="dialog" aria-label="Graphics settings">
      <div className="flex max-h-full w-full max-w-[720px] flex-col gap-3 rounded-xl border-4 border-[#1b1433] bg-[#0e0b1c] p-4 text-[8px] text-white/75">
        <div className="flex items-center justify-between">
          <span className="text-[10px] text-yellow-200">GRAPHICS</span>
          <button type="button" className="btn-pixel px-3 py-2 text-[8px]" onClick={onClose}>
            DONE
          </button>
        </div>
        <div className="flex flex-wrap gap-2">
          {PRESET_NAMES.map((p) => (
            <button
              key={p}
              type="button"
              aria-pressed={s.preset === p}
              onClick={() => commit(applyPreset(s, p))}
              className={`rounded border-2 border-[#08060f] px-2 py-1.5 uppercase ${s.preset === p ? "bg-yellow-300 text-[#08060f]" : "bg-[#2b2450]"}`}
            >
              {p}
            </button>
          ))}
        </div>
        <div className="grid grid-cols-1 gap-x-6 gap-y-2 overflow-y-auto pr-1 sm:grid-cols-2">
          {ROWS.map((r) => (
            <label key={r.key} className="flex items-center justify-between gap-2">
              <span>{r.label}</span>
              {"toggle" in r ? (
                <input type="checkbox" checked={s[r.key] as boolean} onChange={(e) => set(r.key, e.target.checked)} />
              ) : "range" in r ? (
                <input type="range" min={r.range[0]} max={r.range[1]} step={0.01} value={s[r.key] as number} onChange={(e) => set(r.key, Number(e.target.value))} />
              ) : (
                <select
                  className="rounded border border-white/20 bg-[#161028] p-1"
                  value={String(s[r.key])}
                  onChange={(e) => set(r.key, r.choices.find((c) => String(c[1]) === e.target.value)![1])}
                >
                  {r.choices.map(([name, v]) => (
                    <option key={name} value={String(v)}>
                      {name}
                    </option>
                  ))}
                </select>
              )}
            </label>
          ))}
        </div>
        <div className="text-[7px] text-white/40">V-Sync is always on: the browser controls it.</div>
      </div>
    </div>
  );
}
