mod audio;
mod input;
mod render;

use std::io::{self, Write};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use crossterm::cursor::{Hide, Show};
use crossterm::event::{
    DisableMouseCapture, EnableMouseCapture, KeyboardEnhancementFlags,
    PopKeyboardEnhancementFlags, PushKeyboardEnhancementFlags,
};
use crossterm::execute;
use crossterm::terminal::{
    self, disable_raw_mode, enable_raw_mode, Clear, ClearType, EnterAlternateScreen,
    LeaveAlternateScreen,
};
use funtime_core::GameSession;

use audio::TuiAudio;
use input::{poll_tui_events, HoldState, PollOutcome};
use render::{compute_layout, HalfBlockRenderer};

struct TermGuard {
    enhanced_keys: bool,
}

impl TermGuard {
    fn enter() -> io::Result<Self> {
        enable_raw_mode()?;
        let mut out = io::stdout();
        execute!(out, EnterAlternateScreen, EnableMouseCapture, Hide, Clear(ClearType::All))?;
        let enhanced_keys = execute!(
            out,
            PushKeyboardEnhancementFlags(KeyboardEnhancementFlags::REPORT_EVENT_TYPES)
        )
        .is_ok();
        Ok(Self { enhanced_keys })
    }
}

impl Drop for TermGuard {
    fn drop(&mut self) {
        let mut out = io::stdout();
        if self.enhanced_keys {
            let _ = execute!(out, PopKeyboardEnhancementFlags);
        }
        let _ = execute!(out, DisableMouseCapture, Show, LeaveAlternateScreen);
        let _ = disable_raw_mode();
    }
}

pub fn run_relay(port: u16) -> io::Result<()> {
    funtime_core::net::run_relay_server(port)
}

pub fn run_tui(no_audio: bool) -> io::Result<()> {
    let _guard = TermGuard::enter()?;
    let seed = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos() as u64)
        .unwrap_or(123456);
    let mut session = GameSession::new(seed, false);
    let mut audio = TuiAudio::new(session.is_muted(), no_audio);
    let mut hold = HoldState::default();
    let mut term_renderer = HalfBlockRenderer::new();

    let mut last = Instant::now();
    let mut last_size = terminal::size().unwrap_or((100, 32));

    loop {
        let now = Instant::now();
        let dt_raw = now.duration_since(last).as_secs_f32().min(0.08);
        last = now;
        hold.decay(dt_raw);

        let cur_size = terminal::size().unwrap_or(last_size);
        if cur_size != last_size {
            last_size = cur_size;
            term_renderer.invalidate();
            let _ = execute!(io::stdout(), Clear(ClearType::All));
        }
        let layout = compute_layout(cur_size.0, cur_size.1);

        match poll_tui_events(&mut session, &mut hold, layout.as_tuple())? {
            PollOutcome::Quit => return Ok(()),
            PollOutcome::Resized(w, h) => {
                last_size = (w, h);
                term_renderer.invalidate();
                let _ = execute!(io::stdout(), Clear(ClearType::All));
            }
            PollOutcome::Continue => {}
        }

        if session.is_playing() {
            hold.apply_to_input(&mut session.input);
        } else {
            session.input = Default::default();
        }

        let events = session.step_simulation(dt_raw);
        audio.process(events);

        let frame = session.render_frame();
        let ansi = term_renderer.render_diff(frame, layout, cur_size.0, cur_size.1, hold.auto_fire);
        if !ansi.is_empty() {
            let mut out = io::stdout();
            out.write_all(ansi.as_bytes())?;
            out.flush()?;
        }

        // ~50 FPS terminal cap keeps terminal input & diff rendering snappy without pegging CPU
        let elapsed = Instant::now().duration_since(now);
        let target = Duration::from_millis(20);
        if elapsed < target {
            std::thread::sleep(target - elapsed);
        }
    }
}
