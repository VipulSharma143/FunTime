use serde::{Deserialize, Serialize};

use super::metrics::{DifficultyTier, PerformanceMetrics};
use super::profile::DifficultyProfile;

/// Shared, zero-allocation Adaptive Difficulty Engine.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AdaptiveDifficulty {
    skill: f32,
    tier: DifficultyTier,
    #[serde(default = "default_player_count")]
    player_count: usize,
    pub metrics: PerformanceMetrics,

    win_time: f32,
    win_shots_fired: u32,
    win_shots_hit: u32,
    win_damage_taken: u32,
    win_damage_dealt: f32,
    win_kills: u32,
    win_dodges: u32,
    stage_deaths: u32,

    tier_cooldown: f32,
    breather_timer: f32,
}

fn default_player_count() -> usize {
    1
}

const EVAL_INTERVAL_SEC: f32 = 4.0;
const INITIAL_SKILL: f32 = 0.12;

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
            player_count: 1,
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
    pub fn player_count(&self) -> usize {
        self.player_count
    }

    #[inline]
    pub fn set_player_count(&mut self, count: usize) {
        self.player_count = count.clamp(1, 4);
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
            self.player_count,
            self.metrics.hp_ratio,
            self.breather_timer,
            self.metrics.consecutive_deaths,
        )
    }

    pub fn begin_stage(&mut self, expected_time: f32, hp_ratio: f32) {
        self.metrics.level_time = 0.0;
        self.metrics.expected_level_time = expected_time.max(15.0);
        self.metrics.hp_ratio = hp_ratio.clamp(0.0, 1.0);
        self.stage_deaths = 0;
        self.reset_window();
        if self.metrics.consecutive_deaths > 0 || self.tier <= DifficultyTier::Easy {
            self.breather_timer = self.breather_timer.max(if self.player_count > 1 { 1.4 } else { 2.4 });
        }
    }

    pub fn begin_stage_with_players(&mut self, expected_time: f32, hp_ratio: f32, player_count: usize) {
        self.set_player_count(player_count);
        self.begin_stage(expected_time, hp_ratio);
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

    pub fn record_player_death(&mut self) {
        self.metrics.deaths = self.metrics.deaths.saturating_add(1);
        self.metrics.consecutive_deaths = self.metrics.consecutive_deaths.saturating_add(1);
        self.stage_deaths = self.stage_deaths.saturating_add(1);

        let drop = if self.metrics.consecutive_deaths >= 2 { 0.14 } else { 0.06 };
        self.shift_skill(-drop, true);
        self.breather_timer = (2.8 + (self.metrics.consecutive_deaths.min(4) as f32) * 0.55).min(5.0);
        self.reset_window();
    }

    pub fn record_attempt_failed(&mut self) {
        self.metrics.failed_attempts = self.metrics.failed_attempts.saturating_add(1);
        self.metrics.consecutive_deaths = self.metrics.consecutive_deaths.saturating_add(1);
        let penalty = (0.12 + (self.metrics.failed_attempts.min(3) as f32) * 0.045).min(0.26);
        self.shift_skill(-penalty, true);
        self.breather_timer = 4.2;
        self.reset_window();
    }

    pub fn record_stage_clear(&mut self, hp_ratio: f32) {
        self.metrics.levels_completed = self.metrics.levels_completed.saturating_add(1);
        self.metrics.hp_ratio = hp_ratio.clamp(0.0, 1.0);
        let time_ratio = (self.metrics.level_time / self.metrics.expected_level_time.max(15.0)).clamp(0.3, 2.5);
        let speed_bonus = ((1.25 - time_ratio) * 0.09).clamp(-0.04, 0.075);
        let health_bonus = (self.metrics.hp_ratio - 0.45) * 0.08;
        let evasion_bonus = (self.metrics.evasion_rating() - 0.45) * 0.05;
        let accuracy_bonus = (self.metrics.accuracy() - 0.35) * 0.06;

        if self.stage_deaths == 0 {
            self.metrics.consecutive_deaths = 0;
            let delta = (0.045 + speed_bonus + health_bonus + evasion_bonus + accuracy_bonus).clamp(0.015, 0.115);
            self.shift_skill(delta, false);
        } else if self.stage_deaths == 1 {
            let delta = (speed_bonus + health_bonus * 0.5).clamp(-0.04, 0.03);
            self.shift_skill(delta, false);
        } else {
            self.shift_skill(-0.06, false);
        }
        self.reset_window();
    }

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
        let win_evade = if self.win_dodges + self.win_damage_taken > 0 {
            self.win_dodges as f32 / (self.win_dodges + self.win_damage_taken) as f32
        } else {
            0.5
        };

        let mut delta = 0.0f32;
        if self.win_damage_taken == 0 && (self.win_kills >= 2 || self.win_damage_dealt >= 4.0) {
            delta += 0.045;
            if self.metrics.hp_ratio >= 0.66 {
                delta += 0.018;
            }
            if win_acc >= 0.50 {
                delta += 0.016;
            }
            if win_evade >= 0.65 && self.win_dodges >= 2 {
                delta += 0.015;
            }
            self.metrics.consecutive_deaths = self.metrics.consecutive_deaths.saturating_sub(1);
        } else if self.win_damage_taken == 1 {
            if self.win_kills >= 3 && self.metrics.hp_ratio >= 0.60 {
                delta += 0.014;
            }
        } else if self.win_damage_taken >= 2 {
            delta -= 0.06 * (self.win_damage_taken.min(4) as f32 * 0.5);
        }

        if self.metrics.struggle_ratio() >= 0.5 && delta > 0.0 {
            delta *= 0.65;
        }
        if self.metrics.hp_ratio <= 0.34 {
            delta -= 0.035;
        }
        if self.win_shots_fired >= 10 && win_acc < 0.20 && self.win_kills == 0 {
            delta -= 0.025;
        }

        self.shift_skill(delta.clamp(-0.12, 0.085), false);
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
                self.tier = DifficultyTier::from_index(cur_idx + 1);
                self.tier_cooldown = 7.0;
            }
        } else if bypass_down_cooldown || self.tier_cooldown <= 0.0 {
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
        assert!(diff.profile().spawn_cap_mul < 0.70);
        assert!(!diff.profile().allow_rear_ambush);

        diff.record_shot_fired();
        diff.record_shot_hit(2.0);
        diff.record_enemy_defeated();
        diff.tick(1.0, 1.0);
        assert_eq!(diff.tier(), DifficultyTier::Beginner);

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
                assert!(t.as_index() <= observed_tiers.last().unwrap().as_index() + 1);
                observed_tiers.push(t);
            }
        }
        assert!(diff.tier() >= DifficultyTier::Hard);
        assert!(diff.profile().aim_lead > 0.6);
        assert!(diff.profile().volley_count(2, 1, 4) >= 2);
    }

    #[test]
    fn lowers_difficulty_and_grants_breather_when_struggling() {
        let mut diff = AdaptiveDifficulty::new();
        for _ in 0..40 {
            diff.record_shot_fired();
            diff.record_shot_hit(3.0);
            diff.record_enemy_defeated();
            diff.tick(1.0, 1.0);
        }
        let peak = diff.tier();
        assert!(peak >= DifficultyTier::Normal);

        diff.record_damage_taken(2, 0.33);
        diff.record_player_death();
        diff.record_player_death();
        diff.record_attempt_failed();

        assert!(diff.tier() < peak);
        assert!(diff.breather_active());
        assert_eq!(diff.profile().max_simultaneous_attackers, 1);
        assert!(!diff.profile().allow_rear_ambush);
        assert_eq!(diff.profile().volley_count(3, 1, 4), 1);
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
        diff.record_damage_taken(1, 0.67);
        diff.tick(4.1, 0.67);
        assert_eq!(diff.tier(), tier_before);
    }

    #[test]
    fn shared_ai_helpers_lead_target_only_at_higher_difficulty() {
        let mut beginner = AdaptiveDifficulty::new();
        let prof_low = beginner.profile();
        assert_eq!(prof_low.lead_target(10.0, 10.0, 100.0, 100.0, 120.0, 0.0, 200.0), (100.0, 100.0));

        for _ in 0..60 {
            beginner.record_shot_fired();
            beginner.record_shot_hit(3.0);
            beginner.record_enemy_defeated();
            beginner.record_attack_dodged();
            beginner.tick(1.0, 1.0);
        }
        let prof_high = beginner.profile();
        let (tx, _) = prof_high.lead_target(10.0, 10.0, 100.0, 100.0, 120.0, 0.0, 200.0);
        assert!(tx > 105.0);
    }

    #[test]
    fn scales_difficulty_smoothly_across_1_2_3_and_4_players() {
        let mut diff = AdaptiveDifficulty::new();
        diff.begin_stage_with_players(60.0, 1.0, 1);
        let p1 = diff.profile();
        diff.set_player_count(2);
        let p2 = diff.profile();
        diff.set_player_count(3);
        let p3 = diff.profile();
        diff.set_player_count(4);
        let p4 = diff.profile();

        assert_eq!(p1.player_count, 1);
        assert_eq!(p4.player_count, 4);
        assert!(p1.enemy_hp_mul < p2.enemy_hp_mul && p2.enemy_hp_mul < p3.enemy_hp_mul && p3.enemy_hp_mul < p4.enemy_hp_mul);
        assert!(p1.boss_hp_mul < p2.boss_hp_mul && p2.boss_hp_mul < p3.boss_hp_mul && p3.boss_hp_mul < p4.boss_hp_mul);
        assert!(p1.spawn_cap_mul < p2.spawn_cap_mul && p2.spawn_cap_mul < p3.spawn_cap_mul && p3.spawn_cap_mul < p4.spawn_cap_mul);
        assert!(p1.spawn_interval_mul > p2.spawn_interval_mul && p2.spawn_interval_mul > p3.spawn_interval_mul && p3.spawn_interval_mul > p4.spawn_interval_mul);
        assert!(p1.volley_factor < p2.volley_factor && p2.volley_factor < p3.volley_factor && p3.volley_factor < p4.volley_factor);
    }
}
