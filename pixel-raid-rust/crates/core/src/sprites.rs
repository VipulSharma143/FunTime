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
    GruntA,
    GruntB,
    GruntC,
    GruntD,
    RunnerA,
    RunnerB,
    RunnerC,
    RunnerD,
    Gunner,
    GunnerStep,
    Hopper,
    HopperJump,
    DroneA,
    DroneB,
    Sentry,
    Pod,
    Boss,
}

impl SpriteId {
    pub const COUNT: usize = 24;
}

#[derive(Debug, Clone)]
pub struct SpritePixels {
    pub w: usize,
    pub h: usize,
    /// Premultiplied-ready RGBA pixels (4 bytes per pixel).
    pub rgba: Vec<u8>,
    /// Solid white silhouette for hit flashes.
    pub flash_rgba: Vec<u8>,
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

const GRUNT_PAL: &[(char, &str)] = &[
    ('k', "#101018"), ('g', "#5f9a3c"), ('l', "#a3d867"), ('d', "#33582a"),
    ('o', "#14210f"), ('y', "#ffd84d"),
];

const RUNNER_PAL: &[(char, &str)] = &[
    ('k', "#120d18"), ('r', "#e0457b"), ('d', "#8c2350"), ('w', "#f4eefa"),
    ('y', "#ffe45c"), ('t', "#3a1f45"), ('l', "#ff8fb3"),
];

const GUNNER_PAL: &[(char, &str)] = &[
    ('k', "#0e1220"), ('g', "#4a6fa8"), ('l', "#8fb8e8"), ('d', "#243a5c"),
    ('o', "#131c2e"), ('y', "#ffb347"),
];

const HOPPER_PAL: &[(char, &str)] = &[
    ('k', "#160e24"), ('p', "#8a5cd6"), ('q', "#5b3a94"), ('w', "#c9a7ff"),
    ('y', "#ffe45c"),
];

const DRONE_PAL: &[(char, &str)] = &[
    ('k', "#120f1c"), ('p', "#7d5bd0"), ('l', "#b79cff"), ('d', "#4a3387"),
    ('r', "#ff5d5d"), ('y', "#ffe45c"),
];

const SENTRY_PAL: &[(char, &str)] = &[
    ('k', "#14111e"), ('s', "#8b93a8"), ('t', "#454c60"), ('r', "#ff4d4d"),
    ('y', "#ffe45c"), ('o', "#2a2f42"), ('l', "#c8d0e2"),
];

const POD_PAL: &[(char, &str)] = &[
    ('k', "#1a1424"), ('y', "#ffd166"), ('o', "#b8791f"), ('w', "#fff3c4"),
    ('c', "#4de2ff"),
];

const BOSS_PAL: &[(char, &str)] = &[
    ('k', "#130d1e"), ('p', "#7a3fd0"), ('l', "#b07cff"), ('d', "#43217a"),
    ('s', "#98a1b8"), ('t', "#4e566d"), ('r', "#ff4747"), ('y', "#ffe45c"),
    ('o', "#ff9a3c"), ('w', "#ffffff"), ('c', "#4de2ff"),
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

fn build_boss_rows() -> Vec<String> {
    const W: usize = 48;
    const H: usize = 44;
    let mut g = vec![vec![b'.'; W]; H];

    fn rect(g: &mut [Vec<u8>], x: i32, y: i32, w: i32, h: i32, c: u8) {
        for yy in y.max(0)..(y + h).min(H as i32) {
            for xx in x.max(0)..(x + w).min(W as i32) {
                g[yy as usize][xx as usize] = c;
            }
        }
    }
    fn sym(g: &mut [Vec<u8>], x: i32, y: i32, w: i32, h: i32, c: u8) {
        rect(g, x, y, w, h, c);
        rect(g, W as i32 - x - w, y, w, h, c);
    }

    sym(&mut g, 3, 0, 8, 14, b'k');
    sym(&mut g, 4, 2, 6, 11, b'p');
    sym(&mut g, 5, 3, 2, 7, b'l');
    sym(&mut g, 4, 10, 6, 2, b'd');

    sym(&mut g, 0, 11, 16, 12, b'k');
    sym(&mut g, 1, 12, 14, 10, b'p');
    sym(&mut g, 2, 13, 12, 3, b'l');
    sym(&mut g, 3, 17, 3, 3, b'd');
    sym(&mut g, 10, 17, 3, 3, b'd');
    sym(&mut g, 1, 20, 14, 2, b'd');
    sym(&mut g, 2, 22, 11, 1, b's');

    rect(&mut g, 16, 4, 16, 13, b'k');
    rect(&mut g, 17, 5, 14, 11, b'p');
    rect(&mut g, 18, 6, 12, 3, b'l');
    rect(&mut g, 19, 9, 10, 1, b'd');
    rect(&mut g, 17, 11, 14, 4, b'd');
    rect(&mut g, 18, 11, 12, 4, b'k');
    rect(&mut g, 19, 12, 4, 2, b'r');
    rect(&mut g, 25, 12, 4, 2, b'r');
    rect(&mut g, 20, 12, 1, 2, b'y');
    rect(&mut g, 27, 12, 1, 2, b'y');
    rect(&mut g, 19, 15, 10, 2, b'p');

    rect(&mut g, 11, 15, 26, 20, b'k');
    rect(&mut g, 12, 16, 24, 18, b'p');
    rect(&mut g, 13, 18, 22, 2, b'l');
    rect(&mut g, 14, 22, 20, 12, b'd');
    rect(&mut g, 16, 22, 16, 9, b'p');
    rect(&mut g, 18, 24, 12, 2, b'd');
    sym(&mut g, 13, 27, 4, 5, b'd');

    rect(&mut g, 20, 26, 8, 8, b'k');
    rect(&mut g, 21, 27, 6, 6, b'o');
    rect(&mut g, 22, 28, 4, 4, b'y');
    rect(&mut g, 23, 29, 2, 2, b'w');

    sym(&mut g, 0, 22, 11, 18, b'k');
    sym(&mut g, 1, 23, 9, 16, b's');
    sym(&mut g, 2, 26, 7, 3, b't');
    sym(&mut g, 3, 31, 5, 2, b't');
    sym(&mut g, 2, 36, 7, 2, b'o');

    rect(&mut g, 10, 34, 28, 8, b'k');
    rect(&mut g, 12, 35, 24, 5, b'p');
    rect(&mut g, 14, 35, 20, 2, b'l');
    sym(&mut g, 14, 40, 7, 4, b'k');
    sym(&mut g, 15, 40, 5, 3, b'c');
    sym(&mut g, 16, 40, 3, 2, b'w');
    rect(&mut g, 22, 40, 4, 4, b'k');
    rect(&mut g, 23, 40, 2, 3, b'o');

    g.into_iter().map(|r| String::from_utf8(r).unwrap()).collect()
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

pub fn icon_glyph(name: &str) -> &'static [&'static str] {
    match name {
        "plus" => &[".###.", "#####", "#####", "#####", ".###."],
        "S" => &["####.", "#....", "####.", "....#", "####."],
        "L" => &["#....", "#....", "#....", "#....", "#####"],
        "R" => &["####.", "#...#", "####.", "#.#..", "#..#."],
        "shield" => &["#####", "#...#", "#...#", ".#.#.", "..#.."],
        "heart" => &[".#.#.", "#####", "#####", ".###.", "..#.."],
        _ => &[".###.", "#####", "#####", "#####", ".###."],
    }
}

pub const HERO_FACE_ICON: &[&str] = &[".kkkk.", "krrrrk", "kssssk", "kspspk", "kssssk", "kwwwwk"];

/// Pre-baked sprite table indexed directly by `SpriteId` for O(1), zero-allocation rendering.
pub struct SpriteBank {
    slots: Vec<SpritePixels>,
}

impl SpriteBank {
    pub fn new() -> Self {
        let svec = |slice: &[&str]| -> Vec<String> { slice.iter().map(|s| (*s).to_string()).collect() };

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

        let grunt_a = svec(&[
            "....kkkkkk....", "...kllllllk...", "..kllllllllk..", "..kggggggggk..",
            "..kkooooookk..", "..kkyyyyookk..", "....kggggk....", "..kggllllggk..",
            "..kggggggggk..", "..kgdggggdgk..", "..kddddddddk..", "..kggggggggk..",
            "..kkggkkggkk..", "..kggkkkkggk..", "..kookkkkook..", "..koookkoook..",
        ]);
        let grunt_b = svec(&[
            "....kkkkkk....", "...kllllllk...", "..kllllllllk..", "..kggggggggk..",
            "..kkooooookk..", "..kkyyyyookk..", "....kggggk....", "..kggllllggk..",
            "..kggggggggk..", "..kgdggggdgk..", "..kddddddddk..", "..kggggggggk..",
            "..kkggkkggkk..", ".kggk....kggk.", ".kook....kook.", ".koook..koook.",
        ]);
        let mut grunt_c = grunt_a[0..12].to_vec();
        grunt_c.extend(svec(&["..kkggkkggkk..", "...kggkkggk...", "...kookkook...", "...kook.koook."]));
        let mut grunt_d = grunt_a[0..12].to_vec();
        grunt_d.extend(svec(&["..kkggkkggkk..", "...kggkkggk...", "...kookkook...", ".koook.kook..."]));

        let runner_a = svec(&[
            "....kkkkkk....", "...krrrrrrk...", "..krrrrrrrrk..", "..krddddddrk..",
            "..kwwwwwwwwk..", "..kkyywwyykk..", "....krrrrk....", "..krrrwwrrrk..",
            ".kkrrrrrrrrkk.", "..krdrrrrdrk..", "..kddddddddk..", "..krrrrrrrrk..",
            "..kkrrkkrrkk..", "..krrkkkkrrk..", "..kttkkkkttk..", "..ktttkktttk..",
        ]);
        let runner_b = svec(&[
            "....kkkkkk....", "...krrrrrrk...", "..krrrrrrrrk..", "..krddddddrk..",
            "..kwwwwwwwwk..", "..kkyywwyykk..", "....krrrrk....", "..krrrwwrrrk..",
            ".kkrrrrrrrrkk.", "..krdrrrrdrk..", "..kddddddddk..", "..krrrrrrrrk..",
            "..kkrrkkrrkk..", ".krrk....krrk.", ".kttk....kttk.", "kttk......kttk",
        ]);
        let mut runner_c = runner_a[0..12].to_vec();
        runner_c.extend(svec(&["..kkrrkkrrkk..", "...krrkkrrk...", "...kttkkttk...", "...kttk.ktttk."]));
        let mut runner_d = runner_a[0..12].to_vec();
        runner_d.extend(svec(&["..kkrrkkrrkk..", "...krrkkrrk...", "...kttkkttk...", ".ktttk.kttk..."]));

        let gunner = svec(&[
            "....kkkkkk....", "...kllllllk...", "..kllllllllk..", "..kggggggggk..",
            "..kkkkkkkkkk..", "..kyyooooook..", "....kggggk....", "..kggllllggk..",
            ".kggggggggggk.", "..kgglgglggk..", "..kddddddddk..", "..kggggggggk..",
            "..kkggkkggkk..", "..kggkkkkggk..", "..koookkoook..", "..koookkoook..",
        ]);
        let mut gunner_step = gunner[0..13].to_vec();
        gunner_step.extend(svec(&[".kggk....kggk.", ".koook..koook.", ".koook..koook."]));

        let hopper = svec(&[
            "....kkkkkk....", "...kwwwwwwk...", "..kppppppppk..", "..kpwwwwwwpk..",
            "..kpyyppyykp..", "..kppppppppk..", "..kqppppppqk..", "...kqqqqqqk...",
            "..kppppppppk..", "..kqqppppqqk..", ".kqqkkkkkkqqk.", ".kqqk....kqqk.",
            "kqqkk....kkqqk", "kkkk......kkkk",
        ]);
        let mut hopper_jump = hopper[0..10].to_vec();
        hopper_jump.extend(svec(&["..kqqk..kqqk..", "..kqqk..kqqk..", "..kqk....kqk..", "..kkk....kkk.."]));

        let drone_a = svec(&[
            "..kkkk....kkkk..", "...kk......kk...", "....kkkkkkkk....", "..kkppppppppkk..",
            ".kppppllllppppk.", ".kpprryyyyrrppk.", ".kppppppppppppk.", "..kkppppppppkk..",
            "....kppppppk....", ".....kkkkkk.....", "....kddkkddk....", ".....kk..kk.....",
        ]);
        let drone_b = svec(&[
            "...kkkk..kkkk...", "..kk......kk....", "....kkkkkkkk....", "..kkppppppppkk..",
            ".kppppllllppppk.", ".kpprryyyyrrppk.", ".kppppppppppppk.", "..kkppppppppkk..",
            "....kppppppk....", ".....kkkkkk.....", "....kddkkddk....", ".....kk..kk.....",
        ]);

        let sentry = svec(&[
            "....kkkkkkkk....", "..kksssssssskk..", ".kssllllllllssk.", ".kssssssssssssk.",
            ".kssskkkkkksssk.", ".ksskryyyyrkssk.", ".kssskkkkkksssk.", ".kssssssssssssk.",
            ".kssssssssssssk.", "..kkkkkkkkkkkk..", "..kttttttttttk..", "..ktoooooooootk.",
            "..kttttttttttk..", "..kkkkkkkkkkkk..", "...kk......kk...", "..kkkk....kkkk..",
        ]);

        let pod = svec(&[
            "....kkkkkkkk....", "..kkyyyyyyyykk..", ".kyywwwwwwwwyyk.", ".kywoooooooowyk.",
            ".kyowccwwccwoyk.", ".kyowcwyywcwoyk.", ".kyowccwwccwoyk.", ".kywoooooooowyk.",
            ".kyywwwwwwwwyyk.", "..kkyyyyyyyykk..", "....kkoooook....", ".....koyyok.....",
            "......kook......", ".......kk.......",
        ]);

        let boss = build_boss_rows();

        // Must match the exact variant order of SpriteId.
        let mut slots = Vec::with_capacity(SpriteId::COUNT);
        slots.push(bake_sprite(&hero_idle, HERO_PAL));
        slots.push(bake_sprite(&hero_run_a, HERO_PAL));
        slots.push(bake_sprite(&hero_run_b, HERO_PAL));
        slots.push(bake_sprite(&hero_run_c, HERO_PAL));
        slots.push(bake_sprite(&hero_run_d, HERO_PAL));
        slots.push(bake_sprite(&hero_breathe, HERO_PAL));
        slots.push(bake_sprite(&hero_jump, HERO_PAL));
        slots.push(bake_sprite(&grunt_a, GRUNT_PAL));
        slots.push(bake_sprite(&grunt_b, GRUNT_PAL));
        slots.push(bake_sprite(&grunt_c, GRUNT_PAL));
        slots.push(bake_sprite(&grunt_d, GRUNT_PAL));
        slots.push(bake_sprite(&runner_a, RUNNER_PAL));
        slots.push(bake_sprite(&runner_b, RUNNER_PAL));
        slots.push(bake_sprite(&runner_c, RUNNER_PAL));
        slots.push(bake_sprite(&runner_d, RUNNER_PAL));
        slots.push(bake_sprite(&gunner, GUNNER_PAL));
        slots.push(bake_sprite(&gunner_step, GUNNER_PAL));
        slots.push(bake_sprite(&hopper, HOPPER_PAL));
        slots.push(bake_sprite(&hopper_jump, HOPPER_PAL));
        slots.push(bake_sprite(&drone_a, DRONE_PAL));
        slots.push(bake_sprite(&drone_b, DRONE_PAL));
        slots.push(bake_sprite(&sentry, SENTRY_PAL));
        slots.push(bake_sprite(&pod, POD_PAL));
        slots.push(bake_sprite(&boss, BOSS_PAL));

        Self { slots }
    }

    #[inline]
    pub fn get(&self, id: SpriteId) -> &SpritePixels {
        &self.slots[id as usize]
    }
}

impl Default for SpriteBank {
    fn default() -> Self {
        Self::new()
    }
}
