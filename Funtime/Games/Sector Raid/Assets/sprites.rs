pub use funtime_common::{icon_glyph, WeaponKind, HERO_FACE_ICON};
pub use funtime_utilities::SpritePixels;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(usize)]
pub enum WeaponOrient {
    Horiz = 0,
    DiagUp = 1,
    Up = 2,
    DiagDown = 3,
    Down = 4,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(usize)]
pub enum SpriteId {
    HeroIdle = 0,
    HeroRunA,
    HeroRunB,
    HeroRunC,
    HeroRunD,
    HeroBreathe,
    HeroJump,
    // Humanoids
    TrooperIdle,
    TrooperWalkA,
    TrooperWalkB,
    TrooperCrouch,
    AssassinIdle,
    AssassinRunA,
    AssassinRunB,
    AssassinLunge,
    PyroWalkA,
    PyroWalkB,
    PyroFire,
    // Monsters
    CrawlerA,
    CrawlerB,
    CrawlerLunge,
    StalkerIdle,
    StalkerRunA,
    StalkerRunB,
    StalkerLeap,
    // Aliens
    SkitterA,
    SkitterB,
    PsyEyeIdle,
    PsyEyeBlink,
    // Mechanical
    SentryIdle,
    SentryAim,
    SentryShield,
    DroneA,
    DroneB,
    // Mutants
    SporeHulkWalkA,
    SporeHulkWalkB,
    SporeHulkSlam,
    VespoidFlyA,
    VespoidFlyB,
    VespoidDive,
    // Support
    Pod,
    // 4 Unique Bosses
    BossColossus,
    BossGorgon,
    BossArchitect,
    BossCommander,
    BossCommanderDash,
}

impl SpriteId {
    pub const COUNT: usize = SpriteId::BossCommanderDash as usize + 1;
}

fn hex_rgba(hex: &str) -> [u8; 4] {
    let h = hex.trim_start_matches('#');
    let v = u32::from_str_radix(h, 16).unwrap_or(0xFFFFFF);
    [((v >> 16) & 0xFF) as u8, ((v >> 8) & 0xFF) as u8, (v & 0xFF) as u8, 255]
}

fn pal_lookup(pal: &[(char, &str)], c: char) -> Option<[u8; 4]> {
    pal.iter().find(|&&(k, _)| k == c).map(|&(_, hex)| hex_rgba(hex))
}

const HERO_PAL: &[(char, &str)] = &[
    ('k', "#17111f"), ('r', "#e8453c"), ('d', "#a5282f"), ('s', "#f6b183"),
    ('o', "#c47b50"), ('h', "#3b2418"), ('w', "#eef2f8"), ('g', "#aab4c8"),
    ('b', "#3e63cc"), ('n', "#26397f"), ('t', "#7c4a2c"), ('y', "#ffd166"),
    ('p', "#17111f"),
];

const TROOPER_PAL: &[(char, &str)] = &[
    ('k', "#0d111d"), ('b', "#2563eb"), ('l', "#60a5fa"), ('d', "#1e3a8a"),
    ('s', "#94a3b8"), ('c', "#4de2ff"), ('r', "#ff4d6a"), ('g', "#334155"),
];

const ASSASSIN_PAL: &[(char, &str)] = &[
    ('k', "#0b0712"), ('v', "#2e1065"), ('m', "#581c87"), ('r', "#ff4fa3"),
    ('c', "#4de2ff"), ('w', "#f8fafc"), ('d', "#1e1b4b"),
];

const PYRO_PAL: &[(char, &str)] = &[
    ('k', "#140c0a"), ('o', "#ea580c"), ('y', "#facc15"), ('d', "#7c2d12"),
    ('s', "#64748b"), ('l', "#94a3b8"), ('r', "#ef4444"), ('w', "#fff7ed"),
];

const CRAWLER_PAL: &[(char, &str)] = &[
    ('k', "#14060b"), ('r', "#be123c"), ('d', "#6b0f26"), ('l', "#fb7185"),
    ('y', "#fde047"), ('w', "#fff1f2"), ('p', "#4c1d95"),
];

const STALKER_PAL: &[(char, &str)] = &[
    ('k', "#0c0409"), ('m', "#881337"), ('r', "#f43f5e"), ('d', "#4c0519"),
    ('b', "#e2e8f0"), ('y', "#ffe45c"), ('t', "#a855f7"),
];

const SKITTER_PAL: &[(char, &str)] = &[
    ('k', "#06121e"), ('c', "#0284c7"), ('l', "#38bdf8"), ('g', "#7dd3fc"),
    ('d', "#0c4a6e"), ('y', "#a3e635"), ('w', "#f0f9ff"),
];

const PSYEYE_PAL: &[(char, &str)] = &[
    ('k', "#120720"), ('p', "#7e22ce"), ('l', "#c084fc"), ('d', "#3b0764"),
    ('w', "#f5f3ff"), ('c', "#22d3ee"), ('r', "#ff4fa3"), ('y', "#fde047"),
];

const SENTRY_PAL: &[(char, &str)] = &[
    ('k', "#111420"), ('s', "#8b93a8"), ('t', "#454c60"), ('r', "#ff4d4d"),
    ('y', "#ffe45c"), ('o', "#2a2f42"), ('l', "#cbd5e1"), ('c', "#4de2ff"),
];

const DRONE_PAL: &[(char, &str)] = &[
    ('k', "#0e1522"), ('b', "#0e7490"), ('l', "#67e8f9"), ('d', "#164e63"),
    ('r', "#ff4d6a"), ('y', "#ffe45c"), ('s', "#94a3b8"),
];

const HULK_PAL: &[(char, &str)] = &[
    ('k', "#0b1407"), ('g', "#4d7c0f"), ('l', "#84cc16"), ('d', "#365314"),
    ('p', "#a855f7"), ('y', "#bef264"), ('w', "#ecfccb"), ('r', "#fb7185"),
];

const VESPOID_PAL: &[(char, &str)] = &[
    ('k', "#101606"), ('g', "#65a30d"), ('l', "#a3e635"), ('d', "#365314"),
    ('w', "#e2e8f0"), ('y', "#fde047"), ('r', "#f43f5e"), ('c', "#bef264"),
];

const POD_PAL: &[(char, &str)] = &[
    ('k', "#1a1424"), ('y', "#ffd166"), ('o', "#b8791f"), ('w', "#fff3c4"),
    ('c', "#4de2ff"),
];

const BOSS_COLOSSUS_PAL: &[(char, &str)] = &[
    ('k', "#0b0f1c"), ('s', "#64748b"), ('l', "#cbd5e1"), ('t', "#334155"),
    ('b', "#1d4ed8"), ('c', "#4de2ff"), ('r', "#ff3b5c"), ('y', "#fde047"),
    ('o', "#ff9a3c"), ('w', "#ffffff"),
];

const BOSS_GORGON_PAL: &[(char, &str)] = &[
    ('k', "#12040a"), ('m', "#881337"), ('r', "#e11d48"), ('d', "#4c0519"),
    ('p', "#7e22ce"), ('g', "#84cc16"), ('y', "#bef264"), ('w', "#ffe4e6"),
    ('o', "#fb923c"),
];

const BOSS_ARCHITECT_PAL: &[(char, &str)] = &[
    ('k', "#090418"), ('d', "#3b0764"), ('p', "#7e22ce"), ('l', "#c084fc"),
    ('c', "#22d3ee"), ('w', "#f0f9ff"), ('r', "#ff4fa3"), ('y', "#fde047"),
];

const BOSS_COMMANDER_PAL: &[(char, &str)] = &[
    ('k', "#0b0612"), ('d', "#4c0519"), ('r', "#e11d48"), ('p', "#ff4fa3"),
    ('s', "#475569"), ('l', "#cbd5e1"), ('c', "#4de2ff"), ('y', "#ffe45c"),
    ('w', "#ffffff"),
];

const HERO_HEAD: &[&str] = &[
    "....kkkk....",
    "...krrrrk...",
    "..krrrrrrk..",
    "..khsssshk..",
    "..kspsspsk..",
    "..kksssskk..",
    "....kssk....",
    "..kwwwwwwk..",
];

const WEAPON_PAL: &[(char, &str)] = &[
    ('k', "#110d1b"), ('s', "#f6b183"), ('d', "#334155"), ('m', "#64748b"),
    ('l', "#cbd5e1"), ('y', "#ffe45c"), ('o', "#ff9a3c"), ('a', "#ffd166"),
    ('c', "#4de2ff"), ('w', "#e8fdff"),
];

fn grid_rect(g: &mut [Vec<u8>], w: i32, h: i32, x: i32, y: i32, rw: i32, rh: i32, c: u8) {
    for yy in y.max(0)..(y + rh).min(h) {
        for xx in x.max(0)..(x + rw).min(w) {
            g[yy as usize][xx as usize] = c;
        }
    }
}

fn grid_sym(g: &mut [Vec<u8>], w: i32, h: i32, x: i32, y: i32, rw: i32, rh: i32, c: u8) {
    grid_rect(g, w, h, x, y, rw, rh, c);
    grid_rect(g, w, h, w - x - rw, y, rw, rh, c);
}

fn grid_to_strings(g: Vec<Vec<u8>>) -> Vec<String> {
    g.into_iter().map(|r| String::from_utf8(r).unwrap()).collect()
}

/// Boss 1: IRON COLOSSUS (52x46) — heavy armored orbital mech with shoulder missile racks & plasma core
fn build_colossus_rows() -> Vec<String> {
    const W: i32 = 52;
    const H: i32 = 46;
    let mut g = vec![vec![b'.'; W as usize]; H as usize];

    // Shoulder missile pods
    grid_sym(&mut g, W, H, 1, 2, 11, 13, b'k');
    grid_sym(&mut g, W, H, 2, 3, 9, 11, b's');
    grid_sym(&mut g, W, H, 3, 4, 7, 2, b'l');
    grid_sym(&mut g, W, H, 3, 7, 3, 3, b'r');
    grid_sym(&mut g, W, H, 7, 7, 3, 3, b'r');
    grid_sym(&mut g, W, H, 3, 11, 7, 2, b't');

    // Armored head & scanner visor
    grid_rect(&mut g, W, H, 17, 2, 18, 12, b'k');
    grid_rect(&mut g, W, H, 18, 3, 16, 10, b'b');
    grid_rect(&mut g, W, H, 19, 4, 14, 2, b'c');
    grid_rect(&mut g, W, H, 18, 7, 16, 4, b'k');
    grid_rect(&mut g, W, H, 20, 8, 12, 2, b'r');
    grid_rect(&mut g, W, H, 25, 8, 2, 2, b'y');

    // Heavy torso chassis + reactor core
    grid_rect(&mut g, W, H, 11, 13, 30, 22, b'k');
    grid_rect(&mut g, W, H, 12, 14, 28, 20, b's');
    grid_rect(&mut g, W, H, 13, 15, 26, 3, b'l');
    grid_rect(&mut g, W, H, 14, 19, 24, 13, b't');
    grid_rect(&mut g, W, H, 17, 20, 18, 10, b'b');
    grid_rect(&mut g, W, H, 21, 21, 10, 8, b'k');
    grid_rect(&mut g, W, H, 22, 22, 8, 6, b'c');
    grid_rect(&mut g, W, H, 24, 23, 4, 4, b'w');

    // Dual arm cannons
    grid_sym(&mut g, W, H, 2, 17, 9, 20, b'k');
    grid_sym(&mut g, W, H, 3, 18, 7, 17, b't');
    grid_sym(&mut g, W, H, 4, 19, 5, 4, b'l');
    grid_sym(&mut g, W, H, 4, 34, 5, 3, b'o');
    grid_sym(&mut g, W, H, 5, 35, 3, 2, b'y');

    // Thruster skirt & jets
    grid_rect(&mut g, W, H, 12, 35, 28, 8, b'k');
    grid_rect(&mut g, W, H, 13, 36, 26, 5, b't');
    grid_sym(&mut g, W, H, 15, 40, 7, 5, b'k');
    grid_sym(&mut g, W, H, 16, 40, 5, 4, b'c');
    grid_sym(&mut g, W, H, 17, 41, 3, 2, b'w');
    grid_rect(&mut g, W, H, 24, 40, 4, 5, b'k');
    grid_rect(&mut g, W, H, 25, 40, 2, 4, b'o');

    grid_to_strings(g)
}

/// Boss 2: GORGON MAW (54x46) — horned bio-leviathan with jagged maw & glowing acid sacs
fn build_gorgon_rows() -> Vec<String> {
    const W: i32 = 54;
    const H: i32 = 46;
    let mut g = vec![vec![b'.'; W as usize]; H as usize];

    // Curved horns & dorsal spikes
    grid_sym(&mut g, W, H, 4, 1, 7, 10, b'k');
    grid_sym(&mut g, W, H, 5, 2, 5, 8, b'w');
    grid_sym(&mut g, W, H, 6, 4, 4, 6, b'o');
    grid_sym(&mut g, W, H, 11, 5, 5, 7, b'k');
    grid_sym(&mut g, W, H, 12, 6, 3, 5, b'r');

    // Bulging armored cranium + 4 predatory eyes
    grid_rect(&mut g, W, H, 14, 5, 26, 15, b'k');
    grid_rect(&mut g, W, H, 15, 6, 24, 13, b'm');
    grid_rect(&mut g, W, H, 17, 7, 20, 4, b'r');
    grid_sym(&mut g, W, H, 17, 11, 5, 3, b'k');
    grid_sym(&mut g, W, H, 18, 12, 3, 2, b'y');
    grid_sym(&mut g, W, H, 23, 9, 2, 2, b'g');

    // Massive hunched torso + gaping fanged maw
    grid_rect(&mut g, W, H, 8, 16, 38, 22, b'k');
    grid_rect(&mut g, W, H, 9, 17, 36, 20, b'd');
    grid_rect(&mut g, W, H, 12, 18, 30, 14, b'm');
    // Maw opening
    grid_rect(&mut g, W, H, 16, 20, 22, 12, b'k');
    grid_rect(&mut g, W, H, 18, 22, 18, 8, b'd');
    for tx in [18, 22, 26, 30, 34] {
        grid_rect(&mut g, W, H, tx, 20, 2, 3, b'w');
        grid_rect(&mut g, W, H, tx + 1, 29, 2, 3, b'w');
    }
    grid_rect(&mut g, W, H, 23, 24, 8, 4, b'g');
    grid_rect(&mut g, W, H, 25, 25, 4, 2, b'y');

    // Clawed forelimbs & glowing shoulder venom sacs
    grid_sym(&mut g, W, H, 1, 14, 9, 13, b'k');
    grid_sym(&mut g, W, H, 2, 15, 7, 10, b'p');
    grid_sym(&mut g, W, H, 3, 17, 5, 5, b'g');
    grid_sym(&mut g, W, H, 4, 18, 3, 3, b'y');
    grid_sym(&mut g, W, H, 2, 27, 8, 12, b'k');
    grid_sym(&mut g, W, H, 3, 28, 6, 9, b'm');
    grid_sym(&mut g, W, H, 3, 37, 2, 5, b'w');
    grid_sym(&mut g, W, H, 7, 37, 2, 5, b'w');

    // Lower clawed legs
    grid_sym(&mut g, W, H, 13, 37, 10, 8, b'k');
    grid_sym(&mut g, W, H, 14, 38, 8, 5, b'm');
    grid_sym(&mut g, W, H, 14, 42, 3, 3, b'w');
    grid_sym(&mut g, W, H, 19, 42, 3, 3, b'w');

    grid_to_strings(g)
}

/// Boss 3: VOID ARCHITECT (48x48) — geometric eldritch alien monolith with giant central iris & crown spires
fn build_architect_rows() -> Vec<String> {
    const W: i32 = 48;
    const H: i32 = 48;
    let mut g = vec![vec![b'.'; W as usize]; H as usize];

    // Crown spires
    grid_rect(&mut g, W, H, 21, 0, 6, 10, b'k');
    grid_rect(&mut g, W, H, 22, 1, 4, 8, b'c');
    grid_sym(&mut g, W, H, 11, 3, 5, 9, b'k');
    grid_sym(&mut g, W, H, 12, 4, 3, 7, b'l');

    // Outer alien diamond carapace
    for y in 8..38i32 {
        let dist = (y - 23).abs();
        let half = (21 - dist * 2 / 3).max(6);
        grid_rect(&mut g, W, H, 24 - half, y, half * 2, 1, b'k');
        if half > 2 {
            let inner = half - 2;
            grid_rect(&mut g, W, H, 24 - inner, y, inner * 2, 1, if y < 14 { b'l' } else { b'p' });
        }
        if half > 5 && y > 11 && y < 35 {
            let core = half - 5;
            grid_rect(&mut g, W, H, 24 - core, y, core * 2, 1, b'd');
        }
    }

    // Giant central psychic eye
    grid_rect(&mut g, W, H, 15, 16, 18, 13, b'k');
    grid_rect(&mut g, W, H, 16, 17, 16, 11, b'w');
    grid_rect(&mut g, W, H, 19, 18, 10, 9, b'c');
    grid_rect(&mut g, W, H, 22, 19, 4, 7, b'k');
    grid_rect(&mut g, W, H, 23, 21, 2, 3, b'r');
    grid_rect(&mut g, W, H, 20, 19, 2, 2, b'w');

    // Cheek runes & floating side pylons
    grid_sym(&mut g, W, H, 2, 17, 5, 12, b'k');
    grid_sym(&mut g, W, H, 3, 18, 3, 10, b'c');
    grid_sym(&mut g, W, H, 12, 31, 4, 3, b'y');

    // Lower floating spire tail
    grid_rect(&mut g, W, H, 18, 38, 12, 6, b'k');
    grid_rect(&mut g, W, H, 19, 38, 10, 4, b'p');
    grid_rect(&mut g, W, H, 21, 42, 6, 5, b'k');
    grid_rect(&mut g, W, H, 22, 42, 4, 4, b'c');

    grid_to_strings(g)
}

/// Boss 4: CRIMSON COMMANDER (34x40) — winged cyber-warlord exosuit with energy blade
fn build_commander_rows(dashing: bool) -> Vec<String> {
    const W: i32 = 34;
    const H: i32 = 40;
    let mut g = vec![vec![b'.'; W as usize]; H as usize];

    // Swept jetpack wings
    let wing_y = if dashing { 11 } else { 7 };
    grid_sym(&mut g, W, H, 0, wing_y, 10, 6, b'k');
    grid_sym(&mut g, W, H, 1, wing_y + 1, 8, 4, b'r');
    grid_sym(&mut g, W, H, 2, wing_y + 2, 6, 2, b'p');
    grid_sym(&mut g, W, H, 3, wing_y + 6, 5, 7, b'k');
    grid_sym(&mut g, W, H, 4, wing_y + 6, 3, 5, b'c');

    // Horned cyber helmet
    grid_rect(&mut g, W, H, 12, 2, 10, 10, b'k');
    grid_sym(&mut g, W, H, 10, 0, 3, 5, b'k');
    grid_sym(&mut g, W, H, 11, 1, 2, 3, b'y');
    grid_rect(&mut g, W, H, 13, 3, 8, 8, b'r');
    grid_rect(&mut g, W, H, 14, 6, 6, 3, b'k');
    grid_rect(&mut g, W, H, 15, 7, 4, 2, b'c');

    // Exosuit torso & reactor
    grid_rect(&mut g, W, H, 10, 12, 14, 15, b'k');
    grid_rect(&mut g, W, H, 11, 13, 12, 13, b's');
    grid_rect(&mut g, W, H, 12, 14, 10, 4, b'r');
    grid_rect(&mut g, W, H, 15, 19, 4, 4, b'k');
    grid_rect(&mut g, W, H, 16, 20, 2, 2, b'y');

    // Energy blade arm (extended forward when dashing)
    if dashing {
        grid_rect(&mut g, W, H, 23, 16, 11, 4, b'k');
        grid_rect(&mut g, W, H, 24, 17, 10, 2, b'c');
        grid_rect(&mut g, W, H, 28, 17, 5, 1, b'w');
    } else {
        grid_rect(&mut g, W, H, 23, 15, 5, 10, b'k');
        grid_rect(&mut g, W, H, 24, 16, 3, 7, b'r');
        grid_rect(&mut g, W, H, 25, 23, 2, 10, b'c');
    }
    grid_rect(&mut g, W, H, 6, 15, 5, 9, b'k');
    grid_rect(&mut g, W, H, 7, 16, 3, 7, b'd');

    // Armored greaves
    grid_sym(&mut g, W, H, 10, 27, 5, 12, b'k');
    grid_sym(&mut g, W, H, 11, 27, 3, 10, b'd');
    grid_sym(&mut g, W, H, 11, 30, 3, 2, b'l');
    grid_sym(&mut g, W, H, 10, 36, 5, 3, b'r');

    grid_to_strings(g)
}

fn mirror_rows(rows: &[String]) -> Vec<String> {
    rows.iter().map(|r| r.chars().rev().collect()).collect()
}

fn bake_sprite(rows: &[String], pal: &[(char, &str)]) -> SpritePixels {
    let w = rows.iter().map(|r| r.len()).max().unwrap_or(1).max(1);
    let h = rows.len().max(1);
    let mut rgba = vec![0u8; w * h * 4];
    let mut flash_rgba = vec![0u8; w * h * 4];

    for (y, row) in rows.iter().enumerate() {
        for (x, ch) in row.chars().enumerate() {
            if ch == '.' || ch == ' ' {
                continue;
            }
            if let Some(c) = pal_lookup(pal, ch) {
                let idx = (y * w + x) * 4;
                rgba[idx..idx + 4].copy_from_slice(&c);
                flash_rgba[idx..idx + 4].copy_from_slice(&[255, 255, 255, 255]);
            }
        }
    }

    SpritePixels { w, h, rgba, flash_rgba }
}

/// Pre-baked sprite table indexed directly by `SpriteId` for O(1), zero-allocation rendering.
pub struct SpriteBank {
    slots: Vec<SpritePixels>,
    weapons: Vec<SpritePixels>,
    hero_avatars: Vec<SpritePixels>,
}

impl SpriteBank {
    pub fn new() -> Self {
        let svec = |slice: &[&str]| -> Vec<String> { slice.iter().map(|s| (*s).to_string()).collect() };

        // Hero sprites
        let mut hero_idle = svec(HERO_HEAD);
        hero_idle.extend(svec(&[
            ".kswwwwwwsk.", ".kswwwwwwsk.", "..kgyyyygk..", "..kbbbbbbk..",
            "..kbbkkbbk..", "..kbbkkbbk..", "..kttkkttk..", ".ktttkktttk.",
        ]));
        let mut hero_run_a = svec(HERO_HEAD);
        hero_run_a.extend(svec(&[
            ".kswwwwwwsk.", ".kswwwwwwsk.", "..kgyyyygk..", "..kbbbbbbk..",
            ".kbbkkkbbk..", ".kbbk.kbbk..", ".kttk.kttk..", "ktttk.ktttk.",
        ]));
        let mut hero_run_b = svec(HERO_HEAD);
        hero_run_b.extend(svec(&[
            ".kswwwwwwsk.", ".kswwwwwwsk.", "..kgyyyygk..", "..kbbbbbbk..",
            "..kbbbbbbk..", "..kbbkkbbk..", "...kttttk...", "..kttkkttk..",
        ]));
        let mut hero_jump = svec(&HERO_HEAD[0..6]);
        hero_jump.extend(svec(&[
            "....kssk....", "..kwwwwwwk..", "kkswwwwwwskk", "..kwwwwwwk..",
            "..kgyyyygk..", "..kbbbbbbk..", "..kbbkkbbk..", ".kbbk..kbbk.",
            ".kttk..kttk.", "kttk....kttk",
        ]));
        let mut hero_run_c = hero_run_a[0..12].to_vec();
        hero_run_c.extend(mirror_rows(&hero_run_a[12..]));
        let mut hero_run_d = hero_run_b[0..12].to_vec();
        hero_run_d.extend(mirror_rows(&hero_run_b[12..]));
        let mut hero_breathe = vec!["............".to_string()];
        hero_breathe.extend_from_slice(&hero_idle[0..13]);
        hero_breathe.extend_from_slice(&hero_idle[14..]);

        // 1. Humanoid: Shock Trooper (visor helmet, shoulder plates, rifle)
        let trooper_idle = svec(&[
            "....kkkkkk....",
            "...kllllllk...",
            "..kllbbbbllk..",
            "..kkcccccckk..",
            "..kbbggggbbk..",
            "....kddddk....",
            ".kllbbbbbbllk.",
            ".kdbbbbbsssbd.",
            "..kbbddddkkkk.",
            "..kddddddddk..",
            "..kkbbkkbbkk..",
            "..kbbk..kbbk..",
            "..kddk..kddk..",
            "..kssk..kssk..",
            "..kggk..kggk..",
            ".kgggk..kgggk.",
        ]);
        let mut trooper_walk_a = trooper_idle[0..11].to_vec();
        trooper_walk_a.extend(svec(&[
            ".kbbk....kbbk.", ".kddk....kddk.", "kssk......kssk", "kggk......kggk", "kkkk......kkkk",
        ]));
        let mut trooper_walk_b = trooper_idle[0..11].to_vec();
        trooper_walk_b.extend(svec(&[
            "...kbbkkbbk...", "...kddkkddk...", "..kssk..kssk..", "..kggk..kggk..", "..kkkk..kkkk..",
        ]));
        let trooper_crouch = svec(&[
            "..............", "..............",
            "....kkkkkk....", "...kllllllk...", "..kllbbbbllk..", "..kkcccccckk..",
            ".kllbbbbbbkkk.", ".kdbbbbbsssssk", "..kbbddddkkkk.", "..kddddddddk..",
            "..kbbk..kbbk..", ".kddk....kddk.", ".kssk....kssk.", ".kggk....kggk.",
            "kgggk....kgggk", "kkkkk....kkkkk",
        ]);

        // 2. Humanoid: Shadow Blade Assassin (hooded, flowing scarf, twin plasma blades)
        let assassin_idle = svec(&[
            "....kkkkk.....",
            "...kvvvvvk....",
            "..kvvvvvvvk...",
            "..kkrrkrrkk...",
            ".kkdvvvvvdk...",
            "krrkmmmmmmk...",
            "kk.kdvvvvdkcc.",
            "...kmvvvvkmcc.",
            "...kddvvddkc..",
            "...kkvvkkvv...",
            "...kvvk.kvvk..",
            "..kvvk...kvvk.",
            "..kddk...kddk.",
            "..kddk...kddk.",
            ".kddk.....kddk",
            ".kkk......kkkk",
        ]);
        let assassin_run_a = svec(&[
            "..............",
            "....kkkkk.....",
            "...kvvvvvk....",
            "krrkvvvvvvk...",
            "krkkrrkrrkk...",
            "..kkmmmmmmk...",
            "..kdvvvvvdkcc.",
            "...kmmmmmmkcc.",
            "...kddvvddk...",
            "..kvvkkkbbk...",
            ".kvvk...kvvk..",
            "kddk.....kddk.",
            "kddk......kddk",
            "kkk.......kkkk",
            "..............",
            "..............",
        ]);
        let assassin_run_b = svec(&[
            "..............",
            "....kkkkk.....",
            "...kvvvvvk....",
            ".krkvvvvvvk...",
            ".kkkrrkrrkk...",
            "..kkmmmmmmk...",
            "..kdvvvvvdkcc.",
            "...kmmmmmmkcc.",
            "...kddvvddk...",
            "....kvvkkvv...",
            "...kvvk..kvvk.",
            "..kvvk...kddk.",
            "..kddk...kkk..",
            "..kkk.........",
            "..............",
            "..............",
        ]);
        let assassin_lunge = svec(&[
            "..............",
            "..............",
            "krr.kkkkk.....",
            "krrkvvvvvvk...",
            ".kkkvvrrkrrk..",
            "..kkmmmmmmkccc",
            ".kdvvvvvvvcccc",
            "..kmmmmmmmcccc",
            "..kddvvdddk...",
            ".kvvk...kvvk..",
            "kddk.....kddk.",
            "kkk.......kkkk",
            "..............",
            "..............",
            "..............",
            "..............",
        ]);

        // 3. Humanoid: Pyro Heavy (16x18 — bulky hazmat helmet, fuel tank backpack, heavy nozzle)
        let pyro_walk_a = svec(&[
            "....kkkkkkkk....",
            "...kooooooook...",
            "..kooyyyyyyook..",
            "..kooywwwwyook..",
            "..kooooooooook..",
            ".ksskooooookss..",
            "kssskdddddddddd.",
            "kssskooooooklllk",
            "krrskddooodklllk",
            "krrskddddookkkkk",
            ".ksskddddddk....",
            "..kkoooooooook..",
            "..kdddk..kdddk..",
            "..kdddk..kdddk..",
            "..ksssk..ksssk..",
            ".kssssk..kssssk.",
            ".kkkkkk..kkkkkk.",
            "................",
        ]);
        let mut pyro_walk_b = pyro_walk_a[0..12].to_vec();
        pyro_walk_b.extend(svec(&[
            ".kdddk....kdddk.", "kdddk......kdddk", "ksssk......ksssk", "kkkk........kkkk",
            "................", "................",
        ]));
        let mut pyro_fire = pyro_walk_a[0..6].to_vec();
        pyro_fire.extend(svec(&[
            "kssskdddddddddk.", "kssskooooookllyy", "krrskddooodkllyw", "krrskddddookkkkk",
            ".ksskddddddk....", "..kkoooooooook..", "..kdddk..kdddk..", "..kdddk..kdddk..",
            "..ksssk..ksssk..", ".kssssk..kssssk.", ".kkkkkk..kkkkkk.", "................",
        ]));

        // 4. Monster: Tunnel Hound Crawler (16x11 — low quadruped beast with fangs & spiked back)
        let crawler_a = svec(&[
            "...kk..kk..kk...",
            "..kllkkllkkllk..",
            ".krrrrrrrrrrrrk.",
            "krrddddddddddwwk",
            "krdyyddddddddyyk",
            "krrrrrrrrrrrrwwk",
            ".kkddddddddddkk.",
            ".krrk.krrk.krrk.",
            "kddk..kddk..kddk",
            "kkk...kkk...kkk.",
            "................",
        ]);
        let crawler_b = svec(&[
            "....kk..kk..kk..",
            "...kllkkllkkllk.",
            ".krrrrrrrrrrrrk.",
            "krrddddddddddwwk",
            "krdyyddddddddyyk",
            "krrrrrrrrrrrrwwk",
            ".kkddddddddddkk.",
            "..krrk.krrk.krrk",
            "..kddk.kddk.kddk",
            "..kkk..kkk..kkk.",
            "................",
        ]);
        let crawler_lunge = svec(&[
            "...kk..kk.......",
            "..kllkkllk......",
            "krrrrrrrrrrrrwwk",
            "krdyyddddddddyyk",
            "krrrrrrrrrrrrwwk",
            ".kkddddddddddkk.",
            "kddk........kddk",
            "kkk..........kkk",
            "................",
            "................",
            "................",
        ]);

        // 5. Monster: Abyssal Stalker (16x20 — tall horned predator with wicked bone claws)
        let stalker_idle = svec(&[
            "..kk........kk..",
            ".kbbk......kbbk.",
            "..kmbk....kbmkk.",
            "...kmmkkkkmmk...",
            "...kmmmmmmmmk...",
            "...kmyykkmyyk...",
            "....kmmmmmmk....",
            "..kkdmmmmmmkdk..",
            ".kmmrrrrrrrrrmk.",
            "kmmkddddddddkmmk",
            "kmk.kmmmmmmk.kmk",
            "kbk.kddmmddk.kbk",
            "kkk.kmmmmmmk.kkk",
            "....kmmkkmmk....",
            "...kmmk..kmmk...",
            "...kddk..kddk...",
            "..kddk....kddk..",
            "..kbbk....kbbk..",
            ".kbbbk....kbbbk.",
            ".kkkk......kkkk.",
        ]);
        let mut stalker_run_a = stalker_idle[0..14].to_vec();
        stalker_run_a.extend(svec(&[
            "..kmmk....kmmk..", ".kddk......kddk.", "kddk........kddk", "kbbk........kbbk",
            "kkkk........kkkk", "................",
        ]));
        let mut stalker_run_b = stalker_idle[0..14].to_vec();
        stalker_run_b.extend(svec(&[
            "...kmmkkmmk.....", "....kddkkddk....", "...kddk..kddk...", "...kbbk..kbbk...",
            "...kkkk..kkkk...", "................",
        ]));
        let stalker_leap = svec(&[
            "..kk........kk..",
            ".kbbk......kbbk.",
            "..kmmkkkkmmk....",
            "..kmyykkmyyk....",
            ".kkrrrrrrrrkk...",
            "kbbbmmmmmmbbbk..",
            "kbbkddddddkbbk..",
            ".kk.kmmmmk.kk...",
            "....kmmmmk......",
            "...kddkkddk.....",
            "..kddk..kddk....",
            ".kbbk....kbbk...",
            ".kkkk....kkkk...",
            "................",
            "................",
            "................",
            "................",
            "................",
            "................",
            "................",
        ]);

        // 6. Alien: Void Mite Skitter (14x12 — bulbous alien bio-pod with 4 scuttling legs)
        let skitter_a = svec(&[
            "....kkkkkk....",
            "..kkcccccckk..",
            ".kcccllllccck.",
            "kcclgggggglcck",
            "kccgyyccyygcck",
            "kccddddddddcck",
            ".kkddddddddkk.",
            ".kcck.kk.kcck.",
            "kcck..kk..kcck",
            "kddk.kddk.kddk",
            "kkk..kkk...kkk",
            "..............",
        ]);
        let skitter_b = svec(&[
            "....kkkkkk....",
            "..kkcccccckk..",
            ".kcccllllccck.",
            "kcclgggggglcck",
            "kccgwwccwwgcck",
            "kccddddddddcck",
            ".kkddddddddkk.",
            "..kcck..kcck..",
            "..kcck..kcck..",
            ".kddk....kddk.",
            ".kkk......kkk.",
            "..............",
        ]);

        // 7. Alien: Astral Watcher PsyEye (16x16 — floating brain-eye with glowing iris)
        let psy_idle = svec(&[
            "....kkkkkkkk....",
            "..kkppppppppkk..",
            ".kpppllllllpppk.",
            ".kpplppppppplpk.",
            "kppkwwwwwwwwkppk",
            "kppkwccccccwkppk",
            "kppkwckrrkcwkppk",
            "kppkwckyykcwkppk",
            "kppkwccccccwkppk",
            "kppkwwwwwwwwkppk",
            ".kppddddddddppk.",
            "..kkddddddddkk..",
            "...kppk..kppk...",
            "...kppk..kppk...",
            "....kk....kk....",
            "................",
        ]);
        let psy_blink = svec(&[
            "....kkkkkkkk....",
            "..kkllllllllkk..",
            ".kllccccccccclk.",
            ".kllcwwwwwwcllk.",
            "kllkcccccccckllk",
            "kllkcwwwwwwckllk",
            "kllkcwyyyywckllk",
            "kllkcwwwwwwckllk",
            "kllkcccccccckllk",
            "kllkcccccccckllk",
            ".kllppppppppllk.",
            "..kkppppppppkk..",
            "...kllk..kllk...",
            "....kk....kk....",
            "................",
            "................",
        ]);

        // 8. Mechanical: Aegis Rail Turret Sentry (16x16 — tripod railgun + shield hatch)
        let sentry_idle = svec(&[
            "....kkkkkkkk....",
            "..kksssssssskk..",
            ".kssllllllllssk.",
            ".kssssssssssssk.",
            ".kssskkkkkksssk.",
            ".ksskrccccrkssk.",
            ".kssskkkkkksssk.",
            ".kssssssssssssk.",
            "..kkkkkkkkkkkk..",
            "..kttttttttttk..",
            "..ktoooooooootk.",
            "..kttttttttttk..",
            "..kkkkkkkkkkkk..",
            "..kttk....kttk..",
            ".kssk......kssk.",
            "kkkk........kkkk",
        ]);
        let sentry_aim = svec(&[
            "....kkkkkkkk....",
            "..kksssssssskk..",
            ".kssllllllllssk.",
            ".kssskkkkkkssss.",
            ".ksskryyyyrkkkkk",
            ".ksskryyyyrkcccc",
            ".kssskkkkkkssss.",
            ".kssssssssssssk.",
            "..kkkkkkkkkkkk..",
            "..kttttttttttk..",
            "..ktoooooooootk.",
            "..kttttttttttk..",
            "..kkkkkkkkkkkk..",
            "..kttk....kttk..",
            ".kssk......kssk.",
            "kkkk........kkkk",
        ]);
        let sentry_shield = svec(&[
            "....kkkkkkkk....",
            "..kkcccccccckk..",
            ".kccsssssssscck.",
            ".kccllllllllcck.",
            ".kccsssssssscck.",
            ".kccssccccsscck.",
            ".kccsssssssscck.",
            ".kccsssssssscck.",
            "..kkcccccccckk..",
            "..kttttttttttk..",
            "..ktoooooooootk.",
            "..kttttttttttk..",
            "..kkkkkkkkkkkk..",
            "..kttk....kttk..",
            ".kssk......kssk.",
            "kkkk........kkkk",
        ]);

        // 9. Mechanical: Hunter Drone (16x12 — twin rotor gunship)
        let drone_a = svec(&[
            "..kkkk....kkkk..",
            "...kk......kk...",
            "....kkkkkkkk....",
            "..kkbbbbbbbbkk..",
            ".kbbbllllllbbbk.",
            ".kbbrryyyyrrbbk.",
            ".kbbbbbbbbbbbbk.",
            "..kksssssssskk..",
            "....kddddddk....",
            ".....kkkkkk.....",
            "....ksskkssk....",
            ".....kk..kk.....",
        ]);
        let drone_b = svec(&[
            "...kkkk..kkkk...",
            "..kk......kk....",
            "....kkkkkkkk....",
            "..kkbbbbbbbbkk..",
            ".kbbbllllllbbbk.",
            ".kbbrryyyyrrbbk.",
            ".kbbbbbbbbbbbbk.",
            "..kksssssssskk..",
            "....kddddddk....",
            ".....kkkkkk.....",
            "....ksskkssk....",
            ".....kk..kk.....",
        ]);

        // 10. Mutant: Blight Hulk (20x20 — asymmetrical swollen arm & toxic spore sacs)
        let hulk_walk_a = svec(&[
            "......kkkkkkkk......",
            "....kkggggggggkk....",
            "...kggllllllllggk...",
            "...kggppggggppggk...",
            "...kgrrggggggrrgk...",
            "...kggddddddddggk...",
            "..kkggggggggggggkk..",
            ".kppppggggggggggggk.",
            "kppyyppggggllllggllk",
            "kppppppggggggggggllk",
            ".kggggddddddddddgllk",
            "..kgggddddddddddkllk",
            "..kggggggggggggkkllk",
            "...kgggkkkkkgggk.kk.",
            "...kgggk...kgggk....",
            "..kdddk.....kdddk...",
            "..kdddk.....kdddk...",
            ".kddddk.....kddddk..",
            ".kkkkkk.....kkkkkk..",
            "....................",
        ]);
        let mut hulk_walk_b = hulk_walk_a[0..14].to_vec();
        hulk_walk_b.extend(svec(&[
            "....kgggk.kgggk.....",
            "....kdddk.kdddk.....",
            "...kdddk...kdddk....",
            "...kdddk...kdddk....",
            "...kkkkk...kkkkk....",
            "....................",
        ]));
        let hulk_slam = svec(&[
            "....................",
            "......kkkkkkkk......",
            "....kkggggggggkk....",
            "...kggllllllllggk...",
            "...kgrryyyyyyrrgk...",
            "..kkggddddddddggkk..",
            ".kppppggggggggggggk.",
            "kppyyppggggllllggkkk",
            "kppppppggggggggggllk",
            ".kggggddddddddddgllk",
            "..kgggddddddddddkllk",
            "..kggggggggggggkkllk",
            "...kgggk...kgggkkllk",
            "..kdddk.....kdddkllk",
            ".kdddk.......kdddkkk",
            ".kkkkk.......kkkkk..",
            "....................",
            "....................",
            "....................",
            "....................",
        ]);

        // 11. Mutant: Vespoid Chimera Wasp (16x14 — translucent beating wings & acid stinger)
        let vespoid_fly_a = svec(&[
            ".kwwwk....kwwwk.",
            "kwwwwwk..kwwwwwk",
            ".kwwwkk..kkwwwk.",
            "....kkkkkkkk....",
            "...kggggggggk...",
            "..kggllllllggk..",
            "..kgrryyyyrggk..",
            "...kddddddddk...",
            "....kggyyggk....",
            ".....kddydk.....",
            "......kddk......",
            ".......kyk......",
            "........k.......",
            "................",
        ]);
        let vespoid_fly_b = svec(&[
            "................",
            "..kwwwk..kwwwk..",
            ".kwwwwwkkwwwwwk.",
            "....kkkkkkkk....",
            "...kggggggggk...",
            "..kggllllllggk..",
            "..kgrryyyyrggk..",
            "...kddddddddk...",
            "....kggyyggk....",
            ".....kddydk.....",
            "......kddk......",
            ".......kyk......",
            "........k.......",
            "................",
        ]);
        let vespoid_dive = svec(&[
            "..kwwwk..kwwwk..",
            "...kwwk..kwwk...",
            "....kkkkkkkk....",
            "...kggggggggk...",
            "..kggllllllggk..",
            "..kgrryyyyrggk..",
            "...kddddddddk...",
            "....kggyyggk....",
            ".....kddydk.....",
            "......kcck......",
            ".......kyk......",
            ".......kyk......",
            "........k.......",
            "................",
        ]);

        let pod = svec(&[
            "....kkkkkkkk....", "..kkyyyyyyyykk..", ".kyywwwwwwwwyyk.", ".kywoooooooowyk.",
            ".kyowccwwccwoyk.", ".kyowcwyywcwoyk.", ".kyowccwwccwoyk.", ".kywoooooooowyk.",
            ".kyywwwwwwwwyyk.", "..kkyyyyyyyykk..", "....kkoooook....", ".....koyyok.....",
            "......kook......", ".......kk.......",
        ]);

        let boss_colossus = build_colossus_rows();
        let boss_gorgon = build_gorgon_rows();
        let boss_architect = build_architect_rows();
        let boss_commander = build_commander_rows(false);
        let boss_commander_dash = build_commander_rows(true);

        let mut slots = Vec::with_capacity(SpriteId::COUNT);
        slots.push(bake_sprite(&hero_idle, HERO_PAL));
        slots.push(bake_sprite(&hero_run_a, HERO_PAL));
        slots.push(bake_sprite(&hero_run_b, HERO_PAL));
        slots.push(bake_sprite(&hero_run_c, HERO_PAL));
        slots.push(bake_sprite(&hero_run_d, HERO_PAL));
        slots.push(bake_sprite(&hero_breathe, HERO_PAL));
        slots.push(bake_sprite(&hero_jump, HERO_PAL));

        slots.push(bake_sprite(&trooper_idle, TROOPER_PAL));
        slots.push(bake_sprite(&trooper_walk_a, TROOPER_PAL));
        slots.push(bake_sprite(&trooper_walk_b, TROOPER_PAL));
        slots.push(bake_sprite(&trooper_crouch, TROOPER_PAL));

        slots.push(bake_sprite(&assassin_idle, ASSASSIN_PAL));
        slots.push(bake_sprite(&assassin_run_a, ASSASSIN_PAL));
        slots.push(bake_sprite(&assassin_run_b, ASSASSIN_PAL));
        slots.push(bake_sprite(&assassin_lunge, ASSASSIN_PAL));

        slots.push(bake_sprite(&pyro_walk_a, PYRO_PAL));
        slots.push(bake_sprite(&pyro_walk_b, PYRO_PAL));
        slots.push(bake_sprite(&pyro_fire, PYRO_PAL));

        slots.push(bake_sprite(&crawler_a, CRAWLER_PAL));
        slots.push(bake_sprite(&crawler_b, CRAWLER_PAL));
        slots.push(bake_sprite(&crawler_lunge, CRAWLER_PAL));

        slots.push(bake_sprite(&stalker_idle, STALKER_PAL));
        slots.push(bake_sprite(&stalker_run_a, STALKER_PAL));
        slots.push(bake_sprite(&stalker_run_b, STALKER_PAL));
        slots.push(bake_sprite(&stalker_leap, STALKER_PAL));

        slots.push(bake_sprite(&skitter_a, SKITTER_PAL));
        slots.push(bake_sprite(&skitter_b, SKITTER_PAL));

        slots.push(bake_sprite(&psy_idle, PSYEYE_PAL));
        slots.push(bake_sprite(&psy_blink, PSYEYE_PAL));

        slots.push(bake_sprite(&sentry_idle, SENTRY_PAL));
        slots.push(bake_sprite(&sentry_aim, SENTRY_PAL));
        slots.push(bake_sprite(&sentry_shield, SENTRY_PAL));

        slots.push(bake_sprite(&drone_a, DRONE_PAL));
        slots.push(bake_sprite(&drone_b, DRONE_PAL));

        slots.push(bake_sprite(&hulk_walk_a, HULK_PAL));
        slots.push(bake_sprite(&hulk_walk_b, HULK_PAL));
        slots.push(bake_sprite(&hulk_slam, HULK_PAL));

        slots.push(bake_sprite(&vespoid_fly_a, VESPOID_PAL));
        slots.push(bake_sprite(&vespoid_fly_b, VESPOID_PAL));
        slots.push(bake_sprite(&vespoid_dive, VESPOID_PAL));

        slots.push(bake_sprite(&pod, POD_PAL));

        slots.push(bake_sprite(&boss_colossus, BOSS_COLOSSUS_PAL));
        slots.push(bake_sprite(&boss_gorgon, BOSS_GORGON_PAL));
        slots.push(bake_sprite(&boss_architect, BOSS_ARCHITECT_PAL));
        slots.push(bake_sprite(&boss_commander, BOSS_COMMANDER_PAL));
        slots.push(bake_sprite(&boss_commander_dash, BOSS_COMMANDER_PAL));

        debug_assert_eq!(slots.len(), SpriteId::COUNT);

        // Held weapon sprites (3 WeaponKind x 5 WeaponOrient = 15 pre-baked pixel sprites)
        let flip_v = |rows: &[String]| -> Vec<String> { rows.iter().rev().cloned().collect() };
        let pulse_horiz = svec(&[
            "..kkkkk...",
            "kkmlllykkk",
            "ksmddddyyk",
            "kskkmmkkk.",
            ".kk.......",
        ]);
        let pulse_diag_up = svec(&[
            "......kk",
            ".....kyk",
            "....kdmk",
            "...kdyk.",
            "..kmmk..",
            ".ksdk...",
            "ksk.....",
            ".kk.....",
        ]);
        let pulse_up = svec(&[
            ".kkk.",
            ".kyk.",
            ".kdk.",
            "kmymk",
            "kmdmk",
            "kmdmk",
            ".kdk.",
            "kssmk",
            "kssk.",
            ".kkk.",
        ]);
        let spread_horiz = svec(&[
            "..kkkkkkk..",
            "kkmooooookk",
            "ksmaaaaaook",
            "ksmddoooook",
            "kskkmmmkkk.",
            ".kk........",
        ]);
        let spread_diag_up = svec(&[
            "......kkk",
            ".....kook",
            "....kooak",
            "...koaook",
            "..kdaook.",
            ".ksmaak..",
            "kssmmk...",
            "kskkk....",
            ".kk......",
        ]);
        let spread_up = svec(&[
            ".kkkk.",
            "koooak",
            "kaoaok",
            "kooaok",
            "kddddk",
            "kmmmmk",
            "ksmmsk",
            "ksssk.",
            ".kkkk.",
        ]);
        let laser_horiz = svec(&[
            "..kkkkkkkkkkk",
            "kkmwcccccccwk",
            "ksmddddccccwk",
            "kskkmmkkkkkkk",
            ".kk..........",
        ]);
        let laser_diag_up = svec(&[
            "........kk",
            ".......kwk",
            "......kcck",
            ".....kcwck",
            "....kccdk.",
            "...kccdk..",
            "..kmmmk...",
            ".kssdk....",
            "kssk......",
            ".kkk......",
        ]);
        let laser_up = svec(&[
            ".kkk.",
            ".kwk.",
            ".kck.",
            ".kck.",
            "kcwck",
            "kcwck",
            "kccck",
            "kmddk",
            "kmmmk",
            "kssmk",
            "kssk.",
            ".kkk.",
        ]);

        let mut weapons = Vec::with_capacity(15);
        for (h, du, u) in [
            (&pulse_horiz, &pulse_diag_up, &pulse_up),
            (&spread_horiz, &spread_diag_up, &spread_up),
            (&laser_horiz, &laser_diag_up, &laser_up),
        ] {
            weapons.push(bake_sprite(h, WEAPON_PAL));
            weapons.push(bake_sprite(du, WEAPON_PAL));
            weapons.push(bake_sprite(u, WEAPON_PAL));
            weapons.push(bake_sprite(&flip_v(du), WEAPON_PAL));
            weapons.push(bake_sprite(&flip_v(u), WEAPON_PAL));
        }

        // Pre-bake all 6 Hero avatar palette variants (6 x 7 = 42 sprites) so 4P rendering has zero per-frame RGB scans.
        let mut hero_avatars = Vec::with_capacity(funtime_common::PlayerAvatar::ALL.len() * 7);
        for &av in &funtime_common::PlayerAvatar::ALL {
            for hero_slot in 0..7 {
                let base = &slots[hero_slot];
                let mut rgba = base.rgba.clone();
                for px in rgba.chunks_exact_mut(4) {
                    let mapped = av.remap_hero_rgba([px[0], px[1], px[2], px[3]]);
                    px.copy_from_slice(&mapped);
                }
                hero_avatars.push(SpritePixels {
                    w: base.w,
                    h: base.h,
                    rgba,
                    flash_rgba: base.flash_rgba.clone(),
                });
            }
        }

        Self {
            slots,
            weapons,
            hero_avatars,
        }
    }

    #[inline]
    pub fn get(&self, id: SpriteId) -> &SpritePixels {
        &self.slots[id as usize]
    }

    #[inline]
    pub fn get_hero_avatar(&self, id: SpriteId, avatar: funtime_common::PlayerAvatar) -> &SpritePixels {
        let hero_idx = (id as usize).min(6);
        &self.hero_avatars[avatar.index() * 7 + hero_idx]
    }

    #[inline]
    pub fn get_weapon(&self, weapon: WeaponKind, orient: WeaponOrient) -> &SpritePixels {
        let w_idx = match weapon {
            WeaponKind::Pulse => 0,
            WeaponKind::Spread => 1,
            WeaponKind::Laser => 2,
        };
        &self.weapons[w_idx * 5 + orient as usize]
    }
}

impl Default for SpriteBank {
    fn default() -> Self {
        Self::new()
    }
}
