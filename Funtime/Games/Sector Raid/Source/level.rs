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

struct ChunkDef {
    id: &'static str,
    w: usize,
    ground: &'static str,
    plats: &'static [(usize, usize, usize)],
    blocks: &'static [(usize, usize, usize, usize, char)],
    ents: &'static [(EnemyKind, usize, i32)],
    cp: Option<(usize, i32)>,
    min_stage: i32,
    weight: f32,
}

const CHUNKS: &[ChunkDef] = &[
    ChunkDef { id: "start", w: 10, ground: "##########", plats: &[], blocks: &[], ents: &[], cp: None, min_stage: 1, weight: 0.0 },
    ChunkDef { id: "flat", w: 10, ground: "##########", plats: &[], blocks: &[], ents: &[(EnemyKind::Grunt, 5, 15)], cp: None, min_stage: 1, weight: 1.1 },
    ChunkDef {
        id: "bumps",
        w: 10,
        ground: "##########",
        plats: &[],
        blocks: &[(4, 13, 2, 2, 'x')],
        ents: &[(EnemyKind::Grunt, 1, 15), (EnemyKind::Grunt, 8, 15)],
        cp: None,
        min_stage: 1,
        weight: 1.0,
    },
    ChunkDef {
        id: "platformIntro",
        w: 12,
        ground: "############",
        plats: &[(3, 1, 4), (0, 4, 4), (1, 7, 4)],
        blocks: &[],
        ents: &[(EnemyKind::Grunt, 5, 10), (EnemyKind::Grunt, 9, 15)],
        cp: None,
        min_stage: 1,
        weight: 1.0,
    },
    ChunkDef {
        id: "gapSmall",
        w: 12,
        ground: "#####..#####",
        plats: &[],
        blocks: &[],
        ents: &[(EnemyKind::Grunt, 9, 15)],
        cp: None,
        min_stage: 1,
        weight: 1.0,
    },
    ChunkDef {
        id: "gapWide",
        w: 12,
        ground: "####...#####",
        plats: &[(1, 5, 2)],
        blocks: &[],
        ents: &[(EnemyKind::Grunt, 10, 15)],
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
        ents: &[(EnemyKind::Grunt, 8, 8), (EnemyKind::Pod, 11, 6)],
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
        ents: &[(EnemyKind::Grunt, 7, 12), (EnemyKind::Runner, 6, 8)],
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
        ents: &[(EnemyKind::Grunt, 4, 15), (EnemyKind::Runner, 7, 6), (EnemyKind::Pod, 11, 12)],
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
        ents: &[(EnemyKind::Pod, 8, 4), (EnemyKind::Grunt, 6, 10), (EnemyKind::Grunt, 5, 15)],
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
        ents: &[(EnemyKind::Grunt, 6, 12), (EnemyKind::Grunt, 5, 8)],
        cp: None,
        min_stage: 1,
        weight: 1.0,
    },
    ChunkDef {
        id: "fortressBunker",
        w: 14,
        ground: "##############",
        plats: &[(3, 1, 3), (3, 10, 3), (1, 3, 8)],
        blocks: &[(4, 11, 6, 1, 'B')],
        ents: &[(EnemyKind::Grunt, 7, 15), (EnemyKind::Gunner, 6, 8)],
        cp: None,
        min_stage: 2,
        weight: 1.05,
    },
    ChunkDef {
        id: "skyStack",
        w: 16,
        ground: "####^^....^^####",
        plats: &[(3, 2, 12), (1, 4, 8), (4, 6, 4)],
        blocks: &[],
        ents: &[(EnemyKind::Gunner, 8, 12), (EnemyKind::Drone, 8, 3), (EnemyKind::Hopper, 6, 8)],
        cp: None,
        min_stage: 2,
        weight: 0.95,
    },
    ChunkDef {
        id: "turret",
        w: 12,
        ground: "############",
        plats: &[],
        blocks: &[(2, 13, 2, 2, 'x')],
        ents: &[(EnemyKind::Sentry, 7, 15)],
        cp: None,
        min_stage: 2,
        weight: 1.0,
    },
    ChunkDef {
        id: "gauntlet",
        w: 14,
        ground: "###..###..####",
        plats: &[(0, 6, 2)],
        blocks: &[],
        ents: &[(EnemyKind::Runner, 4, 15), (EnemyKind::Grunt, 10, 15)],
        cp: None,
        min_stage: 2,
        weight: 0.9,
    },
    ChunkDef { id: "spikes", w: 10, ground: "###^##^###", plats: &[], blocks: &[], ents: &[], cp: None, min_stage: 1, weight: 0.7 },
    ChunkDef {
        id: "pods",
        w: 10,
        ground: "##########",
        plats: &[],
        blocks: &[],
        ents: &[(EnemyKind::Pod, 4, 12), (EnemyKind::Grunt, 8, 15)],
        cp: None,
        min_stage: 1,
        weight: 1.0,
    },
    ChunkDef {
        id: "drones",
        w: 12,
        ground: "############",
        plats: &[(0, 3, 4)],
        blocks: &[],
        ents: &[(EnemyKind::Drone, 5, 8), (EnemyKind::Drone, 9, 7)],
        cp: None,
        min_stage: 2,
        weight: 1.0,
    },
    ChunkDef {
        id: "hoppers",
        w: 12,
        ground: "############",
        plats: &[(1, 5, 3)],
        blocks: &[],
        ents: &[(EnemyKind::Hopper, 2, 15), (EnemyKind::Hopper, 9, 15)],
        cp: None,
        min_stage: 2,
        weight: 0.9,
    },
    ChunkDef {
        id: "skyRoad",
        w: 12,
        ground: "####..######",
        plats: &[(0, 5, 3)],
        blocks: &[],
        ents: &[(EnemyKind::Drone, 8, 6), (EnemyKind::Gunner, 9, 15)],
        cp: None,
        min_stage: 3,
        weight: 0.9,
    },
    ChunkDef {
        id: "dense",
        w: 12,
        ground: "#####..#####",
        plats: &[],
        blocks: &[(7, 13, 2, 2, 'x')],
        ents: &[(EnemyKind::Gunner, 3, 15), (EnemyKind::Gunner, 8, 15)],
        cp: None,
        min_stage: 3,
        weight: 1.0,
    },
    ChunkDef {
        id: "bridge",
        w: 12,
        ground: "###......###",
        plats: &[(0, 4, 5)],
        blocks: &[],
        ents: &[],
        cp: None,
        min_stage: 3,
        weight: 0.85,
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
    matches!(id, "gapSmall" | "gapWide" | "gauntlet" | "bridge" | "skyRoad" | "contraBridge" | "skyStack")
}

pub fn generate_level(stage: i32, seed: u32) -> LevelData {
    let mut rng = Mulberry32::new(seed.wrapping_add((stage as u32).wrapping_mul(7919)));
    let boss_stage = has_boss(stage);
    let base_target = (310 + (stage - 1) * 20).min(420) as usize;
    let target_cols = base_target - if boss_stage { 36 } else { 0 };

    let mut plan: Vec<&'static ChunkDef> = Vec::new();
    let mut used: usize = 0;

    let start_chunk = find_chunk("start");
    let flat_chunk = find_chunk("flat");
    plan.push(start_chunk);
    used += start_chunk.w;
    plan.push(flat_chunk);
    used += flat_chunk.w;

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
        for &(kind, col, row) in ch.ents {
            enemies.push(EnemySpawn {
                kind,
                x: (base + col) as f32 * TILE_F + TILE_F / 2.0,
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
