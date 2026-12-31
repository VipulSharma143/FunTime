use crate::constants::TILE_F;
use crate::level::{is_one_way, is_solid, LevelData, T_SPIKE};
use crate::types::Enemy;

#[inline]
pub fn clamp(v: f32, a: f32, b: f32) -> f32 {
    v.clamp(a, b)
}

#[inline]
pub fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

#[inline]
pub fn approach(v: f32, target: f32, delta: f32) -> f32 {
    if v < target {
        (v + delta).min(target)
    } else {
        (v - delta).max(target)
    }
}

#[inline]
pub fn overlaps(ax: f32, ay: f32, aw: f32, ah: f32, bx: f32, by: f32, bw: f32, bh: f32) -> bool {
    ax < bx + bw && ax + aw > bx && ay < by + bh && ay + ah > by
}

pub struct MoveRes {
    pub hit_wall: bool,
    pub landed: bool,
}

pub fn solid_bounds(level: &LevelData, x: f32, y: f32, w: f32, h: f32) -> Option<(i32, i32, i32, i32)> {
    let c0 = ((x + 0.01) / TILE_F).floor() as i32;
    let c1 = ((x + w - 0.01) / TILE_F).floor() as i32;
    let r0 = ((y + 0.01) / TILE_F).floor() as i32;
    let r1 = ((y + h - 0.01) / TILE_F).floor() as i32;
    let mut min_c = i32::MAX;
    let mut max_c = i32::MIN;
    let mut min_r = i32::MAX;
    let mut max_r = i32::MIN;
    for r in r0..=r1 {
        for c in c0..=c1 {
            if is_solid(level.tile_at(c, r)) {
                min_c = min_c.min(c);
                max_c = max_c.max(c);
                min_r = min_r.min(r);
                max_r = max_r.max(r);
            }
        }
    }
    if min_c == i32::MAX {
        None
    } else {
        Some((min_c, max_c, min_r, max_r))
    }
}

#[allow(clippy::too_many_arguments)]
pub fn move_body_raw(
    level: &LevelData,
    x: &mut f32,
    y: &mut f32,
    w: f32,
    h: f32,
    vx: &mut f32,
    vy: &mut f32,
    on_ground: &mut bool,
    dt: f32,
    use_one_way: bool,
    drop_through: bool,
) -> MoveRes {
    let mut res = MoveRes { hit_wall: false, landed: false };

    *x += *vx * dt;
    if let Some((min_c, max_c, _, _)) = solid_bounds(level, *x, *y, w, h) {
        if *vx > 0.0 {
            *x = min_c as f32 * TILE_F - w;
        } else if *vx < 0.0 {
            *x = (max_c + 1) as f32 * TILE_F;
        } else {
            let mid = (min_c + max_c + 1) as f32 * 0.5 * TILE_F;
            *x = if *x + w / 2.0 < mid { min_c as f32 * TILE_F - w } else { (max_c + 1) as f32 * TILE_F };
        }
        *vx = 0.0;
        res.hit_wall = true;
    }

    let prev_bottom = *y + h;
    *y += *vy * dt;
    *on_ground = false;
    let cols0 = ((*x + 1.0) / TILE_F).floor() as i32;
    let cols1 = ((*x + w - 1.0) / TILE_F).floor() as i32;

    if *vy >= 0.0 {
        if let Some((_, _, min_r, _)) = solid_bounds(level, *x, *y, w, h) {
            *y = min_r as f32 * TILE_F - h;
            *vy = 0.0;
            *on_ground = true;
            res.landed = true;
        } else if use_one_way && !drop_through {
            let new_bottom = *y + h;
            let r0 = (prev_bottom / TILE_F).floor() as i32;
            let r1 = (new_bottom / TILE_F).floor() as i32;
            let mut landed_row = -1;
            'rows: for r in r0..=r1 {
                for c in cols0..=cols1 {
                    let t = level.tile_at(c, r);
                    if is_one_way(t) && prev_bottom <= r as f32 * TILE_F + 2.0 && new_bottom >= r as f32 * TILE_F {
                        landed_row = r;
                        break 'rows;
                    }
                }
            }
            if landed_row >= 0 {
                *y = landed_row as f32 * TILE_F - h;
                *vy = 0.0;
                *on_ground = true;
                res.landed = true;
            }
        }
    } else if let Some((_, _, _, max_r)) = solid_bounds(level, *x, *y, w, h) {
        *y = (max_r + 1) as f32 * TILE_F;
        *vy = 0.0;
    }

    res
}

pub fn standing_on_one_way(level: &LevelData, x: f32, y: f32, w: f32, h: f32) -> bool {
    let row = ((y + h + 1.0) / TILE_F).floor() as i32;
    let c0 = ((x + 1.0) / TILE_F).floor() as i32;
    let c1 = ((x + w - 1.0) / TILE_F).floor() as i32;
    let mut found_plat = false;
    for c in c0..=c1 {
        let t = level.tile_at(c, row);
        if is_solid(t) {
            return false;
        }
        if is_one_way(t) {
            found_plat = true;
        }
    }
    found_plat
}

pub fn ground_ahead(level: &LevelData, e: &Enemy, dir: i32) -> bool {
    let px = e.x + e.w / 2.0 + dir as f32 * (e.w / 2.0 + 3.0);
    let py = e.y + e.h + 3.0;
    let t = level.tile_at((px / TILE_F).floor() as i32, (py / TILE_F).floor() as i32);
    is_solid(t) || is_one_way(t) || t == T_SPIKE
}
