use std::io::{Read, Write};
use std::net::TcpListener;
use std::path::{Path, PathBuf};
use std::process::Command;

fn print_help() {
    println!(
        "FUNTIME v{} — Pure Rust Multi-Game CD Console & Arcade Emulator\n\n\
         USAGE:\n  \
           pixel-raid                Launch native Desktop GUI app (Windows / Linux)\n  \
           pixel-raid --terminal     Play right inside this terminal (24-bit RGB TUI)\n  \
           pixel-raid --web          Serve & open the Web WASM version in browser\n  \
           pixel-raid --no-audio     Combine with --terminal to disable audio\n  \
           pixel-raid --version      Print current FunTime version\n  \
           pixel-raid --help         Show this help\n",
        env!("CARGO_PKG_VERSION")
    );
}

fn find_gui_binary() -> Option<PathBuf> {
    let name = if cfg!(windows) { "pixel-raid-app.exe" } else { "pixel-raid-app" };
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            let candidate = dir.join(name);
            if candidate.exists() {
                return Some(candidate);
            }
        }
    }
    Some(PathBuf::from(name))
}

fn find_web_dir() -> Option<PathBuf> {
    let mut candidates = Vec::new();
    if let Ok(cwd) = std::env::current_dir() {
        candidates.push(cwd.join("web"));
        candidates.push(cwd.join("pixel-raid-rust").join("web"));
    }
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            candidates.push(dir.join("web"));
            candidates.push(dir.join("../web"));
            candidates.push(dir.join("../../web"));
        }
    }
    candidates.push(PathBuf::from(concat!(env!("CARGO_MANIFEST_DIR"), "/../../web")));
    candidates
        .into_iter()
        .find(|p| p.join("index.html").exists() && p.join("pixel_raid_app.wasm").exists())
}

fn open_browser(url: &str) {
    #[cfg(target_os = "windows")]
    {
        let _ = Command::new("cmd").args(["/C", "start", "", url]).spawn();
    }
    #[cfg(target_os = "linux")]
    {
        let _ = Command::new("xdg-open").arg(url).spawn();
    }
    #[cfg(target_os = "macos")]
    {
        let _ = Command::new("open").arg(url).spawn();
    }
}

fn serve_web(web_dir: &Path) -> std::io::Result<()> {
    let listener = TcpListener::bind("127.0.0.1:4173")
        .or_else(|_| TcpListener::bind("127.0.0.1:0"))?;
    let addr = listener.local_addr()?;
    let url = format!("http://127.0.0.1:{}", addr.port());
    println!("PIXEL RAID Web server listening at {}", url);
    println!("Press Ctrl+C to stop.");
    open_browser(&url);

    for stream in listener.incoming().flatten() {
        let dir = web_dir.to_path_buf();
        std::thread::spawn(move || {
            let mut s = stream;
            let mut buf = [0u8; 2048];
            let Ok(n) = s.read(&mut buf) else {
                return;
            };
            let req = String::from_utf8_lossy(&buf[..n]);
            let path = req
                .lines()
                .next()
                .and_then(|l| l.split_whitespace().nth(1))
                .unwrap_or("/");
            let clean = path.split('?').next().unwrap_or("/");
            let rel = if clean == "/" { "index.html" } else { clean.trim_start_matches('/') };
            if rel.contains("..") {
                let _ = s.write_all(b"HTTP/1.1 403 Forbidden\r\nContent-Length: 0\r\n\r\n");
                return;
            }
            let file_path = dir.join(rel);
            match std::fs::read(&file_path) {
                Ok(bytes) => {
                    let mime = if rel.ends_with(".wasm") {
                        "application/wasm"
                    } else if rel.ends_with(".js") {
                        "application/javascript; charset=utf-8"
                    } else if rel.ends_with(".html") {
                        "text/html; charset=utf-8"
                    } else {
                        "application/octet-stream"
                    };
                    let header = format!(
                        "HTTP/1.1 200 OK\r\nContent-Type: {}\r\nContent-Length: {}\r\nCache-Control: no-cache\r\n\r\n",
                        mime,
                        bytes.len()
                    );
                    let _ = s.write_all(header.as_bytes());
                    let _ = s.write_all(&bytes);
                }
                Err(_) => {
                    let _ = s.write_all(b"HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\n\r\n");
                }
            }
        });
    }
    Ok(())
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.iter().any(|a| a == "--version" || a == "-V" || a == "-v") {
        println!("FunTime v{}", env!("CARGO_PKG_VERSION"));
        return;
    }
    if args.iter().any(|a| a == "--help" || a == "-h") {
        print_help();
        return;
    }

    if args.iter().any(|a| a == "--terminal" || a == "-t" || a == "tui") {
        let no_audio = args.iter().any(|a| a == "--no-audio");
        if let Err(e) = pixel_raid_tui::run_tui(no_audio) {
            eprintln!("Terminal TUI error: {}", e);
            std::process::exit(1);
        }
        return;
    }

    if args.iter().any(|a| a == "--web" || a == "-w" || a == "web") {
        match find_web_dir() {
            Some(dir) => {
                if let Err(e) = serve_web(&dir) {
                    eprintln!("Web server error: {}", e);
                    std::process::exit(1);
                }
            }
            None => {
                eprintln!("Web WASM bundle not found yet. Build it first with:\n  scripts/run-web.ps1 (Windows) or scripts/run-web.sh (Linux)");
                std::process::exit(1);
            }
        }
        return;
    }

    if let Some(bin) = find_gui_binary() {
        match Command::new(&bin).spawn() {
            Ok(_) => return,
            Err(e) => {
                eprintln!(
                    "Could not launch GUI binary ({}): {}\n\
                     Tip: run with `pixel-raid --terminal` to play right inside the terminal, or run scripts/install-cli.ps1.",
                    bin.display(),
                    e
                );
                std::process::exit(1);
            }
        }
    }
}
