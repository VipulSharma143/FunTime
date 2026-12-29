fn main() {
    let no_audio = std::env::args().any(|a| a == "--no-audio");
    if let Err(e) = pixel_raid_tui::run_tui(no_audio) {
        eprintln!("PIXEL RAID TUI error: {}", e);
        std::process::exit(1);
    }
}
