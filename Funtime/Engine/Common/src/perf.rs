use crate::types::GfxSettings;

/// Zero-allocation adaptive frame-time governor for low-end mobile, WebAssembly, and legacy PCs.
///
/// Observes raw frame delta `dt_raw`, computes an exponential moving average (EMA) of frame
/// duration, and automatically downgrades costly software post-FX passes (`bloom`, `ao`,
/// `lights`, `water`, `gi`, `post`) when hardware cannot sustain smooth frame rates, without
/// altering the user's persisted `SaveData::gfx` preset on disk.
#[derive(Debug, Clone)]
pub struct PerformanceGovernor {
    ema_ms: f32,
    quality_step: u8,
    over_budget_t: f32,
    under_budget_t: f32,
    sample_count: u32,
}

impl Default for PerformanceGovernor {
    fn default() -> Self {
        Self::new()
    }
}

impl PerformanceGovernor {
    pub fn new() -> Self {
        // Start slightly conservative on Android/WASM so weak phones launch smoothly from frame 1;
        // fast devices automatically promote back up to step 0 within ~4 seconds.
        let initial_step = if cfg!(any(target_arch = "wasm32", target_os = "android")) {
            1
        } else {
            0
        };
        Self {
            ema_ms: 16.6,
            quality_step: initial_step,
            over_budget_t: 0.0,
            under_budget_t: 0.0,
            sample_count: 0,
        }
    }

    #[inline]
    pub fn quality_step(&self) -> u8 {
        self.quality_step
    }

    #[inline]
    pub fn is_low_end_active(&self) -> bool {
        self.quality_step >= 1
    }

    #[inline]
    pub fn max_particles_budget(&self) -> usize {
        match self.quality_step {
            0 => 420,
            1 => 220,
            2 => 120,
            _ => 64,
        }
    }

    /// Feed raw elapsed frame time (`seconds`). Smoothly adjusts `quality_step` in `0..=3`.
    pub fn record_frame(&mut self, dt_raw: f32) {
        let clamped_s = dt_raw.clamp(0.002, 0.12);
        let ms = clamped_s * 1000.0;
        self.sample_count = self.sample_count.saturating_add(1);
        if self.sample_count <= 4 {
            self.ema_ms = ms;
            return;
        }
        self.ema_ms = self.ema_ms * 0.90 + ms * 0.10;

        if self.ema_ms > 23.5 {
            self.over_budget_t += clamped_s;
            self.under_budget_t = 0.0;
            if self.over_budget_t >= 1.4 && self.quality_step < 3 {
                self.quality_step += 1;
                self.over_budget_t = 0.0;
            }
        } else if self.ema_ms < 14.5 {
            self.under_budget_t += clamped_s;
            self.over_budget_t = 0.0;
            if self.under_budget_t >= 5.5 && self.quality_step > 0 {
                self.quality_step -= 1;
                self.under_budget_t = 0.0;
            }
        } else {
            self.over_budget_t = (self.over_budget_t - clamped_s * 0.5).max(0.0);
            self.under_budget_t = (self.under_budget_t - clamped_s * 0.5).max(0.0);
        }
    }

    /// Returns an effective runtime `GfxSettings` capped cleanly for current device performance.
    pub fn effective_gfx(&self, base: &GfxSettings) -> GfxSettings {
        let mut g = base.clone();
        match self.quality_step {
            0 => {}
            1 => {
                g.bloom = false;
                g.ao = false;
                g.lights = g.lights.min(6);
                g.particles = g.particles.min(0.55);
            }
            2 => {
                g.bloom = false;
                g.ao = false;
                g.gi = false;
                g.shadows = false;
                g.reflections = false;
                g.water = false;
                g.lights = 0;
                g.particles = g.particles.min(0.35);
            }
            _ => {
                g.bloom = false;
                g.ao = false;
                g.gi = false;
                g.shadows = false;
                g.reflections = false;
                g.water = false;
                g.fog = false;
                g.post = false;
                g.scanlines = false;
                g.vignette = false;
                g.grain = false;
                g.lights = 0;
                g.particles = g.particles.min(0.20);
            }
        }
        g
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn degrades_gracefully_on_slow_frames_and_recovers_on_fast_hardware() {
        let mut gov = PerformanceGovernor {
            quality_step: 0,
            ..PerformanceGovernor::new()
        };
        let high = GfxSettings::default();
        // Simulate sustained slow frames (~33ms = 30 FPS)
        for _ in 0..90 {
            gov.record_frame(0.033);
        }
        assert!(gov.quality_step() >= 1);
        let scaled = gov.effective_gfx(&high);
        assert!(!scaled.bloom);
        assert!(scaled.lights <= 6);

        // Simulate sustained fast frames (~8ms = 120 FPS across 2 recovery cooldown windows)
        for _ in 0..1600 {
            gov.record_frame(0.008);
        }
        assert_eq!(gov.quality_step(), 0);
        assert_eq!(gov.effective_gfx(&high).bloom, high.bloom);
    }
}
