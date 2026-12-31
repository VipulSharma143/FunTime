use serde::{Deserialize, Serialize};

/// Six internal difficulty tiers managed automatically by the Adaptive Difficulty Engine.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[repr(u8)]
pub enum DifficultyTier {
    Beginner = 0,
    Easy = 1,
    Normal = 2,
    Challenging = 3,
    Hard = 4,
    Expert = 5,
}

impl DifficultyTier {
    pub fn from_skill(skill: f32) -> Self {
        let s = skill.clamp(0.0, 1.0);
        if s < 0.18 {
            DifficultyTier::Beginner
        } else if s < 0.34 {
            DifficultyTier::Easy
        } else if s < 0.52 {
            DifficultyTier::Normal
        } else if s < 0.70 {
            DifficultyTier::Challenging
        } else if s < 0.86 {
            DifficultyTier::Hard
        } else {
            DifficultyTier::Expert
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            DifficultyTier::Beginner => "BEGINNER",
            DifficultyTier::Easy => "EASY",
            DifficultyTier::Normal => "NORMAL",
            DifficultyTier::Challenging => "CHALLENGING",
            DifficultyTier::Hard => "HARD",
            DifficultyTier::Expert => "EXPERT",
        }
    }

    pub fn as_index(self) -> u8 {
        self as u8
    }

    pub fn from_index(idx: u8) -> Self {
        match idx {
            0 => DifficultyTier::Beginner,
            1 => DifficultyTier::Easy,
            2 => DifficultyTier::Normal,
            3 => DifficultyTier::Challenging,
            4 => DifficultyTier::Hard,
            _ => DifficultyTier::Expert,
        }
    }
}

/// Snapshot of tracked player performance counters across active play.
#[derive(Debug, Clone, Copy, Default, Serialize, Deserialize)]
pub struct PerformanceMetrics {
    pub deaths: u32,
    pub consecutive_deaths: u32,
    pub failed_attempts: u32,
    pub level_time: f32,
    pub expected_level_time: f32,
    pub hp_ratio: f32,
    pub damage_taken: u32,
    pub damage_dealt: f32,
    pub shots_fired: u32,
    pub shots_hit: u32,
    pub enemies_defeated: u32,
    pub attacks_dodged: u32,
}

impl PerformanceMetrics {
    pub fn accuracy(&self) -> f32 {
        if self.shots_fired == 0 {
            0.5
        } else {
            (self.shots_hit as f32 / self.shots_fired as f32).clamp(0.0, 1.0)
        }
    }
}

/// Cached per-phase tuning multipliers consumed directly by both games.
#[derive(Debug, Clone, Copy)]
pub struct DifficultyProfile {
    pub tier: DifficultyTier,
    pub skill: f32,
    pub spawn_cap_mul: f32,
    pub spawn_interval_mul: f32,
    pub enemy_hp_mul: f32,
    pub fire_cooldown_mul: f32,
    pub projectile_speed_mul: f32,
    pub move_speed_mul: f32,
    pub aim_lead: f32,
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
    fn from_state(tier: DifficultyTier, skill: f32, hp_ratio: f32, breather_t: f32, streak_deaths: u32) -> Self {
        let s = skill.clamp(0.0, 1.0);
        let lerp = |a: f32, b: f32| a + (b - a) * s;

        let mut spawn_cap_mul = lerp(0.55, 1.18);
        let mut spawn_interval_mul = lerp(1.65, 0.78);
        let enemy_hp_mul = lerp(0.80, 1.20);
        let mut fire_cooldown_mul = lerp(1.55, 0.78);
        let projectile_speed_mul = lerp(0.76, 1.15);
        let move_speed_mul = lerp(0.82, 1.15);
        let aim_lead = ((s - 0.15) / 0.75).clamp(0.0, 1.0);
        let special_aggression = lerp(0.35, 1.0);
        let boss_hp_mul = lerp(0.80, 1.18);
        let mut boss_telegraph_mul = lerp(1.35, 0.88);

        let mut max_simultaneous_attackers = match tier {
            DifficultyTier::Beginner => 1,
            DifficultyTier::Easy => 2,
            DifficultyTier::Normal => 2,
            DifficultyTier::Challenging => 3,
            DifficultyTier::Hard => 3,
            DifficultyTier::Expert => 4,
        };
        let mut allow_rear_ambush = tier >= DifficultyTier::Normal;
        let mut flank_chance = match tier {
            DifficultyTier::Beginner => 0.0,
            DifficultyTier::Easy => 0.12,
            DifficultyTier::Normal => 0.30,
            DifficultyTier::Challenging => 0.50,
            DifficultyTier::Hard => 0.70,
            DifficultyTier::Expert => 0.85,
        };

        // Respawn/restart breather softly protects struggling or freshly respawned players.
        let breather_active = breather_t > 0.0;
        if breather_active {
            spawn_cap_mul *= 0.75;
            spawn_interval_mul *= 1.45;
            fire_cooldown_mul *= 1.35;
            boss_telegraph_mul *= 1.18;
            max_simultaneous_attackers = 1;
            allow_rear_ambush = false;
            flank_chance = 0.0;
        }

        // Dynamic helpful pickup boost when injured, struggling, or in lower tiers.
        let low_hp_boost = if hp_ratio <= 0.4 { 0.16 } else if hp_ratio <= 0.65 { 0.06 } else { 0.0 };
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
            spawn_cap_mul,
            spawn_interval_mul,
            enemy_hp_mul,
            fire_cooldown_mul,
            projectile_speed_mul,
            move_speed_mul,
            aim_lead,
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
}

/// Shared, zero-allocation Adaptive Difficulty Engine.
///
/// Tracks multi-factor player performance in rolling evaluation windows with cooldowns
/// so difficulty adapts smoothly between `Beginner` and `Expert` without erratic swings.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AdaptiveDifficulty {
    skill: f32,
    tier: DifficultyTier,
    pub metrics: PerformanceMetrics,

    // Rolling evaluation window accumulators (reset every EVAL_INTERVAL_SEC)
    win_time: f32,
    win_shots_fired: u32,
    win_shots_hit: u32,
    win_damage_taken: u32,
    win_damage_dealt: f32,
    win_kills: u32,
    win_dodges: u32,
    stage_deaths: u32,

    // Anti-oscillation cooldowns & mercy timers
    tier_cooldown: f32,
    breather_timer: f32,
}

const EVAL_INTERVAL_SEC: f32 = 4.0;
const INITIAL_SKILL: f32 = 0.12; // Starts comfortably approachable at Beginner

impl Default for AdaptiveDifficulty {
    fn default() -> Self {
        Self::new()
    }
}

impl AdaptiveDifficulty {
    pub fn new() -> Self {
        Self {
            skill: INITIAL_SKILL,
            tier: DifficultyTier::from_skill(INITIAL_SKILL),
            metrics: PerformanceMetrics {
                hp_ratio: 1.0,
                expected_level_time: 60.0,
                ..Default::default()
            },
            win_time: 0.0,
            win_shots_fired: 0,
            win_shots_hit: 0,
            win_damage_taken: 0,
            win_damage_dealt: 0.0,
            win_kills: 0,
            win_dodges: 0,
            stage_deaths: 0,
            tier_cooldown: 0.0,
            breather_timer: 0.0,
        }
    }

    #[inline]
    pub fn tier(&self) -> DifficultyTier {
        self.tier
    }

    #[inline]
    pub fn skill(&self) -> f32 {
        self.skill
    }

    #[inline]
    pub fn breather_active(&self) -> bool {
        self.breather_timer > 0.0
    }

    #[inline]
    pub fn profile(&self) -> DifficultyProfile {
        DifficultyProfile::from_state(
            self.tier,
            self.skill,
            self.metrics.hp_ratio,
            self.breather_timer,
            self.metrics.consecutive_deaths,
        )
    }

    /// Resets per-stage timers while preserving learned player skill and recent struggle state.
    pub fn begin_stage(&mut self, expected_time: f32, hp_ratio: f32) {
        self.metrics.level_time = 0.0;
        self.metrics.expected_level_time = expected_time.max(15.0);
        self.metrics.hp_ratio = hp_ratio.clamp(0.0, 1.0);
        self.stage_deaths = 0;
        self.reset_window();
        // Give a gentle moment at the start of any stage or retry, longer if struggling.
        if self.metrics.consecutive_deaths > 0 || self.tier <= DifficultyTier::Easy {
            self.breather_timer = self.breather_timer.max(2.2);
        }
    }

    #[inline]
    pub fn record_shot_fired(&mut self) {
        self.metrics.shots_fired = self.metrics.shots_fired.saturating_add(1);
        self.win_shots_fired = self.win_shots_fired.saturating_add(1);
    }

    #[inline]
    pub fn record_shot_hit(&mut self, dmg: f32) {
        self.metrics.shots_hit = self.metrics.shots_hit.saturating_add(1);
        self.win_shots_hit = self.win_shots_hit.saturating_add(1);
        let d = dmg.max(0.0);
        self.metrics.damage_dealt += d;
        self.win_damage_dealt += d;
    }

    #[inline]
    pub fn record_enemy_defeated(&mut self) {
        self.metrics.enemies_defeated = self.metrics.enemies_defeated.saturating_add(1);
        self.win_kills = self.win_kills.saturating_add(1);
    }

    #[inline]
    pub fn record_attack_dodged(&mut self) {
        self.metrics.attacks_dodged = self.metrics.attacks_dodged.saturating_add(1);
        self.win_dodges = self.win_dodges.saturating_add(1);
    }

    #[inline]
    pub fn record_damage_taken(&mut self, amount: u32, remaining_hp_ratio: f32) {
        self.metrics.damage_taken = self.metrics.damage_taken.saturating_add(amount.max(1));
        self.win_damage_taken = self.win_damage_taken.saturating_add(amount.max(1));
        self.metrics.hp_ratio = remaining_hp_ratio.clamp(0.0, 1.0);
    }

    /// Called when the player loses a life or dies cleanly mid-stage.
    pub fn record_player_death(&mut self) {
        self.metrics.deaths = self.metrics.deaths.saturating_add(1);
        self.metrics.consecutive_deaths = self.metrics.consecutive_deaths.saturating_add(1);
        self.stage_deaths = self.stage_deaths.saturating_add(1);

        // Single death gives light softening; repeated deaths lower difficulty more decisively.
        let drop = if self.metrics.consecutive_deaths >= 2 { 0.13 } else { 0.055 };
        self.shift_skill(-drop, true);
        self.breather_timer = (2.6 + (self.metrics.consecutive_deaths.min(4) as f32) * 0.55).min(4.8);
        self.reset_window();
    }

    /// Called when the player runs out of lives or restarts a stage after failing.
    pub fn record_attempt_failed(&mut self) {
        self.metrics.failed_attempts = self.metrics.failed_attempts.saturating_add(1);
        self.metrics.consecutive_deaths = self.metrics.consecutive_deaths.saturating_add(1);
        let penalty = (0.12 + (self.metrics.failed_attempts.min(3) as f32) * 0.04).min(0.24);
        self.shift_skill(-penalty, true);
        self.breather_timer = 4.0;
        self.reset_window();
    }

    /// Called when a stage or wave is cleared successfully.
    pub fn record_stage_clear(&mut self, hp_ratio: f32) {
        self.metrics.hp_ratio = hp_ratio.clamp(0.0, 1.0);
        let time_ratio = (self.metrics.level_time / self.metrics.expected_level_time.max(15.0)).clamp(0.3, 2.5);
        let speed_bonus = ((1.25 - time_ratio) * 0.09).clamp(-0.04, 0.07);
        let health_bonus = (self.metrics.hp_ratio - 0.45) * 0.08;
        let accuracy_bonus = (self.metrics.accuracy() - 0.35) * 0.06;

        if self.stage_deaths == 0 {
            self.metrics.consecutive_deaths = 0;
            let delta = (0.045 + speed_bonus + health_bonus + accuracy_bonus).clamp(0.01, 0.11);
            self.shift_skill(delta, false);
        } else if self.stage_deaths == 1 {
            // Cleared despite 1 death: hold steady or tiny nudge if high health
            let delta = (speed_bonus + health_bonus * 0.5).clamp(-0.04, 0.03);
            self.shift_skill(delta, false);
        } else {
            // Barely survived with repeated deaths: soften slightly before next level
            self.shift_skill(-0.05, false);
        }
        self.reset_window();
    }

    /// Lightweight per-frame update; evaluates performance once per `EVAL_INTERVAL_SEC`.
    pub fn tick(&mut self, dt: f32, hp_ratio: f32) {
        self.metrics.level_time += dt;
        self.metrics.hp_ratio = hp_ratio.clamp(0.0, 1.0);
        self.tier_cooldown = (self.tier_cooldown - dt).max(0.0);
        self.breather_timer = (self.breather_timer - dt).max(0.0);
        self.win_time += dt;

        if self.win_time >= EVAL_INTERVAL_SEC {
            self.evaluate_window();
            self.reset_window();
        }
    }

    fn evaluate_window(&mut self) {
        let had_combat = self.win_kills > 0
            || self.win_damage_dealt >= 2.0
            || self.win_damage_taken > 0
            || self.win_dodges >= 2
            || self.win_shots_fired >= 3;
        if !had_combat {
            return;
        }

        let win_acc = if self.win_shots_fired > 0 {
            (self.win_shots_hit as f32 / self.win_shots_fired as f32).clamp(0.0, 1.0)
        } else {
            0.5
        };

        let mut delta = 0.0f32;
        if self.win_damage_taken == 0 && (self.win_kills >= 2 || self.win_damage_dealt >= 4.0) {
            // Clean combat execution
            delta += 0.045;
            if self.metrics.hp_ratio >= 0.75 {
                delta += 0.018;
            }
            if win_acc >= 0.50 {
                delta += 0.016;
            }
            if self.win_dodges >= 2 {
                delta += 0.012;
            }
            // Sustained clean play clears death streak gradually
            self.metrics.consecutive_deaths = self.metrics.consecutive_deaths.saturating_sub(1);
        } else if self.win_damage_taken == 1 {
            // Minor scrape while still dealing damage
            if self.win_kills >= 3 && self.metrics.hp_ratio >= 0.6 {
                delta += 0.015;
            }
        } else if self.win_damage_taken >= 2 {
            // Taking repeated hits in 4 seconds -> ease off
            delta -= 0.055 * (self.win_damage_taken.min(4) as f32 * 0.5);
        }

        if self.metrics.hp_ratio <= 0.25 {
            delta -= 0.035;
        }
        if self.win_shots_fired >= 10 && win_acc < 0.20 && self.win_kills == 0 {
            delta -= 0.025;
        }

        self.shift_skill(delta.clamp(-0.12, 0.08), false);
    }

    fn shift_skill(&mut self, delta: f32, bypass_down_cooldown: bool) {
        if delta.abs() < 0.0001 {
            return;
        }
        self.skill = (self.skill + delta).clamp(0.0, 1.0);
        let desired = DifficultyTier::from_skill(self.skill);
        if desired == self.tier {
            return;
        }

        let cur_idx = self.tier.as_index();
        let des_idx = desired.as_index();
        if des_idx > cur_idx {
            if self.tier_cooldown <= 0.0 {
                // Smooth single-step upward promotion
                self.tier = DifficultyTier::from_index(cur_idx + 1);
                self.tier_cooldown = 7.5;
            }
        } else if bypass_down_cooldown || self.tier_cooldown <= 0.0 {
            // Step down cleanly (allow faster down-shift on repeated deaths/failed attempts)
            let step_idx = if bypass_down_cooldown && cur_idx > des_idx + 1 {
                cur_idx.saturating_sub(2)
            } else {
                cur_idx.saturating_sub(1)
            };
            self.tier = DifficultyTier::from_index(step_idx);
            self.tier_cooldown = if bypass_down_cooldown { 2.0 } else { 3.5 };
        }
    }

    fn reset_window(&mut self) {
        self.win_time = 0.0;
        self.win_shots_fired = 0;
        self.win_shots_hit = 0;
        self.win_damage_taken = 0;
        self.win_damage_dealt = 0.0;
        self.win_kills = 0;
        self.win_dodges = 0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn starts_approachable_and_smoothly_scales_for_skilled_play() {
        let mut diff = AdaptiveDifficulty::new();
        assert_eq!(diff.tier(), DifficultyTier::Beginner);
        assert!(diff.profile().spawn_cap_mul < 0.75);
        assert!(!diff.profile().allow_rear_ambush);

        // Single lucky kill or shot should NOT immediately jump tiers
        diff.record_shot_fired();
        diff.record_shot_hit(2.0);
        diff.record_enemy_defeated();
        diff.tick(1.0, 1.0);
        assert_eq!(diff.tier(), DifficultyTier::Beginner);

        // Sustained high-accuracy, high-HP performance gradually ascends tiers (one step at a time with cooldowns)
        let mut observed_tiers = vec![diff.tier()];
        for sec in 0..80 {
            if sec % 2 == 0 {
                diff.record_shot_fired();
                diff.record_shot_hit(2.0);
                diff.record_enemy_defeated();
                diff.record_attack_dodged();
            }
            diff.tick(1.0, 1.0);
            let t = diff.tier();
            if *observed_tiers.last().unwrap() != t {
                assert!(
                    t.as_index() <= observed_tiers.last().unwrap().as_index() + 1,
                    "Tier must climb smoothly by at most 1 step, jumped {:?} -> {:?}",
                    observed_tiers.last().unwrap(),
                    t
                );
                observed_tiers.push(t);
            }
        }
        assert!(diff.tier() >= DifficultyTier::Hard, "Skilled play should climb toward Hard/Expert, got {:?}", diff.tier());
    }

    #[test]
    fn lowers_difficulty_and_grants_breather_when_struggling() {
        let mut diff = AdaptiveDifficulty::new();
        // Push to Normal first
        for _ in 0..40 {
            diff.record_shot_fired();
            diff.record_shot_hit(3.0);
            diff.record_enemy_defeated();
            diff.tick(1.0, 1.0);
        }
        let peak = diff.tier();
        assert!(peak >= DifficultyTier::Normal);

        // Repeated deaths and failed attempt should detect struggle and ease difficulty + activate breather
        diff.record_damage_taken(2, 0.2);
        diff.record_player_death();
        diff.record_player_death();
        diff.record_attempt_failed();

        assert!(diff.tier() < peak, "Struggling should lower difficulty below {:?}", peak);
        assert!(diff.breather_active(), "Restart/death should activate breathing room timer");
        assert_eq!(diff.profile().max_simultaneous_attackers, 1);
        assert!(!diff.profile().allow_rear_ambush);
        assert!(diff.profile().drop_bonus >= 0.20, "Struggling should boost helpful pickup drops");
    }

    #[test]
    fn single_unlucky_hit_does_not_oscillate_difficulty() {
        let mut diff = AdaptiveDifficulty::new();
        for _ in 0..35 {
            diff.record_shot_fired();
            diff.record_shot_hit(3.0);
            diff.record_enemy_defeated();
            diff.tick(1.0, 1.0);
        }
        let tier_before = diff.tier();
        // One scrape while still performing shouldn't cause a sudden drop
        diff.record_damage_taken(1, 0.8);
        diff.tick(4.1, 0.8);
        assert_eq!(diff.tier(), tier_before);
    }
}
