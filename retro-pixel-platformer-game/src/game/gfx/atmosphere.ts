// Time of day and weather. Purely visual: the simulation never reads this.

import { gfx } from "./settings";

export type RGB = [number, number, number];

interface Key {
  t: number;
  ambient: RGB;
  sun: RGB;
  elev: number; // sun/moon height, 0 = horizon
  x: number; // screen position of the sun/moon, 0..1
  sky: RGB; // tint applied to the painted background
  night: number;
}

const KEYS: Key[] = [
  { t: 0.0, ambient: [0.72, 0.62, 0.66], sun: [0.55, 0.32, 0.2], elev: 0.15, x: 0.08, sky: [1.05, 0.85, 0.85], night: 0.3 }, // sunrise
  { t: 0.14, ambient: [0.9, 0.9, 0.92], sun: [0.3, 0.27, 0.2], elev: 0.6, x: 0.25, sky: [1, 1, 1], night: 0 }, // morning
  { t: 0.36, ambient: [0.95, 0.95, 0.95], sun: [0.25, 0.24, 0.2], elev: 1.0, x: 0.55, sky: [1, 1, 1], night: 0 }, // afternoon
  { t: 0.56, ambient: [0.78, 0.62, 0.6], sun: [0.65, 0.35, 0.12], elev: 0.14, x: 0.86, sky: [1.12, 0.78, 0.66], night: 0.25 }, // sunset
  { t: 0.66, ambient: [0.66, 0.62, 0.84], sun: [0.18, 0.14, 0.3], elev: 0.1, x: 0.93, sky: [0.62, 0.52, 0.8], night: 0.7 }, // twilight
  { t: 0.82, ambient: [0.74, 0.78, 0.98], sun: [0.12, 0.18, 0.3], elev: 0.8, x: 0.7, sky: [0.55, 0.62, 0.9], night: 1 }, // moonlit night
  { t: 1.0, ambient: [0.72, 0.62, 0.66], sun: [0.55, 0.32, 0.2], elev: 0.15, x: 0.08, sky: [1.05, 0.85, 0.85], night: 0.3 },
];

const CYCLE = 240; // seconds for a full day
const START = [0.14, 0.66, 0.56, 0.36, 0.5]; // where each theme's day begins

const mix = (a: number, b: number, k: number) => a + (b - a) * k;
const mix3 = (a: RGB, b: RGB, k: number): RGB => [mix(a[0], b[0], k), mix(a[1], b[1], k), mix(a[2], b[2], k)];

export interface Sky {
  ambient: RGB;
  sun: RGB;
  elev: number;
  sunX: number;
  tint: RGB;
  night: number;
  rain: number;
  snow: number;
  fog: number;
  wet: number;
  cover: number; // settled snow
  wind: number; // pixels per second, negative = leftwards
}

export class Atmosphere {
  private state = { rain: 0, snow: 0, fog: 0, wet: 0, cover: 0 };
  private last = 0;

  update(time: number, theme: number): Sky {
    const dt = Math.min(0.1, Math.max(0, time - this.last));
    this.last = time;
    const t =
      gfx.time === "day" ? 0.3 : gfx.time === "sunset" ? 0.56 : gfx.time === "night" ? 0.82 : (START[theme % 5] + time / CYCLE) % 1;
    let i = 0;
    while (i < KEYS.length - 2 && t > KEYS[i + 1].t) i++;
    const a = KEYS[i];
    const b = KEYS[i + 1];
    const k = (t - a.t) / (b.t - a.t);

    let kind = gfx.weather;
    if (kind === "auto") {
      if (theme === 0) kind = time % 90 > 45 ? "rain" : "clear"; // showers roll through the hills
      else kind = theme === 1 ? "rain" : theme === 3 ? "snow" : "clear";
    }
    const s = this.state;
    const ease = (v: number, target: number, rate: number) => (v < target ? Math.min(target, v + rate * dt) : Math.max(target, v - rate * dt));
    s.rain = ease(s.rain, kind === "rain" ? 1 : 0, 0.25);
    s.snow = ease(s.snow, kind === "snow" ? 1 : 0, 0.25);
    s.fog = ease(s.fog, kind === "fog" ? 1 : kind === "rain" ? 0.45 : kind === "snow" ? 0.35 : 0.12, 0.2);
    s.wet = ease(s.wet, kind === "rain" ? 1 : 0, kind === "rain" ? 0.2 : 0.05); // dries slowly
    s.cover = ease(s.cover, kind === "snow" ? 1 : 0, 0.08);

    // rain and cloud soften the direct light
    const dull = 1 - 0.25 * Math.max(s.rain, s.snow * 0.5);
    const sun = mix3(a.sun, b.sun, k);
    return {
      ambient: mix3(a.ambient, b.ambient, k),
      sun: [sun[0] * dull, sun[1] * dull, sun[2] * dull],
      elev: mix(a.elev, b.elev, k),
      sunX: mix(a.x, b.x, k),
      tint: mix3(a.sky, b.sky, k),
      night: mix(a.night, b.night, k),
      wind: -28 - 30 * Math.sin(time * 0.23) - 40 * s.rain,
      ...s,
    };
  }
}
