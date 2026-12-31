use crate::constants::{EnemyKind, GROUND_ROW, PLAT_ROWS, ROWS, TILE, TILE_F};
use crate::rng::Mulberry32;

pub const T_EMPTY: u8 = 0;
pub const T_GROUND: u8 = 1;
pub const T_BLOCK: u8 = 2;
pub const T_BRICK: u8 = 3;
pub const T_METAL: u8 = 4;
pub const T_PLAT: u8 = 5;
pub const T_SPIKE: u8 = 6;

#[derive(Debug, Clone)]
pub struct EnemySpawn {
    pub kind: EnemyKind,
    pub x: f32,
    pub y: f32,
    pub row: i32,
}

#[derive(Debug, Clone)]
pub struct Point {
    pub x: f32,
    pub y: f32,
}

#[derive(Debug, Clone)]
pub struct Rect {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

#[derive(Debug, Clone)]
pub struct LevelData {
    pub stage: i32,
    pub theme: usize,
    pub cols: usize,
    pub width: f32,
    pub grid: Vec<u8>,
    pub spawn: Point,
    pub enemies: Vec<EnemySpawn>,
    pub checkpoints: Vec<Point>,
    pub portal: Rect,
    pub arena_x: f32,
    pub has_boss: bool,
}

#[derive(Clone, Copy)]
enum EncounterSlot {
    FrontPatrol,
    FastRush,
    HeavyRanged,
    Leaper,
    Turret,
    Aerial,
    MutantBrute,
    Psychic,
    Pod,
}

struct ChunkDef {
    id: &'static str,
    w: usize,
    ground: &'static str,
    plats: &'static [(usize, usize, usize)],
    blocks: &'static [(usize, usize, usize, usize, char)],
    ents: &'static [(EncounterSlot, usize, i32)],
    cp: Option<(usize, i32)>,
    min_stage: i32,
    weight: f32,
}

const CHUNKS: &[ChunkDef] = &[
    ChunkDef { id: "start", w: 10, ground: "##########", plats: &[], blocks: &[], ents: &[], cp: None, min_stage: 1, weight: 0.0 },
    ChunkDef { id: "flat", w: 10, ground: "##########", plats: &[], blocks: &[], ents: &[(EncounterSlot::FrontPatrol, 6, 15)], cp: None, min_stage: 1, weight: 1.0 },
    ChunkDef {
        id: "crawlerDen",
        w: 12,
        ground: "############",
        plats: &[(3, 2, 3), (0, 6, 4)],
        blocks: &[(4, 13, 2, 2, 'x')],
        ents: &[(EncounterSlot::FastRush, 2, 15), (EncounterSlot::FastRush, 9, 15), (EncounterSlot::FrontPatrol, 8, 10)],
        cp: None,
        min_stage: 2,
        weight: 1.1,
    },
    ChunkDef {
        id: "platformIntro",
        w: 12,
        ground: "############",
        plats: &[(3, 1, 4), (0, 4, 4), (1, 7, 4)],
        blocks: &[],
        ents: &[(EncounterSlot::FrontPatrol, 6, 10)],
        cp: None,
        min_stage: 1,
        weight: 1.1,
    },
    ChunkDef {
        id: "gapSmall",
        w: 12,
        ground: "#####..#####",
        plats: &[],
        blocks: &[],
        ents: &[(EncounterSlot::FrontPatrol, 9, 15), (EncounterSlot::Aerial, 6, 7)],
        cp: None,
        min_stage: 1,
        weight: 0.95,
    },
    ChunkDef {
        id: "gapWide",
        w: 12,
        ground: "####...#####",
        plats: &[(1, 5, 2)],
        blocks: &[],
        ents: &[(EncounterSlot::Aerial, 6, 5), (EncounterSlot::FastRush, 10, 15)],
        cp: None,
        min_stage: 2,
        weight: 0.9,
    },
    ChunkDef {
        id: "stairs",
        w: 14,
        ground: "##############",
        plats: &[(3, 1, 3), (0, 3, 4), (1, 6, 4), (2, 9, 4)],
        blocks: &[],
        ents: &[(EncounterSlot::FrontPatrol, 8, 8), (EncounterSlot::Pod, 11, 6)],
        cp: None,
        min_stage: 1,
        weight: 0.95,
    },
    ChunkDef {
        id: "contraBridge",
        w: 14,
        ground: "###........###",
        plats: &[(3, 2, 10), (1, 4, 6)],
        blocks: &[],
        ents: &[(EncounterSlot::FrontPatrol, 7, 12), (EncounterSlot::FastRush, 6, 8), (EncounterSlot::Aerial, 10, 5)],
        cp: None,
        min_stage: 1,
        weight: 1.15,
    },
    ChunkDef {
        id: "splitRoutes",
        w: 14,
        ground: "##############",
        plats: &[(3, 1, 4), (3, 9, 4), (0, 3, 8), (2, 5, 5)],
        blocks: &[(6, 14, 2, 1, 'x')],
        ents: &[(EncounterSlot::FastRush, 4, 15), (EncounterSlot::HeavyRanged, 7, 6), (EncounterSlot::Pod, 11, 12)],
        cp: None,
        min_stage: 1,
        weight: 1.1,
    },
    ChunkDef {
        id: "towerClimb",
        w: 14,
        ground: "##############",
        plats: &[(3, 1, 4), (0, 4, 5), (1, 1, 5), (2, 4, 6), (4, 6, 5)],
        blocks: &[(11, 13, 2, 2, 'x')],
        ents: &[(EncounterSlot::Pod, 8, 4), (EncounterSlot::FrontPatrol, 6, 10), (EncounterSlot::Leaper, 5, 15)],
        cp: None,
        min_stage: 1,
        weight: 0.95,
    },
    ChunkDef {
        id: "catwalkOverpass",
        w: 12,
        ground: "############",
        plats: &[(3, 1, 10), (1, 3, 6)],
        blocks: &[],
        ents: &[(EncounterSlot::FrontPatrol, 6, 12), (EncounterSlot::Psychic, 5, 5)],
        cp: None,
        min_stage: 2,
        weight: 1.0,
    },
    ChunkDef {
        id: "fortressBunker",
        w: 14,
        ground: "##############",
        plats: &[(3, 1, 3), (3, 10, 3), (1, 3, 8)],
        blocks: &[(4, 11, 6, 1, 'B')],
        ents: &[(EncounterSlot::MutantBrute, 7, 15), (EncounterSlot::HeavyRanged, 6, 8)],
        cp: None,
        min_stage: 2,
        weight: 1.1,
    },
    ChunkDef {
        id: "skyStack",
        w: 16,
        ground: "####^^....^^####",
        plats: &[(3, 2, 12), (1, 4, 8), (4, 6, 4)],
        blocks: &[],
        ents: &[(EncounterSlot::HeavyRanged, 8, 12), (EncounterSlot::Aerial, 8, 3), (EncounterSlot::Leaper, 6, 8)],
        cp: None,
        min_stage: 2,
        weight: 1.0,
    },
    ChunkDef {
        id: "turretOverwatch",
        w: 12,
        ground: "############",
        plats: &[(0, 2, 4)],
        blocks: &[(2, 13, 2, 2, 'x')],
        ents: &[(EncounterSlot::Turret, 8, 15), (EncounterSlot::Psychic, 4, 6)],
        cp: None,
        min_stage: 2,
        weight: 1.05,
    },
    ChunkDef {
        id: "ninjaRooftops",
        w: 14,
        ground: "###..####..###",
        plats: &[(3, 1, 4), (0, 5, 5), (2, 8, 5)],
        blocks: &[],
        ents: &[(EncounterSlot::Leaper, 7, 10), (EncounterSlot::FastRush, 10, 6), (EncounterSlot::Aerial, 4, 5)],
        cp: None,
        min_stage: 2,
        weight: 1.05,
    },
    ChunkDef {
        id: "mutantMarsh",
        w: 14,
        ground: "##############",
        plats: &[(3, 2, 3), (1, 7, 4)],
        blocks: &[(5, 14, 1, 1, 'B')],
        ents: &[(EncounterSlot::MutantBrute, 8, 15), (EncounterSlot::FastRush, 4, 15), (EncounterSlot::Aerial, 9, 5)],
        cp: None,
        min_stage: 3,
        weight: 1.1,
    },
    ChunkDef {
        id: "bunkerPyro",
        w: 14,
        ground: "##############",
        plats: &[(0, 2, 4), (1, 8, 4)],
        blocks: &[(5, 12, 2, 3, 'x')],
        ents: &[(EncounterSlot::HeavyRanged, 9, 15), (EncounterSlot::Turret, 10, 8), (EncounterSlot::Pod, 3, 9)],
        cp: None,
        min_stage: 3,
        weight: 1.05,
    },
    ChunkDef {
        id: "stalkerRuins",
        w: 14,
        ground: "#####..#######",
        plats: &[(3, 2, 4), (0, 7, 5), (2, 3, 4)],
        blocks: &[],
        ents: &[(EncounterSlot::Leaper, 9, 10), (EncounterSlot::Psychic, 5, 4), (EncounterSlot::MutantBrute, 11, 15)],
        cp: None,
        min_stage: 4,
        weight: 1.1,
    },
    ChunkDef { id: "spikes", w: 10, ground: "###^##^###", plats: &[(3, 3, 4)], blocks: &[], ents: &[(EncounterSlot::Aerial, 5, 7)], cp: None, min_stage: 1, weight: 0.7 },
    ChunkDef {
        id: "pods",
        w: 10,
        ground: "##########",
        plats: &[],
        blocks: &[],
        ents: &[(EncounterSlot::Pod, 4, 12), (EncounterSlot::FrontPatrol, 8, 15)],
        cp: None,
        min_stage: 1,
        weight: 1.0,
    },
    ChunkDef {
        id: "skyRoad",
        w: 12,
        ground: "####..######",
        plats: &[(0, 5, 3), (2, 8, 3)],
        blocks: &[],
        ents: &[(EncounterSlot::Aerial, 8, 5), (EncounterSlot::HeavyRanged, 9, 15)],
        cp: None,
        min_stage: 3,
        weight: 0.95,
    },
    ChunkDef {
        id: "dense",
        w: 12,
        ground: "#####..#####",
        plats: &[(3, 1, 3), (1, 7, 4)],
        blocks: &[(7, 13, 2, 2, 'x')],
        ents: &[(EncounterSlot::HeavyRanged, 3, 15), (EncounterSlot::Turret, 9, 8)],
        cp: None,
        min_stage: 4,
        weight: 1.0,
    },
    ChunkDef { id: "checkpoint", w: 8, ground: "########", plats: &[], blocks: &[], ents: &[], cp: Some((4, 15)), min_stage: 1, weight: 0.0 },
    ChunkDef { id: "finish", w: 10, ground: "##########", plats: &[], blocks: &[], ents: &[], cp: None, min_stage: 1, weight: 0.0 },
    ChunkDef {
        id: "arena",
        w: 30,
        ground: "##############################",
        plats: &[(3, 1, 3), (3, 26, 3), (0, 3, 4), (0, 22, 4), (1, 9, 3), (1, 17, 3), (2, 4, 4), (2, 22, 4), (4, 12, 6)],
        blocks: &[],
        ents: &[],
        cp: None,
        min_stage: 1,
        weight: 0.0,
    },
];

/// Maps abstract encounter slots to stage- & difficulty-appropriate creatures.
fn pick_enemy_for_stage(
    slot: EncounterSlot,
    stage: i32,
    complexity: f32,
    rng: &mut Mulberry32,
) -> EnemyKind {
    let r = rng.next_f32();
    let skilled = complexity >= 0.52;
    let beginner = complexity < 0.24;
    match slot {
        EncounterSlot::Pod => EnemyKind::Pod,
        EncounterSlot::FrontPatrol => match stage {
            1 if beginner => EnemyKind::Trooper,
            1 => if r < 0.72 { EnemyKind::Trooper } else { EnemyKind::Crawler },
            2 => if r < 0.48 && !skilled { EnemyKind::Trooper } else if r < 0.75 { EnemyKind::Trooper } else { EnemyKind::Assassin },
            3 => if r < 0.42 { EnemyKind::Trooper } else if r < 0.75 { EnemyKind::Pyro } else { EnemyKind::Crawler },
            _ => if r < 0.32 && skilled { EnemyKind::Stalker } else if r < 0.68 { EnemyKind::Assassin } else { EnemyKind::Trooper },
        },
        EncounterSlot::FastRush => match stage {
            1 if beginner => EnemyKind::Crawler,
            1 => if r < 0.65 { EnemyKind::Crawler } else { EnemyKind::Skitter },
            2 => if skilled || r < 0.55 { EnemyKind::Assassin } else { EnemyKind::Crawler },
            3 => if r < 0.42 { EnemyKind::Crawler } else if r < 0.75 { EnemyKind::Skitter } else { EnemyKind::Assassin },
            _ => if r < 0.42 { EnemyKind::Assassin } else if r < 0.74 { EnemyKind::Skitter } else { EnemyKind::Crawler },
        },
        EncounterSlot::HeavyRanged => match stage {
            1 => EnemyKind::Trooper,
            2 => if skilled || r > 0.55 { EnemyKind::Sentry } else { EnemyKind::Trooper },
            3 => if r < 0.55 { EnemyKind::Pyro } else { EnemyKind::SporeHulk },
            _ => if skilled && r < 0.40 { EnemyKind::SporeHulk } else if r < 0.76 { EnemyKind::Pyro } else { EnemyKind::Sentry },
        },
        EncounterSlot::Leaper => match stage {
            1 if beginner => EnemyKind::Crawler,
            1 => if r < 0.70 { EnemyKind::Crawler } else { EnemyKind::Skitter },
            2 => if skilled || r < 0.65 { EnemyKind::Assassin } else { EnemyKind::Crawler },
            _ => if r < 0.58 { EnemyKind::Stalker } else { EnemyKind::Assassin },
        },
        EncounterSlot::Turret => {
            if stage <= 1 && beginner {
                EnemyKind::Trooper
            } else {
                EnemyKind::Sentry
            }
        }
        EncounterSlot::Aerial => match stage {
            1 if beginner => EnemyKind::Drone,
            1 => if skilled && r > 0.75 { EnemyKind::PsyEye } else { EnemyKind::Drone },
            2 => if skilled || r > 0.55 { EnemyKind::PsyEye } else { EnemyKind::Drone },
            3 => if r < 0.50 { EnemyKind::Drone } else { EnemyKind::Vespoid },
            _ => if r < 0.38 { EnemyKind::Vespoid } else if r < 0.72 { EnemyKind::PsyEye } else { EnemyKind::Drone },
        },
        EncounterSlot::MutantBrute => match stage {
            1 => EnemyKind::Crawler,
            2 => if skilled || r > 0.50 { EnemyKind::SporeHulk } else { EnemyKind::Crawler },
            _ => if r < 0.62 { EnemyKind::SporeHulk } else { EnemyKind::Stalker },
        },
        EncounterSlot::Psychic => match stage {
            1 if beginner => EnemyKind::Drone,
            1 => if skilled { EnemyKind::PsyEye } else { EnemyKind::Drone },
            2 | 3 => EnemyKind::PsyEye,
            _ => if r < 0.65 { EnemyKind::PsyEye } else { EnemyKind::Vespoid },
        },
    }
}

fn find_chunk(id: &str) -> &'static ChunkDef {
    CHUNKS.iter().find(|c| c.id == id).expect("chunk exists")
}

pub fn theme_for_stage(stage: i32) -> usize {
    ((stage.max(1) - 1) % 5) as usize
}

pub fn has_boss(stage: i32) -> bool {
    stage > 0 && stage % 3 == 0
}

fn is_gap_chunk(id: &str) -> bool {
    matches!(
        id,
        "gapSmall" | "gapWide" | "ninjaRooftops" | "skyRoad" | "contraBridge" | "skyStack" | "stalkerRuins"
    )
}

pub fn expected_stage_time(stage: i32) -> f32 {
    42.0 + (stage - 1).max(0) as f32 * 8.0 + if has_boss(stage) { 18.0 } else { 0.0 }
}

pub fn generate_level(stage: i32, seed: u32) -> LevelData {
    generate_level_with_complexity(stage, seed, 0.12)
}

pub fn generate_level_with_complexity(stage: i32, seed: u32, complexity: f32) -> LevelData {
    let mut rng = Mulberry32::new(seed.wrapping_add((stage as u32).wrapping_mul(7919)));
    let boss_stage = has_boss(stage);
    let base_target = if stage <= 1 {
        240usize
    } else {
        (310 + (stage - 1) * 20).min(420) as usize
    };
    let target_cols = base_target - if boss_stage { 36 } else { 0 };

    let mut plan: Vec<&'static ChunkDef> = Vec::new();
    let mut used: usize = 0;

    let start_chunk = find_chunk("start");
    let flat_chunk = find_chunk("flat");
    plan.push(start_chunk);
    used += start_chunk.w;
    plan.push(flat_chunk);
    used += flat_chunk.w;
    if stage == 1 {
        // Guarantee an early weapon/power-up pod and clean runway in Level 1
        let pods_chunk = find_chunk("pods");
        plan.push(pods_chunk);
        used += pods_chunk.w;
    }

    let pool: Vec<&'static ChunkDef> = CHUNKS
        .iter()
        .filter(|c| {
            !matches!(c.id, "start" | "flat" | "checkpoint" | "finish" | "arena") && c.min_stage <= stage
        })
        .collect();

    let mut next_cp_at = 42usize;
    let mut since_pods = 0usize;
    let mut last_id = "flat";
    let mut last_was_gap = false;
    let mut guard = 0usize;

    while used < target_cols && guard < 200 {
        guard += 1;
        if used >= next_cp_at && used < target_cols.saturating_sub(16) {
            let cp = find_chunk("checkpoint");
            plan.push(cp);
            used += cp.w;
            next_cp_at = used + 46;
            last_id = "checkpoint";
            last_was_gap = false;
            continue;
        }
        if since_pods >= 34 {
            let pods = find_chunk("pods");
            plan.push(pods);
            used += pods.w;
            since_pods = 0;
            last_id = "pods";
            last_was_gap = false;
            continue;
        }

        let mut total = 0.0f32;
        let weights: Vec<f32> = pool
            .iter()
            .map(|c| {
                let mut w = c.weight;
                if c.min_stage >= 2 && c.min_stage == stage {
                    w *= 1.35; // Highlight newly unlocked encounter layouts on their debut stage
                }
                if c.min_stage >= 3 {
                    w *= 1.0 + ((stage - 3) as f32 * 0.14).clamp(0.0, 0.7);
                }
                if c.id == last_id {
                    w *= 0.15;
                }
                if last_was_gap && is_gap_chunk(c.id) {
                    w = 0.0;
                }
                total += w;
                w
            })
            .collect();

        let mut roll = rng.next_f32() * total;
        let mut pick = pool[0];
        for (i, c) in pool.iter().enumerate() {
            roll -= weights[i];
            if roll <= 0.0 {
                pick = c;
                break;
            }
        }

        plan.push(pick);
        used += pick.w;
        if pick.id == "pods" {
            since_pods = 0;
        } else {
            since_pods += pick.w;
        }
        last_id = pick.id;
        last_was_gap = is_gap_chunk(pick.id);
    }

    if boss_stage {
        let arena = find_chunk("arena");
        plan.push(arena);
        used += arena.w;
    } else {
        let finish = find_chunk("finish");
        plan.push(finish);
        used += finish.w;
    }

    let cols = used;
    let mut grid = vec![T_EMPTY; cols * ROWS];
    let mut enemies = Vec::new();
    let mut checkpoints = Vec::new();

    let set = |grid: &mut [u8], col: usize, row: usize, val: u8| {
        if col < cols && row < ROWS {
            grid[row * cols + col] = val;
        }
    };

    let mut base = 0usize;
    for ch in &plan {
        for (i, g) in ch.ground.bytes().enumerate() {
            if g == b'#' {
                set(&mut grid, base + i, GROUND_ROW as usize, T_GROUND);
                set(&mut grid, base + i, (GROUND_ROW + 1) as usize, T_GROUND);
            } else if g == b'^' {
                set(&mut grid, base + i, GROUND_ROW as usize, T_GROUND);
                set(&mut grid, base + i, (GROUND_ROW + 1) as usize, T_GROUND);
                set(&mut grid, base + i, (GROUND_ROW - 1) as usize, T_SPIKE);
            }
        }
        for &(tier, col, len) in ch.plats {
            let row = PLAT_ROWS[tier.min(PLAT_ROWS.len() - 1)] as usize;
            for i in 0..len {
                let c = base + col + i;
                if c < cols && grid[row * cols + c] == T_EMPTY {
                    set(&mut grid, c, row, T_PLAT);
                }
            }
        }
        for &(col, row, len, h, kind) in ch.blocks {
            let tile = match kind {
                'x' => T_METAL,
                'B' => T_BRICK,
                _ => T_BLOCK,
            };
            for i in 0..len {
                for j in 0..h {
                    set(&mut grid, base + col + i, row + j, tile);
                }
            }
        }
        let mut last_combat_x = 0.0f32;
        let mut chunk_combat = 0usize;
        for &(slot, col, row) in ch.ents {
            let kind = pick_enemy_for_stage(slot, stage, complexity, &mut rng);
            let ex = (base + col) as f32 * TILE_F + TILE_F / 2.0;
            // Level 1 beginner pacing: introduce enemies gradually and space out encounters
            if stage == 1 && kind != EnemyKind::Pod {
                let max_per_chunk = if ex < 960.0 { 1 } else { 2 };
                if chunk_combat >= max_per_chunk || (last_combat_x > 0.0 && (ex - last_combat_x).abs() < 84.0) {
                    continue;
                }
                chunk_combat += 1;
                last_combat_x = ex;
            }
            enemies.push(EnemySpawn {
                kind,
                x: ex,
                y: row as f32 * TILE_F,
                row,
            });
        }
        if let Some((cp_c, cp_r)) = ch.cp {
            checkpoints.push(Point {
                x: (base + cp_c) as f32 * TILE_F + TILE_F / 2.0,
                y: cp_r as f32 * TILE_F,
            });
        }
        base += ch.w;
    }

    let width = cols as f32 * TILE_F;
    let spawn = Point {
        x: 40.0,
        y: GROUND_ROW as f32 * TILE_F - 16.0,
    };
    let portal_w = 22.0;
    let portal_h = 30.0;
    let portal = Rect {
        x: width - 52.0,
        y: GROUND_ROW as f32 * TILE_F - portal_h,
        w: portal_w,
        h: portal_h,
    };
    let arena_x = if boss_stage {
        width - find_chunk("arena").w as f32 * TILE_F
    } else {
        -1.0
    };

    LevelData {
        stage,
        theme: theme_for_stage(stage),
        cols,
        width,
        grid,
        spawn,
        enemies,
        checkpoints,
        portal,
        arena_x,
        has_boss: boss_stage,
    }
}

impl LevelData {
    pub fn tile_at(&self, col: i32, row: i32) -> u8 {
        if col < 0 || col >= self.cols as i32 {
            return T_GROUND;
        }
        if row < 0 || row >= ROWS as i32 {
            return T_EMPTY;
        }
        self.grid[(row as usize) * self.cols + (col as usize)]
    }
}

pub fn is_solid(t: u8) -> bool {
    matches!(t, T_GROUND | T_BLOCK | T_BRICK | T_METAL)
}

pub fn is_one_way(t: u8) -> bool {
    t == T_PLAT
}

pub fn is_hazard(t: u8) -> bool {
    t == T_SPIKE
}

pub fn solid_at_px(level: &LevelData, px: f32, py: f32) -> bool {
    is_solid(level.tile_at((px / TILE_F).floor() as i32, (py / TILE_F).floor() as i32))
}

pub fn tile_col(px: f32) -> i32 {
    (px / TILE_F).floor() as i32
}

pub fn tile_row(py: f32) -> i32 {
    (py / TILE_F).floor() as i32
}

pub fn tile_size() -> i32 {
    TILE
}
