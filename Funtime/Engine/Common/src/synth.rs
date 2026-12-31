use std::f32::consts::TAU;

use crate::constants::WeaponKind;
use funtime_utilities::FastRng;
use crate::types::AudioEvent;

pub const SAMPLE_RATE: u32 = 44100;

#[derive(Clone, Copy)]
enum Wave {
    Square,
    Triangle,
    Saw,
}

#[derive(Clone, Copy)]
struct ToneSpec {
    f: f32,
    f2: Option<f32>,
    dur: f32,
    wave: Wave,
    vol: f32,
    at: f32,
    attack: f32,
}

impl Default for ToneSpec {
    fn default() -> Self {
        Self {
            f: 440.0,
            f2: None,
            dur: 0.1,
            wave: Wave::Square,
            vol: 0.12,
            at: 0.0,
            attack: 0.005,
        }
    }
}

fn osc_sample(wave: Wave, phase: f32) -> f32 {
    let p = phase.rem_euclid(1.0);
    match wave {
        Wave::Square => if p < 0.5 { 1.0 } else { -1.0 },
        Wave::Triangle => 1.0 - 4.0 * (p - 0.5).abs(),
        Wave::Saw => 2.0 * p - 1.0,
    }
}

fn render_tone(buf: &mut [f32], t: &ToneSpec) {
    let start = (t.at * SAMPLE_RATE as f32).round() as usize;
    let count = ((t.dur + 0.01) * SAMPLE_RATE as f32).round() as usize;
    let f1 = t.f.max(20.0);
    let f2 = t.f2.unwrap_or(f1).max(20.0);
    let atk = t.attack.max(0.001);
    let mut phase = 0.0f32;

    for i in 0..count {
        let idx = start + i;
        if idx >= buf.len() {
            break;
        }
        let sec = i as f32 / SAMPLE_RATE as f32;
        if sec > t.dur {
            break;
        }
        let frac = (sec / t.dur).clamp(0.0, 1.0);
        let freq = if (f2 - f1).abs() < 0.01 {
            f1
        } else {
            f1 * (f2 / f1).powf(frac)
        };
        phase += freq / SAMPLE_RATE as f32;

        let env = if sec < atk {
            sec / atk
        } else {
            let decay_t = (sec - atk) / (t.dur - atk).max(0.001);
            (1.0 - decay_t).powf(2.2)
        };
        buf[idx] += osc_sample(t.wave, phase) * t.vol * env;
    }
}

fn render_noise_lp(buf: &mut [f32], dur: f32, vol: f32, at: f32, f1: f32, f2: f32, rng: &mut FastRng) {
    let start = (at * SAMPLE_RATE as f32).round() as usize;
    let count = (dur * SAMPLE_RATE as f32).round() as usize;
    let mut lp = 0.0f32;
    for i in 0..count {
        let idx = start + i;
        if idx >= buf.len() {
            break;
        }
        let sec = i as f32 / SAMPLE_RATE as f32;
        let frac = (sec / dur).clamp(0.0, 1.0);
        let cutoff = (f1 * (f2 / f1.max(20.0)).powf(frac)).clamp(40.0, 18000.0);
        let rc = 1.0 / (TAU * cutoff);
        let dt = 1.0 / SAMPLE_RATE as f32;
        let alpha = dt / (rc + dt);
        let white = rng.f32() * 2.0 - 1.0;
        lp += alpha * (white - lp);
        let env = (1.0 - frac).powf(2.0);
        buf[idx] += lp * vol * env;
    }
}

fn render_noise_hp(buf: &mut [f32], dur: f32, vol: f32, at: f32, cutoff: f32, rng: &mut FastRng) {
    let start = (at * SAMPLE_RATE as f32).round() as usize;
    let count = (dur * SAMPLE_RATE as f32).round() as usize;
    let rc = 1.0 / (TAU * cutoff);
    let dt = 1.0 / SAMPLE_RATE as f32;
    let alpha = rc / (rc + dt);
    let mut prev_x = 0.0f32;
    let mut prev_y = 0.0f32;

    for i in 0..count {
        let idx = start + i;
        if idx >= buf.len() {
            break;
        }
        let sec = i as f32 / SAMPLE_RATE as f32;
        let frac = (sec / dur).clamp(0.0, 1.0);
        let x = rng.f32() * 2.0 - 1.0;
        let y = alpha * (prev_y + x - prev_x);
        prev_x = x;
        prev_y = y;
        let env = (1.0 - frac).powf(2.2);
        buf[idx] += y * vol * env;
    }
}

pub fn encode_wav_i16(samples: &[f32], sample_rate: u32) -> Vec<u8> {
    let data_len = (samples.len() * 2) as u32;
    let total_len = 36 + data_len;
    let mut out = Vec::with_capacity(44 + data_len as usize);
    out.extend_from_slice(b"RIFF");
    out.extend_from_slice(&total_len.to_le_bytes());
    out.extend_from_slice(b"WAVE");
    out.extend_from_slice(b"fmt ");
    out.extend_from_slice(&16u32.to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes()); // PCM
    out.extend_from_slice(&1u16.to_le_bytes()); // mono
    out.extend_from_slice(&sample_rate.to_le_bytes());
    out.extend_from_slice(&(sample_rate * 2).to_le_bytes());
    out.extend_from_slice(&2u16.to_le_bytes());
    out.extend_from_slice(&16u16.to_le_bytes());
    out.extend_from_slice(b"data");
    out.extend_from_slice(&data_len.to_le_bytes());
    for &s in samples {
        let clamped = (s * 0.72).clamp(-0.98, 0.98);
        let v = (clamped * 32767.0).round() as i16;
        out.extend_from_slice(&v.to_le_bytes());
    }
    out
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SoundId {
    Start,
    Jump,
    ShootPulse,
    ShootSpread,
    ShootLaser,
    ShootEnemy,
    Hit,
    BossHit,
    Explode,
    ExplodeBig,
    PodBreak,
    Hurt,
    Death,
    Pickup,
    OneUp,
    Warning,
    StageClear,
    GameOver,
    Dash,
    ShieldBlock,
    Charge,
    BeamFire,
    BossRoar,
    MusicLoop,
}

impl SoundId {
    pub fn from_event(ev: AudioEvent) -> Option<Self> {
        match ev {
            AudioEvent::Start => Some(SoundId::Start),
            AudioEvent::Jump => Some(SoundId::Jump),
            AudioEvent::Shoot(WeaponKind::Pulse) => Some(SoundId::ShootPulse),
            AudioEvent::Shoot(WeaponKind::Spread) => Some(SoundId::ShootSpread),
            AudioEvent::Shoot(WeaponKind::Laser) => Some(SoundId::ShootLaser),
            AudioEvent::EnemyShoot => Some(SoundId::ShootEnemy),
            AudioEvent::Hit => Some(SoundId::Hit),
            AudioEvent::BossHit => Some(SoundId::BossHit),
            AudioEvent::Explode { big: false } => Some(SoundId::Explode),
            AudioEvent::Explode { big: true } => Some(SoundId::ExplodeBig),
            AudioEvent::PodBreak => Some(SoundId::PodBreak),
            AudioEvent::Hurt => Some(SoundId::Hurt),
            AudioEvent::Death => Some(SoundId::Death),
            AudioEvent::Pickup => Some(SoundId::Pickup),
            AudioEvent::OneUp => Some(SoundId::OneUp),
            AudioEvent::Warning => Some(SoundId::Warning),
            AudioEvent::StageClear => Some(SoundId::StageClear),
            AudioEvent::GameOver => Some(SoundId::GameOver),
            AudioEvent::Dash => Some(SoundId::Dash),
            AudioEvent::ShieldBlock => Some(SoundId::ShieldBlock),
            AudioEvent::Charge => Some(SoundId::Charge),
            AudioEvent::BeamFire => Some(SoundId::BeamFire),
            AudioEvent::BossRoar => Some(SoundId::BossRoar),
            _ => None,
        }
    }
}

pub struct SoundBank {
    pub wavs: Vec<(SoundId, Vec<u8>)>,
}

impl SoundBank {
    pub fn generate() -> Self {
        let mut rng = FastRng::new(0xC0FF_EE12_3456_789A);
        let mk = |sec: f32| vec![0.0f32; (sec * SAMPLE_RATE as f32).ceil() as usize];

        let mut list: Vec<(SoundId, Vec<u8>)> = Vec::new();

        // Jump
        {
            let mut b = mk(0.16);
            render_tone(&mut b, &ToneSpec { f: 330.0, f2: Some(720.0), dur: 0.13, wave: Wave::Square, vol: 0.16, ..Default::default() });
            list.push((SoundId::Jump, encode_wav_i16(&b, SAMPLE_RATE)));
        }
        // Shoot pulse
        {
            let mut b = mk(0.10);
            render_tone(&mut b, &ToneSpec { f: 900.0, f2: Some(300.0), dur: 0.07, wave: Wave::Square, vol: 0.13, ..Default::default() });
            list.push((SoundId::ShootPulse, encode_wav_i16(&b, SAMPLE_RATE)));
        }
        // Shoot spread
        {
            let mut b = mk(0.13);
            render_tone(&mut b, &ToneSpec { f: 520.0, f2: Some(190.0), dur: 0.10, wave: Wave::Square, vol: 0.14, ..Default::default() });
            render_noise_lp(&mut b, 0.06, 0.12, 0.0, 2400.0, 500.0, &mut rng);
            list.push((SoundId::ShootSpread, encode_wav_i16(&b, SAMPLE_RATE)));
        }
        // Shoot laser
        {
            let mut b = mk(0.14);
            render_tone(&mut b, &ToneSpec { f: 1500.0, f2: Some(420.0), dur: 0.11, wave: Wave::Saw, vol: 0.12, ..Default::default() });
            list.push((SoundId::ShootLaser, encode_wav_i16(&b, SAMPLE_RATE)));
        }
        // Enemy shoot
        {
            let mut b = mk(0.09);
            render_tone(&mut b, &ToneSpec { f: 780.0, f2: Some(260.0), dur: 0.07, wave: Wave::Square, vol: 0.08, ..Default::default() });
            list.push((SoundId::ShootEnemy, encode_wav_i16(&b, SAMPLE_RATE)));
        }
        // Hit
        {
            let mut b = mk(0.08);
            render_tone(&mut b, &ToneSpec { f: 260.0, f2: Some(120.0), dur: 0.05, wave: Wave::Square, vol: 0.11, ..Default::default() });
            render_noise_lp(&mut b, 0.04, 0.10, 0.0, 3000.0, 800.0, &mut rng);
            list.push((SoundId::Hit, encode_wav_i16(&b, SAMPLE_RATE)));
        }
        // Boss hit
        {
            let mut b = mk(0.09);
            render_tone(&mut b, &ToneSpec { f: 180.0, f2: Some(80.0), dur: 0.06, wave: Wave::Square, vol: 0.14, ..Default::default() });
            list.push((SoundId::BossHit, encode_wav_i16(&b, SAMPLE_RATE)));
        }
        // Explode
        {
            let mut b = mk(0.35);
            render_noise_lp(&mut b, 0.30, 0.32, 0.0, 2000.0, 90.0, &mut rng);
            render_tone(&mut b, &ToneSpec { f: 220.0, f2: Some(40.0), dur: 0.26, wave: Wave::Triangle, vol: 0.22, ..Default::default() });
            list.push((SoundId::Explode, encode_wav_i16(&b, SAMPLE_RATE)));
        }
        // Big explode
        {
            let mut b = mk(0.60);
            render_noise_lp(&mut b, 0.55, 0.48, 0.0, 1500.0, 90.0, &mut rng);
            render_tone(&mut b, &ToneSpec { f: 160.0, f2: Some(40.0), dur: 0.50, wave: Wave::Triangle, vol: 0.34, ..Default::default() });
            list.push((SoundId::ExplodeBig, encode_wav_i16(&b, SAMPLE_RATE)));
        }
        // Pod break
        {
            let mut b = mk(0.15);
            render_tone(&mut b, &ToneSpec { f: 880.0, f2: Some(1320.0), dur: 0.10, wave: Wave::Square, vol: 0.14, ..Default::default() });
            render_noise_lp(&mut b, 0.12, 0.15, 0.0, 2600.0, 400.0, &mut rng);
            list.push((SoundId::PodBreak, encode_wav_i16(&b, SAMPLE_RATE)));
        }
        // Hurt
        {
            let mut b = mk(0.30);
            render_tone(&mut b, &ToneSpec { f: 420.0, f2: Some(90.0), dur: 0.26, wave: Wave::Saw, vol: 0.22, ..Default::default() });
            render_noise_lp(&mut b, 0.18, 0.18, 0.0, 1200.0, 200.0, &mut rng);
            list.push((SoundId::Hurt, encode_wav_i16(&b, SAMPLE_RATE)));
        }
        // Death
        {
            let mut b = mk(0.65);
            render_tone(&mut b, &ToneSpec { f: 500.0, f2: Some(60.0), dur: 0.60, wave: Wave::Square, vol: 0.24, ..Default::default() });
            render_noise_lp(&mut b, 0.40, 0.22, 0.0, 1000.0, 100.0, &mut rng);
            list.push((SoundId::Death, encode_wav_i16(&b, SAMPLE_RATE)));
        }
        // Pickup
        {
            let mut b = mk(0.28);
            for (i, &f) in [660.0f32, 880.0, 1320.0].iter().enumerate() {
                render_tone(&mut b, &ToneSpec { f, dur: 0.09, at: i as f32 * 0.055, wave: Wave::Square, vol: 0.16, ..Default::default() });
            }
            list.push((SoundId::Pickup, encode_wav_i16(&b, SAMPLE_RATE)));
        }
        // 1UP
        {
            let mut b = mk(0.45);
            for (i, &f) in [523.0f32, 659.0, 784.0, 1047.0, 1319.0].iter().enumerate() {
                render_tone(&mut b, &ToneSpec { f, dur: 0.11, at: i as f32 * 0.07, wave: Wave::Square, vol: 0.16, ..Default::default() });
            }
            list.push((SoundId::OneUp, encode_wav_i16(&b, SAMPLE_RATE)));
        }
        // Warning
        {
            let mut b = mk(1.15);
            for i in 0..3 {
                render_tone(&mut b, &ToneSpec { f: 720.0, dur: 0.16, at: i as f32 * 0.34, wave: Wave::Square, vol: 0.15, ..Default::default() });
                render_tone(&mut b, &ToneSpec { f: 540.0, dur: 0.16, at: i as f32 * 0.34 + 0.17, wave: Wave::Square, vol: 0.15, ..Default::default() });
            }
            list.push((SoundId::Warning, encode_wav_i16(&b, SAMPLE_RATE)));
        }
        // Stage clear
        {
            let mut b = mk(1.1);
            let notes = [523.0f32, 659.0, 784.0, 1047.0, 988.0, 1047.0, 1319.0];
            let times = [0.0f32, 0.1, 0.2, 0.32, 0.5, 0.6, 0.74];
            for i in 0..notes.len() {
                render_tone(&mut b, &ToneSpec { f: notes[i], dur: 0.24, at: times[i], wave: Wave::Square, vol: 0.15, ..Default::default() });
                render_tone(&mut b, &ToneSpec { f: notes[i] / 2.0, dur: 0.24, at: times[i], wave: Wave::Triangle, vol: 0.16, ..Default::default() });
            }
            list.push((SoundId::StageClear, encode_wav_i16(&b, SAMPLE_RATE)));
        }
        // Game over
        {
            let mut b = mk(1.35);
            for (i, &f) in [392.0f32, 330.0, 262.0, 196.0, 147.0].iter().enumerate() {
                render_tone(&mut b, &ToneSpec { f, dur: 0.34, at: i as f32 * 0.22, wave: Wave::Square, vol: 0.17, ..Default::default() });
                render_tone(&mut b, &ToneSpec { f: f / 2.0, dur: 0.36, at: i as f32 * 0.22, wave: Wave::Triangle, vol: 0.17, ..Default::default() });
            }
            list.push((SoundId::GameOver, encode_wav_i16(&b, SAMPLE_RATE)));
        }
        // Start
        {
            let mut b = mk(0.38);
            for (i, &f) in [392.0f32, 523.0, 659.0, 784.0].iter().enumerate() {
                render_tone(&mut b, &ToneSpec { f, dur: 0.10, at: i as f32 * 0.07, wave: Wave::Square, vol: 0.16, ..Default::default() });
            }
            list.push((SoundId::Start, encode_wav_i16(&b, SAMPLE_RATE)));
        }
        // Dash
        {
            let mut b = mk(0.14);
            render_noise_lp(&mut b, 0.12, 0.16, 0.0, 2200.0, 320.0, &mut rng);
            render_tone(&mut b, &ToneSpec { f: 520.0, f2: Some(210.0), dur: 0.10, wave: Wave::Triangle, vol: 0.12, ..Default::default() });
            list.push((SoundId::Dash, encode_wav_i16(&b, SAMPLE_RATE)));
        }
        // Shield block
        {
            let mut b = mk(0.12);
            render_tone(&mut b, &ToneSpec { f: 1180.0, f2: Some(1580.0), dur: 0.08, wave: Wave::Triangle, vol: 0.15, ..Default::default() });
            render_tone(&mut b, &ToneSpec { f: 760.0, f2: Some(440.0), dur: 0.10, wave: Wave::Square, vol: 0.09, ..Default::default() });
            list.push((SoundId::ShieldBlock, encode_wav_i16(&b, SAMPLE_RATE)));
        }
        // Telegraph charge
        {
            let mut b = mk(0.24);
            render_tone(&mut b, &ToneSpec { f: 240.0, f2: Some(680.0), dur: 0.22, wave: Wave::Saw, vol: 0.10, ..Default::default() });
            list.push((SoundId::Charge, encode_wav_i16(&b, SAMPLE_RATE)));
        }
        // Beam fire
        {
            let mut b = mk(0.28);
            render_tone(&mut b, &ToneSpec { f: 960.0, f2: Some(280.0), dur: 0.25, wave: Wave::Saw, vol: 0.16, ..Default::default() });
            render_noise_lp(&mut b, 0.22, 0.18, 0.0, 3200.0, 600.0, &mut rng);
            list.push((SoundId::BeamFire, encode_wav_i16(&b, SAMPLE_RATE)));
        }
        // Boss roar / phase shift
        {
            let mut b = mk(0.55);
            render_tone(&mut b, &ToneSpec { f: 145.0, f2: Some(58.0), dur: 0.48, wave: Wave::Saw, vol: 0.24, ..Default::default() });
            render_noise_lp(&mut b, 0.45, 0.24, 0.02, 700.0, 120.0, &mut rng);
            list.push((SoundId::BossRoar, encode_wav_i16(&b, SAMPLE_RATE)));
        }
        // 4-bar seamless looping chiptune track matching audio.ts
        {
            const BASS: [i32; 16] = [0, 0, 7, 0, 5, 5, 0, 0, 3, 3, 10, 3, 5, 5, 7, 7];
            const LEAD_A: [i32; 16] = [12, 19, 24, 19, 15, 19, 24, 27, 12, 19, 24, 19, 15, 22, 19, 12];
            const LEAD_B: [i32; 16] = [12, 15, 19, 24, 19, 15, 12, 15, 17, 19, 22, 24, 19, 15, 12, 12];
            let step_dur = 0.128f32;
            let total_steps = 64usize;
            let total_sec = total_steps as f32 * step_dur;
            let mut b = mk(total_sec);
            let root = 110.0f32;
            for step in 0..total_steps {
                let s = step % 16;
                let bar = step / 16;
                let at = step as f32 * step_dur;
                let bs = BASS[s];
                render_tone(
                    &mut b,
                    &ToneSpec {
                        f: root * 2.0f32.powf(bs as f32 / 12.0),
                        dur: step_dur * 0.92,
                        at,
                        wave: Wave::Triangle,
                        vol: 0.13,
                        ..Default::default()
                    },
                );
                let lead = if bar % 2 == 0 { &LEAD_A } else { &LEAD_B };
                let ls = lead[s] + if bar == 3 { 12 } else { 0 };
                render_tone(
                    &mut b,
                    &ToneSpec {
                        f: root * 2.0f32.powf(ls as f32 / 12.0),
                        dur: step_dur * 0.72,
                        at,
                        wave: Wave::Square,
                        vol: 0.045,
                        attack: 0.004,
                        ..Default::default()
                    },
                );
                if s % 4 == 2 {
                    render_noise_hp(&mut b, 0.05, 0.032, at, 5000.0, &mut rng);
                }
            }
            list.push((SoundId::MusicLoop, encode_wav_i16(&b, SAMPLE_RATE)));
        }

        Self { wavs: list }
    }
}
