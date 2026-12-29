use std::fs::{create_dir_all, File};
use std::io::{BufWriter, Write};
use std::path::Path;

use pixel_raid_core::arcade::{ArcadeGame, NavKey, StepOutcome};
use pixel_raid_core::constants::{WeaponKind, PLAYER_H, TILE_F, VIEW_H, VIEW_W};
use pixel_raid_core::games::astro_viper::AstroViperCartridge;
use pixel_raid_core::level::T_PLAT;
use pixel_raid_core::renderer::lighting::{apply_emissive_bloom, BloomBuffer};
use pixel_raid_core::renderer::FrameBuffer;
use pixel_raid_core::rng::hash2;
use pixel_raid_core::sprites::{SpriteBank, SpriteId};
use pixel_raid_core::system::cd_player::draw_cd_disc;
use pixel_raid_core::{
    Game, GameSession, GfxSettings, InputState, Preset, SaveData, SoftwareRenderer, STEP,
};

struct GifQuantizer {
    palette: Vec<[u8; 3]>,
    lut: Vec<u8>, // 32 * 32 * 32 RGB555 lookup table
}

impl GifQuantizer {
    fn new() -> Self {
        let mut palette = Vec::with_capacity(256);
        let levels = [0u8, 51, 102, 153, 204, 255];
        for r in levels {
            for g in levels {
                for b in levels {
                    palette.push([r, g, b]);
                }
            }
        }
        // 40 exact signature colors from FunTime / Pixel-CD / Pixel Raid palette
        let custom: &[u32] = &[
            0x06040E, 0x0A0C18, 0x0E0B1C, 0x12162A, 0x1D3A8A, 0x3F77D6, 0x9FD3F2, 0xFFE45C,
            0xFFD166, 0xD13A2A, 0xE8453C, 0x4DE2FF, 0x67E8F9, 0xFF5D6C, 0x7CFF9B, 0xFF9A3C,
            0xFF4FA3, 0xCBD5E1, 0x94A3B8, 0xFDE047, 0xF6B183, 0x4FAE3F, 0x8FE05A, 0x8A5A34,
            0x1F5488, 0x1A5A80, 0x8EE8FF, 0xB79CFF, 0x7A3FD0, 0xFFB347, 0x17111F, 0x3E63CC,
            0xEBF7FF, 0x2B2450, 0x5C0F14, 0xC23A1E, 0x1B1450, 0x4A1F78, 0x174A33, 0x2C587A,
        ];
        for &c in custom {
            palette.push([((c >> 16) & 0xFF) as u8, ((c >> 8) & 0xFF) as u8, (c & 0xFF) as u8]);
        }
        debug_assert_eq!(palette.len(), 256);

        let mut lut = vec![0u8; 32 * 32 * 32];
        for r5 in 0..32usize {
            let r = ((r5 * 255 + 15) / 31) as i32;
            for g5 in 0..32usize {
                let g = ((g5 * 255 + 15) / 31) as i32;
                for b5 in 0..32usize {
                    let b = ((b5 * 255 + 15) / 31) as i32;
                    let mut best = 0u8;
                    let mut best_d = i32::MAX;
                    for (idx, p) in palette.iter().enumerate() {
                        let dr = r - p[0] as i32;
                        let dg = g - p[1] as i32;
                        let db = b - p[2] as i32;
                        let d = dr * dr + dg * dg + db * db;
                        if d < best_d {
                            best_d = d;
                            best = idx as u8;
                        }
                    }
                    lut[(r5 << 10) | (g5 << 5) | b5] = best;
                }
            }
        }
        Self { palette, lut }
    }

    fn quantize_crop(&self, rgba: &[u8], src_w: usize, y0: usize, h: usize, out: &mut [u8]) {
        for y in 0..h {
            let src_row = (y0 + y) * src_w;
            let dst_row = y * src_w;
            for x in 0..src_w {
                let i = (src_row + x) * 4;
                let r5 = (rgba[i] as usize) >> 3;
                let g5 = (rgba[i + 1] as usize) >> 3;
                let b5 = (rgba[i + 2] as usize) >> 3;
                out[dst_row + x] = self.lut[(r5 << 10) | (g5 << 5) | b5];
            }
        }
    }
}

struct BitPacker {
    bytes: Vec<u8>,
    cur: u32,
    bits: u8,
}

impl BitPacker {
    fn new() -> Self {
        Self {
            bytes: Vec::with_capacity(4096),
            cur: 0,
            bits: 0,
        }
    }

    fn push(&mut self, code: u16, width: u8) {
        self.cur |= (code as u32) << self.bits;
        self.bits += width;
        while self.bits >= 8 {
            self.bytes.push((self.cur & 0xFF) as u8);
            self.cur >>= 8;
            self.bits -= 8;
        }
    }

    fn finish(mut self) -> Vec<u8> {
        if self.bits > 0 {
            self.bytes.push((self.cur & 0xFF) as u8);
        }
        self.bytes
    }
}

/// Fast GIF89a LZW encoder for 8-bit indexed pixel streams (`min_code_size = 8`).
fn lzw_compress(indices: &[u8]) -> Vec<u8> {
    const CLEAR: u16 = 256;
    const EOI: u16 = 257;
    const EMPTY: u16 = u16::MAX;

    let mut table = vec![EMPTY; 4096 * 256];
    let mut packer = BitPacker::new();
    let mut next_code: u16 = 258;
    let mut width: u8 = 9;

    packer.push(CLEAR, width);
    if indices.is_empty() {
        packer.push(EOI, width);
        return packer.finish();
    }

    let mut prefix = indices[0] as u16;
    for &b in &indices[1..] {
        let key = (prefix as usize) * 256 + (b as usize);
        let entry = table[key];
        if entry != EMPTY {
            prefix = entry;
        } else {
            packer.push(prefix, width);
            if next_code < 4096 {
                table[key] = next_code;
                next_code += 1;
                if next_code > (1u16 << width) && width < 12 {
                    width += 1;
                }
            } else {
                packer.push(CLEAR, width);
                table.fill(EMPTY);
                next_code = 258;
                width = 9;
            }
            prefix = b as u16;
        }
    }
    packer.push(prefix, width);
    packer.push(EOI, width);
    packer.finish()
}

fn write_gif(path: &Path, w: u16, h: u16, palette: &[[u8; 3]], frames: &[(&[u8], u16)]) {
    let mut f = BufWriter::new(File::create(path).expect("create gif"));
    // Header + Logical Screen Descriptor (Global Color Table 256 entries)
    f.write_all(b"GIF89a").unwrap();
    f.write_all(&w.to_le_bytes()).unwrap();
    f.write_all(&h.to_le_bytes()).unwrap();
    f.write_all(&[0xF7, 0x00, 0x00]).unwrap();
    for c in palette {
        f.write_all(c).unwrap();
    }
    // NETSCAPE2.0 infinite loop application block
    f.write_all(&[0x21, 0xFF, 0x0B]).unwrap();
    f.write_all(b"NETSCAPE2.0").unwrap();
    f.write_all(&[0x03, 0x01, 0x00, 0x00, 0x00]).unwrap();

    for &(idx_buf, delay_cs) in frames {
        // Graphic Control Extension
        f.write_all(&[0x21, 0xF9, 0x04, 0x04]).unwrap();
        f.write_all(&delay_cs.to_le_bytes()).unwrap();
        f.write_all(&[0x00, 0x00]).unwrap();

        // Image Descriptor
        f.write_all(&[0x2C]).unwrap();
        f.write_all(&0u16.to_le_bytes()).unwrap();
        f.write_all(&0u16.to_le_bytes()).unwrap();
        f.write_all(&w.to_le_bytes()).unwrap();
        f.write_all(&h.to_le_bytes()).unwrap();
        f.write_all(&[0x00]).unwrap();

        // LZW Image Data (sub-blocks <= 255 bytes)
        f.write_all(&[8]).unwrap();
        let compressed = lzw_compress(idx_buf);
        for chunk in compressed.chunks(255) {
            f.write_all(&[chunk.len() as u8]).unwrap();
            f.write_all(chunk).unwrap();
        }
        f.write_all(&[0x00]).unwrap();
    }
    f.write_all(&[0x3B]).unwrap();
    f.flush().unwrap();
}

fn generate_banner_gif(out_dir: &Path, q: &GifQuantizer) {
    let w = VIEW_W;
    let h = 104usize;
    let mut fb = FrameBuffer::new();
    let mut bloom = BloomBuffer::new();
    let sprites = SpriteBank::new();

    let n_frames = 32usize;
    let mut raw_frames = Vec::with_capacity(n_frames);

    for fi in 0..n_frames {
        let t = fi as f32 / n_frames as f32;
        let angle = t * std::f32::consts::TAU;

        fb.fill_rect(0, 0, w as i32, VIEW_H as i32, 0xFF06040E);
        // Subtle gradient horizon & synth grid lines
        for row in 0..h as i32 {
            let glow = if row > 70 { 0xFF161836 } else { 0xFF0A0D1E };
            if row % 2 == 0 {
                fb.fill_rect_alpha(0, row, w as i32, 1, glow, 0.55);
            }
        }
        fb.fill_rect(0, 0, w as i32, 2, 0xFF4DE2FF);
        fb.fill_rect(0, h as i32 - 2, w as i32, 2, 0xFFFF4FA3);

        // Parallax twinkling stars
        for si in 0..36 {
            let sx = (((hash2(si, 5) * 480.0 - t * 480.0 * (0.25 + 0.25 * (si % 2) as f32)) % 480.0 + 480.0) % 480.0) as i32;
            let sy = (8.0 + hash2(si, 9) * 84.0) as i32;
            let col = if si % 3 == 0 { 0xFF67E8F9 } else { 0xFFFFFFFF };
            fb.fill_rect(sx, sy, if si % 5 == 0 { 2 } else { 1 }, 1, col);
        }

        // Left spinning Pixel-CD emblem
        fb.fill_circle_alpha(58, 52, 40, 0xFF4DE2FF, 0.20);
        draw_cd_disc(&mut fb, 58, 52, 32, angle * 2.0, 0xFFD13A2A, 0xFF4DE2FF, 0xFFFFE45C, "01", t * 6.0);

        // Right spinning Astro Viper disc emblem
        fb.fill_circle_alpha(w as i32 - 58, 52, 40, 0xFFFF4FA3, 0.20);
        draw_cd_disc(&mut fb, w as i32 - 58, 52, 32, -angle * 2.0, 0xFF1D6A9E, 0xFFFF8AD8, 0xFF4DE2FF, "02", t * 6.0);

        // Center pixel title + animated running hero & blaster bolt
        fb.draw_text_centered_outlined("FUNTIME", w as i32 / 2, 16, 4, 0xFFFFE45C, 0xFFD13A2A);
        fb.draw_text_centered("RETRO MULTI-GAME CD EMULATOR  ·  PURE RUST", w as i32 / 2, 54, 1, 0xFF67E8F9);
        fb.draw_text_centered("WINDOWS · LINUX · MACOS · ANDROID · WEB · TERMINAL", w as i32 / 2, 68, 1, 0xFFCBD5E1);
        fb.draw_text_centered("1-PLAYER LIVE NOW  ·  MULTIPLAYER CO-OP & VERSUS SOON", w as i32 / 2, 82, 1, 0xFF7CFF9B);

        // Animated running hero sprite + laser streak underneath title edges
        let hero_frames = [SpriteId::HeroRunA, SpriteId::HeroRunB, SpriteId::HeroRunC, SpriteId::HeroRunD];
        let spr = sprites.get(hero_frames[(fi / 2) % 4]);
        let hx = (108 + (fi * 2) % 44) as i32;
        fb.blit_sprite(spr, hx, 68, false, false, 0, 1.0);
        let bolt_x = hx + 18 + ((fi * 10) % 70) as i32;
        if bolt_x < 210 {
            fb.fill_rect(bolt_x, 76, 10, 2, 0xFF4DE2FF);
            fb.fill_rect(bolt_x + 2, 76, 6, 1, 0xFFFFFFFF);
        }

        let enemy_spr = sprites.get(if fi % 4 < 2 { SpriteId::DroneA } else { SpriteId::DroneB });
        fb.blit_sprite(enemy_spr, w as i32 - 126 - ((fi as i32 % 12) - 6).abs(), 66, true, false, 0, 1.0);

        apply_emissive_bloom(&mut fb, &mut bloom, 0.50);

        let mut indexed = vec![0u8; w * h];
        q.quantize_crop(&fb.pixels, VIEW_W, 0, h, &mut indexed);
        raw_frames.push(indexed);
    }

    let refs: Vec<(&[u8], u16)> = raw_frames.iter().map(|b| (b.as_slice(), 6u16)).collect();
    write_gif(&out_dir.join("funtime-banner.gif"), w as u16, h as u16, &q.palette, &refs);
}

fn generate_boot_cd_gif(out_dir: &Path, q: &GifQuantizer) {
    let mut save = SaveData::default();
    save.hi = 12450;
    let mut session = GameSession::from_save(2026, save, false);

    let mut raw_frames = Vec::new();
    let mut delays = Vec::new();

    // 1. Capture 2.4s boot screen (~24 frames at 0.1s intervals -> speed x1.5 crisp animation)
    for _ in 0..26 {
        let _ = session.step_simulation(0.10);
        let frame = session.render_frame();
        let mut idx = vec![0u8; VIEW_W * VIEW_H];
        q.quantize_crop(frame, VIEW_W, 0, VIEW_H, &mut idx);
        raw_frames.push(idx);
        delays.push(7u16);
    }

    // 2. Disc 01: PIXEL RAID CD Player showcase (14 frames spinning + EQ dancing)
    for _ in 0..14 {
        let _ = session.step_simulation(0.08);
        let frame = session.render_frame();
        let mut idx = vec![0u8; VIEW_W * VIEW_H];
        q.quantize_crop(frame, VIEW_W, 0, VIEW_H, &mut idx);
        raw_frames.push(idx);
        delays.push(7u16);
    }

    // 3. Switch to Disc 02: ASTRO VIPER (14 frames spinning + EQ dancing)
    session.on_nav(NavKey::Right);
    for _ in 0..14 {
        let _ = session.step_simulation(0.08);
        let frame = session.render_frame();
        let mut idx = vec![0u8; VIEW_W * VIEW_H];
        q.quantize_crop(frame, VIEW_W, 0, VIEW_H, &mut idx);
        raw_frames.push(idx);
        delays.push(7u16);
    }

    let refs: Vec<(&[u8], u16)> = raw_frames.iter().zip(delays.iter()).map(|(b, &d)| (b.as_slice(), d)).collect();
    write_gif(&out_dir.join("funtime-boot-cd.gif"), VIEW_W as u16, VIEW_H as u16, &q.palette, &refs);
}

fn generate_pixel_raid_gif(out_dir: &Path, q: &GifQuantizer) {
    let mut g = Game::new(4242, 12450, false);
    g.start_game();
    g.tick(STEP);

    // Find a multi-tier Contra bridge / pit section to showcase platforms, water reflections & 8-way laser/spread fire
    let mut focus_col = 40i32;
    for c in 24..(g.level.cols as i32 - 30) {
        let has_pit = g.level.tile_at(c, 15) == 0 && g.level.tile_at(c, 16) == 0;
        let has_bridge = (4..=12).any(|r| g.level.tile_at(c, r) == T_PLAT);
        if has_pit && has_bridge {
            focus_col = (c - 6).max(20);
            break;
        }
    }
    g.player.x = focus_col as f32 * TILE_F;
    g.player.y = 12.0 * TILE_F - PLAYER_H;
    g.player.weapon = WeaponKind::Spread;
    g.player.rapid = true;
    g.player.invuln = 0.0;
    g.cam_x = (g.player.x - 140.0).max(0.0);

    let mut renderer = SoftwareRenderer::new(false);
    let mut gfx = GfxSettings::default();
    gfx.apply_preset(Preset::Ultra);

    let mut raw_frames = Vec::new();
    for step_idx in 0..66 {
        // Choreograph Contra run + jump up + 8-way diagonal/up/down fire!
        let mut inp = InputState { right: true, fire: true, ..Default::default() };
        if step_idx >= 12 && step_idx < 28 {
            inp.up = true; // Diagonal up-right spread!
        } else if step_idx >= 28 && step_idx < 42 {
            g.player.weapon = WeaponKind::Laser;
            inp.right = false;
            inp.up = true; // Straight up laser!
        } else if step_idx >= 42 && step_idx < 56 {
            inp.right = true;
            inp.down = true; // Diagonal down-right laser over water reflection!
        }
        if step_idx == 8 || step_idx == 46 {
            inp.jump = true;
            g.press_jump();
        }
        g.input = inp;
        g.player.hp = 5;
        g.player.dead = false;
        g.tick(STEP);

        // Step 2x for crisp 30fps action GIF
        g.tick(STEP);

        let hud = g.hud_state();
        let snap = g.render_snapshot();
        renderer.render(&snap, &hud, &gfx, g.stage_summary.as_ref());
        let mut idx = vec![0u8; VIEW_W * VIEW_H];
        q.quantize_crop(renderer.frame(), VIEW_W, 0, VIEW_H, &mut idx);
        raw_frames.push(idx);
    }

    let refs: Vec<(&[u8], u16)> = raw_frames.iter().map(|b| (b.as_slice(), 6u16)).collect();
    write_gif(&out_dir.join("funtime-pixel-raid.gif"), VIEW_W as u16, VIEW_H as u16, &q.palette, &refs);
}

fn generate_astro_viper_gif(out_dir: &Path, q: &GifQuantizer) {
    let mut cart = AstroViperCartridge::new(9001, false);
    let mut fb = FrameBuffer::new();
    let mut bloom = BloomBuffer::new();
    let mut buttons = Vec::new();
    let mut out = StepOutcome::default();
    let _ = cart.on_nav(NavKey::Confirm, &mut out);

    let mut raw_frames = Vec::new();
    for fi in 0..48 {
        let dir = if (fi / 12) % 2 == 0 { 1 } else { -1 };
        let inp = InputState {
            left: dir < 0,
            right: dir > 0,
            up: fi % 16 < 8,
            down: fi % 16 >= 8,
            fire: true,
            jump: false,
        };
        for _ in 0..2 {
            out.audio_events.clear();
            cart.tick(STEP, inp, &mut out);
        }
        buttons.clear();
        cart.render(&mut fb, &mut buttons, false);
        apply_emissive_bloom(&mut fb, &mut bloom, 0.55);

        let mut idx = vec![0u8; VIEW_W * VIEW_H];
        q.quantize_crop(&fb.pixels, VIEW_W, 0, VIEW_H, &mut idx);
        raw_frames.push(idx);
    }

    let refs: Vec<(&[u8], u16)> = raw_frames.iter().map(|b| (b.as_slice(), 6u16)).collect();
    write_gif(&out_dir.join("funtime-astro-viper.gif"), VIEW_W as u16, VIEW_H as u16, &q.palette, &refs);
}

fn main() {
    let out_dir = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("..")
        .join("..")
        .join("assets");
    create_dir_all(&out_dir).expect("create assets dir");

    let q = GifQuantizer::new();
    generate_banner_gif(&out_dir, &q);
    generate_boot_cd_gif(&out_dir, &q);
    generate_pixel_raid_gif(&out_dir, &q);
    generate_astro_viper_gif(&out_dir, &q);

    for name in [
        "funtime-banner.gif",
        "funtime-boot-cd.gif",
        "funtime-pixel-raid.gif",
        "funtime-astro-viper.gif",
    ] {
        let sz = std::fs::metadata(out_dir.join(name)).map(|m| m.len()).unwrap_or(0);
        println!("Generated {} ({} bytes)", name, sz);
    }
}
