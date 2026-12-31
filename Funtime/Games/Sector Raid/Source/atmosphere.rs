use crate::types::{GfxSettings, TimeMode, WeatherMode};

pub type Rgb = [f32; 3];

#[derive(Clone, Copy)]
struct Keyframe {
    t: f32,
    ambient: Rgb,
    sun: Rgb,
    elev: f32,
    x: f32,
    sky: Rgb,
    night: f32,
}

const KEYS: &[Keyframe] = &[
    Keyframe { t: 0.0, ambient: [0.72, 0.62, 0.66], sun: [0.55, 0.32, 0.2], elev: 0.15, x: 0.08, sky: [1.05, 0.85, 0.85], night: 0.3 },
    Keyframe { t: 0.14, ambient: [0.9, 0.9, 0.92], sun: [0.3, 0.27, 0.2], elev: 0.6, x: 0.25, sky: [1.0, 1.0, 1.0], night: 0.0 },
    Keyframe { t: 0.36, ambient: [0.95, 0.95, 0.95], sun: [0.25, 0.24, 0.2], elev: 1.0, x: 0.55, sky: [1.0, 1.0, 1.0], night: 0.0 },
    Keyframe { t: 0.56, ambient: [0.78, 0.62, 0.6], sun: [0.65, 0.35, 0.12], elev: 0.14, x: 0.86, sky: [1.12, 0.78, 0.66], night: 0.25 },
    Keyframe { t: 0.66, ambient: [0.66, 0.62, 0.84], sun: [0.18, 0.14, 0.3], elev: 0.1, x: 0.93, sky: [0.62, 0.52, 0.8], night: 0.7 },
    Keyframe { t: 0.82, ambient: [0.74, 0.78, 0.98], sun: [0.12, 0.18, 0.3], elev: 0.8, x: 0.7, sky: [0.55, 0.62, 0.9], night: 1.0 },
    Keyframe { t: 1.0, ambient: [0.72, 0.62, 0.66], sun: [0.55, 0.32, 0.2], elev: 0.15, x: 0.08, sky: [1.05, 0.85, 0.85], night: 0.3 },
];

const CYCLE: f32 = 240.0;
const START: [f32; 5] = [0.14, 0.66, 0.56, 0.36, 0.5];

fn mix(a: f32, b: f32, k: f32) -> f32 {
    a + (b - a) * k
}

fn mix3(a: Rgb, b: Rgb, k: f32) -> Rgb {
    [mix(a[0], b[0], k), mix(a[1], b[1], k), mix(a[2], b[2], k)]
}

#[derive(Debug, Clone, Copy)]
pub struct Sky {
    pub ambient: Rgb,
    pub sun: Rgb,
    pub elev: f32,
    pub sun_x: f32,
    pub tint: Rgb,
    pub night: f32,
    pub rain: f32,
    pub snow: f32,
    pub fog: f32,
    pub wet: f32,
    pub cover: f32,
    pub wind: f32,
}

#[derive(Debug, Clone)]
pub struct Atmosphere {
    rain: f32,
    snow: f32,
    fog: f32,
    wet: f32,
    cover: f32,
    last: f32,
}

impl Default for Atmosphere {
    fn default() -> Self {
        Self {
            rain: 0.0,
            snow: 0.0,
            fog: 0.0,
            wet: 0.0,
            cover: 0.0,
            last: 0.0,
        }
    }
}

impl Atmosphere {
    pub fn update(&mut self, time: f32, theme: usize, gfx: &GfxSettings) -> Sky {
        let dt = (time - self.last).clamp(0.0, 0.1);
        self.last = time;

        let t = match gfx.time {
            TimeMode::Day => 0.3,
            TimeMode::Sunset => 0.56,
            TimeMode::Night => 0.82,
            TimeMode::Auto => (START[theme % 5] + time / CYCLE) % 1.0,
        };

        let mut i = 0;
        while i < KEYS.len() - 2 && t > KEYS[i + 1].t {
            i += 1;
        }
        let a = KEYS[i];
        let b = KEYS[i + 1];
        let k = (t - a.t) / (b.t - a.t);

        let kind = match gfx.weather {
            WeatherMode::Auto => {
                if theme % 5 == 0 {
                    if time % 90.0 > 45.0 { WeatherMode::Rain } else { WeatherMode::Clear }
                } else if theme % 5 == 1 {
                    WeatherMode::Rain
                } else if theme % 5 == 3 {
                    WeatherMode::Snow
                } else {
                    WeatherMode::Clear
                }
            }
            w => w,
        };

        let ease = |v: f32, target: f32, rate: f32| -> f32 {
            if v < target {
                (v + rate * dt).min(target)
            } else {
                (v - rate * dt).max(target)
            }
        };

        self.rain = ease(self.rain, if kind == WeatherMode::Rain { 1.0 } else { 0.0 }, 0.25);
        self.snow = ease(self.snow, if kind == WeatherMode::Snow { 1.0 } else { 0.0 }, 0.25);
        let target_fog = match kind {
            WeatherMode::Fog => 1.0,
            WeatherMode::Rain => 0.45,
            WeatherMode::Snow => 0.35,
            _ => 0.12,
        };
        self.fog = ease(self.fog, target_fog, 0.2);
        self.wet = ease(self.wet, if kind == WeatherMode::Rain { 1.0 } else { 0.0 }, if kind == WeatherMode::Rain { 0.2 } else { 0.05 });
        self.cover = ease(self.cover, if kind == WeatherMode::Snow { 1.0 } else { 0.0 }, 0.08);

        let dull = 1.0 - 0.25 * self.rain.max(self.snow * 0.5);
        let sun = mix3(a.sun, b.sun, k);

        Sky {
            ambient: mix3(a.ambient, b.ambient, k),
            sun: [sun[0] * dull, sun[1] * dull, sun[2] * dull],
            elev: mix(a.elev, b.elev, k),
            sun_x: mix(a.x, b.x, k),
            tint: mix3(a.sky, b.sky, k),
            night: mix(a.night, b.night, k),
            wind: -28.0 - 30.0 * (time * 0.23).sin() - 40.0 * self.rain,
            rain: self.rain,
            snow: self.snow,
            fog: self.fog,
            wet: self.wet,
            cover: self.cover,
        }
    }
}
