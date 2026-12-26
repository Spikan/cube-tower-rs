use std::fs;
use std::io::{Read, Write};
use std::net::TcpListener;
use std::path::PathBuf;
use std::process::Command;

/// Lightweight zero-dependency desktop launcher for Cube Tower's 3D GPU WebGL2 PBR engine.
/// Serves `docs/` on an ephemeral localhost port and opens a native standalone `--app` GPU window.
fn main() {
    let root = find_docs_dir();
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind localhost");
    let port = listener.local_addr().unwrap().port();
    let url = format!("http://127.0.0.1:{}/index.html", port);
    println!("Cube Tower 3D PBR Engine running at {}", url);

    // Launch standalone GPU game window (Edge or Chrome --app mode)
    let candidates = [
        r"C:\Program Files\Google\Chrome\Application\chrome.exe",
        r"C:\Program Files (x86)\Microsoft\Edge\Application\msedge.exe",
    ];
    let mut launched = false;
    for exe in candidates {
        if std::path::Path::new(exe).exists() {
            let _ = Command::new(exe)
                .arg(format!("--app={}", url))
                .arg("--window-size=1600,900")
                .spawn();
            launched = true;
            break;
        }
    }
    if !launched {
        let _ = Command::new("cmd").args(["/C", "start", &url]).spawn();
    }

    for stream in listener.incoming().flatten() {
        let mut stream = stream;
        let mut buf = [0u8; 2048];
        let n = stream.read(&mut buf).unwrap_or(0);
        if n == 0 {
            continue;
        }
        let req = String::from_utf8_lossy(&buf[..n]);
        let path_part = req
            .lines()
            .next()
            .and_then(|l| l.split_whitespace().nth(1))
            .unwrap_or("/index.html");
        let clean = path_part.split('?').next().unwrap_or("/index.html");
        let rel = match clean {
            "/" | "/index.html" => "index.html",
            "/tower_web.wasm" => "tower_web.wasm",
            _ => clean.trim_start_matches('/'),
        };
        if rel.contains("..") {
            let _ = stream.write_all(b"HTTP/1.1 403 Forbidden\r\nContent-Length: 0\r\n\r\n");
            continue;
        }
        let file_path = root.join(rel);
        if let Ok(bytes) = fs::read(&file_path) {
            let mime = if rel.ends_with(".wasm") {
                "application/wasm"
            } else if rel.ends_with(".html") {
                "text/html; charset=utf-8"
            } else if rel.ends_with(".mp3") {
                "audio/mpeg"
            } else if rel.ends_with(".ogg") {
                "audio/ogg"
            } else if rel.ends_with(".wav") {
                "audio/wav"
            } else if rel.ends_with(".js") {
                "text/javascript; charset=utf-8"
            } else {
                "application/octet-stream"
            };
            let header = format!(
                "HTTP/1.1 200 OK\r\nContent-Type: {}\r\nContent-Length: {}\r\nCache-Control: no-store\r\nConnection: close\r\n\r\n",
                mime,
                bytes.len()
            );
            let _ = stream.write_all(header.as_bytes());
            let _ = stream.write_all(&bytes);
        } else {
            let _ = stream.write_all(b"HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\n\r\n");
        }
    }
}

fn find_docs_dir() -> PathBuf {
    let cwd = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
    if cwd.join("docs").join("index.html").exists() {
        return cwd.join("docs");
    }
    if let Ok(exe) = std::env::current_exe() {
        let mut p = exe.parent();
        while let Some(dir) = p {
            if dir.join("docs").join("index.html").exists() {
                return dir.join("docs");
            }
            p = dir.parent();
        }
    }
    cwd.join("docs")
}
