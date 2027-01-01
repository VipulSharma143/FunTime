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

    #[inline]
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
    pub levels_completed: u32,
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

    pub fn evasion_rating(&self) -> f32 {
        let total = self.attacks_dodged + self.damage_taken;
        if total == 0 {
            0.5
        } else {
            (self.attacks_dodged as f32 / total as f32).clamp(0.0, 1.0)
        }
    }

    pub fn struggle_ratio(&self) -> f32 {
        let total = self.failed_attempts + self.levels_completed;
        if total == 0 {
            0.0
        } else {
            (self.failed_attempts as f32 / total as f32).clamp(0.0, 1.0)
        }
    }

    /// Composite skill estimate `[0.0, 1.0]` combining combat efficiency, evasion, clear pace & survival.
    pub fn combat_score(&self) -> f32 {
        let acc = self.accuracy();
        let eva = self.evasion_rating();
        let deal_ratio =
            (self.damage_dealt / (self.damage_dealt + (self.damage_taken as f32 * 4.0) + 1.0)).clamp(0.0, 1.0);
        let speed_score = if self.expected_level_time > 1.0 && self.level_time > 0.1 {
            (self.expected_level_time / self.level_time).clamp(0.5, 1.5) - 0.5
        } else {
            0.5
        };
        let fail_penalty = self.struggle_ratio() * 0.25 + (self.consecutive_deaths.min(3) as f32) * 0.10;
        (acc * 0.26 + eva * 0.28 + deal_ratio * 0.28 + speed_score * 0.18 - fail_penalty).clamp(0.0, 1.0)
    }
}
