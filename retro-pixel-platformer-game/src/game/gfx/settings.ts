// Graphics options and presets. Saved under their own key, apart from the hi-score.

export type Preset = "low" | "medium" | "high" | "ultra" | "cinematic";

export interface GfxSettings {
  preset: Preset | "custom";
  scale: number; // render resolution multiplier over 480x270
  lights: number; // max dynamic lights (0 = flat lighting)
  shadows: number; // ray-march steps (0 = off)
  softness: number; // 0..1
  gi: boolean;
  ao: boolean;
  reflections: boolean;
  water: boolean;
  fog: boolean;
  particles: number; // 0..1 density
  materials: boolean; // derived normals + specular
  bloom: boolean;
  hdr: boolean;
  dof: boolean;
  motionBlur: boolean;
  shafts: boolean;
  flare: boolean;
  grain: boolean;
  chroma: boolean;
  vignette: boolean;
  sharpen: boolean;
  scanlines: boolean;
  post: boolean; // master switch for the post-process effects and grading
  aa: boolean;
  dynamicRes: boolean;
  fpsLimit: number; // 0 = follow the display
  brightness: number;
  contrast: number;
  gamma: number;
  exposure: number;
  time: "auto" | "day" | "sunset" | "night";
  weather: "auto" | "clear" | "rain" | "snow" | "fog";
}

const BASE: GfxSettings = {
  preset: "high",
  scale: 2, lights: 16, shadows: 16, softness: 0.5, gi: true, ao: true, reflections: true, water: true, fog: true,
  particles: 0.7, materials: true, bloom: true, hdr: true, dof: true, motionBlur: false, shafts: false, flare: false,
  grain: false, chroma: false, vignette: true, sharpen: false, scanlines: true, post: true, aa: false,
  dynamicRes: true, fpsLimit: 0, brightness: 0, contrast: 1, gamma: 1, exposure: 1, time: "auto", weather: "auto",
};

export const PRESETS: Record<Preset, Partial<GfxSettings>> = {
  low: { scale: 1, lights: 0, shadows: 0, gi: false, ao: false, reflections: false, water: false, fog: false, particles: 0.25, materials: false, hdr: false, bloom: false, dof: false },
  medium: { scale: 2, lights: 8, shadows: 0, ao: false, dof: false, particles: 0.5 },
  high: {},
  ultra: { scale: 3, lights: 24, shadows: 28, particles: 1, shafts: true, sharpen: true },
  cinematic: { scale: 3, lights: 24, shadows: 32, softness: 0.8, particles: 1, shafts: true, flare: true, grain: true, chroma: true, motionBlur: true },
};

const KEY = "pixelraid.gfx";

export function applyPreset(current: GfxSettings, preset: Preset): GfxSettings {
  // picture adjustments and time/weather are the player's taste, so presets keep them
  const { brightness, contrast, gamma, exposure, time, weather, fpsLimit } = current;
  return { ...BASE, ...PRESETS[preset], preset, brightness, contrast, gamma, exposure, time, weather, fpsLimit };
}

export function loadSettings(): GfxSettings {
  try {
    return { ...BASE, ...JSON.parse(localStorage.getItem(KEY) ?? "{}") };
  } catch {
    return { ...BASE };
  }
}

/** Live object read by the renderer every frame. */
export const gfx: GfxSettings = loadSettings();

export function updateSettings(next: GfxSettings): void {
  Object.assign(gfx, next);
  try {
    localStorage.setItem(KEY, JSON.stringify(gfx));
  } catch {
    /* ignore */
  }
}
