mod audio;
mod input;

use macroquad::prelude::*;
use pixel_raid_core::{GameSession, VIEW_H, VIEW_W};

use audio::AudioPlayer;
use input::{poll_app_input, viewport_rect};

fn current_seed() -> u64 {
    ((macroquad::miniquad::date::now() * 1000.0) as u64) ^ 0x51A7_E1D9
}

pub fn window_conf() -> Conf {
    Conf {
        window_title: format!("FUNTIME v{} — Retro Multi-Game CD Emulator", env!("CARGO_PKG_VERSION")),
        window_width: (VIEW_W * 2) as i32,
        window_height: (VIEW_H * 2) as i32,
        window_resizable: true,
        high_dpi: true,
        ..Default::default()
    }
}

#[cfg(target_os = "android")]
#[no_mangle]
pub unsafe extern "C" fn quad_main() {
    macroquad::Window::from_config(window_conf(), run_game());
}

pub async fn run_game() {
    let default_touch = cfg!(target_os = "android");
    let mut session = GameSession::new(current_seed(), default_touch);
    let mut audio = AudioPlayer::new(session.is_muted());

    let tex = Texture2D::from_rgba8(VIEW_W as u16, VIEW_H as u16, &session.fb.pixels);
    tex.set_filter(FilterMode::Nearest);

    let mut fullscreen = false;

    loop {
        let dt_raw = get_frame_time();
        let vp = viewport_rect();

        poll_app_input(&mut session, vp, &mut fullscreen);

        let events = session.step_simulation(dt_raw);
        audio.process(events);

        let frame = session.render_frame();
        tex.update_from_bytes(VIEW_W as u32, VIEW_H as u32, frame);

        clear_background(Color::from_rgba(7, 6, 15, 255));
        draw_texture_ex(
            &tex,
            vp.0,
            vp.1,
            WHITE,
            DrawTextureParams {
                dest_size: Some(vec2(vp.2, vp.3)),
                ..Default::default()
            },
        );

        next_frame().await;
    }
}
