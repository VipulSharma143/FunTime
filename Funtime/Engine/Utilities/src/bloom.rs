use crate::{FrameBuffer, VIEW_H, VIEW_W};

const BLOOM_W: usize = VIEW_W / 4; // 120
const BLOOM_H: usize = VIEW_H / 4 + 1; // 68 (270 / 4 ceil)

/// Reusable quarter-resolution separable bloom buffer (zero per-frame allocations).
pub struct BloomBuffer {
    a: Vec<[u16; 3]>,
    b: Vec<[u16; 3]>,
}

impl BloomBuffer {
    pub fn new() -> Self {
        let len = BLOOM_W * BLOOM_H;
        Self {
            a: vec![[0; 3]; len],
            b: vec![[0; 3]; len],
        }
    }
}

impl Default for BloomBuffer {
    fn default() -> Self {
        Self::new()
    }
}

/// Soft quarter-res emissive HDR-style bloom pass over bright pixels and vivid neon hues.
pub fn apply_emissive_bloom(fb: &mut FrameBuffer, bloom: &mut BloomBuffer, intensity: f32) {
    if intensity <= 0.01 {
        return;
    }

    // 1. Bright-pass threshold + 4x4 block downsample into `bloom.a`
    for by in 0..BLOOM_H {
        let y0 = by * 4;
        let y1 = (y0 + 4).min(VIEW_H);
        let row_out = by * BLOOM_W;
        for bx in 0..BLOOM_W {
            let x0 = bx * 4;
            let x1 = (x0 + 4).min(VIEW_W);
            let mut acc = [0u32; 3];
            for sy in y0..y1 {
                let row_in = sy * VIEW_W;
                for sx in x0..x1 {
                    let i = (row_in + sx) * 4;
                    let r = fb.pixels[i];
                    let g = fb.pixels[i + 1];
                    let b = fb.pixels[i + 2];
                    let max_c = r.max(g).max(b);
                    let min_c = r.min(g).min(b);
                    let sat = max_c - min_c;
                    if max_c > 212 || (max_c > 175 && sat > 85) {
                        let lift = (max_c.saturating_sub(150)) as u32;
                        acc[0] += (r as u32 * lift) >> 6;
                        acc[1] += (g as u32 * lift) >> 6;
                        acc[2] += (b as u32 * lift) >> 6;
                    }
                }
            }
            let idx = row_out + bx;
            bloom.a[idx] = [
                (acc[0] >> 4).min(512) as u16,
                (acc[1] >> 4).min(512) as u16,
                (acc[2] >> 4).min(512) as u16,
            ];
        }
    }

    // 2. Separable 5-tap blur (`[1, 3, 4, 3, 1] / 12`) horizontal then vertical (x2 passes)
    for _pass in 0..2 {
        for y in 0..BLOOM_H {
            let row = y * BLOOM_W;
            for x in 0..BLOOM_W {
                let xm2 = x.saturating_sub(2);
                let xm1 = x.saturating_sub(1);
                let xp1 = (x + 1).min(BLOOM_W - 1);
                let xp2 = (x + 2).min(BLOOM_W - 1);
                for c in 0..3 {
                    let v = bloom.a[row + xm2][c] as u32
                        + bloom.a[row + xm1][c] as u32 * 3
                        + bloom.a[row + x][c] as u32 * 4
                        + bloom.a[row + xp1][c] as u32 * 3
                        + bloom.a[row + xp2][c] as u32;
                    bloom.b[row + x][c] = (v / 12) as u16;
                }
            }
        }
        for y in 0..BLOOM_H {
            let ym2 = y.saturating_sub(2) * BLOOM_W;
            let ym1 = y.saturating_sub(1) * BLOOM_W;
            let y0 = y * BLOOM_W;
            let yp1 = (y + 1).min(BLOOM_H - 1) * BLOOM_W;
            let yp2 = (y + 2).min(BLOOM_H - 1) * BLOOM_W;
            for x in 0..BLOOM_W {
                for c in 0..3 {
                    let v = bloom.b[ym2 + x][c] as u32
                        + bloom.b[ym1 + x][c] as u32 * 3
                        + bloom.b[y0 + x][c] as u32 * 4
                        + bloom.b[yp1 + x][c] as u32 * 3
                        + bloom.b[yp2 + x][c] as u32;
                    bloom.a[y0 + x][c] = (v / 12) as u16;
                }
            }
        }
    }

    // 3. Bilinear upsample + additive screen-blend back onto `fb`
    let scale_fp = (intensity.clamp(0.0, 1.5) * 192.0).round() as u32;
    for y in 0..VIEW_H {
        let fy = (y as usize * (BLOOM_H - 1)) as u32;
        let by0 = (fy / VIEW_H as u32) as usize;
        let by1 = (by0 + 1).min(BLOOM_H - 1);
        let wy = ((fy % VIEW_H as u32) * 256) / VIEW_H as u32;
        let row_dst = y * VIEW_W;
        let row_a0 = by0 * BLOOM_W;
        let row_a1 = by1 * BLOOM_W;

        for x in 0..VIEW_W {
            let fx = (x as usize * (BLOOM_W - 1)) as u32;
            let bx0 = (fx / VIEW_W as u32) as usize;
            let bx1 = (bx0 + 1).min(BLOOM_W - 1);
            let wx = ((fx % VIEW_W as u32) * 256) / VIEW_W as u32;
            let inv_wx = 256 - wx;
            let inv_wy = 256 - wy;

            let w00 = (inv_wx * inv_wy) >> 8;
            let w10 = (wx * inv_wy) >> 8;
            let w01 = (inv_wx * wy) >> 8;
            let w11 = (wx * wy) >> 8;

            let p00 = bloom.a[row_a0 + bx0];
            let p10 = bloom.a[row_a0 + bx1];
            let p01 = bloom.a[row_a1 + bx0];
            let p11 = bloom.a[row_a1 + bx1];

            let i = (row_dst + x) * 4;
            for c in 0..3 {
                let sample = (p00[c] as u32 * w00
                    + p10[c] as u32 * w10
                    + p01[c] as u32 * w01
                    + p11[c] as u32 * w11)
                    >> 8;
                let glow = (sample * scale_fp) >> 8;
                if glow > 0 {
                    fb.pixels[i + c] = (fb.pixels[i + c] as u32 + glow).min(255) as u8;
                }
            }
        }
    }
}
