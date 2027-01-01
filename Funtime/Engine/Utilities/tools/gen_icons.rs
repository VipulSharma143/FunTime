use std::fs::{create_dir_all, write};
use std::path::Path;

fn crc32(data: &[u8]) -> u32 {
    let mut crc: u32 = 0xFFFF_FFFF;
    for &b in data {
        crc ^= b as u32;
        for _ in 0..8 {
            let mask = (crc & 1).wrapping_neg();
            crc = (crc >> 1) ^ (0xEDB8_8320 & mask);
        }
    }
    !crc
}

fn adler32(data: &[u8]) -> u32 {
    const MOD: u32 = 65521;
    let mut s1: u32 = 1;
    let mut s2: u32 = 0;
    for &b in data {
        s1 = (s1 + b as u32) % MOD;
        s2 = (s2 + s1) % MOD;
    }
    (s2 << 16) | s1
}

fn push_chunk(out: &mut Vec<u8>, tag: &[u8; 4], data: &[u8]) {
    out.extend_from_slice(&(data.len() as u32).to_be_bytes());
    out.extend_from_slice(tag);
    out.extend_from_slice(data);
    let mut crc_in = Vec::with_capacity(4 + data.len());
    crc_in.extend_from_slice(tag);
    crc_in.extend_from_slice(data);
    out.extend_from_slice(&crc32(&crc_in).to_be_bytes());
}

fn encode_png(w: usize, h: usize, rgba: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(rgba.len() + 128);
    out.extend_from_slice(b"\x89PNG\r\n\x1a\n");

    let mut ihdr = Vec::with_capacity(13);
    ihdr.extend_from_slice(&(w as u32).to_be_bytes());
    ihdr.extend_from_slice(&(h as u32).to_be_bytes());
    ihdr.extend_from_slice(&[8, 6, 0, 0, 0]); // 8-bit RGBA
    push_chunk(&mut out, b"IHDR", &ihdr);

    // Raw scanlines prefixed by filter byte 0
    let row_len = 1 + w * 4;
    let mut raw = Vec::with_capacity(row_len * h);
    for y in 0..h {
        raw.push(0);
        raw.extend_from_slice(&rgba[y * w * 4..(y + 1) * w * 4]);
    }

    // Stored zlib stream (uncompressed deflate blocks <= 65535 bytes)
    let mut zlib = Vec::with_capacity(raw.len() + 64);
    zlib.extend_from_slice(&[0x78, 0x01]);
    let chunks: Vec<&[u8]> = raw.chunks(65535).collect();
    for (idx, chunk) in chunks.iter().enumerate() {
        let is_last = if idx + 1 == chunks.len() { 1u8 } else { 0u8 };
        let len = chunk.len() as u16;
        let nlen = !len;
        zlib.push(is_last);
        zlib.extend_from_slice(&len.to_le_bytes());
        zlib.extend_from_slice(&nlen.to_le_bytes());
        zlib.extend_from_slice(chunk);
    }
    zlib.extend_from_slice(&adler32(&raw).to_be_bytes());
    push_chunk(&mut out, b"IDAT", &zlib);
    push_chunk(&mut out, b"IEND", &[]);
    out
}

/// Renders a crisp 16x16 pixel-art Funtime badge matching Android ic_launcher's hero palette & retro bezel, scaled nearest-neighbor to `size x size`.
fn render_icon_rgba(size: usize) -> Vec<u8> {
    // 16x16 master pixel grid matching ic_launcher hero + retro Funtime gold/cyan border
    const GRID: [&str; 16] = [
        "..yyyyyyyyyyyy..",
        ".ykkkkkkkkkkkky.",
        "yk..rrrrrrrr..ky",
        "yk.rrrrrrrrrr.ky",
        "yk.rrrrrrrrrr.ky",
        "ykssssssssssssky",
        "yksskksssskkssky",
        "yksskksssskkssky",
        "ykssssssssssssky",
        "yk.bbbbwwbbbb.ky",
        "yk.bbbbwwbbbb.ky",
        "yk.bbbbwwbbbb.ky",
        "yckkbbbbbbbbkkcy",
        "ycckkkkkkkkkkccy",
        ".yccccccccccccy.",
        "..yyyyyyyyyyyy..",
    ];

    let color_for = |ch: char| -> [u8; 4] {
        match ch {
            'k' => [7, 6, 15, 255],       // #07060f
            'y' => [255, 228, 92, 255],   // #ffe45c
            'r' => [232, 69, 60, 255],    // #e8453c
            's' => [246, 177, 131, 255],  // #f6b183
            'b' => [62, 99, 204, 255],    // #3e63cc
            'w' => [238, 242, 248, 255],  // #eef2f8
            'c' => [77, 226, 255, 255],   // #4de2ff
            _ => [0, 0, 0, 0],
        }
    };

    let mut rgba = vec![0u8; size * size * 4];
    for py in 0..size {
        let gy = (py * 16) / size;
        let row: Vec<char> = GRID[gy].chars().collect();
        for px in 0..size {
            let gx = (px * 16) / size;
            let c = color_for(row[gx]);
            let i = (py * size + px) * 4;
            rgba[i..i + 4].copy_from_slice(&c);
        }
    }
    rgba
}

/// Builds a 32-bit BGRA ICO DIB entry (for 16/32/48 compatibility with older tools & rc.exe).
fn build_bmp_ico_entry(size: usize, rgba: &[u8]) -> Vec<u8> {
    let mut dib = Vec::with_capacity(40 + size * size * 4 + (size * ((size + 31) / 32 * 4)));
    dib.extend_from_slice(&40u32.to_le_bytes()); // biSize
    dib.extend_from_slice(&(size as i32).to_le_bytes());
    dib.extend_from_slice(&((size * 2) as i32).to_le_bytes()); // XOR + AND height
    dib.extend_from_slice(&1u16.to_le_bytes()); // planes
    dib.extend_from_slice(&32u16.to_le_bytes()); // bpp
    dib.extend_from_slice(&0u32.to_le_bytes()); // BI_RGB
    dib.extend_from_slice(&((size * size * 4) as u32).to_le_bytes());
    dib.extend_from_slice(&[0u8; 16]);

    // Bottom-up BGRA pixels
    for y in (0..size).rev() {
        for x in 0..size {
            let i = (y * size + x) * 4;
            dib.push(rgba[i + 2]);
            dib.push(rgba[i + 1]);
            dib.push(rgba[i]);
            dib.push(rgba[i + 3]);
        }
    }
    // 1-bit transparency AND mask (bottom-up, rows padded to 4 bytes)
    let mask_row_bytes = ((size + 31) / 32) * 4;
    for y in (0..size).rev() {
        let mut row = vec![0u8; mask_row_bytes];
        for x in 0..size {
            if rgba[(y * size + x) * 4 + 3] < 128 {
                row[x / 8] |= 1 << (7 - (x % 8));
            }
        }
        dib.extend_from_slice(&row);
    }
    dib
}

fn build_ico(entries: &[(usize, Vec<u8>)]) -> Vec<u8> {
    let count = entries.len() as u16;
    let mut ico = Vec::new();
    ico.extend_from_slice(&0u16.to_le_bytes());
    ico.extend_from_slice(&1u16.to_le_bytes()); // ICO type
    ico.extend_from_slice(&count.to_le_bytes());

    let mut offset = 6 + entries.len() * 16;
    for (sz, data) in entries {
        let dim = if *sz >= 256 { 0u8 } else { *sz as u8 };
        ico.push(dim);
        ico.push(dim);
        ico.push(0); // color count
        ico.push(0); // reserved
        ico.extend_from_slice(&1u16.to_le_bytes());
        ico.extend_from_slice(&32u16.to_le_bytes());
        ico.extend_from_slice(&(data.len() as u32).to_le_bytes());
        ico.extend_from_slice(&(offset as u32).to_le_bytes());
        offset += data.len();
    }
    for (_, data) in entries {
        ico.extend_from_slice(data);
    }
    ico
}

fn build_icns(chunks: &[(&[u8; 4], Vec<u8>)]) -> Vec<u8> {
    let total_len: usize = 8 + chunks.iter().map(|(_, d)| 8 + d.len()).sum::<usize>();
    let mut icns = Vec::with_capacity(total_len);
    icns.extend_from_slice(b"icns");
    icns.extend_from_slice(&(total_len as u32).to_be_bytes());
    for (tag, data) in chunks {
        icns.extend_from_slice(*tag);
        icns.extend_from_slice(&((8 + data.len()) as u32).to_be_bytes());
        icns.extend_from_slice(data);
    }
    icns
}

fn main() {
    let icon_dir = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("..")
        .join("packaging")
        .join("icons");
    create_dir_all(&icon_dir).expect("create packaging/icons");

    let sizes = [16usize, 32, 48, 64, 128, 256, 512];
    let mut pngs = Vec::new();
    for sz in sizes {
        let rgba = render_icon_rgba(sz);
        let png = encode_png(sz, sz, &rgba);
        write(icon_dir.join(format!("funtime-{}.png", sz)), &png).unwrap();
        pngs.push((sz, rgba, png));
    }
    write(icon_dir.join("funtime.png"), &pngs.iter().find(|x| x.0 == 256).unwrap().2).unwrap();

    // Windows ICO (16, 32, 48 DIB + 256 PNG)
    let mut ico_entries = Vec::new();
    for (sz, rgba, png) in &pngs {
        if matches!(*sz, 16 | 32 | 48) {
            ico_entries.push((*sz, build_bmp_ico_entry(*sz, rgba)));
        } else if *sz == 256 {
            ico_entries.push((256, png.clone()));
        }
    }
    write(icon_dir.join("funtime.ico"), build_ico(&ico_entries)).unwrap();

    // macOS ICNS (ic07=128, ic08=256, ic09=512 PNG frames)
    let p128 = pngs.iter().find(|x| x.0 == 128).unwrap().2.clone();
    let p256 = pngs.iter().find(|x| x.0 == 256).unwrap().2.clone();
    let p512 = pngs.iter().find(|x| x.0 == 512).unwrap().2.clone();
    write(
        icon_dir.join("funtime.icns"),
        build_icns(&[(b"ic07", p128), (b"ic08", p256), (b"ic09", p512)]),
    )
    .unwrap();

    println!("Generated Funtime icons (.png, .ico, .icns) in {}", icon_dir.display());
}
