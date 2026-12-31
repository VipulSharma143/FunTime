#![cfg_attr(all(not(debug_assertions), target_os = "windows"), windows_subsystem = "windows")]

fn main() {
    macroquad::Window::from_config(pixel_raid_android::window_conf(), pixel_raid_android::run_game());
}
