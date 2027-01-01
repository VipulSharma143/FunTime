pub mod archive;
pub mod cli;
pub mod manifest;
pub mod net;
pub mod paths;
pub mod sha256;

use std::process::Command;

use cli::{
    cleanup_stale_windows_old_binaries, cmd_check_update, cmd_uninstall, cmd_update, cmd_version,
    find_gui_binary, find_web_dir, print_help, serve_web,
};
use paths::AppDirs;

fn launch_gui(dirs: &AppDirs) -> i32 {
    if let Some(bin) = find_gui_binary(dirs) {
        match Command::new(&bin).spawn() {
            Ok(_) => return 0,
            Err(e) => {
                eprintln!(
                    "Could not launch Funtime ({}): {e}\nTip: try `funtime --terminal` or reinstall.",
                    bin.display()
                );
                return 1;
            }
        }
    }
    eprintln!(
        "Funtime GUI binary not found in {}.\nRun `funtime update` to download Funtime, or `funtime --terminal` to play in the terminal.",
        dirs.app_dir.display()
    );
    1
}

pub fn run_cli() {
    let dirs = match AppDirs::resolve() {
        Ok(d) => d,
        Err(e) => {
            eprintln!("Funtime initialization error: {e}");
            std::process::exit(1);
        }
    };
    cleanup_stale_windows_old_binaries(&dirs);

    let args: Vec<String> = std::env::args().skip(1).collect();
    let first = args.first().map(|s| s.as_str());

    if matches!(first, Some("--version" | "-V" | "-v" | "version")) {
        cmd_version(&dirs);
        return;
    }
    if matches!(first, Some("--help" | "-h" | "help")) {
        print_help();
        return;
    }
    if matches!(first, Some("relay")) {
        let port = args
            .windows(2)
            .find(|w| w[0] == "--port" || w[0] == "-p")
            .and_then(|w| w[1].parse::<u16>().ok())
            .unwrap_or(7788);
        if let Err(e) = pixel_raid_tui::run_relay(port) {
            eprintln!("Relay server error: {e}");
            std::process::exit(1);
        }
        return;
    }
    if matches!(first, Some("check-update")) {
        if let Err(e) = cmd_check_update(&dirs) {
            eprintln!("Error: {e}");
            std::process::exit(1);
        }
        return;
    }
    if matches!(first, Some("update")) {
        let force = args.iter().any(|a| a == "--force" || a == "-f");
        if let Err(e) = cmd_update(&dirs, force) {
            eprintln!("Update failed: {e}");
            std::process::exit(1);
        }
        return;
    }
    if matches!(first, Some("uninstall")) {
        let purge = args.iter().any(|a| a == "--purge-data");
        if let Err(e) = cmd_uninstall(&dirs, purge) {
            eprintln!("Uninstall failed: {e}");
            std::process::exit(1);
        }
        return;
    }
    if args.iter().any(|a| a == "--terminal" || a == "-t" || a == "tui") {
        let no_audio = args.iter().any(|a| a == "--no-audio");
        if let Err(e) = pixel_raid_tui::run_tui(no_audio) {
            eprintln!("Funtime TUI error: {e}");
            std::process::exit(1);
        }
        return;
    }
    if args.iter().any(|a| a == "--web" || a == "-w" || a == "web") {
        match find_web_dir(&dirs) {
            Some(dir) => {
                if let Err(e) = serve_web(&dir) {
                    eprintln!("Web server error: {e}");
                    std::process::exit(1);
                }
            }
            None => {
                eprintln!(
                    "Funtime WebAssembly bundle not found. Build or install Funtime first, or run scripts/run-web.ps1 (Windows) or scripts/run-web.sh (Linux)."
                );
                std::process::exit(1);
            }
        }
        return;
    }

    if first.is_none() || first == Some("launch") {
        let code = launch_gui(&dirs);
        if code != 0 {
            std::process::exit(code);
        }
        return;
    }

    eprintln!("Unknown command '{}'. Run `funtime help` for usage.", args.join(" "));
    std::process::exit(2);
}
