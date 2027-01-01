use crate::config::constants::GFX_ROW_COUNT;
pub use crate::config::DISC;
use crate::engine::Game;
use crate::renderer::{FrameBuffer, HitButton, SoftwareRenderer, UiAction};
use funtime_common::{
    ArcadeGame, AudioEvent, DiscInfo, GfxSettings, Hotkey, InputState, Mode, NavKey,
    PerformanceGovernor, SaveData, StepOutcome,
};

pub struct PixelRaidCartridge {
    pub game: Game,
    pub renderer: SoftwareRenderer,
    pub gfx: GfxSettings,
    eff_gfx: Option<GfxSettings>,
    last_hi: i32,
    last_muted: bool,
}

impl PixelRaidCartridge {
    pub fn new(seed: u64, saved: &SaveData) -> Self {
        let game = Game::new(seed, saved.hi, saved.muted);
        let last_hi = game.hi;
        let last_muted = game.muted;
        Self {
            game,
            renderer: SoftwareRenderer::new(false),
            gfx: saved.gfx.clone(),
            eff_gfx: None,
            last_hi,
            last_muted,
        }
    }

    fn flush_events_and_sync(&mut self, out: &mut StepOutcome) {
        out.audio_events.extend(self.game.take_audio_events());
        if !self.game.is_coop && self.game.hi != self.last_hi {
            self.last_hi = self.game.hi;
            out.updated_hi = Some(self.game.hi);
        }
        if self.game.muted != self.last_muted {
            self.last_muted = self.game.muted;
            out.updated_muted = Some(self.game.muted);
        }
    }
}

pub fn create(seed: u64, save: &SaveData) -> Box<dyn ArcadeGame> {
    Box::new(PixelRaidCartridge::new(seed, save))
}

impl ArcadeGame for PixelRaidCartridge {
    fn info(&self) -> &'static DiscInfo {
        &DISC
    }

    fn tick(&mut self, dt: f32, input: InputState, out: &mut StepOutcome) {
        self.game.input = if self.is_playing() { input } else { InputState::default() };
        self.game.tick(dt);
        self.flush_events_and_sync(out);
    }

    fn render(&mut self, fb: &mut FrameBuffer, buttons: &mut Vec<HitButton>, show_touch: bool) {
        self.renderer.show_touch = show_touch;
        let hud = self.game.hud_state();
        let snap = self.game.render_snapshot();
        let render_gfx = if self.renderer.gfx_open {
            &self.gfx
        } else {
            self.eff_gfx.as_ref().unwrap_or(&self.gfx)
        };
        self.renderer
            .render(&snap, &hud, render_gfx, self.game.stage_summary.as_ref());
        fb.pixels.copy_from_slice(self.renderer.frame());
        buttons.extend_from_slice(&self.renderer.buttons);
    }

    fn on_hotkey(&mut self, key: Hotkey, out: &mut StepOutcome) -> bool {
        match key {
            Hotkey::BackOrPause => {
                if self.renderer.gfx_open {
                    self.renderer.gfx_open = false;
                    out.updated_gfx = Some(self.gfx.clone());
                } else {
                    self.game.toggle_pause();
                    self.flush_events_and_sync(out);
                }
                true
            }
            Hotkey::ToggleMute => {
                self.game.toggle_mute();
                self.flush_events_and_sync(out);
                true
            }
            Hotkey::ToggleGfx => {
                if self.renderer.gfx_open {
                    self.renderer.gfx_open = false;
                    out.updated_gfx = Some(self.gfx.clone());
                } else {
                    if self.game.mode == Mode::Playing {
                        self.game.pause();
                        self.flush_events_and_sync(out);
                    }
                    self.renderer.gfx_open = true;
                }
                true
            }
            Hotkey::Restart => {
                if matches!(self.game.mode, Mode::Playing | Mode::Paused) {
                    self.game.retry_stage();
                    self.flush_events_and_sync(out);
                    true
                } else {
                    false
                }
            }
            Hotkey::EjectDisc => {
                out.audio_events.push(AudioEvent::StopMusic);
                out.eject_to_cd = true;
                true
            }
            Hotkey::CycleWeapon => {
                if self.is_playing() {
                    self.game.cycle_weapon();
                    self.flush_events_and_sync(out);
                    true
                } else {
                    false
                }
            }
        }
    }

    fn on_nav(&mut self, nav: NavKey, out: &mut StepOutcome) -> bool {
        if self.renderer.gfx_open {
            match nav {
                NavKey::Up => {
                    self.renderer.gfx_cursor = if self.renderer.gfx_cursor == 0 {
                        GFX_ROW_COUNT - 1
                    } else {
                        self.renderer.gfx_cursor - 1
                    };
                    return true;
                }
                NavKey::Down => {
                    self.renderer.gfx_cursor = (self.renderer.gfx_cursor + 1) % GFX_ROW_COUNT;
                    return true;
                }
                NavKey::Confirm => {
                    SoftwareRenderer::cycle_gfx_row(&mut self.gfx, self.renderer.gfx_cursor);
                    out.updated_gfx = Some(self.gfx.clone());
                    return true;
                }
                _ => return false,
            }
        }

        if nav == NavKey::Confirm {
            let handled = match self.game.mode {
                Mode::Title => {
                    self.game.start_game();
                    true
                }
                Mode::Paused => {
                    self.game.resume();
                    true
                }
                Mode::Clear if self.game.can_advance() => {
                    self.game.next_stage();
                    true
                }
                Mode::GameOver if self.game.can_advance() => {
                    self.game.retry_stage();
                    true
                }
                _ => false,
            };
            if handled {
                self.flush_events_and_sync(out);
            }
            return handled;
        }
        false
    }

    fn on_jump_press(&mut self) {
        if self.is_playing() {
            self.game.press_jump();
        }
    }

    fn on_ui_action(&mut self, action: UiAction, out: &mut StepOutcome) -> bool {
        match action {
            UiAction::StartGame => self.game.start_game(),
            UiAction::Resume => self.game.resume(),
            UiAction::RestartStage => self.game.retry_stage(),
            UiAction::ToTitle => self.game.to_title(),
            UiAction::NextStage => self.game.next_stage(),
            UiAction::ContinueGame => self.game.retry_stage(),
            UiAction::TogglePause => self.game.toggle_pause(),
            UiAction::ToggleMute => {
                self.game.toggle_mute();
            }
            UiAction::OpenGfx => {
                if self.game.mode == Mode::Playing {
                    self.game.pause();
                }
                self.renderer.gfx_open = true;
            }
            UiAction::CloseGfx => {
                self.renderer.gfx_open = false;
                out.updated_gfx = Some(self.gfx.clone());
            }
            UiAction::Preset(p) => {
                self.gfx.apply_preset(p);
                out.updated_gfx = Some(self.gfx.clone());
            }
            UiAction::CycleGfxRow(row) => {
                self.renderer.gfx_cursor = row;
                SoftwareRenderer::cycle_gfx_row(&mut self.gfx, row);
                out.updated_gfx = Some(self.gfx.clone());
            }
            UiAction::EjectDisc => {
                out.audio_events.push(AudioEvent::StopMusic);
                out.eject_to_cd = true;
                return true;
            }
            UiAction::OpenCoopRooms => {
                out.audio_events.push(AudioEvent::StopMusic);
                out.open_coop_rooms = true;
                return true;
            }
            UiAction::CycleWeapon => {
                if self.is_playing() {
                    self.game.cycle_weapon();
                } else {
                    return false;
                }
            }
            _ => return false,
        }
        self.flush_events_and_sync(out);
        true
    }

    fn is_playing(&self) -> bool {
        self.game.mode == Mode::Playing && !self.renderer.gfx_open
    }

    fn current_hi(&self) -> i32 {
        self.game.hi
    }

    fn current_muted(&self) -> bool {
        self.game.muted
    }

    fn gfx_open(&self) -> bool {
        self.renderer.gfx_open
    }

    fn wants_shell_bloom(&self) -> bool {
        false
    }

    fn set_perf_tier(&mut self, gov: &PerformanceGovernor) {
        self.game.max_particles_cap = gov.max_particles_budget();
        if gov.is_low_end_active() {
            self.eff_gfx = Some(gov.effective_gfx(&self.gfx));
        } else {
            self.eff_gfx = None;
        }
    }
}
