use crate::catalog::{create_disc, GAME_CATALOG};
use crate::system::{BootScreen, CdPlayerUi, ChangelogMenu, ControlsMenu, ControlsTab};
use funtime_common::{
    ArcadeGame, AudioEvent, BindAction, ControlKey, GameControls, GfxSettings, Hotkey, InputState,
    NavKey, SaveData, StepOutcome, TouchElement, TouchLayout, TouchVisualState, UiAction,
    HitButton, draw_touch_overlay, STEP,
};
use funtime_utilities::{apply_emissive_bloom, BloomBuffer, FrameBuffer};

pub const GFX_ROW_COUNT: usize = 10;

#[cfg(not(target_arch = "wasm32"))]
fn save_path() -> Option<std::path::PathBuf> {
    if let Ok(custom) = std::env::var("FUNTIME_DATA_DIR") {
        let trimmed = custom.trim();
        if !trimmed.is_empty() {
            return Some(std::path::PathBuf::from(trimmed).join("save.json"));
        }
    }
    #[cfg(target_os = "windows")]
    {
        if let Ok(local) = std::env::var("LOCALAPPDATA") {
            return Some(
                std::path::PathBuf::from(local)
                    .join("Funtime")
                    .join("data")
                    .join("save.json"),
            );
        }
    }
    #[cfg(target_os = "macos")]
    {
        if let Ok(home) = std::env::var("HOME") {
            return Some(
                std::path::PathBuf::from(home)
                    .join("Library")
                    .join("Application Support")
                    .join("Funtime")
                    .join("data")
                    .join("save.json"),
            );
        }
    }
    #[cfg(not(any(target_os = "windows", target_os = "macos", target_os = "android")))]
    {
        if let Ok(xdg) = std::env::var("XDG_DATA_HOME") {
            if !xdg.trim().is_empty() {
                return Some(
                    std::path::PathBuf::from(xdg)
                        .join("funtime")
                        .join("data")
                        .join("save.json"),
                );
            }
        }
        if let Ok(home) = std::env::var("HOME") {
            return Some(
                std::path::PathBuf::from(home)
                    .join(".local")
                    .join("share")
                    .join("funtime")
                    .join("data")
                    .join("save.json"),
            );
        }
    }
    None
}

#[cfg(not(target_arch = "wasm32"))]
fn legacy_save_path() -> Option<std::path::PathBuf> {
    #[cfg(target_os = "windows")]
    {
        if let Ok(local) = std::env::var("LOCALAPPDATA") {
            return Some(
                std::path::PathBuf::from(local)
                    .join("PixelRaid")
                    .join("save.json"),
            );
        }
    }
    #[cfg(not(any(target_os = "windows", target_os = "android")))]
    {
        if let Ok(home) = std::env::var("HOME") {
            return Some(
                std::path::PathBuf::from(home)
                    .join(".local")
                    .join("share")
                    .join("pixel-raid")
                    .join("save.json"),
            );
        }
    }
    None
}

#[cfg(not(target_arch = "wasm32"))]
fn load_save_from_paths(primary: Option<&std::path::Path>, legacy: Option<&std::path::Path>) -> SaveData {
    if let Some(p) = primary {
        if let Ok(txt) = std::fs::read_to_string(p) {
            if let Ok(s) = serde_json::from_str::<SaveData>(&txt) {
                return s;
            }
        }
    }
    if let Some(lp) = legacy {
        if let Ok(txt) = std::fs::read_to_string(lp) {
            if let Ok(s) = serde_json::from_str::<SaveData>(&txt) {
                if let Some(p) = primary {
                    if let Some(parent) = p.parent() {
                        let _ = std::fs::create_dir_all(parent);
                    }
                    let _ = std::fs::write(p, &txt);
                }
                return s;
            }
        }
    }
    SaveData::default()
}

pub fn load_save() -> SaveData {
    #[cfg(not(target_arch = "wasm32"))]
    {
        let primary = save_path();
        let legacy = legacy_save_path();
        return load_save_from_paths(primary.as_deref(), legacy.as_deref());
    }
    #[cfg(target_arch = "wasm32")]
    SaveData::default()
}

pub fn store_save(hi: i32, muted: bool, gfx: &GfxSettings) {
    let mut existing = load_save();
    existing.hi = hi;
    existing.muted = muted;
    existing.gfx = gfx.clone();
    store_save_full(&existing);
}

pub fn store_save_full(data: &SaveData) {
    #[cfg(not(target_arch = "wasm32"))]
    {
        if let Some(p) = save_path() {
            if let Some(parent) = p.parent() {
                let _ = std::fs::create_dir_all(parent);
            }
            if let Ok(txt) = serde_json::to_string_pretty(data) {
                let _ = std::fs::write(p, txt);
            }
        }
    }
    #[cfg(target_arch = "wasm32")]
    {
        let _ = data;
    }
}

enum SessionMode {
    Boot(BootScreen),
    CdPlayer(CdPlayerUi),
    InGame(Box<dyn ArcadeGame>),
}

/// Top-level runtime controller: Boot Screen -> CD Player Deck -> Active Game Disc.
pub struct GameSession {
    seed: u64,
    mode: SessionMode,
    controls_menu: Option<ControlsMenu>,
    changelog_menu: Option<ChangelogMenu>,
    pub save: SaveData,
    pub show_touch: bool,
    pub touch_visual: TouchVisualState,
    pub fb: FrameBuffer,
    pub buttons: Vec<HitButton>,
    pub input: InputState,
    acc: f32,
    audio_queue: Vec<AudioEvent>,
    bloom: BloomBuffer,
}

impl GameSession {
    pub fn new(seed: u64, show_touch: bool) -> Self {
        let saved = load_save();
        Self::from_save(seed, saved, show_touch)
    }

    pub fn from_save(seed: u64, saved: SaveData, show_touch: bool) -> Self {
        Self {
            seed,
            mode: SessionMode::Boot(BootScreen::new()),
            controls_menu: None,
            changelog_menu: None,
            save: saved,
            show_touch,
            touch_visual: TouchVisualState::default(),
            fb: FrameBuffer::new(),
            buttons: Vec::with_capacity(32),
            input: InputState::default(),
            acc: 0.0,
            audio_queue: Vec::new(),
            bloom: BloomBuffer::new(),
        }
    }

    #[inline]
    pub fn is_controls_open(&self) -> bool {
        self.controls_menu.is_some()
    }

    #[inline]
    pub fn is_touch_editor_open(&self) -> bool {
        matches!(&self.controls_menu, Some(m) if m.tab == ControlsTab::Touch)
    }

    #[inline]
    pub fn is_capturing_key(&self) -> bool {
        matches!(&self.controls_menu, Some(m) if m.capturing.is_some())
    }

    #[inline]
    pub fn active_disc_id(&self) -> &'static str {
        if let Some(menu) = &self.controls_menu {
            return menu.active_disc_id();
        }
        match &self.mode {
            SessionMode::InGame(g) => g.info().id,
            _ => GAME_CATALOG[self.selected_disc() % GAME_CATALOG.len()].info.id,
        }
    }

    pub fn active_controls(&self) -> GameControls {
        self.save.controls_for_disc(self.active_disc_id())
    }

    pub fn editor_touch_layout(&self) -> Option<(String, TouchLayout)> {
        let menu = self.controls_menu.as_ref()?;
        if menu.tab != ControlsTab::Touch {
            return None;
        }
        let id = menu.active_disc_id();
        Some((id.to_string(), self.save.controls_for_disc(id).touch))
    }

    pub fn select_touch_element(&mut self, elem: TouchElement) {
        if let Some(menu) = &mut self.controls_menu {
            menu.selected_elem = elem;
        }
    }

    pub fn move_touch_element(&mut self, elem: TouchElement, x: f32, y: f32) {
        let Some(menu) = &mut self.controls_menu else {
            return;
        };
        menu.selected_elem = elem;
        let id = menu.active_disc_id();
        self.save.controls_for_disc_mut(id).touch.move_element(elem, x, y);
    }

    pub fn set_touch_visual(&mut self, visual: TouchVisualState) {
        self.touch_visual = visual;
    }

    pub fn cancel_key_capture(&mut self) {
        if let Some(menu) = &mut self.controls_menu {
            menu.capturing = None;
        }
    }

    pub fn assign_captured_key(&mut self, key: ControlKey) {
        let Some(menu) = &mut self.controls_menu else {
            return;
        };
        if let Some((action, alt)) = menu.capturing.take() {
            let id = menu.active_disc_id();
            self.save.controls_for_disc_mut(id).keys.set(action, alt, key);
            self.save();
        }
    }

    pub fn open_controls(&mut self) {
        let idx = self.selected_disc();
        self.controls_menu = Some(ControlsMenu::new(idx, self.show_touch));
    }

    pub fn close_controls(&mut self) {
        if self.controls_menu.take().is_some() {
            self.save();
        }
    }

    #[inline]
    pub fn save(&self) {
        store_save_full(&self.save);
    }

    #[inline]
    pub fn in_boot(&self) -> bool {
        matches!(self.mode, SessionMode::Boot(_))
    }

    #[inline]
    pub fn in_cd_player(&self) -> bool {
        matches!(self.mode, SessionMode::CdPlayer(_))
    }

    #[inline]
    pub fn is_playing(&self) -> bool {
        self.controls_menu.is_none()
            && self.changelog_menu.is_none()
            && matches!(&self.mode, SessionMode::InGame(g) if g.is_playing())
    }

    #[inline]
    pub fn is_gfx_open(&self) -> bool {
        matches!(&self.mode, SessionMode::InGame(g) if g.gfx_open())
    }

    #[inline]
    pub fn is_muted(&self) -> bool {
        self.save.muted
    }

    pub fn selected_disc(&self) -> usize {
        match &self.mode {
            SessionMode::CdPlayer(cd) => cd.selected,
            _ => self.save.last_disc % GAME_CATALOG.len(),
        }
    }

    pub fn skip_boot(&mut self) {
        if self.in_boot() {
            self.mode = SessionMode::CdPlayer(CdPlayerUi::new(self.save.last_disc));
        }
    }

    pub fn replay_boot(&mut self) {
        self.mode = SessionMode::Boot(BootScreen::new());
    }

    pub fn launch_disc(&mut self, index: usize) {
        let idx = index % GAME_CATALOG.len();
        self.save.last_disc = idx;
        self.save();
        self.acc = 0.0;
        let game = create_disc(idx, self.seed, &self.save);
        self.mode = SessionMode::InGame(game);
    }

    pub fn eject_to_cd(&mut self) {
        let disc = self.save.last_disc;
        self.acc = 0.0;
        self.input = InputState::default();
        self.audio_queue.push(AudioEvent::StopMusic);
        self.mode = SessionMode::CdPlayer(CdPlayerUi::new(disc));
    }

    fn apply_outcome(&mut self, out: StepOutcome) {
        self.audio_queue.extend(out.audio_events);
        let mut dirty = false;
        if let Some(hi) = out.updated_hi {
            if hi != self.save.hi {
                self.save.hi = hi;
                dirty = true;
            }
        }
        if let Some(m) = out.updated_muted {
            if m != self.save.muted {
                self.save.muted = m;
                dirty = true;
            }
        }
        if let Some(gfx) = out.updated_gfx {
            self.save.gfx = gfx;
            dirty = true;
        }
        if dirty {
            self.save();
        }
        if out.eject_to_cd {
            self.eject_to_cd();
        }
    }

    pub fn on_hotkey(&mut self, key: Hotkey) -> bool {
        if self.changelog_menu.is_some() {
            if key == Hotkey::BackOrPause {
                self.changelog_menu = None;
                return true;
            }
            return false;
        }
        if let Some(menu) = &mut self.controls_menu {
            if key == Hotkey::BackOrPause {
                if menu.capturing.is_some() {
                    menu.capturing = None;
                } else {
                    self.close_controls();
                }
                return true;
            }
            if key == Hotkey::ToggleMute {
                self.save.muted = !self.save.muted;
                self.audio_queue.push(AudioEvent::SetMuted(self.save.muted));
                self.save();
                return true;
            }
            return false;
        }
        match &mut self.mode {
            SessionMode::Boot(_) => {
                if key == Hotkey::ToggleMute {
                    self.save.muted = !self.save.muted;
                    self.audio_queue.push(AudioEvent::SetMuted(self.save.muted));
                    self.save();
                    true
                } else {
                    self.skip_boot();
                    true
                }
            }
            SessionMode::CdPlayer(cd) => match key {
                Hotkey::ToggleMute => {
                    self.save.muted = !self.save.muted;
                    self.audio_queue.push(AudioEvent::SetMuted(self.save.muted));
                    self.save();
                    true
                }
                Hotkey::Restart => {
                    self.replay_boot();
                    true
                }
                _ => {
                    let _ = cd;
                    false
                }
            },
            SessionMode::InGame(game) => {
                let mut out = StepOutcome::default();
                let handled = game.on_hotkey(key, &mut out);
                self.apply_outcome(out);
                handled
            }
        }
    }

    pub fn on_nav(&mut self, nav: NavKey) -> bool {
        if let Some(cl) = &mut self.changelog_menu {
            match nav {
                NavKey::Left => cl.prev_version(),
                NavKey::Right => cl.next_version(),
                NavKey::Up => cl.scroll_up(),
                NavKey::Down => cl.scroll_down(),
                NavKey::Confirm => {
                    self.changelog_menu = None;
                }
            }
            return true;
        }
        if let Some(menu) = &mut self.controls_menu {
            if menu.capturing.is_some() {
                return false;
            }
            match menu.tab {
                ControlsTab::Keyboard => match nav {
                    NavKey::Up => {
                        let len = BindAction::ALL.len();
                        menu.key_cursor = if menu.key_cursor == 0 { len - 1 } else { menu.key_cursor - 1 };
                        return true;
                    }
                    NavKey::Down => {
                        menu.key_cursor = (menu.key_cursor + 1) % BindAction::ALL.len();
                        return true;
                    }
                    NavKey::Left | NavKey::Right => {
                        menu.key_alt = !menu.key_alt;
                        return true;
                    }
                    NavKey::Confirm => {
                        let act = BindAction::ALL[menu.key_cursor % BindAction::ALL.len()];
                        menu.capturing = Some((act, menu.key_alt));
                        return true;
                    }
                },
                ControlsTab::Touch => match nav {
                    NavKey::Left => {
                        menu.prev_game();
                        return true;
                    }
                    NavKey::Right => {
                        menu.next_game();
                        return true;
                    }
                    NavKey::Up => {
                        let id = menu.active_disc_id();
                        let elem = menu.selected_elem;
                        self.save.controls_for_disc_mut(id).touch.adjust_scale(elem, 0.10);
                        self.save();
                        return true;
                    }
                    NavKey::Down => {
                        let id = menu.active_disc_id();
                        let elem = menu.selected_elem;
                        self.save.controls_for_disc_mut(id).touch.adjust_scale(elem, -0.10);
                        self.save();
                        return true;
                    }
                    NavKey::Confirm => {
                        self.close_controls();
                        return true;
                    }
                },
            }
        }
        match &mut self.mode {
            SessionMode::Boot(_) => {
                if nav == NavKey::Confirm {
                    self.skip_boot();
                    true
                } else {
                    false
                }
            }
            SessionMode::CdPlayer(cd) => match nav {
                NavKey::Left | NavKey::Up => {
                    cd.prev_disc();
                    if !self.save.muted {
                        self.audio_queue.push(AudioEvent::Pickup);
                    }
                    true
                }
                NavKey::Right | NavKey::Down => {
                    cd.next_disc();
                    if !self.save.muted {
                        self.audio_queue.push(AudioEvent::Pickup);
                    }
                    true
                }
                NavKey::Confirm => {
                    if !self.save.muted {
                        self.audio_queue.push(AudioEvent::Start);
                    }
                    cd.begin_launch();
                    true
                }
            },
            SessionMode::InGame(game) => {
                let mut out = StepOutcome::default();
                let handled = game.on_nav(nav, &mut out);
                self.apply_outcome(out);
                handled
            }
        }
    }

    pub fn on_jump_press(&mut self) {
        if let SessionMode::InGame(game) = &mut self.mode {
            game.on_jump_press();
        }
    }

    pub fn click_virtual(&mut self, vx: f32, vy: f32) -> bool {
        let Some(action) = self
            .buttons
            .iter()
            .find(|b| b.contains(vx, vy))
            .map(|b| b.action)
        else {
            return false;
        };

        if let Some(cl) = &mut self.changelog_menu {
            match action {
                UiAction::CloseChangelog => self.changelog_menu = None,
                UiAction::ChangelogPrev => cl.prev_version(),
                UiAction::ChangelogNext => cl.next_version(),
                _ => return false,
            }
            return true;
        }
        if self.controls_menu.is_some() {
            return self.handle_controls_action(action);
        }

        match &mut self.mode {
            SessionMode::Boot(_) => {
                if action == UiAction::BootSkip {
                    self.skip_boot();
                    return true;
                }
                false
            }
            SessionMode::CdPlayer(cd) => {
                match action {
                    UiAction::CdPrevDisc => {
                        cd.prev_disc();
                        if !self.save.muted {
                            self.audio_queue.push(AudioEvent::Pickup);
                        }
                    }
                    UiAction::CdNextDisc => {
                        cd.next_disc();
                        if !self.save.muted {
                            self.audio_queue.push(AudioEvent::Pickup);
                        }
                    }
                    UiAction::CdSelectDisc(i) => {
                        cd.select_disc(i);
                        if !self.save.muted {
                            self.audio_queue.push(AudioEvent::Pickup);
                        }
                    }
                    UiAction::CdLaunchDisc => {
                        if !self.save.muted {
                            self.audio_queue.push(AudioEvent::Start);
                        }
                        cd.begin_launch();
                    }
                    UiAction::OpenControls => self.open_controls(),
                    UiAction::OpenChangelog => self.changelog_menu = Some(ChangelogMenu::new()),
                    UiAction::ReplayBoot => self.replay_boot(),
                    UiAction::ToggleMute => {
                        self.save.muted = !self.save.muted;
                        self.audio_queue.push(AudioEvent::SetMuted(self.save.muted));
                        self.save();
                    }
                    _ => return false,
                }
                true
            }
            SessionMode::InGame(game) => {
                if action == UiAction::OpenControls {
                    self.open_controls();
                    return true;
                }
                let mut out = StepOutcome::default();
                let handled = game.on_ui_action(action, &mut out);
                self.apply_outcome(out);
                handled
            }
        }
    }

    fn handle_controls_action(&mut self, action: UiAction) -> bool {
        let Some(menu) = &mut self.controls_menu else {
            return false;
        };
        let disc_id = menu.active_disc_id();
        match action {
            UiAction::CloseControls => {
                self.close_controls();
            }
            UiAction::ControlsPrevGame => {
                menu.prev_game();
            }
            UiAction::ControlsNextGame => {
                menu.next_game();
            }
            UiAction::ControlsTabKeyboard => {
                menu.capturing = None;
                menu.tab = ControlsTab::Keyboard;
            }
            UiAction::ControlsTabTouch => {
                menu.capturing = None;
                menu.tab = ControlsTab::Touch;
            }
            UiAction::ControlsBindSlot { row, alt } => {
                if row < BindAction::ALL.len() {
                    menu.key_cursor = row;
                    menu.key_alt = alt;
                    menu.capturing = Some((BindAction::ALL[row], alt));
                }
            }
            UiAction::ControlsSwapKeysLR => {
                menu.capturing = None;
                self.save.controls_for_disc_mut(disc_id).keys.swap_left_right();
                self.save();
            }
            UiAction::ControlsResetGame => {
                menu.capturing = None;
                self.save.controls.insert(
                    disc_id.to_string(),
                    GameControls::default_for_disc(disc_id),
                );
                self.save();
            }
            UiAction::TouchSelectElement(elem) => {
                menu.selected_elem = elem;
            }
            UiAction::TouchScaleDelta(sign) => {
                let elem = menu.selected_elem;
                self.save
                    .controls_for_disc_mut(disc_id)
                    .touch
                    .adjust_scale(elem, sign as f32 * 0.10);
                self.save();
            }
            UiAction::TouchScaleAllDelta(sign) => {
                self.save
                    .controls_for_disc_mut(disc_id)
                    .touch
                    .adjust_all_scales(sign as f32 * 0.10);
                self.save();
            }
            UiAction::TouchSwapSides => {
                self.save.controls_for_disc_mut(disc_id).touch.swap_left_right_sides();
                self.save();
            }
            UiAction::TouchSwapJumpFire => {
                self.save.controls_for_disc_mut(disc_id).touch.swap_jump_fire();
                self.save();
            }
            UiAction::TouchToggleInvertX => {
                let t = &mut self.save.controls_for_disc_mut(disc_id).touch;
                t.invert_x = !t.invert_x;
                self.save();
            }
            _ => return false,
        }
        true
    }

    pub fn step_simulation(&mut self, dt_raw: f32) -> Vec<AudioEvent> {
        if self.controls_menu.is_some() || self.changelog_menu.is_some() {
            return std::mem::take(&mut self.audio_queue);
        }
        let dt = dt_raw.clamp(0.0, 0.08);
        let mut launch_idx: Option<usize> = None;
        let mut pending_out: Option<StepOutcome> = None;
        let mut skip_boot = false;

        match &mut self.mode {
            SessionMode::Boot(boot) => {
                let mut ev = Vec::new();
                if boot.step(dt, self.save.muted, &mut ev) {
                    skip_boot = true;
                }
                self.audio_queue.extend(ev);
            }
            SessionMode::CdPlayer(cd) => {
                launch_idx = cd.step(dt);
            }
            SessionMode::InGame(game) => {
                self.acc += dt;
                let mut guard = 0;
                let mut total = StepOutcome::default();
                while self.acc >= STEP && guard < 5 {
                    let mut out = StepOutcome::default();
                    game.tick(STEP, self.input, &mut out);
                    total.audio_events.extend(out.audio_events);
                    if out.updated_hi.is_some() {
                        total.updated_hi = out.updated_hi;
                    }
                    if out.updated_muted.is_some() {
                        total.updated_muted = out.updated_muted;
                    }
                    if out.updated_gfx.is_some() {
                        total.updated_gfx = out.updated_gfx;
                    }
                    total.eject_to_cd |= out.eject_to_cd;
                    self.acc -= STEP;
                    guard += 1;
                    if total.eject_to_cd {
                        break;
                    }
                }
                if guard >= 5 {
                    self.acc = 0.0;
                }
                pending_out = Some(total);
            }
        }

        if skip_boot {
            self.skip_boot();
        }
        if let Some(idx) = launch_idx {
            self.launch_disc(idx);
        }
        if let Some(out) = pending_out {
            self.apply_outcome(out);
        }

        std::mem::take(&mut self.audio_queue)
    }

    pub fn render_frame(&mut self) -> &[u8] {
        self.buttons.clear();
        let shell_bloom = match &mut self.mode {
            SessionMode::Boot(boot) => {
                boot.render(&mut self.fb, &mut self.buttons);
                true
            }
            SessionMode::CdPlayer(cd) => {
                cd.render(&mut self.fb, &mut self.buttons, &self.save);
                true
            }
            SessionMode::InGame(game) => {
                game.render(&mut self.fb, &mut self.buttons, self.show_touch);
                game.wants_shell_bloom()
            }
        };
        if shell_bloom && self.save.gfx.bloom {
            apply_emissive_bloom(&mut self.fb, &mut self.bloom, 0.55);
        }
        if let Some(cl) = &self.changelog_menu {
            self.buttons.clear();
            cl.render(&mut self.fb, &mut self.buttons);
        } else if let Some(menu) = &self.controls_menu {
            self.buttons.clear();
            menu.render(&mut self.fb, &mut self.buttons, &self.save);
        } else if self.show_touch && self.is_playing() {
            let touch = self.active_controls().touch;
            draw_touch_overlay(&mut self.fb, &touch, &self.touch_visual, None);
        }
        &self.fb.pixels
    }
}

#[cfg(all(test, not(any(target_arch = "wasm32", target_os = "android"))))]
mod tests {
    use super::*;
    use std::collections::BTreeMap;

    #[test]
    fn controls_persist_independently_per_game() {
        let mut save = SaveData::default();
        save.controls_for_disc_mut("pixel-raid").keys.fire = ControlKey::F;
        save.controls_for_disc_mut("pixel-raid").touch.swap_left_right_sides();

        // Astro Viper stays at its own independent defaults!
        let pr = save.controls_for_disc("pixel-raid");
        let av = save.controls_for_disc("astro-viper");
        assert_eq!(pr.keys.fire, ControlKey::F);
        assert_eq!(av.keys.fire, ControlKey::J);
        assert!(pr.touch.stick.x > 300.0);
        assert!(av.touch.stick.x < 120.0);

        // JSON roundtrip preserves custom bindings & touch layout
        let json = serde_json::to_string(&save).unwrap();
        let reloaded: SaveData = serde_json::from_str(&json).unwrap();
        assert_eq!(reloaded.controls_for_disc("pixel-raid"), pr);
        assert_eq!(reloaded.controls_for_disc("astro-viper"), av);
    }

    #[test]
    fn load_save_migrates_legacy_without_overwriting_primary() {
        let base = std::env::temp_dir().join(format!("funtime-save-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        let legacy_dir = base.join("legacy");
        let primary_dir = base.join("Funtime").join("data");
        std::fs::create_dir_all(&legacy_dir).unwrap();

        let legacy_file = legacy_dir.join("save.json");
        let primary_file = primary_dir.join("save.json");

        let old = SaveData {
            hi: 9900,
            muted: true,
            gfx: GfxSettings::default(),
            last_disc: 1,
            controls: BTreeMap::new(),
        };
        std::fs::write(&legacy_file, serde_json::to_string(&old).unwrap()).unwrap();

        // First load migrates legacy save to new Funtime data path
        let loaded = load_save_from_paths(Some(&primary_file), Some(&legacy_file));
        assert_eq!(loaded.hi, 9900);
        assert!(loaded.muted);
        assert_eq!(loaded.last_disc, 1);
        assert!(primary_file.exists());

        // Subsequent updates in primary are never overwritten by legacy
        let newer = SaveData {
            hi: 15400,
            muted: false,
            gfx: GfxSettings::default(),
            last_disc: 0,
            controls: BTreeMap::new(),
        };
        std::fs::write(&primary_file, serde_json::to_string(&newer).unwrap()).unwrap();
        let reloaded = load_save_from_paths(Some(&primary_file), Some(&legacy_file));
        assert_eq!(reloaded.hi, 15400);
        assert!(!reloaded.muted);

        let _ = std::fs::remove_dir_all(&base);
    }
}
