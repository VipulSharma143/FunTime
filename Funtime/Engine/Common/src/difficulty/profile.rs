use super::metrics::DifficultyTier;

/// Cached per-phase tuning multipliers and shared AI helpers consumed by both games.
///
/// NOTE: Adaptive difficulty adjusts enemy AI, spawning, projectile speeds, volley counts,
/// encounter composition, and telegraphs. It NEVER increases player health above 3.
#[derive(Debug, Clone, Copy)]
pub struct DifficultyProfile {
    pub tier: DifficultyTier,
    pub skill: f32,
    pub player_count: usize,
    pub spawn_cap_mul: f32,
    pub spawn_interval_mul: f32,
    pub enemy_hp_mul: f32,
    pub fire_cooldown_mul: f32,
    pub projectile_speed_mul: f32,
    pub move_speed_mul: f32,
    pub aim_lead: f32,
    pub volley_factor: f32,
    pub encounter_complexity: f32,
    pub max_simultaneous_attackers: usize,
    pub allow_rear_ambush: bool,
    pub flank_chance: f32,
    pub special_aggression: f32,
    pub boss_hp_mul: f32,
    pub boss_telegraph_mul: f32,
    pub drop_bonus: f32,
    pub breather_active: bool,
}

impl DifficultyProfile {
    pub(crate) fn from_state(
        tier: DifficultyTier,
        skill: f32,
        player_count: usize,
        hp_ratio: f32,
        breather_t: f32,
        streak_deaths: u32,
    ) -> Self {
        let s = skill.clamp(0.0, 1.0);
        let players = player_count.clamp(1, 4);
        let lerp = |a: f32, b: f32| a + (b - a) * s;

        let mut spawn_cap_mul = lerp(0.50, 1.20);
        let mut spawn_interval_mul = lerp(1.75, 0.76);
        let mut enemy_hp_mul = lerp(0.80, 1.20);
        let mut fire_cooldown_mul = lerp(1.65, 0.76);
        let projectile_speed_mul = lerp(0.75, 1.16);
        let move_speed_mul = lerp(0.80, 1.15);
        let aim_lead = ((s - 0.16) / 0.80).clamp(0.0, 1.0);
        let mut volley_factor = lerp(0.50, 1.40);
        let mut encounter_complexity = s;
        let mut special_aggression = lerp(0.30, 1.0);
        let mut boss_hp_mul = lerp(0.80, 1.18);
        let mut boss_telegraph_mul = lerp(1.40, 0.86);

        let mut max_simultaneous_attackers = match tier {
            DifficultyTier::Beginner => 1,
            DifficultyTier::Easy => 2,
            DifficultyTier::Normal => 2,
            DifficultyTier::Challenging => 3,
            DifficultyTier::Hard => 3,
            DifficultyTier::Expert => 4,
        };
        let mut allow_rear_ambush = tier >= DifficultyTier::Normal;
        let mut flank_chance: f32 = match tier {
            DifficultyTier::Beginner => 0.0,
            DifficultyTier::Easy => 0.10,
            DifficultyTier::Normal => 0.28,
            DifficultyTier::Challenging => 0.48,
            DifficultyTier::Hard => 0.68,
            DifficultyTier::Expert => 0.85,
        };

        // Progressive multiplayer scaling integrated into the Adaptive Difficulty Engine:
        // 1P = 1.0x baseline, 2P = mild boost, 3P = moderate boost, 4P = high co-op intensity.
        match players {
            1 => {}
            2 => {
                spawn_cap_mul *= 1.24;
                spawn_interval_mul *= 0.88;
                enemy_hp_mul *= 1.22;
                boss_hp_mul *= 1.30;
                fire_cooldown_mul *= 0.94;
                volley_factor *= 1.14;
                special_aggression = (special_aggression * 1.08).min(1.15);
                encounter_complexity = (encounter_complexity + 0.08).clamp(0.0, 1.0);
                max_simultaneous_attackers += 1;
            }
            3 => {
                spawn_cap_mul *= 1.50;
                spawn_interval_mul *= 0.76;
                enemy_hp_mul *= 1.48;
                boss_hp_mul *= 1.65;
                fire_cooldown_mul *= 0.88;
                volley_factor *= 1.32;
                special_aggression = (special_aggression * 1.18).min(1.25);
                encounter_complexity = (encounter_complexity + 0.16).clamp(0.0, 1.0);
                max_simultaneous_attackers += 1;
                flank_chance = (flank_chance + 0.12).clamp(0.0, 0.95);
            }
            _ => {
                spawn_cap_mul *= 1.80;
                spawn_interval_mul *= 0.66;
                enemy_hp_mul *= 1.75;
                boss_hp_mul *= 2.00;
                fire_cooldown_mul *= 0.82;
                volley_factor *= 1.50;
                special_aggression = (special_aggression * 1.28).min(1.35);
                encounter_complexity = (encounter_complexity + 0.24).clamp(0.0, 1.0);
                max_simultaneous_attackers += 2;
                flank_chance = (flank_chance + 0.22).clamp(0.0, 0.98);
            }
        }

        let breather_active = breather_t > 0.0;
        if breather_active {
            spawn_cap_mul *= 0.70;
            spawn_interval_mul *= 1.50;
            fire_cooldown_mul *= 1.40;
            boss_telegraph_mul *= 1.20;
            max_simultaneous_attackers = if players > 1 { 2 } else { 1 };
            allow_rear_ambush = false;
            flank_chance = 0.0;
        }

        let low_hp_boost = if hp_ratio <= 0.35 {
            0.16
        } else if hp_ratio <= 0.68 {
            0.07
        } else {
            0.0
        };
        let tier_boost = match tier {
            DifficultyTier::Beginner => 0.14,
            DifficultyTier::Easy => 0.09,
            DifficultyTier::Normal => 0.03,
            _ => 0.0,
        };
        let struggle_boost = (streak_deaths as f32 * 0.06).min(0.16);
        let drop_bonus = (low_hp_boost + tier_boost + struggle_boost).min(0.35);

        Self {
            tier,
            skill: s,
            player_count: players,
            spawn_cap_mul,
            spawn_interval_mul,
            enemy_hp_mul,
            fire_cooldown_mul,
            projectile_speed_mul,
            move_speed_mul,
            aim_lead,
            volley_factor,
            encounter_complexity,
            max_simultaneous_attackers,
            allow_rear_ambush,
            flank_chance,
            special_aggression,
            boss_hp_mul,
            boss_telegraph_mul,
            drop_bonus,
            breather_active,
        }
    }

    #[allow(clippy::too_many_arguments)]
    #[inline]
    pub fn lead_target(
        &self,
        shooter_x: f32,
        shooter_y: f32,
        target_x: f32,
        target_y: f32,
        target_vx: f32,
        target_vy: f32,
        proj_speed: f32,
    ) -> (f32, f32) {
        if self.aim_lead <= 0.02 || proj_speed <= 1.0 {
            return (target_x, target_y);
        }
        let dist = (target_x - shooter_x).hypot(target_y - shooter_y);
        let travel_t = (dist / proj_speed).min(0.42) * self.aim_lead * 0.65;
        (target_x + target_vx * travel_t, target_y + target_vy * travel_t)
    }

    #[inline]
    pub fn volley_count(&self, normal_count: usize, min_count: usize, max_count: usize) -> usize {
        if self.breather_active {
            return min_count.max(1);
        }
        ((normal_count as f32) * self.volley_factor)
            .round()
            .clamp(min_count as f32, max_count as f32) as usize
    }

    #[inline]
    pub fn effective_speed(&self, base_speed: f32) -> f32 {
        base_speed * self.move_speed_mul
    }

    #[inline]
    pub fn scale_cooldown(&self, base_cd: f32, min_cd: f32) -> f32 {
        (base_cd * self.fire_cooldown_mul).max(min_cd)
    }

    #[inline]
    pub fn scale_interval(&self, base_interval: f32, min_interval: f32) -> f32 {
        (base_interval * self.spawn_interval_mul).max(min_interval)
    }
}
