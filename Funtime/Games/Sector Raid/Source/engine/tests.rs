use super::*;

#[test]
fn test_simulation_flow_and_boss() {
    let mut g = Game::new(4242, 0, false);
    assert_eq!(g.mode, Mode::Title);
    for _ in 0..30 {
        g.tick(STEP);
    }
    assert_eq!(g.mode, Mode::Title);

    g.start_game();
    assert_eq!(g.mode, Mode::Playing);
    for i in 0..60 * 15 {
        g.input.right = true;
        g.input.fire = true;
        g.input.jump = (i % 44) < 16;
        if g.mode == Mode::GameOver && g.can_advance() {
            g.retry_stage();
        }
        if g.mode == Mode::Clear && g.can_advance() {
            g.next_stage();
        }
        g.tick(STEP);
    }
    assert!(g.player.x > 40.0);

    g.start_game();
    g.tick(STEP);
    let portal_x = g.portal.as_ref().unwrap().x;
    g.player.x = portal_x - 64.0;
    g.player.y = 224.0;
    g.player.vy = 0.0;
    g.input = InputState { right: true, ..Default::default() };
    for _ in 0..360 {
        if g.mode != Mode::Playing {
            break;
        }
        g.player.hp = MAX_HP;
        g.player.dead = false;
        g.player.invuln = 5.0;
        g.tick(STEP);
    }
    assert_eq!(g.mode, Mode::Clear);
    for _ in 0..200 {
        g.tick(STEP);
    }
    assert!(g.can_advance());
    g.next_stage();
    assert_eq!(g.stage, 2);
    assert_eq!(g.mode, Mode::Playing);

    g.start_game();
    g.stage = 3;
    g.load_stage(3);
    g.mode = Mode::Playing;
    assert!(g.level.has_boss);
    g.player.x = g.arena_x + 70.0;
    g.player.y = 224.0;
    for _ in 0..10 {
        g.tick(STEP);
    }
    assert!(g.boss.is_some());

    let plat_x = g.level.arena_x + 5.0 * 16.0;
    let mut f = 0;
    while g.boss.as_ref().is_some_and(|b| !b.dead) && f < 60 * 150 {
        let bx = g.boss.as_ref().unwrap().x + g.boss.as_ref().unwrap().w / 2.0;
        g.player.dead = false;
        g.player.dead_t = 0.0;
        g.player.x = plat_x;
        g.player.y = 144.0;
        g.player.vx = 0.0;
        g.player.vy = 0.0;
        g.player.on_ground = true;
        g.player.hp = MAX_HP;
        g.player.invuln = 1.0;
        g.player.facing = if bx > g.player.x + g.player.w / 2.0 { 1 } else { -1 };
        g.input = InputState { fire: true, ..Default::default() };
        g.tick(STEP);
        f += 1;
    }
    assert!(g.boss.as_ref().unwrap().dead);
    assert!(g.portal.as_ref().unwrap().active);
}

#[test]
fn test_contra_multi_tier_drop_and_climb() {
    let mut g = Game::new(1337, 0, false);
    g.start_game();
    g.stage = 2;
    g.load_stage(2);
    g.mode = Mode::Playing;

    let plat_rows_used: std::collections::HashSet<usize> = PLAT_ROWS
        .iter()
        .copied()
        .filter(|&r| {
            (0..g.level.cols as i32).any(|c| g.level.tile_at(c, r) == crate::level::T_PLAT)
        })
        .map(|r| r as usize)
        .collect();
    assert!(plat_rows_used.len() >= 3, "Expected multi-tier platforms, saw rows {:?}", plat_rows_used);

    g.stage = 3;
    g.load_stage(3);
    g.mode = Mode::Playing;
    g.player.x = g.level.arena_x + 5.0 * TILE_F;
    g.player.y = 6.0 * TILE_F - PLAYER_H;
    g.player.vy = 0.0;
    g.player.on_ground = true;

    g.input = InputState { down: true, jump: true, ..Default::default() };
    g.tick(STEP);
    g.input = InputState::default();
    for _ in 0..35 {
        g.tick(STEP);
    }
    assert!(
        g.player.y > 6.0 * TILE_F,
        "Player should have dropped below row 6 catwalk, got y={}",
        g.player.y
    );
}

#[test]
fn test_eight_way_contra_aiming_and_weapons() {
    let mut g = Game::new(777, 0, false);
    g.start_game();
    g.tick(STEP);
    let start_y = g.player.y;

    // 1. Holding Up shoots straight UP without jumping
    g.bullets.clear();
    g.player.fire_cd = 0.0;
    g.input = InputState { up: true, fire: true, ..Default::default() };
    g.tick(STEP);
    assert!(g.player.on_ground, "Aiming Up must not trigger Jump");
    assert!((g.player.y - start_y).abs() < 0.01);
    let b = g.bullets.last().expect("bullet spawned upward");
    assert!(b.vx.abs() < 1.0 && b.vy < -250.0, "Expected straight UP shot, got ({}, {})", b.vx, b.vy);

    // 2. Holding Up + Right shoots diagonally Up-Right for all 3 weapons
    for w in [WeaponKind::Pulse, WeaponKind::Spread, WeaponKind::Laser] {
        g.bullets.clear();
        g.player.weapon = w;
        g.player.fire_cd = 0.0;
        g.input = InputState { up: true, right: true, fire: true, ..Default::default() };
        g.tick(STEP);
        let shot_count = match w {
            WeaponKind::Spread => 3,
            _ => 1,
        };
        assert!(g.bullets.len() >= shot_count);
        let mid = &g.bullets[if w == WeaponKind::Spread { 1 } else { 0 }];
        assert!(mid.vx > 150.0 && mid.vy < -150.0, "{:?} diagonal up-right failed: ({}, {})", w, mid.vx, mid.vy);
    }

    // 3. Holding Down + Left fires diagonally Down-Left while staying grounded on T_PLAT
    g.stage = 3;
    g.load_stage(3);
    g.mode = Mode::Playing;
    g.player.x = g.level.arena_x + 5.0 * TILE_F;
    g.cam_x = g.level.arena_x;
    g.player.y = 6.0 * TILE_F - PLAYER_H;
    g.player.vy = 0.0;
    g.player.on_ground = true;
    g.player.weapon = WeaponKind::Laser;
    g.player.fire_cd = 0.0;
    g.bullets.clear();
    g.input = InputState { down: true, left: true, fire: true, ..Default::default() };
    g.tick(STEP);
    let lb = g.bullets.last().expect("laser down-left");
    assert!(lb.vx < -250.0 && lb.vy > 250.0, "Expected diagonal DOWN-LEFT shot, got ({}, {})", lb.vx, lb.vy);
    assert!(g.player.on_ground, "Running+firing down-left on bridge must keep footing until Down+Jump");

    // 4. Holding Down alone fires straight DOWN in midair
    g.player.on_ground = false;
    g.player.vy = -50.0;
    g.player.fire_cd = 0.0;
    g.bullets.clear();
    g.input = InputState { down: true, fire: true, ..Default::default() };
    g.tick(STEP);
    let db = g.bullets.last().expect("straight down bullet");
    assert!(db.vx.abs() < 1.0 && db.vy > 300.0, "Expected straight DOWN shot, got ({}, {})", db.vx, db.vy);
}

#[test]
fn test_all_enemy_categories_and_stage_progression() {
    use std::collections::HashSet;
    let mut seen_kinds = HashSet::new();
    let mut seen_categories = HashSet::new();
    for st in 1..=6 {
        let mut g = Game::new(4242 + st as u64, 0, false);
        g.start_game();
        g.stage = st;
        g.load_stage(st);
        g.mode = Mode::Playing;
        for e in &g.enemies {
            if let EntityKind::Enemy(k) = e.kind {
                seen_kinds.insert(k);
                seen_categories.insert(k.category());
            }
        }
        for _ in 0..90 {
            g.input.right = true;
            g.input.fire = true;
            g.player.hp = MAX_HP;
            g.player.invuln = 1.0;
            g.tick(STEP);
        }
    }
    assert!(seen_kinds.len() >= 9, "Expected rich enemy variety across stages, saw {:?}", seen_kinds);
    assert_eq!(seen_categories.len(), 5, "Expected all 5 creature categories across stages");
}

#[test]
fn test_all_four_unique_bosses_and_abilities() {
    for (stage, expected_kind) in [
        (3, BossKind::IronColossus),
        (6, BossKind::GorgonMaw),
        (9, BossKind::VoidArchitect),
        (12, BossKind::CrimsonCommander),
    ] {
        let mut g = Game::new(9001, 0, false);
        g.start_game();
        g.stage = stage;
        g.load_stage(stage);
        g.mode = Mode::Playing;
        assert!(g.level.has_boss);
        g.player.x = g.arena_x + 70.0;
        g.player.y = GROUND_ROW as f32 * TILE_F - PLAYER_H;
        for _ in 0..10 {
            g.tick(STEP);
        }
        let boss = g.boss.as_ref().expect("boss spawned");
        assert_eq!(boss.kind, EntityKind::Boss(expected_kind));
        assert_eq!(g.hud_state().boss_name, expected_kind.name());

        for _ in 0..240 {
            g.player.hp = MAX_HP;
            g.player.dead = false;
            g.player.invuln = 1.0;
            g.tick(STEP);
        }
        assert!(g.boss.is_some());
    }
}

#[test]
fn test_sentry_shield_blocks_normal_and_laser_pierces() {
    let mut g = Game::new(101, 0, false);
    g.start_game();
    g.tick(STEP);
    g.enemies.clear();
    let mut sentry = g.make_enemy(EntityKind::Enemy(EnemyKind::Sentry), 180.0, 0.0, GROUND_ROW);
    sentry.active = true;
    sentry.dir = -1;
    sentry.shielded = true;
    let start_hp = sentry.hp;
    g.enemies.push(sentry);

    g.damage_enemy_by_idx(0, 1.0, 300.0, false);
    assert_eq!(g.enemies[0].hp, start_hp);

    g.damage_enemy_by_idx(0, 2.0, 450.0, true);
    assert_eq!(g.enemies[0].hp, start_hp - 2.0);
}

#[test]
fn test_every_enemy_kind_updates_animates_dies_and_renders() {
    const ALL_KINDS: [EnemyKind; 12] = [
        EnemyKind::Trooper,
        EnemyKind::Assassin,
        EnemyKind::Pyro,
        EnemyKind::Crawler,
        EnemyKind::Stalker,
        EnemyKind::Skitter,
        EnemyKind::PsyEye,
        EnemyKind::Sentry,
        EnemyKind::Drone,
        EnemyKind::SporeHulk,
        EnemyKind::Vespoid,
        EnemyKind::Pod,
    ];

    let mut g = Game::new(2026, 0, false);
    let mut renderer = crate::renderer::SoftwareRenderer::new(false);
    let gfx = GfxSettings::default();
    g.start_game();
    g.tick(STEP);

    for &kind in &ALL_KINDS {
        g.enemies.clear();
        let mut e = g.make_enemy(EntityKind::Enemy(kind), 180.0, 90.0, GROUND_ROW);
        e.active = true;
        e.shielded = false;
        g.enemies.push(e);

        for _ in 0..45 {
            g.player.hp = MAX_HP;
            g.player.invuln = 1.0;
            g.tick(STEP);
        }
        let hud = g.hud_state();
        let snap = g.render_snapshot();
        renderer.render(&snap, &hud, &gfx, None);

        if !g.enemies.is_empty() && !g.enemies[0].dead {
            let hp = g.enemies[0].hp + 5.0;
            g.damage_enemy_by_idx(0, hp, 200.0, true);
        }
        assert!(g.enemies.is_empty() || g.enemies[0].dead, "{:?} did not die cleanly", kind);
        for _ in 0..5 {
            g.tick(STEP);
            let hud = g.hud_state();
            let snap = g.render_snapshot();
            renderer.render(&snap, &hud, &gfx, None);
        }
    }
}

#[test]
fn test_adaptive_difficulty_level1_pacing_and_struggle_recovery() {
    let mut g = Game::new(2026, 0, false);
    g.start_game();
    assert_eq!(g.stage, 1);
    assert_eq!(g.difficulty.tier(), DifficultyTier::Beginner);

    g.player.x = 180.0;
    g.cam_x = 80.0;
    for _ in 0..240 {
        g.player.invuln = 1.0;
        g.player.hp = MAX_HP;
        g.tick(STEP);
    }
    let hunters_behind = g
        .enemies
        .iter()
        .filter(|e| e.hunter && e.x < g.cam_x)
        .count();
    assert_eq!(hunters_behind, 0, "Level 1 Beginner must not flank/ambush from behind");

    for sec in 0..50 {
        if sec % 2 == 0 {
            g.difficulty.record_shot_fired();
            g.difficulty.record_shot_hit(2.0);
            g.difficulty.record_enemy_defeated();
            g.difficulty.record_attack_dodged();
        }
        g.difficulty.tick(1.0, 1.0);
    }
    let climbed = g.difficulty.tier();
    assert!(climbed >= DifficultyTier::Normal, "Skilled play should climb to Normal+, got {:?}", climbed);

    g.player.invuln = 0.0;
    g.kill_player(false);
    for _ in 0..90 {
        g.tick(STEP);
    }
    g.kill_player(false);
    for _ in 0..90 {
        g.tick(STEP);
    }
    g.retry_stage();
    assert!(g.difficulty.tier() < climbed, "Repeated struggle + retry must reduce difficulty");
    assert!(g.difficulty.breather_active(), "Restart must grant breathing room");
    assert_eq!(g.difficulty.profile().max_simultaneous_attackers, 1);
}

#[test]
fn test_weapon_visuals_and_switching_match_attack() {
    let mut g = Game::new(3131, 0, false);
    let mut renderer = crate::renderer::SoftwareRenderer::new(false);
    let gfx = GfxSettings::default();
    g.start_game();
    g.enemies.clear();
    g.tick(STEP);

    renderer.render(&g.render_snapshot(), &g.hud_state(), &gfx, None);
    let frame_pulse = renderer.frame().to_vec();

    g.spawn_pickup(g.player.x + 2.0, g.player.y + 2.0, Some(PickupKind::Spread));
    g.tick(STEP);
    assert_eq!(g.player.weapon, WeaponKind::Spread);
    renderer.render(&g.render_snapshot(), &g.hud_state(), &gfx, None);
    let frame_spread = renderer.frame().to_vec();
    assert_ne!(frame_pulse, frame_spread, "Held weapon visual must change on Spread pickup");

    g.bullets.clear();
    g.player.fire_cd = 0.0;
    g.input = InputState { fire: true, ..Default::default() };
    g.tick(STEP);
    assert_eq!(g.bullets.iter().filter(|b| b.kind == BulletKind::Spread).count(), 3);

    g.spawn_pickup(g.player.x + 2.0, g.player.y + 2.0, Some(PickupKind::Laser));
    g.tick(STEP);
    assert_eq!(g.player.weapon, WeaponKind::Laser);
    renderer.render(&g.render_snapshot(), &g.hud_state(), &gfx, None);
    let frame_laser = renderer.frame().to_vec();
    assert_ne!(frame_spread, frame_laser, "Held weapon visual must change on Laser pickup");

    assert!(g.cycle_weapon());
    assert_eq!(g.player.weapon, WeaponKind::Pulse);
    renderer.render(&g.render_snapshot(), &g.hud_state(), &gfx, None);
    let frame_cycled = renderer.frame().to_vec();
    assert_ne!(frame_laser, frame_cycled);

    g.spawn_pickup(g.player.x + 2.0, g.player.y + 2.0, Some(PickupKind::Rapid));
    g.tick(STEP);
    assert!(g.player.rapid);
    renderer.render(&g.render_snapshot(), &g.hud_state(), &gfx, None);
    assert_ne!(frame_cycled, renderer.frame(), "Rapid upgrade must update held weapon visual");

    for (ax, ay) in [(1, 0), (1, -1), (0, -1), (-1, -1), (-1, 0), (-1, 1), (0, 1), (1, 1)] {
        g.player.aim_x = ax;
        g.player.aim_y = ay;
        g.player.facing = if ax < 0 { -1 } else if ax > 0 { 1 } else { g.player.facing };
        renderer.render(&g.render_snapshot(), &g.hud_state(), &gfx, None);
    }
}

#[test]
fn test_enemy_drops_three_second_lifetime_and_single_collection() {
    let mut g = Game::new(888, 0, false);
    g.start_game();
    g.tick(STEP);
    g.pickups.clear();

    for i in 0..4 {
        g.enemies.clear();
        let mut e = g.make_enemy(EntityKind::Enemy(EnemyKind::Trooper), 220.0 + i as f32 * 5.0, 0.0, GROUND_ROW);
        e.active = true;
        g.enemies.push(e);
        let hp = g.enemies[0].hp + 2.0;
        g.damage_enemy_by_idx(0, hp, 200.0, true);
    }
    assert!(!g.pickups.is_empty(), "Defeated enemies must drop power-ups onto the field");

    g.pickups.clear();
    let drop_x = g.player.x + 120.0;
    g.spawn_pickup(drop_x, g.player.y, Some(PickupKind::Spread));
    assert_eq!(g.pickups.len(), 1);
    for _ in 0..177 {
        g.tick(STEP);
    }
    assert_eq!(g.pickups.len(), 1, "Pickup must remain collectible for nearly the full 3 seconds");
    for _ in 0..4 {
        g.tick(STEP);
    }
    assert_eq!(g.pickups.len(), 0, "Pickup must be removed automatically after 3 seconds");

    g.start_game();
    g.tick(STEP);
    assert_eq!(g.player.hp, 3);
    assert_eq!(g.lives, 2);
    g.spawn_pickup(g.player.x + 2.0, g.player.y + 2.0, Some(PickupKind::Life));
    g.pickups[0].on_ground = true;
    for _ in 0..3 {
        g.tick(STEP);
    }
    assert_eq!(g.lives, 3);
    assert!(g.pickups.is_empty(), "Collected pickup must be removed immediately");

    g.spawn_pickup(g.player.x + 2.0, g.player.y + 2.0, Some(PickupKind::Life));
    g.pickups[0].on_ground = true;
    for _ in 0..3 {
        g.tick(STEP);
    }
    assert_eq!(g.lives, 4);
    g.spawn_pickup(g.player.x + 2.0, g.player.y + 2.0, Some(PickupKind::Life));
    g.pickups[0].on_ground = true;
    for _ in 0..3 {
        g.tick(STEP);
    }
    assert_eq!(g.lives, 4, "Lives must never exceed MAX_LIVES (4)");
}

#[test]
fn test_health_lives_and_damage_weapon_drop_flow() {
    let mut g = Game::new(5150, 0, false);
    let mut renderer = crate::renderer::SoftwareRenderer::new(false);
    let gfx = GfxSettings::default();
    g.start_game();
    g.enemies.clear();
    g.bullets.clear();
    g.pickups.clear();
    g.tick(STEP);

    assert_eq!(g.player.hp, 3);
    assert_eq!(g.lives, 2);
    assert_eq!(g.player.weapon, WeaponKind::Pulse);

    renderer.render(&g.render_snapshot(), &g.hud_state(), &gfx, None);
    let default_frame = renderer.frame().to_vec();

    g.player.invuln = 0.0;
    g.hurt_player(1, g.player.x + 20.0, true);
    assert_eq!(g.player.hp, 2);
    assert!(g.pickups.is_empty(), "No weapon/power-up equipped -> nothing dropped");

    g.spawn_pickup(g.player.x + 2.0, g.player.y + 2.0, Some(PickupKind::Laser));
    g.tick(STEP);
    assert_eq!(g.player.weapon, WeaponKind::Laser);
    renderer.render(&g.render_snapshot(), &g.hud_state(), &gfx, None);
    let armed_frame = renderer.frame().to_vec();
    assert_ne!(default_frame, armed_frame, "Equipped Laser must render visibly in hands");

    g.pickups.clear();
    g.hurt_player(1, g.player.x + 20.0, true);
    assert_eq!(g.player.hp, 2);
    assert_eq!(g.player.weapon, WeaponKind::Laser);
    assert!(g.pickups.is_empty(), "Invulnerable hit must not drop equipped weapon");

    g.player.invuln = 0.0;
    g.player.vx = 0.0;
    g.player.vy = 0.0;
    g.hurt_player(1, g.player.x + 20.0, true);
    assert_eq!(g.player.hp, 1);
    assert_eq!(g.player.weapon, WeaponKind::Pulse, "Default attack must be restored after drop");
    assert!(!g.cycle_weapon(), "Dropped weapon must be removed from unlocked arsenal too");
    assert_eq!(g.pickups.len(), 1);
    assert_eq!(g.pickups[0].kind, PickupKind::Laser);

    g.player.vx = 0.0;
    g.player.vy = 0.0;
    g.player.on_ground = true;
    g.player.invuln = 0.0;
    renderer.render(&g.render_snapshot(), &g.hud_state(), &gfx, None);
    assert_eq!(g.player.weapon, WeaponKind::Pulse);
    assert!(!g.player.rapid);

    for _ in 0..16 {
        g.player.invuln = 0.5;
        g.tick(STEP);
    }
    assert_eq!(g.pickups.len(), 1, "Dropped weapon stays on ground for 3 seconds");
    g.player.x = g.pickups[0].x;
    g.player.y = g.pickups[0].y + g.pickups[0].h - g.player.h;
    g.tick(STEP);
    assert_eq!(g.player.weapon, WeaponKind::Laser, "Recollected item restores Laser");
    assert!(g.pickups.is_empty(), "Collected drop removed without duplicating");

    g.player.hp = 1;
    g.player.invuln = 0.0;
    g.hurt_player(1, g.player.x + 20.0, true);
    assert!(g.player.dead);
    assert_eq!(g.lives, 1, "Health hitting 0 consumes exactly 1 life");
    for _ in 0..90 {
        g.tick(STEP);
    }
    assert!(!g.player.dead);
    assert_eq!(g.player.hp, 3, "Respawning restores health cleanly to 3");
    assert_eq!(g.lives, 1);
    assert!(g.hud_state().vfx.life_lost_t > 0.0, "HUD shows clear life-lost feedback");

    g.player.hp = 1;
    g.player.invuln = 0.0;
    g.hurt_player(1, g.player.x + 20.0, true);
    assert_eq!(g.lives, 0);
    for _ in 0..90 {
        g.tick(STEP);
    }
    assert_eq!(g.mode, Mode::GameOver);
}

#[test]
fn test_coop_4_players_lives_spectate_difficulty_and_net_sync() {
    let roster = vec![
        RoomPlayerMeta { slot: 0, name: "ALPHA".into(), avatar: PlayerAvatar::Striker, ready: true, is_host: true, connected: true },
        RoomPlayerMeta { slot: 1, name: "BRAVO".into(), avatar: PlayerAvatar::Cobalt, ready: true, is_host: false, connected: true },
        RoomPlayerMeta { slot: 2, name: "CHARLIE".into(), avatar: PlayerAvatar::Viper, ready: true, is_host: false, connected: true },
        RoomPlayerMeta { slot: 3, name: "DELTA".into(), avatar: PlayerAvatar::Blaze, ready: true, is_host: false, connected: true },
    ];
    let mut host = Game::new(9090, 5000, false);
    host.start_coop_match(4242, &roster, 0);
    assert!(host.is_coop);
    assert_eq!(host.player_count(), 4);
    assert_eq!(host.hi, 0, "Multiplayer run must not persist hi-score");
    assert_eq!(host.difficulty.player_count(), 4);
    assert!(host.difficulty.profile().boss_hp_mul > 1.5);

    for idx in 0..4 {
        assert_eq!(host.player_ref(idx).hp, 3);
        assert_eq!(host.player_ref(idx).lives, 2);
        assert_eq!(host.player_ref(idx).avatar, roster[idx].avatar);
        assert_eq!(host.player_ref(idx).name, roster[idx].name);
    }

    host.enemies.clear();
    host.pickups.clear();
    host.player_mut(1).invuln = 0.0;
    host.player_mut(1).hp = 1;
    host.hurt_player_slot(1, 1, host.player_ref(1).x + 20.0, true);
    for _ in 0..85 {
        host.tick(STEP);
    }
    assert_eq!(host.player_ref(1).lives, 1);
    assert_eq!(host.player_ref(1).hp, 3);
    host.player_mut(1).invuln = 0.0;
    host.player_mut(1).hp = 1;
    host.hurt_player_slot(1, 1, host.player_ref(1).x + 20.0, true);
    for _ in 0..85 {
        host.tick(STEP);
    }
    assert!(host.player_ref(1).eliminated);
    assert_eq!(host.mode, Mode::Playing, "Match must continue while teammates have lives left");

    let net_state = host.export_net_state(true);
    let mut client = Game::new(1, 9999, false);
    client.apply_net_state(net_state, 2);
    assert!(client.is_coop);
    assert_eq!(client.player_count(), 4);
    assert_eq!(client.player_ref(0).name, "ALPHA");
    assert_eq!(client.player_ref(1).avatar, PlayerAvatar::Cobalt);
    assert!(client.player_ref(1).eliminated);
    assert_eq!(client.player_ref(3).avatar, PlayerAvatar::Blaze);
    assert_eq!(client.hud_state().hp, client.player_ref(2).hp);

    host.mode = Mode::Clear;
    host.next_stage();
    assert!(!host.player_ref(1).eliminated);
    assert_eq!(host.player_ref(1).lives, 1);
    assert_eq!(host.player_ref(1).hp, 3);
}
