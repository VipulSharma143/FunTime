use funtime_utilities::FrameBuffer;

use crate::perf::PerformanceGovernor;
use crate::types::{AudioEvent, GfxSettings, InputState, SaveData};
use crate::ui::{HitButton, UiAction};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NavKey {
    Up,
    Down,
    Left,
    Right,
    Confirm,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Hotkey {
    BackOrPause,
    ToggleMute,
    ToggleGfx,
    Restart,
    EjectDisc,
    CycleWeapon,
}

/// Static cartridge / disc metadata shown inside the CD Player launcher.
#[derive(Debug, Clone, Copy)]
pub struct DiscInfo {
    pub disc_number: u8,
    pub id: &'static str,
    pub title: &'static str,
    pub subtitle: &'static str,
    pub genre: &'static str,
    pub year: &'static str,
    pub players: &'static str,
    pub controls_hint: &'static str,
    pub summary: &'static str,
    pub disc_color: u32,
    pub accent_color: u32,
    pub trim_color: u32,
}

/// Registry entry linking a game disc's metadata to its constructor.
#[derive(Clone, Copy)]
pub struct DiscEntry {
    pub info: &'static DiscInfo,
    pub create: fn(seed: u64, save: &SaveData) -> Box<dyn ArcadeGame>,
}

#[derive(Default)]
pub struct StepOutcome {
    pub audio_events: Vec<AudioEvent>,
    pub updated_hi: Option<i32>,
    pub updated_muted: Option<bool>,
    pub updated_gfx: Option<GfxSettings>,
    pub eject_to_cd: bool,
    pub open_coop_rooms: bool,
}

/// Pluggable interface implemented by every game playable from the CD Player library.
pub trait ArcadeGame {
    fn info(&self) -> &'static DiscInfo;

    /// Advance one fixed simulation step (`dt` in seconds).
    fn tick(&mut self, dt: f32, input: InputState, out: &mut StepOutcome);

    /// Rasterize the active game frame into `fb` (`480x270`) and append clickable `HitButton`s.
    fn render(&mut self, fb: &mut FrameBuffer, buttons: &mut Vec<HitButton>, show_touch: bool);

    /// Handle global hotkeys (`Esc`/`P`, `M`, `G`, `R`, `Tab`). Returns `true` if handled.
    fn on_hotkey(&mut self, key: Hotkey, out: &mut StepOutcome) -> bool;

    /// Handle UI menu / overlay navigation (`Up`/`Down`/`Left`/`Right`/`Confirm`).
    fn on_nav(&mut self, nav: NavKey, out: &mut StepOutcome) -> bool;

    /// Edge-triggered jump press for buffered platforming input.
    fn on_jump_press(&mut self) {}

    /// Handle pointer/mouse/touch button activation emitted by `render`.
    fn on_ui_action(&mut self, action: UiAction, out: &mut StepOutcome) -> bool;

    /// Returns `true` when gameplay movement/fire controls should be forwarded.
    fn is_playing(&self) -> bool;

    /// Optional accessors for persistence synchronization.
    fn current_hi(&self) -> i32 {
        0
    }
    fn current_muted(&self) -> bool {
        false
    }
    fn gfx_open(&self) -> bool {
        false
    }
    /// Whether `GameSession` should apply shell emissive bloom after rendering.
    fn wants_shell_bloom(&self) -> bool {
        true
    }
    /// Optional runtime quality scaling hint for low-end mobile / WebAssembly devices.
    fn set_perf_tier(&mut self, _gov: &PerformanceGovernor) {}
}
