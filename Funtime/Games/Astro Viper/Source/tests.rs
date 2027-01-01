use super::*;
use std::collections::HashSet;

#[test]
fn astro_viper_launches_and_fires() {
    let mut game = AstroViperCartridge::new(42, false);
    assert_eq!(game.info().id, "astro-viper");
    let mut out = StepOutcome::default();
    assert!(game.on_nav(NavKey::Confirm, &mut out));
    assert!(game.is_playing());
    game.tick(
        1.0 / 60.0,
        InputState {
            fire: true,
            ..Default::default()
        },
        &mut out,
    );
    assert!(!game.bolts.is_empty());
}

#[test]
fn astro_viper_wave_progression_covers_all_categories_and_bosses() {
    let mut game = AstroViperCartridge::new(777, false);
    let mut out = StepOutcome::default();
    game.reset_run(false, &mut out);

    let mut seen_kinds = HashSet::new();
    let mut seen_cats = HashSet::new();
    let mut seen_bosses = Vec::new();
    let mut fb = FrameBuffer::new();
    let mut buttons = Vec::new();

    for w in 1..=12 {
        game.start_wave(w, &mut out);
        for e in game.enemies.iter().chain(game.pending_spawns.iter()) {
            seen_kinds.insert(e.kind);
            seen_cats.insert(e.kind.spec().category);
        }
        if let Some(b) = &game.boss {
            seen_bosses.push(b.kind);
            seen_cats.insert(b.kind.category());
        }
        for _ in 0..90 {
            game.hp = START_HP;
            game.invuln = 1.0;
            game.tick(1.0 / 60.0, InputState { right: true, fire: true, ..Default::default() }, &mut out);
        }
        buttons.clear();
        game.render(&mut fb, &mut buttons, false);
    }

    assert_eq!(seen_kinds.len(), 10, "All 10 space enemy kinds should appear across waves");
    assert_eq!(seen_cats.len(), 5, "All 5 creature categories should appear");
    assert_eq!(
        seen_bosses,
        vec![
            SpaceBossKind::Dreadnought,
            SpaceBossKind::LeviathanHydra,
            SpaceBossKind::AstralOvermind,
            SpaceBossKind::ValkyriePrime,
        ]
    );
}

#[test]
fn astro_viper_aegis_shield_and_pickups_work() {
    let mut game = AstroViperCartridge::new(99, false);
    let mut out = StepOutcome::default();
    game.reset_run(false, &mut out);
    game.enemies.clear();
    game.pending_spawns.clear();

    let prof = game.difficulty.profile();
    let mut drone = super::super::enemies::make_space_enemy(
        SpaceEnemyKind::AegisDrone,
        240.0,
        80.0,
        0,
        5,
        &prof,
        &mut game.next_id,
        &mut game.rng,
    );
    drone.t = 0.0;
    drone.shielded = true;
    let start_hp = drone.hp;
    game.enemies.push(drone);

    // Normal pulse bolt is blocked by active AegisDrone shield
    game.bolts.push(SpaceBolt {
        x: 240.0, y: 80.0, vx: 0.0, vy: -300.0,
        w: 3.0, h: 8.0, friendly: true, pierce: false,
        kind: BoltKind::PlayerPulse, color: BOLT_NORMAL, life: 1.0, t: 0.0, grazed: false,
    });
    game.tick(1.0 / 60.0, InputState::default(), &mut out);
    assert_eq!(game.enemies[0].hp, start_hp);

    // Twin Laser pierces the shield!
    let ex = game.enemies[0].x;
    let ey = game.enemies[0].y;
    game.bolts.push(SpaceBolt {
        x: ex, y: ey, vx: 0.0, vy: -300.0,
        w: 3.0, h: 8.0, friendly: true, pierce: true,
        kind: BoltKind::PlayerTwin, color: BOLT_TWIN, life: 1.0, t: 0.0, grazed: false,
    });
    game.tick(1.0 / 60.0, InputState::default(), &mut out);
    assert_eq!(game.enemies[0].hp, start_hp - 1);

    // Pickups apply upgrades cleanly
    game.spawn_pickup(game.px, game.py, Some(SpacePickupKind::SpreadCannon));
    game.tick(1.0 / 60.0, InputState::default(), &mut out);
    assert_eq!(game.weapon, SpaceWeapon::Spread);
}

#[test]
fn astro_viper_boss_defeat_advances_wave_and_handles_dense_swarm() {
    let mut game = AstroViperCartridge::new(555, false);
    let mut out = StepOutcome::default();
    game.reset_run(false, &mut out);

    // Verify boss defeat on wave 3 transitions cleanly to wave 4
    game.start_wave(3, &mut out);
    assert!(game.boss.is_some());
    if let Some(b) = game.boss.as_mut() {
        b.state = SpaceBossState::Move;
        b.y = 54.0;
        b.hp = 1;
    }
    game.bolts.push(SpaceBolt {
        x: game.boss.as_ref().unwrap().x + 20.0,
        y: game.boss.as_ref().unwrap().y + 16.0,
        vx: 0.0, vy: -200.0, w: 3.0, h: 8.0,
        friendly: true, pierce: true, kind: BoltKind::PlayerTwin,
        color: BOLT_TWIN, life: 1.0, t: 0.0, grazed: false,
    });
    // Step through Dying sequence + wave clear delay -> wave 4
    for _ in 0..240 {
        game.hp = START_HP;
        game.invuln = 1.0;
        game.tick(1.0 / 60.0, InputState::default(), &mut out);
        if game.wave == 4 {
            break;
        }
    }
    assert_eq!(game.wave, 4);
    assert!(game.boss.is_none());

    // Stress test dense enemy count + sparks cap
    let prof = game.difficulty.profile();
    for i in 0..24 {
        let e = super::super::enemies::make_space_enemy(
            SpaceEnemyKind::NebulaJelly,
            30.0 + (i % 8) as f32 * 52.0,
            40.0 + (i / 8) as f32 * 30.0,
            i,
            10,
            &prof,
            &mut game.next_id,
            &mut game.rng,
        );
        game.enemies.push(e);
    }
    let mut fb = FrameBuffer::new();
    let mut btns = Vec::new();
    for _ in 0..120 {
        game.hp = START_HP;
        game.invuln = 1.0;
        game.tick(1.0 / 60.0, InputState { fire: true, ..Default::default() }, &mut out);
    }
    game.render(&mut fb, &mut btns, false);
    assert!(game.sparks.len() <= 256);
}

#[test]
fn astro_viper_adaptive_difficulty_wave1_pacing_and_struggle() {
    let mut game = AstroViperCartridge::new(404, false);
    let mut out = StepOutcome::default();
    game.reset_run(false, &mut out);

    // Wave 1 must start at Beginner with bounded active enemies onscreen
    assert_eq!(game.difficulty.tier(), funtime_common::DifficultyTier::Beginner);
    assert!(game.enemies.len() <= 4, "Wave 1 Beginner should cap initial onscreen enemies, got {}", game.enemies.len());

    // Skilled performance climbs difficulty
    for sec in 0..45 {
        if sec % 2 == 0 {
            game.difficulty.record_shot_fired();
            game.difficulty.record_shot_hit(2.0);
            game.difficulty.record_enemy_defeated();
            game.difficulty.record_attack_dodged();
        }
        game.difficulty.tick(1.0, 1.0);
    }
    let peak = game.difficulty.tier();
    assert!(peak >= funtime_common::DifficultyTier::Normal);

    // Retrying after struggle lowers difficulty and engages breather protection
    game.difficulty.record_player_death();
    game.reset_run(true, &mut out);
    assert!(game.difficulty.tier() < peak);
    assert!(game.difficulty.breather_active());
}

#[test]
fn astro_viper_weapon_visuals_switching_and_3s_drops() {
    let mut game = AstroViperCartridge::new(606, false);
    let mut out = StepOutcome::default();
    game.reset_run(false, &mut out);
    let mut fb = FrameBuffer::new();
    let mut btns = Vec::new();

    game.render(&mut fb, &mut btns, false);
    let pulse_pixels = fb.pixels.clone();

    // Collect TwinLaser -> weapon & ship visuals change immediately
    game.spawn_pickup(game.px, game.py, Some(SpacePickupKind::TwinLaser));
    game.tick(1.0 / 60.0, InputState::default(), &mut out);
    assert_eq!(game.weapon, SpaceWeapon::Twin);
    btns.clear();
    game.render(&mut fb, &mut btns, false);
    assert_ne!(pulse_pixels, fb.pixels, "Viper visual must reflect TwinLaser weapon pod");

    // Collect SpreadCannon -> changes weapon again; CycleWeapon switches back cleanly
    game.spawn_pickup(game.px, game.py, Some(SpacePickupKind::SpreadCannon));
    game.tick(1.0 / 60.0, InputState::default(), &mut out);
    assert_eq!(game.weapon, SpaceWeapon::Spread);
    assert!(game.cycle_weapon(&mut out));
    assert_eq!(game.weapon, SpaceWeapon::Pulse);

    // Verify dropped pickup stays available for 3 seconds and vanishes automatically after 3s
    game.pickups.clear();
    game.spawn_pickup(60.0, 80.0, Some(SpacePickupKind::ShieldCell));
    assert_eq!(game.pickups.len(), 1);
    for _ in 0..177 {
        game.tick(1.0 / 60.0, InputState::default(), &mut out); // 2.95s
    }
    assert_eq!(game.pickups.len(), 1, "Astro Viper pickup must last ~3s");
    for _ in 0..4 {
        game.tick(1.0 / 60.0, InputState::default(), &mut out); // > 3.0s
    }
    assert_eq!(game.pickups.len(), 0, "Astro Viper pickup must expire after 3s");

    // Verify ExtraLife pickup adds 1 life, caps at MAX_LIVES (4), never exceeds 4
    assert_eq!(game.hp, 3);
    assert_eq!(game.lives, 2);
    game.spawn_pickup(game.px, game.py, Some(SpacePickupKind::ExtraLife));
    for _ in 0..3 {
        game.tick(1.0 / 60.0, InputState::default(), &mut out);
    }
    assert_eq!(game.lives, 3);
    assert!(game.pickups.is_empty());

    game.spawn_pickup(game.px, game.py, Some(SpacePickupKind::ExtraLife));
    game.tick(1.0 / 60.0, InputState::default(), &mut out);
    assert_eq!(game.lives, 4);
    game.spawn_pickup(game.px, game.py, Some(SpacePickupKind::ExtraLife));
    game.tick(1.0 / 60.0, InputState::default(), &mut out);
    assert_eq!(game.lives, 4, "Astro Viper lives must never exceed 4");
}

#[test]
fn astro_viper_health_lives_and_damage_weapon_drop() {
    let mut game = AstroViperCartridge::new(717, false);
    let mut out = StepOutcome::default();
    game.reset_run(false, &mut out);
    game.enemies.clear();
    game.pending_spawns.clear();
    game.shield_t = 0.0;
    let mut fb = FrameBuffer::new();
    let mut btns = Vec::new();

    // 1. Starts with 3 HP, 2 Lives, default clean Viper hull
    assert_eq!(game.hp, 3);
    assert_eq!(game.lives, 2);
    assert_eq!(game.weapon, SpaceWeapon::Pulse);
    game.render(&mut fb, &mut btns, false);
    let clean_hull = fb.pixels.clone();

    // 2. Equip TwinLaser -> visual & weapon change; invulnerable hit must NOT drop weapon
    game.spawn_pickup(game.px, game.py, Some(SpacePickupKind::TwinLaser));
    game.tick(1.0 / 60.0, InputState::default(), &mut out);
    assert_eq!(game.weapon, SpaceWeapon::Twin);
    btns.clear();
    game.render(&mut fb, &mut btns, false);
    assert_ne!(clean_hull, fb.pixels);

    game.pickups.clear();
    game.invuln = 1.0;
    game.hurt_ship(&mut out); // ignored during invuln
    assert_eq!(game.hp, 3);
    assert_eq!(game.weapon, SpaceWeapon::Twin);
    assert!(game.pickups.is_empty());

    // 3. Valid enemy hit removes exact 1 HP, drops TwinLaser onto playfield, restores Pulse & removes wing pods
    game.invuln = 0.0;
    game.hurt_ship(&mut out);
    assert_eq!(game.hp, 2);
    assert_eq!(game.weapon, SpaceWeapon::Pulse);
    assert_eq!(game.pickups.len(), 1);
    assert_eq!(game.pickups[0].kind, SpacePickupKind::TwinLaser);

    // Wait past 0.22s drop grace, then move ship to recollect dropped TwinLaser within 3s window
    for _ in 0..16 {
        game.invuln = 0.5;
        game.tick(1.0 / 60.0, InputState::default(), &mut out);
    }
    assert_eq!(game.pickups.len(), 1);
    game.px = game.pickups[0].x;
    game.py = game.pickups[0].y;
    game.tick(1.0 / 60.0, InputState::default(), &mut out);
    assert_eq!(game.weapon, SpaceWeapon::Twin);
    assert!(game.pickups.is_empty());

    // 4. Losing all 3 HP consumes 1 life and restores HP to 3 cleanly; 0 lives triggers GameOver
    game.hp = 1;
    game.invuln = 0.0;
    game.hurt_ship(&mut out);
    assert_eq!(game.lives, 1);
    assert_eq!(game.hp, 3);
    assert_eq!(game.mode, Mode::Playing);
    assert!(game.hud_vfx.life_lost_t > 0.0);

    // Drain second life -> GameOver
    game.hp = 1;
    game.invuln = 0.0;
    game.hurt_ship(&mut out);
    assert_eq!(game.lives, 0);
    assert_eq!(game.mode, Mode::GameOver);
}
