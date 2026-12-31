pub use funtime_utilities::SpritePixels;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(usize)]
pub enum SpaceSpriteId {
    ShipCenter = 0,
    ShipLeft,
    ShipRight,
    // 10 Space Enemies (2 frames each where animated)
    XenoScoutA,
    XenoScoutB,
    VoidWeaverIdle,
    VoidWeaverBlink,
    NebulaJellyA,
    NebulaJellyB,
    StarLeechSwim,
    StarLeechLunge,
    GorgonEyeIdle,
    GorgonEyeCharge,
    BlightPodA,
    BlightPodB,
    BioMiteA,
    BioMiteB,
    CorsairAceCenter,
    CorsairAceBank,
    AegisDroneOpen,
    AegisDroneShield,
    RailTurretIdle,
    RailTurretAim,
    // 4 Space Bosses
    BossDreadnought,
    BossLeviathan,
    BossOvermind,
    BossValkyrie,
    BossValkyrieDash,
    // Ship Mounted Weapon Pods (20x14 overlays)
    MountPulse,
    MountTwin,
    MountSpread,
}

impl SpaceSpriteId {
    pub const COUNT: usize = SpaceSpriteId::MountSpread as usize + 1;
}

fn hex_rgba(hex: &str) -> [u8; 4] {
    let h = hex.trim_start_matches('#');
    let v = u32::from_str_radix(h, 16).unwrap_or(0xFFFFFF);
    [((v >> 16) & 0xFF) as u8, ((v >> 8) & 0xFF) as u8, (v & 0xFF) as u8, 255]
}

fn bake(rows: &[String], pal: &[(char, &str)]) -> SpritePixels {
    let w = rows.iter().map(|r| r.len()).max().unwrap_or(1).max(1);
    let h = rows.len().max(1);
    let mut rgba = vec![0u8; w * h * 4];
    let mut flash_rgba = vec![0u8; w * h * 4];
    for (y, row) in rows.iter().enumerate() {
        for (x, ch) in row.chars().enumerate() {
            if ch == '.' || ch == ' ' {
                continue;
            }
            if let Some(&(_, hex)) = pal.iter().find(|&&(k, _)| k == ch) {
                let c = hex_rgba(hex);
                let i = (y * w + x) * 4;
                rgba[i..i + 4].copy_from_slice(&c);
                flash_rgba[i..i + 4].copy_from_slice(&[255, 255, 255, 255]);
            }
        }
    }
    SpritePixels { w, h, rgba, flash_rgba }
}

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

fn to_strings(g: Vec<Vec<u8>>) -> Vec<String> {
    g.into_iter().map(|r| String::from_utf8(r).unwrap()).collect()
}

fn build_dreadnought() -> Vec<String> {
    const W: i32 = 60;
    const H: i32 = 38;
    let mut g = vec![vec![b'.'; W as usize]; H as usize];
    // Main armored hull
    grid_rect(&mut g, W, H, 12, 4, 36, 26, b'k');
    grid_rect(&mut g, W, H, 13, 5, 34, 24, b's');
    grid_rect(&mut g, W, H, 15, 6, 30, 5, b'l');
    grid_rect(&mut g, W, H, 16, 12, 28, 13, b't');
    // Wing weapon sponsons
    grid_sym(&mut g, W, H, 1, 10, 12, 22, b'k');
    grid_sym(&mut g, W, H, 2, 11, 10, 20, b'b');
    grid_sym(&mut g, W, H, 3, 12, 8, 4, b'c');
    grid_sym(&mut g, W, H, 4, 26, 6, 7, b't');
    grid_sym(&mut g, W, H, 5, 32, 4, 4, b'o');
    // Central plasma cannon + reactor core
    grid_rect(&mut g, W, H, 24, 14, 12, 12, b'k');
    grid_rect(&mut g, W, H, 25, 15, 10, 10, b'c');
    grid_rect(&mut g, W, H, 27, 17, 6, 6, b'w');
    grid_rect(&mut g, W, H, 26, 28, 8, 9, b'k');
    grid_rect(&mut g, W, H, 27, 29, 6, 7, b'r');
    grid_rect(&mut g, W, H, 29, 31, 2, 5, b'y');
    // Upper engine thrusters
    grid_sym(&mut g, W, H, 18, 0, 7, 5, b'k');
    grid_sym(&mut g, W, H, 19, 1, 5, 3, b'o');
    to_strings(g)
}

fn build_leviathan() -> Vec<String> {
    const W: i32 = 62;
    const H: i32 = 42;
    let mut g = vec![vec![b'.'; W as usize]; H as usize];
    // Curved space-monster horns
    grid_sym(&mut g, W, H, 3, 1, 9, 10, b'k');
    grid_sym(&mut g, W, H, 4, 2, 7, 8, b'w');
    grid_sym(&mut g, W, H, 7, 5, 5, 7, b'o');
    // Massive chitinous skull
    grid_rect(&mut g, W, H, 13, 4, 36, 28, b'k');
    grid_rect(&mut g, W, H, 14, 5, 34, 26, b'm');
    grid_rect(&mut g, W, H, 16, 6, 30, 6, b'r');
    // 4 glaring predatory eyes
    grid_sym(&mut g, W, H, 17, 13, 6, 4, b'k');
    grid_sym(&mut g, W, H, 18, 14, 4, 2, b'y');
    grid_sym(&mut g, W, H, 25, 11, 3, 3, b'g');
    // Gaping fanged maw
    grid_rect(&mut g, W, H, 20, 20, 22, 13, b'k');
    grid_rect(&mut g, W, H, 22, 22, 18, 9, b'd');
    for tx in [22, 26, 30, 34, 38] {
        grid_rect(&mut g, W, H, tx, 20, 2, 3, b'w');
        grid_rect(&mut g, W, H, tx, 29, 2, 3, b'w');
    }
    grid_rect(&mut g, W, H, 28, 24, 6, 4, b'g');
    // Lower mandible claws & lateral bio-fins
    grid_sym(&mut g, W, H, 2, 15, 11, 16, b'k');
    grid_sym(&mut g, W, H, 3, 16, 9, 13, b'p');
    grid_sym(&mut g, W, H, 4, 20, 6, 6, b'g');
    grid_sym(&mut g, W, H, 15, 32, 8, 9, b'k');
    grid_sym(&mut g, W, H, 16, 33, 6, 6, b'r');
    to_strings(g)
}

fn build_overmind() -> Vec<String> {
    const W: i32 = 54;
    const H: i32 = 46;
    let mut g = vec![vec![b'.'; W as usize]; H as usize];
    // Crown spires
    grid_rect(&mut g, W, H, 24, 0, 6, 9, b'k');
    grid_rect(&mut g, W, H, 25, 1, 4, 7, b'c');
    grid_sym(&mut g, W, H, 12, 3, 6, 8, b'k');
    grid_sym(&mut g, W, H, 13, 4, 4, 6, b'l');
    // Eldritch diamond shell
    for y in 7..37i32 {
        let dist = (y - 22).abs();
        let half = (23 - dist * 3 / 4).max(7);
        grid_rect(&mut g, W, H, 27 - half, y, half * 2, 1, b'k');
        if half > 2 {
            grid_rect(&mut g, W, H, 27 - (half - 2), y, (half - 2) * 2, 1, if y < 14 { b'l' } else { b'p' });
        }
        if half > 5 && y > 10 && y < 34 {
            grid_rect(&mut g, W, H, 27 - (half - 5), y, (half - 5) * 2, 1, b'd');
        }
    }
    // Giant central psionic eye
    grid_rect(&mut g, W, H, 17, 15, 20, 14, b'k');
    grid_rect(&mut g, W, H, 18, 16, 18, 12, b'w');
    grid_rect(&mut g, W, H, 21, 17, 12, 10, b'c');
    grid_rect(&mut g, W, H, 25, 18, 4, 8, b'k');
    grid_rect(&mut g, W, H, 26, 20, 2, 4, b'r');
    grid_sym(&mut g, W, H, 3, 17, 5, 12, b'k');
    grid_sym(&mut g, W, H, 4, 18, 3, 10, b'c');
    grid_rect(&mut g, W, H, 21, 37, 12, 8, b'k');
    grid_rect(&mut g, W, H, 22, 37, 10, 6, b'p');
    to_strings(g)
}

fn build_valkyrie(dashing: bool) -> Vec<String> {
    const W: i32 = 44;
    const H: i32 = 40;
    let mut g = vec![vec![b'.'; W as usize]; H as usize];
    let wy = if dashing { 12 } else { 8 };
    // Swept ace wings
    grid_sym(&mut g, W, H, 0, wy, 14, 8, b'k');
    grid_sym(&mut g, W, H, 1, wy + 1, 12, 6, b'r');
    grid_sym(&mut g, W, H, 2, wy + 2, 10, 3, b'p');
    grid_sym(&mut g, W, H, 3, wy + 8, 8, 6, b'k');
    grid_sym(&mut g, W, H, 4, wy + 8, 6, 4, b'c');
    // Armored cyber-pilot head & crest
    grid_rect(&mut g, W, H, 16, 2, 12, 10, b'k');
    grid_sym(&mut g, W, H, 14, 0, 3, 5, b'k');
    grid_sym(&mut g, W, H, 15, 1, 2, 3, b'y');
    grid_rect(&mut g, W, H, 17, 3, 10, 8, b'r');
    grid_rect(&mut g, W, H, 18, 6, 8, 3, b'k');
    grid_rect(&mut g, W, H, 19, 7, 6, 2, b'c');
    // Exosuit torso & twin forward lances
    grid_rect(&mut g, W, H, 14, 12, 16, 17, b'k');
    grid_rect(&mut g, W, H, 15, 13, 14, 15, b's');
    grid_rect(&mut g, W, H, 16, 14, 12, 5, b'r');
    grid_rect(&mut g, W, H, 20, 20, 4, 5, b'k');
    grid_rect(&mut g, W, H, 21, 21, 2, 3, b'y');
    grid_sym(&mut g, W, H, 12, 26, 6, 13, b'k');
    grid_sym(&mut g, W, H, 13, 27, 4, 11, b'c');
    grid_sym(&mut g, W, H, 14, 32, 2, 6, b'w');
    to_strings(g)
}

pub struct SpaceSpriteBank {
    slots: Vec<SpritePixels>,
}

impl SpaceSpriteBank {
    pub fn new() -> Self {
        let svec = |slice: &[&str]| -> Vec<String> { slice.iter().map(|s| (*s).to_string()).collect() };

        let ship_pal = &[
            ('k', "#080c18"), ('w', "#f1f5f9"), ('b', "#38bdf8"), ('c', "#4de2ff"),
            ('s', "#64748b"), ('o', "#ff9a3c"), ('y', "#fde047"),
        ];
        let xeno_pal = &[
            ('k', "#071408"), ('g', "#65a30d"), ('l', "#a3e635"), ('d', "#365314"),
            ('y', "#fde047"), ('c', "#4de2ff"),
        ];
        let weaver_pal = &[
            ('k', "#120720"), ('p', "#7e22ce"), ('l', "#c084fc"), ('d', "#3b0764"),
            ('w', "#f5f3ff"), ('c', "#22d3ee"), ('r', "#ff4fa3"),
        ];
        let jelly_pal = &[
            ('k', "#071426"), ('b', "#0284c7"), ('c', "#38bdf8"), ('w', "#e0f2fe"),
            ('p', "#a855f7"), ('y', "#fde047"),
        ];
        let leech_pal = &[
            ('k', "#16040b"), ('r', "#e11d48"), ('l', "#fb7185"), ('d', "#881337"),
            ('w', "#fff1f2"), ('y', "#fde047"),
        ];
        let gorgon_pal = &[
            ('k', "#140409"), ('m', "#881337"), ('r', "#f43f5e"), ('d', "#4c0519"),
            ('w', "#ffe4e6"), ('y', "#fde047"), ('o', "#fb923c"),
        ];
        let blight_pal = &[
            ('k', "#0b1407"), ('g', "#4d7c0f"), ('l', "#84cc16"), ('p', "#a855f7"),
            ('y', "#bef264"), ('d', "#365314"),
        ];
        let mite_pal = &[
            ('k', "#0c1406"), ('g', "#65a30d"), ('l', "#bef264"), ('r', "#fb7185"),
        ];
        let corsair_pal = &[
            ('k', "#120612"), ('r', "#e11d48"), ('p', "#ff4fa3"), ('d', "#4c0519"),
            ('s', "#94a3b8"), ('c', "#4de2ff"), ('y', "#ffe45c"),
        ];
        let aegis_pal = &[
            ('k', "#0c1424"), ('s', "#64748b"), ('l', "#cbd5e1"), ('c', "#4de2ff"),
            ('b', "#0284c7"), ('r', "#ff4d6a"), ('y', "#fde047"),
        ];
        let turret_pal = &[
            ('k', "#14111c"), ('s', "#64748b"), ('l', "#cbd5e1"), ('o', "#f97316"),
            ('r', "#ff3b5c"), ('y', "#fde047"), ('c', "#4de2ff"),
        ];

        let boss_dread_pal = &[
            ('k', "#0b0f1c"), ('s', "#64748b"), ('l', "#cbd5e1"), ('t', "#334155"),
            ('b', "#1d4ed8"), ('c', "#4de2ff"), ('r', "#ff3b5c"), ('y', "#fde047"),
            ('o', "#ff9a3c"), ('w', "#ffffff"),
        ];
        let boss_lev_pal = &[
            ('k', "#12040a"), ('m', "#881337"), ('r', "#e11d48"), ('d', "#4c0519"),
            ('p', "#7e22ce"), ('g', "#84cc16"), ('y', "#bef264"), ('w', "#ffe4e6"),
            ('o', "#fb923c"),
        ];
        let boss_mind_pal = weaver_pal;
        let boss_valk_pal = &[
            ('k', "#0b0612"), ('r', "#e11d48"), ('p', "#ff4fa3"), ('s', "#475569"),
            ('c', "#4de2ff"), ('y', "#ffe45c"), ('w', "#ffffff"),
        ];

        let ship_center = svec(&[
            ".......kk.......",
            "......kwwk......",
            "......kcck......",
            ".....kwccwk.....",
            ".....kwwwwk.....",
            "....kbbwwbbk....",
            "...kbbbwwbbbk...",
            "..kbbbswwsbbbk..",
            ".kbbk.kwwk.kbbk.",
            "kbbk..kwwk..kbbk",
            "kkk...ksswk..kkk",
            "......kook......",
            "......koyk......",
            ".......kk.......",
        ]);
        let ship_left = svec(&[
            "......kk........",
            ".....kwwk.......",
            ".....kcck.......",
            "....kwccwk......",
            "....kwwwwk......",
            "...kbbwwbbk.....",
            "..kbbbwwbbbk....",
            ".kbbkswwsbbk....",
            "kbbk.kwwk.kbk...",
            "kkk..kwwk..kkk..",
            ".....ksswk......",
            ".....kook.......",
            ".....koyk.......",
            "......kk........",
        ]);
        let ship_right = svec(&[
            "........kk......",
            ".......kwwk.....",
            ".......kcck.....",
            "......kwccwk....",
            "......kwwwwk....",
            ".....kbbwwbbk...",
            "....kbbbwwbbbk..",
            "....kbbbswwskbk.",
            "...kbk.kwwk.kbbk",
            "..kkk..kwwk..kkk",
            "......ksswk.....",
            ".......kook.....",
            ".......koyk.....",
            "........kk......",
        ]);

        let xeno_a = svec(&[
            "..kk........kk..",
            ".kllk......kllk.",
            "kllggkkkkkkggllk",
            "klgggggggggggglk",
            ".kkggyyyyyyggkk.",
            "..kggddccddggk..",
            "..kddddddddddk..",
            "...kddk..kddk...",
            "....kk....kk....",
            "................",
            "................",
            "................",
        ]);
        let xeno_b = svec(&[
            "................",
            "..kk........kk..",
            ".kllkkkkkkkkllk.",
            "kllggggggggggllk",
            "klgggyyyyyyggglk",
            ".kkggddccddggkk.",
            "..kddddddddddk..",
            "..kddk....kddk..",
            "...kk......kk...",
            "................",
            "................",
            "................",
        ]);

        let weaver_idle = svec(&[
            "....kkkkkkkk....",
            "..kkppppppppkk..",
            ".kpppllllllpppk.",
            ".kppwcwrrwcwppk.",
            "kpppwcwrrwcwpppk",
            "kpppddddddddpppk",
            ".kppdkccckdpppk.",
            "..kkpdddddpkkk..",
            "...kppk..kppk...",
            "..kppk....kppk..",
            "..kdk......kdk..",
            "................",
            "................",
            "................",
            "................",
            "................",
        ]);
        let weaver_blink = svec(&[
            "....kkkkkkkk....",
            "..kkllllllllkk..",
            ".kllccccccccclk.",
            ".kllwwwwwwwwllk.",
            "klllcwwwwwwclllk",
            "klllcccccccccllk",
            ".klllpppppppllk.",
            "..kkllllllllkk..",
            "...kcck..kcck...",
            "....kk....kk....",
            "................",
            "................",
            "................",
            "................",
            "................",
            "................",
        ]);

        let jelly_a = svec(&[
            "....kkkkkkkk....",
            "..kkcccccccckk..",
            ".kccwwwwwwwwcck.",
            "kccwbbbbbbbbwcck",
            "kcbbpyybbpyybbck",
            "kbbbbbbbbbbbbbbk",
            ".kkbbbbbbbbbbkk.",
            "..kcck.kk.kcck..",
            "..kppk.kk.kppk..",
            ".kcck..kk..kcck.",
            ".kppk......kppk.",
            "..kk........kk..",
            "................",
            "................",
        ]);
        let jelly_b = svec(&[
            "...kkkkkkkkkk...",
            ".kkcccccccccckk.",
            "kccwwwwwwwwwwcck",
            "kcbppppbbppppbck",
            "kcbbpyybbpyybbck",
            ".kkbbbbbbbbbbkk.",
            "..kcck.kk.kcck..",
            "...kppk..kppk...",
            "...kcck..kcck...",
            "....kk....kk....",
            "................",
            "................",
            "................",
            "................",
        ]);

        let leech_swim = svec(&[
            "...kk......kk...",
            "..krrk....krrk..",
            "..krrkkkkkkrrk..",
            ".krrrrrrrrrrrrk.",
            ".krrddddddddrrk.",
            "..kddyyddyyddk..",
            "..kddddddddddk..",
            "...krrrrrrrrk...",
            "...krrddddrrk...",
            "....krrrrrrk....",
            "....kddwwddk....",
            ".....kwwwwk.....",
            ".....krrkrr.....",
            "......kk.k......",
            "................",
            "................",
        ]);
        let leech_lunge = svec(&[
            "..kk........kk..",
            ".kllk......kllk.",
            "..krrkkkkkkrrk..",
            ".krrrrrrrrrrrrk.",
            ".krdyyyyyyyyddk.",
            "..krrrrrrrrrrk..",
            "...kddddddddk...",
            "...krrrrrrrrk...",
            "....kddwwddk....",
            "...kwwwwwwwwk...",
            "...kwwk..kwwk...",
            "....kk....kk....",
            "................",
            "................",
            "................",
            "................",
        ]);

        let gorgon_idle = svec(&[
            "..kk..........kk..",
            ".kwwk........kwwk.",
            "..kmkkkkkkkkkkmk..",
            ".kmmmmmmmmmmmmmmk.",
            "kmmrrrrrrrrrrrrmmk",
            "kmmkddddddddddkmmk",
            "kmmkdwwyyyywwdkmmk",
            "kmmkdyyrrrrryykmmk",
            ".kdkdwwyyyywwdkdk.",
            "..kkddddddddddkk..",
            "...kmk.kwwk.kmk...",
            "...kdk.kwwk.kdk...",
            "....k...kk...k....",
            "..................",
            "..................",
            "..................",
        ]);
        let gorgon_charge = svec(&[
            "..kk..........kk..",
            ".kwwk........kwwk.",
            "..kmkkkkkkkkkkmk..",
            ".kmmmmmmmmmmmmmmk.",
            "kmmrrrrrrrrrrrrmmk",
            "kmmkddddddddddkmmk",
            "kmmkdyyyyyyyydkmmk",
            "kmmkdyyyyyyyydkmmk",
            ".kdkddddddddddkdk.",
            "..kkwkkwwwwkkwkk..",
            "...kdk.kwwk.kdk...",
            "....k...kk...k....",
            "..................",
            "..................",
            "..................",
            "..................",
        ]);

        let blight_a = svec(&[
            "....kkkkkkkk....",
            "..kkggggggggkk..",
            ".kggppppppppggk.",
            "kggppyyggyyppggk",
            "kggllggggggllggk",
            "kggllddddddggllk",
            "kggppddddddppggk",
            ".kggggggggggggk.",
            "..kkddddddddkk..",
            "...kggk..kggk...",
            "....kk....kk....",
            "................",
            "................",
            "................",
            "................",
            "................",
        ]);
        let blight_b = svec(&[
            "...kkkkkkkkkk...",
            ".kkggggggggggkk.",
            "kggppyyggyyppggk",
            "kggppppppppppggk",
            "kggllggggggllggk",
            "kggddddddddddggk",
            ".kkggggggggggkk.",
            "..kggk....kggk..",
            "...kk......kk...",
            "................",
            "................",
            "................",
            "................",
            "................",
            "................",
            "................",
        ]);

        let mite_a = svec(&[
            "...kkkkkk...",
            ".kkllllllkk.",
            "kllggrrggllk",
            "kggggggggggk",
            ".kkggggggkk.",
            "kggk.kk.kggk",
            "kkk..kk..kkk",
            "............",
            "............",
            "............",
        ]);
        let mite_b = svec(&[
            "...kkkkkk...",
            ".kkllllllkk.",
            "kllggrrggllk",
            "kggggggggggk",
            ".kkggggggkk.",
            ".kggk..kggk.",
            "..kk....kk..",
            "............",
            "............",
            "............",
        ]);

        let corsair_center = svec(&[
            "......kkkk......",
            ".....krrrrk.....",
            ".....ksssyk.....",
            "....krrrrrrk....",
            "...krrrrrrrrk...",
            "..krrkcccckrrk..",
            ".krrkdkcckdkrrk.",
            "kppk.krrrrk.kppk",
            "krrk.kddddk.krrk",
            "kdk..kddddk..kdk",
            ".k...krkkrk...k.",
            ".....kpk.kp.....",
            ".....kyk.ky.....",
            "................",
        ]);
        let corsair_bank = svec(&[
            ".....kkkk.......",
            "....krrrrk......",
            "....ksssyk......",
            "...krrrrrrk.....",
            "..krrrrrrrrk....",
            ".krrkcccckrrk...",
            "kppkdkcckdkrrk..",
            "krrk.krrrrk.kpk.",
            "kdk..kddddk..kk.",
            ".k...krkkrk.....",
            ".....kpk.kp.....",
            ".....kyk.ky.....",
            "................",
            "................",
        ]);

        let aegis_open = svec(&[
            "....kkkkkkkk....",
            "..kksssssssskk..",
            ".kssllllllllssk.",
            "kssskkrrrrkksssk",
            "ksskrryyyyrrkssk",
            "kssskkrrrrkksssk",
            ".kssssssssssssk.",
            "..kkbbbbbbbbkk..",
            "...kssccccssk...",
            "....kkkkkkkk....",
            "................",
            "................",
            "................",
            "................",
        ]);
        let aegis_shield = svec(&[
            "....kkkkkkkk....",
            "..kkcccccccckk..",
            ".kccsssssssscck.",
            "kccssllllllsscck",
            "kccssccccccsscck",
            "kccsssssssssscck",
            ".kccbbbbbbbbcck.",
            "..kkcccccccckk..",
            "...kccsssscck...",
            "....kkkkkkkk....",
            "................",
            "................",
            "................",
            "................",
        ]);

        let turret_idle = svec(&[
            "....kkkkkkkk....",
            "..kksssssssskk..",
            ".kssllllllllssk.",
            ".kssskkkkkksssk.",
            ".ksskssrrsskssk.",
            ".kssskkkkkksssk.",
            "..kksssssssskk..",
            "..kskksssskksk..",
            ".kssk.kssk.kssk.",
            ".ksk..kssk..ksk.",
            ".ksk..kcck..ksk.",
            "..k....kk....k..",
            "................",
            "................",
            "................",
            "................",
        ]);
        let turret_aim = svec(&[
            "....kkkkkkkk....",
            "..kksssssssskk..",
            ".kssllllllllssk.",
            ".kssskkkkkksssk.",
            ".ksskryyyyrkssk.",
            ".kssskkkkkksssk.",
            "..kksssssssskk..",
            "..kskksssskksk..",
            ".kssk.koor.kssk.",
            ".ksk..krrk..ksk.",
            ".ksk..kyyk..ksk.",
            "..k....kk....k..",
            "................",
            "................",
            "................",
            "................",
        ]);

        let svec = |slice: &[&str]| -> Vec<String> { slice.iter().map(|s| (*s).to_string()).collect() };
        let mount_pal: &[(char, &str)] = &[
            ('k', "#090d1a"), ('s', "#64748b"), ('l', "#cbd5e1"),
            ('y', "#ffe45c"), ('c', "#4de2ff"), ('w', "#ffffff"),
            ('o', "#ff9a3c"), ('a', "#ffd166"),
        ];
        let mount_pulse = svec(&[
            "........kkkk........",
            "........kwwk........",
            "........kyyk........",
            "........kssk........",
            ".........kk.........",
            "....................",
            "....................",
            "....................",
            "....................",
            "....................",
            "....................",
            "....................",
            "....................",
            "....................",
        ]);
        let mount_twin = svec(&[
            "..kkk..........kkk..",
            "..kwk..........kwk..",
            "..kck..........kck..",
            "..kck..........kck..",
            ".kcsck........kcwck.",
            ".ksssk........ksssk.",
            ".kslsk........kslsk.",
            "..kkk..........kkk..",
            "....................",
            "....................",
            "....................",
            "....................",
            "....................",
            "....................",
        ]);
        let mount_spread = svec(&[
            "........kkkk........",
            ".kkk....kaak....kkk.",
            ".kak...koooak...kak.",
            "koook..ksssk...koook",
            "koook...kkk....koook",
            "ksssk..........ksssk",
            ".kkk............kkk.",
            "....................",
            "....................",
            "....................",
            "....................",
            "....................",
            "....................",
            "....................",
        ]);

        let dread = build_dreadnought();
        let lev = build_leviathan();
        let mind = build_overmind();
        let valk = build_valkyrie(false);
        let valk_dash = build_valkyrie(true);

        let slots = vec![
            bake(&ship_center, ship_pal),
            bake(&ship_left, ship_pal),
            bake(&ship_right, ship_pal),
            bake(&xeno_a, xeno_pal),
            bake(&xeno_b, xeno_pal),
            bake(&weaver_idle, weaver_pal),
            bake(&weaver_blink, weaver_pal),
            bake(&jelly_a, jelly_pal),
            bake(&jelly_b, jelly_pal),
            bake(&leech_swim, leech_pal),
            bake(&leech_lunge, leech_pal),
            bake(&gorgon_idle, gorgon_pal),
            bake(&gorgon_charge, gorgon_pal),
            bake(&blight_a, blight_pal),
            bake(&blight_b, blight_pal),
            bake(&mite_a, mite_pal),
            bake(&mite_b, mite_pal),
            bake(&corsair_center, corsair_pal),
            bake(&corsair_bank, corsair_pal),
            bake(&aegis_open, aegis_pal),
            bake(&aegis_shield, aegis_pal),
            bake(&turret_idle, turret_pal),
            bake(&turret_aim, turret_pal),
            bake(&dread, boss_dread_pal),
            bake(&lev, boss_lev_pal),
            bake(&mind, boss_mind_pal),
            bake(&valk, boss_valk_pal),
            bake(&valk_dash, boss_valk_pal),
            bake(&mount_pulse, mount_pal),
            bake(&mount_twin, mount_pal),
            bake(&mount_spread, mount_pal),
        ];
        debug_assert_eq!(slots.len(), SpaceSpriteId::COUNT);
        Self { slots }
    }

    #[inline]
    pub fn get(&self, id: SpaceSpriteId) -> &SpritePixels {
        &self.slots[id as usize]
    }
}

impl Default for SpaceSpriteBank {
    fn default() -> Self {
        Self::new()
    }
}
