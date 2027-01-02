pub mod coop_runtime;
pub mod persistence;

use crate::catalog::{create_disc, GAME_CATALOG};
use crate::lobby::{RoomLobbyOutcome, RoomLobbyUi, ACT_AVATAR_NEXT, ACT_AVATAR_PREV};
use crate::system::{BootScreen, CdPlayerUi, ChangelogMenu, ControlsMenu, ControlsTab};
use funtime_common::{
    draw_touch_overlay, ArcadeGame, AudioEvent, BindAction, ControlKey, GameControls, HitButton,
    Hotkey, InputState, NavKey, PerformanceGovernor, SaveData, StepOutcome, TouchElement,
    TouchLayout, TouchVisualState, UiAction, STEP,
};
use funtime_utilities::{apply_emissive_bloom, BloomBuffer, FrameBuffer};

use coop_runtime::CoopMatchSession;

pub use persistence::{load_save, store_save, store_save_full};

pub const GFX_ROW_COUNT: usize = 10;

pub(super) enum SessionMode {
    Boot(BootScreen),
    CdPlayer(CdPlayerUi),
    RoomLobby(Box<RoomLobbyUi>),
    InGame(Box<dyn ArcadeGame>),
    CoopMatch(Box<CoopMatchSession>),
}

/// Top-level runtime controller: Boot Screen -> CD Player Deck -> Active Game Disc.
pub struct GameSession {
    pub(super) seed: u64,
    pub(super) mode: SessionMode,
    controls_menu: Option<ControlsMenu>,
    changelog_menu: Option<ChangelogMenu>,
    pub save: SaveData,
    pub show_touch: bool,
    pub touch_visual: TouchVisualState,
    pub fb: FrameBuffer,
    pub buttons: Vec<HitButton>,
    pub input: InputState,
    pub perf: PerformanceGovernor,
    pub(super) acc: f32,
    pub(super) audio_queue: Vec<AudioEvent>,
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
            perf: PerformanceGovernor::new(),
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
    pub fn is_text_input_active(&self) -> bool {
        self.controls_menu.is_none()
            && self.changelog_menu.is_none()
            && matches!(&self.mode, SessionMode::RoomLobby(l) if l.is_text_input_active())
    }

    pub fn room_lobby(&self) -> Option<&RoomLobbyUi> {
        match &self.mode {
            SessionMode::RoomLobby(l) => Some(l),
            _ => None,
        }
    }

    pub fn room_lobby_mut(&mut self) -> Option<&mut RoomLobbyUi> {
        match &mut self.mode {
            SessionMode::RoomLobby(l) => Some(l),
            _ => None,
        }
    }

    pub fn on_text_char(&mut self, ch: char) {
        if let SessionMode::RoomLobby(l) = &mut self.mode {
            l.push_char(ch);
        }
    }

    pub fn on_text_backspace(&mut self) {
        if let SessionMode::RoomLobby(l) = &mut self.mode {
            l.backspace();
        }
    }

    pub fn paste_text(&mut self, raw: &str) {
        if let SessionMode::RoomLobby(l) = &mut self.mode {
            l.apply_pasted_text(raw);
        }
    }

    pub fn take_clipboard_copy(&mut self) -> Option<String> {
        if let SessionMode::RoomLobby(l) = &mut self.mode {
            l.take_clipboard_copy()
        } else {
            None
        }
    }

    pub fn take_clipboard_paste_request(&mut self) -> bool {
        if let SessionMode::RoomLobby(l) = &mut self.mode {
            l.take_clipboard_paste_request()
        } else {
            false
        }
    }

    pub fn coop_player_count(&self) -> usize {
        match &self.mode {
            SessionMode::CoopMatch(c) => c.cart.game.player_count(),
            _ => 0,
        }
    }

    #[inline]
    pub fn active_disc_id(&self) -> &'static str {
        if let Some(menu) = &self.controls_menu {
            return menu.active_disc_id();
        }
        match &self.mode {
            SessionMode::InGame(g) => g.info().id,
            SessionMode::CoopMatch(c) => c.cart.info().id,
            SessionMode::RoomLobby(_) => "pixel-raid",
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
            && match &self.mode {
                SessionMode::InGame(g) => g.is_playing(),
                SessionMode::CoopMatch(c) => c.cart.is_playing(),
                _ => false,
            }
    }

    #[inline]
    pub fn is_gfx_open(&self) -> bool {
        match &self.mode {
            SessionMode::InGame(g) => g.gfx_open(),
            SessionMode::CoopMatch(c) => c.cart.gfx_open(),
            _ => false,
        }
    }

    pub fn open_coop_rooms(&mut self) {
        self.acc = 0.0;
        self.input = InputState::default();
        self.audio_queue.push(AudioEvent::StopMusic);
        self.mode = SessionMode::RoomLobby(Box::new(RoomLobbyUi::new_with_saved_relay(
            self.seed,
            self.show_touch,
            self.save.relay_url.as_deref(),
        )));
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

    pub(super) fn apply_outcome(&mut self, out: StepOutcome) {
        self.audio_queue.extend(out.audio_events);
        let mut dirty = false;
        if !matches!(self.mode, SessionMode::CoopMatch(_)) {
            if let Some(hi) = out.updated_hi {
                if hi != self.save.hi {
                    self.save.hi = hi;
                    dirty = true;
                }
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
        if out.open_coop_rooms {
            self.open_coop_rooms();
        } else if out.eject_to_cd {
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
            SessionMode::RoomLobby(lobby) => match key {
                Hotkey::ToggleMute => {
                    self.save.muted = !self.save.muted;
                    self.audio_queue.push(AudioEvent::SetMuted(self.save.muted));
                    self.save();
                    true
                }
                Hotkey::BackOrPause => {
                    if lobby.is_text_input_active() {
                        lobby.blur_focus();
                    } else if lobby.in_room() {
                        lobby.leave_room();
                    } else {
                        self.eject_to_cd();
                    }
                    true
                }
                Hotkey::EjectDisc => {
                    lobby.leave_room();
                    self.eject_to_cd();
                    true
                }
                _ => false,
            },
            SessionMode::InGame(game) => {
                let mut out = StepOutcome::default();
                let handled = game.on_hotkey(key, &mut out);
                self.apply_outcome(out);
                handled
            }
            SessionMode::CoopMatch(_) => self.handle_coop_hotkey(key),
        }
    }

    pub fn on_nav(&mut self, nav: NavKey) -> bool {
        if let Some(cl) = &mut self.changelog_menu {
            match nav {
                NavKey::Left => cl.prev_version(),
                NavKey::Right => cl.next_version(),
                NavKey::Up => cl.scroll_up(),
                NavKey::Down => cl.scroll_down(),
                NavKey::Confirm => self.changelog_menu = None,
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
            SessionMode::RoomLobby(lobby) => {
                if lobby.is_text_input_active() {
                    if nav == NavKey::Confirm {
                        lobby.blur_focus();
                        return true;
                    }
                    return false;
                }
                match nav {
                    NavKey::Left | NavKey::Up => {
                        lobby.handle_action(ACT_AVATAR_PREV);
                        true
                    }
                    NavKey::Right | NavKey::Down => {
                        lobby.handle_action(ACT_AVATAR_NEXT);
                        true
                    }
                    NavKey::Confirm => {
                        if lobby.in_room() {
                            lobby.toggle_ready();
                        } else {
                            lobby.create_room();
                        }
                        true
                    }
                }
            }
            SessionMode::InGame(game) => {
                let mut out = StepOutcome::default();
                let handled = game.on_nav(nav, &mut out);
                self.apply_outcome(out);
                handled
            }
            SessionMode::CoopMatch(_) => self.handle_coop_nav(nav),
        }
    }

    pub fn on_jump_press(&mut self) {
        match &mut self.mode {
            SessionMode::InGame(game) => game.on_jump_press(),
            SessionMode::CoopMatch(coop) => coop.local_jump_edge = true,
            _ => {}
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
                    UiAction::OpenCoopRooms => self.open_coop_rooms(),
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
            SessionMode::RoomLobby(lobby) => {
                if let UiAction::RoomUiAction(act) = action {
                    match lobby.handle_action(act) {
                        RoomLobbyOutcome::CloseToDeck => self.eject_to_cd(),
                        RoomLobbyOutcome::LaunchMatch(payload) => {
                            let coop = CoopMatchSession::from_launch(payload, &self.save);
                            self.acc = 0.0;
                            self.input = InputState::default();
                            self.mode = SessionMode::CoopMatch(Box::new(coop));
                        }
                        RoomLobbyOutcome::None => {}
                    }
                    return true;
                }
                false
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
            SessionMode::CoopMatch(_) => self.handle_coop_action(action),
        }
    }

    fn handle_controls_action(&mut self, action: UiAction) -> bool {
        let Some(menu) = &mut self.controls_menu else {
            return false;
        };
        let disc_id = menu.active_disc_id();
        match action {
            UiAction::CloseControls => self.close_controls(),
            UiAction::ControlsPrevGame => menu.prev_game(),
            UiAction::ControlsNextGame => menu.next_game(),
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
            UiAction::TouchSelectElement(elem) => menu.selected_elem = elem,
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
        self.perf.record_frame(dt_raw);
        if self.controls_menu.is_some() || self.changelog_menu.is_some() {
            return std::mem::take(&mut self.audio_queue);
        }
        let dt = dt_raw.clamp(0.0, 0.08);
        let mut launch_idx: Option<usize> = None;
        let mut pending_out: Option<StepOutcome> = None;
        let mut skip_boot = false;
        let mut room_outcome: Option<RoomLobbyOutcome> = None;
        let mut relay_save: Option<Option<String>> = None;
        let mut coop_exit_to_lobby: Option<(funtime_common::RoomCardInfo, bool)> = None;

        match &mut self.mode {
            SessionMode::Boot(boot) => {
                let mut ev = Vec::new();
                if boot.step(dt, self.save.muted, &mut ev) {
                    skip_boot = true;
                }
                self.audio_queue.extend(ev);
            }
            SessionMode::CdPlayer(cd) => launch_idx = cd.step(dt),
            SessionMode::RoomLobby(lobby) => {
                if self.show_touch && !lobby.touch_auto_shown {
                    lobby.show_keypad = true;
                    lobby.touch_auto_shown = true;
                }
                if let Some(new_relay) = lobby.take_relay_save() {
                    relay_save = Some(new_relay);
                }
                let out = lobby.step(dt);
                if !matches!(out, RoomLobbyOutcome::None) {
                    room_outcome = Some(out);
                }
            }
            SessionMode::InGame(game) => {
                game.set_perf_tier(&self.perf);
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
                    total.open_coop_rooms |= out.open_coop_rooms;
                    self.acc -= STEP;
                    guard += 1;
                    if total.eject_to_cd || total.open_coop_rooms {
                        break;
                    }
                }
                if guard >= 5 {
                    self.acc = 0.0;
                }
                pending_out = Some(total);
            }
            SessionMode::CoopMatch(_) => coop_exit_to_lobby = self.step_coop_match(dt),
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
        if let Some(new_relay) = relay_save {
            if self.save.relay_url != new_relay {
                self.save.relay_url = new_relay;
                self.save();
            }
        }
        if let Some(rout) = room_outcome {
            match rout {
                RoomLobbyOutcome::CloseToDeck => self.eject_to_cd(),
                RoomLobbyOutcome::LaunchMatch(payload) => {
                    let coop = CoopMatchSession::from_launch(payload, &self.save);
                    self.acc = 0.0;
                    self.input = InputState::default();
                    self.mode = SessionMode::CoopMatch(Box::new(coop));
                }
                RoomLobbyOutcome::None => {}
            }
        }
        if let Some((room, stay_in_room)) = coop_exit_to_lobby {
            self.finalize_coop_exit(room, stay_in_room);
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
            SessionMode::RoomLobby(lobby) => {
                lobby.render(&mut self.fb, &mut self.buttons);
                false
            }
            SessionMode::InGame(game) => {
                game.render(&mut self.fb, &mut self.buttons, self.show_touch);
                game.wants_shell_bloom()
            }
            SessionMode::CoopMatch(coop) => {
                coop.cart.render(&mut self.fb, &mut self.buttons, self.show_touch);
                coop.cart.wants_shell_bloom()
            }
        };
        let eff_bloom = self.perf.effective_gfx(&self.save.gfx).bloom;
        if shell_bloom && eff_bloom {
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
