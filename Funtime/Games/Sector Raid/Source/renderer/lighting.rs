use std::sync::OnceLock;

use funtime_utilities::{apply_emissive_bloom, BloomBuffer};

use crate::atmosphere::Sky;
use crate::constants::{GROUND_Y, VIEW_H, VIEW_H_F, VIEW_W, VIEW_W_F};
use crate::engine::RenderSnapshot;
use crate::rng::hash2;
use crate::types::{BulletKind, GfxSettings};

use super::backdrop::for_each_lamp_column;
use super::themes::unpack;
use super::FrameBuffer;

pub struct LightSpec {
    pub x: f32,
    pub y: f32,
    pub r: f32,
    pub color: [f32; 3],
    pub power: f32,
}

/// Precomputed 257-entry attenuation table for `(1 - sqrt(t))^2` in `0..=256` fixed point.
fn light_atten_lut() -> &'static [u16; 257] {
    static LUT: OnceLock<[u16; 257]> = OnceLock::new();
    LUT.get_or_init(|| {
        let mut arr = [0u16; 257];
        for (i, slot) in arr.iter_mut().enumerate() {
            let d = (i as f32 / 256.0).sqrt();
            *slot = ((1.0 - d).max(0.0).powi(2) * 256.0).round() as u16;
        }
        arr
    })
}

/// Precomputed static vignette multipliers in `0..=256` fixed point across `VIEW_W x VIEW_H`.
fn vignette_lut() -> &'static [u16] {
    static LUT: OnceLock<Vec<u16>> = OnceLock::new();
    LUT.get_or_init(|| {
        let mut out = Vec::with_capacity(VIEW_W * VIEW_H);
        for y in 0..VIEW_H {
            let ny = y as f32 / VIEW_H_F - 0.5;
            for x in 0..VIEW_W {
                let nx = (x as f32 / VIEW_W_F - 0.5) * 1.15;
                let dist = (nx * nx + ny * ny).sqrt();
                let m = if dist > 0.35 {
                    let t = ((dist - 0.35) / 0.5).clamp(0.0, 1.0);
                    let sm = t * t * (3.0 - 2.0 * t);
                    1.0 - 0.32 * sm
                } else {
                    1.0
                };
                out.push((m * 256.0).round() as u16);
            }
        }
        out
    })
}

#[allow(clippy::too_many_arguments)]
pub fn apply_lighting_and_weather(
    fb: &mut FrameBuffer,
    lights: &mut Vec<LightSpec>,
    bloom: &mut BloomBuffer,
    s: &RenderSnapshot<'_>,
    sky: &Sky,
    cam_i: i32,
    shake_y: i32,
    gfx: &GfxSettings,
) {
    // Subtle volumetric street lamp light cones during dusk/night
    if sky.night > 0.14 && (gfx.lights > 0 || gfx.fog) {
        let cone_a = (sky.night * 0.11).min(0.13);
        for_each_lamp_column(s.level, cam_i, |lx| {
            let sx = lx - cam_i + 7;
            for step_y in 0..10 {
                let w = 8 + step_y * 4;
                let a = cone_a * (1.0 - step_y as f32 / 11.0);
                fb.fill_rect_alpha(
                    sx - w / 2,
                    GROUND_Y as i32 + shake_y - 40 + step_y * 4,
                    w,
                    4,
                    0xFFFFD98A,
                    a,
                );
            }
        });
    }

    // Weather precipitation (rain / snow)
    if sky.rain > 0.03 {
        let count = (260.0 * gfx.particles * sky.rain) as i32;
        for i in 0..count {
            let depth = 0.4 + 0.6 * hash2(i, 17);
            let fall = 330.0 * depth;
            let x = ((hash2(i, 1) * 520.0 + s.time * sky.wind * depth - s.cam_x * depth) % 520.0 + 520.0) % 520.0 - 20.0;
            let y = ((hash2(i, 3) * 300.0 + s.time * fall) % 290.0) - 10.0;
            let ix = x.round() as i32;
            let iy = y.round() as i32;
            let h = (6.0 * depth).round() as i32;
            let dx = (sky.wind / fall * h as f32).round() as i32;
            let alpha = 0.35 * depth * sky.rain;
            for dy in 0..h {
                fb.blend_px(ix + (dx * dy) / h.max(1), iy + dy, 165, 200, 255, alpha);
            }
        }
    }
    if sky.snow > 0.03 {
        let count = (200.0 * gfx.particles * sky.snow) as i32;
        for i in 0..count {
            let depth = 0.4 + 0.6 * hash2(i, 31);
            let fall = 34.0 * depth;
            let x = ((hash2(i, 5) * 520.0 + s.time * sky.wind * depth * 0.5 - s.cam_x * depth + (s.time * 1.3 + i as f32).sin() * 7.0) % 520.0 + 520.0) % 520.0 - 20.0;
            let y = ((hash2(i, 7) * 300.0 + s.time * fall) % 290.0) - 10.0;
            let sz = if depth > 0.75 { 2 } else { 1 };
            fb.fill_rect_alpha(x.round() as i32, y.round() as i32, sz, sz, 0xFFF2F7FF, 0.8 * depth * sky.snow);
        }
    }

    // Dynamic lights (soft radial glow / point bloom)
    if gfx.lights > 0 {
        lights.clear();
        let night_scale = 0.45 + 0.75 * sky.night;
        let push_l = |list: &mut Vec<LightSpec>, wx: f32, wy: f32, r: f32, c: u32, p: f32| {
            let sx = wx - cam_i as f32;
            if sx > -r && sx < VIEW_W_F + r {
                let u = unpack(c);
                list.push(LightSpec {
                    x: sx,
                    y: wy + shake_y as f32,
                    r,
                    color: [u[0] as f32 / 255.0, u[1] as f32 / 255.0, u[2] as f32 / 255.0],
                    power: p * night_scale,
                });
            }
        };

        for_each_lamp_column(s.level, cam_i, |lx| {
            push_l(lights, (lx + 7) as f32, GROUND_Y - 40.0, 78.0, 0xFFFFC773, 0.68);
        });
        for p in std::iter::once(s.player).chain(s.extra_players.iter()) {
            if !p.dead && !p.eliminated {
                if p.muzzle > 0.0 {
                    let ax = p.aim_x as f32;
                    let ay = p.aim_y as f32;
                    let len = (ax * ax + ay * ay).sqrt().max(1.0);
                    push_l(
                        lights,
                        p.x + p.w / 2.0 + (ax / len) * 11.0,
                        p.y + 8.0 + (ay / len) * 11.0,
                        62.0,
                        0xFFFFD966,
                        p.muzzle * 9.5,
                    );
                }
                push_l(lights, p.x + p.w / 2.0, p.y + 4.0, 34.0, 0xFFCCD9FF, 0.28);
            }
        }
        for b in s.bullets {
            push_l(lights, b.x + b.w / 2.0, b.y + b.h / 2.0, if b.kind == BulletKind::Orb { 52.0 } else { 30.0 }, b.color, 0.48);
        }
        for k in s.pickups {
            push_l(lights, k.x + 6.0, k.y + 6.0, 38.0, k.kind.info().color, 0.48);
        }
        if let Some(portal) = s.portal {
            if portal.active {
                push_l(lights, portal.x + 11.0, portal.y + 15.0, 82.0, 0xFF4DE2FF, 0.8);
            }
        }
        if let Some(boss) = s.boss {
            if !boss.dead {
                let bcol = match boss.kind {
                    crate::types::EntityKind::Boss(bk) => bk.core_color(),
                    _ => 0xFFFF8C33,
                };
                push_l(lights, boss.x + boss.w * 0.5, boss.y + boss.h * 0.5, 92.0, bcol, 0.68);
            }
        }

        lights.truncate(gfx.lights);
        let night_dark = sky.night * 0.24;
        if night_dark > 0.02 {
            fb.fill_rect_alpha(0, 0, VIEW_W as i32, VIEW_H as i32, 0xFF0A0D26, night_dark);
        }

        let lut = light_atten_lut();
        let bloom_mul = if gfx.bloom { 0.50 } else { 0.28 };
        for l in lights.iter() {
            let lxi = l.x.round() as i32;
            let lyi = l.y.round() as i32;
            let r = (l.r as i32).max(1);
            let x0 = (lxi - r).max(0);
            let x1 = (lxi + r).min(VIEW_W as i32 - 1);
            let y0 = (lyi - r).max(0);
            let y1 = (lyi + r).min(VIEW_H as i32 - 1);
            let r_sq_i = r * r;
            let strength = l.power * bloom_mul * 165.0;
            let sr = (l.color[0] * strength * 256.0).round() as u32;
            let sg = (l.color[1] * strength * 256.0).round() as u32;
            let sb = (l.color[2] * strength * 256.0).round() as u32;

            for py in y0..=y1 {
                let dy = py - lyi;
                let dy2 = dy * dy;
                let row = py as usize * VIEW_W;
                for px in x0..=x1 {
                    let dx = px - lxi;
                    let d2 = dx * dx + dy2;
                    if d2 >= r_sq_i {
                        continue;
                    }
                    let idx = ((d2 * 256) / r_sq_i).min(256) as usize;
                    let att = lut[idx] as u32;
                    let i = (row + px as usize) * 4;
                    let r_val = fb.pixels[i] as u32 + ((sr * att) >> 16);
                    let g_val = fb.pixels[i + 1] as u32 + ((sg * att) >> 16);
                    let b_val = fb.pixels[i + 2] as u32 + ((sb * att) >> 16);
                    fb.pixels[i] = r_val.min(255) as u8;
                    fb.pixels[i + 1] = g_val.min(255) as u8;
                    fb.pixels[i + 2] = b_val.min(255) as u8;
                }
            }
        }
    }

    // Global Illumination ambient bounce color shift on horizon & foreground air
    if gfx.gi {
        let warm = (sky.sun[0] - sky.sun[2]).max(0.0);
        if warm > 0.12 {
            let sr = (sky.sun[0] * 255.0) as u8;
            let sg = (sky.sun[1] * 255.0) as u8;
            let sb = (sky.sun[2] * 255.0) as u8;
            let gi_col = ((sr as u32) << 16) | ((sg as u32) << 8) | (sb as u32) | 0xFF00_0000;
            fb.fill_rect_alpha(0, 120, VIEW_W as i32, 120, gi_col, (warm * 0.16).min(0.10));
        }
    }

    // True quarter-res HDR-style emissive bloom halo over lasers, portals, magma, sparks & lamps
    if gfx.bloom {
        apply_emissive_bloom(fb, bloom, 0.72);
    }

    // Fused single-pass post-processing: brightness, contrast, vignette, scanlines, film grain
    if gfx.post && (gfx.scanlines || gfx.vignette || gfx.grain || (gfx.contrast - 1.0).abs() > 0.01 || gfx.brightness.abs() > 0.01) {
        let bri = gfx.brightness * 255.0;
        let con = gfx.contrast;
        let has_tone = (con - 1.0).abs() > 0.01 || bri.abs() > 0.5;
        let vig = if gfx.vignette { Some(vignette_lut()) } else { None };
        let time_i = (s.time * 60.0) as i32;

        if !has_tone && !gfx.grain {
            for y in 0..VIEW_H {
                let scan_fp: u32 = if gfx.scanlines && y % 2 == 0 { 236 } else { 256 };
                let row = y * VIEW_W;
                if let Some(v_lut) = vig {
                    for x in 0..VIEW_W {
                        let px_idx = row + x;
                        let m_fp = (scan_fp * v_lut[px_idx] as u32) >> 8;
                        if m_fp < 255 {
                            let i = px_idx * 4;
                            fb.pixels[i] = ((fb.pixels[i] as u32 * m_fp) >> 8) as u8;
                            fb.pixels[i + 1] = ((fb.pixels[i + 1] as u32 * m_fp) >> 8) as u8;
                            fb.pixels[i + 2] = ((fb.pixels[i + 2] as u32 * m_fp) >> 8) as u8;
                        }
                    }
                } else if scan_fp < 256 {
                    let start = row * 4;
                    let end = (row + VIEW_W) * 4;
                    for px in fb.pixels[start..end].chunks_exact_mut(4) {
                        px[0] = ((px[0] as u32 * scan_fp) >> 8) as u8;
                        px[1] = ((px[1] as u32 * scan_fp) >> 8) as u8;
                        px[2] = ((px[2] as u32 * scan_fp) >> 8) as u8;
                    }
                }
            }
        } else {
            for y in 0..VIEW_H {
                let scan_mul = if gfx.scanlines && y % 2 == 0 { 0.92 } else { 1.0 };
                let row = y * VIEW_W;
                for x in 0..VIEW_W {
                    let px_idx = row + x;
                    let i = px_idx * 4;
                    let mut m = scan_mul;
                    if let Some(v_lut) = vig {
                        m *= v_lut[px_idx] as f32 / 256.0;
                    }
                    let grain = if gfx.grain {
                        (hash2(x as i32 + time_i, y as i32) - 0.5) * 12.0
                    } else {
                        0.0
                    };
                    if has_tone || grain != 0.0 {
                        for c in 0..3 {
                            let v = ((fb.pixels[i + c] as f32 - 127.5) * con + 127.5 + bri + grain) * m;
                            fb.pixels[i + c] = v.clamp(0.0, 255.0) as u8;
                        }
                    } else if m < 0.999 {
                        fb.pixels[i] = (fb.pixels[i] as f32 * m) as u8;
                        fb.pixels[i + 1] = (fb.pixels[i + 1] as f32 * m) as u8;
                        fb.pixels[i + 2] = (fb.pixels[i + 2] as f32 * m) as u8;
                    }
                }
            }
        }
    }
}
