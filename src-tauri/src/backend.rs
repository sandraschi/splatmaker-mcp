use std::fs::{self, OpenOptions};
use std::io::{BufRead, BufReader, Write};
use std::net::TcpListener;
use std::path::PathBuf;
use std::process::{Child, Command, Stdio};
use std::sync::Mutex;
use std::thread;
use std::time::Duration;

use tauri::path::BaseDirectory;
use tauri::{AppHandle, Emitter, Manager};

pub struct BackendProcess(pub Mutex<Option<Child>>);

// -- PER-REPO: Customize these constants --
// BACKEND_PORT is the OPERATOR port (side-by-side rule): the installed app
// must never share the dev backend port 11091 — the operator's free_port
// would kill the developer's backend on launch and vice versa.
const BACKEND_NAME: &str = "splatmaker-mcp-backend.exe";
const BACKEND_PORT: u16 = 11284;
const BACKEND_TAG: &str = "splatmaker-mcp-backend-x86_64-pc-windows-msvc.exe";
// ENV names match what the Python entry points actually honor:
// __main__.main() reads MCP_PORT/MCP_HOST, run_server.py reads
// SPLATMAKER_PORT (MCP_PORT fallback) / SPLATMAKER_HOST.
const ENV_PORT: &str = "MCP_PORT";
const ENV_HOST: &str = "MCP_HOST";
const ENV_TAURI: &str = "SPLATMAKER_MCP_TAURI";

fn dev_backend_path() -> Option<PathBuf> {
    if !cfg!(debug_assertions) {
        return None;
    }
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("binaries")
        .join(BACKEND_TAG);
    path.exists().then_some(path)
}

fn log_line(app: &AppHandle, message: &str) {
    eprintln!("[backend] {message}");
    if let Ok(dir) = app.path().app_log_dir() {
        let _ = fs::create_dir_all(&dir);
        let log_path = dir.join("backend-spawn.log");
        if let Ok(mut file) = OpenOptions::new().create(true).append(true).open(log_path) {
            let _ = writeln!(file, "{message}");
        }
    }
}

fn resolve_bundled_backend(app: &AppHandle) -> Result<PathBuf, String> {
    let mut tried = Vec::new();

    if let Ok(path) = app.path().resolve(BACKEND_NAME, BaseDirectory::Resource) {
        tried.push(path.display().to_string());
        if path.exists() {
            return Ok(path);
        }
    }

    let resources_path = format!("resources/{BACKEND_NAME}");
    if let Ok(path) = app.path().resolve(&resources_path, BaseDirectory::Resource) {
        tried.push(path.display().to_string());
        if path.exists() {
            return Ok(path);
        }
    }

    if let Ok(dir) = app.path().executable_dir() {
        let path = dir.join("resources").join(BACKEND_NAME);
        tried.push(path.display().to_string());
        if path.exists() {
            return Ok(path);
        }
    }

    Err(format!("bundled backend missing from resources (tried: {})", tried.join("; ")))
}

fn install_dir_from_backend(path: &PathBuf) -> PathBuf {
    if let Some(parent) = path.parent() {
        if parent
            .file_name()
            .is_some_and(|name| name.eq_ignore_ascii_case("resources"))
        {
            if let Some(install_dir) = parent.parent() {
                return install_dir.to_path_buf();
            }
        }
        return parent.to_path_buf();
    }
    PathBuf::from(".")
}

pub fn materialize_backend(app: &AppHandle) -> Result<PathBuf, String> {
    if let Some(dev_path) = dev_backend_path() {
        log_line(app, &format!("using dev backend: {}", dev_path.display()));
        return Ok(dev_path);
    }

    let bundled = resolve_bundled_backend(app)?;
    log_line(app, &format!("using bundled backend: {}", bundled.display()));
    Ok(bundled)
}

/// Stops stale backends by image name, then waits up to 10 s for the port.
/// Returns false if something else holds it. Never kills by port: the holder may
/// be an unrelated program (TAURI_PRODUCTION_PITFALLS.md section 15).
fn free_port(port: u16, stale_images: &[&str]) -> bool {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        for image in stale_images {
            let _ = Command::new("taskkill.exe")
                .args(["/F", "/T", "/IM", image])
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .creation_flags(CREATE_NO_WINDOW)
                .status();
        }
    }
    for _ in 0..20 {
        if TcpListener::bind(("127.0.0.1", port)).is_ok() {
            return true;
        }
        thread::sleep(Duration::from_millis(500));
    }
    false
}

/// Stops the backend with its whole process tree: the PyInstaller onefile exe is only a
/// launcher, and killing it alone leaves the real server running (BUG-136).
pub fn stop_managed_child(state: &BackendProcess) {
    if let Some(mut child) = state.0.lock().unwrap().take() {
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            const CREATE_NO_WINDOW: u32 = 0x0800_0000;
            // Before kill(): once the launcher is gone, /T cannot find the server through it.
            let _ = Command::new("taskkill.exe")
                .args(["/F", "/T", "/PID", &child.id().to_string()])
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .creation_flags(CREATE_NO_WINDOW)
                .status();
        }
        let _ = child.kill();
        let _ = child.wait();
    }
}

pub fn spawn_backend(app: AppHandle, state: &BackendProcess) -> Result<String, String> {
    stop_managed_child(state);
    if !free_port(BACKEND_PORT, &[BACKEND_NAME, BACKEND_TAG]) {
        let msg = format!("Port {BACKEND_PORT} is in use by another program; backend not started");
        log_line(&app, &msg);
        return Err(msg);
    }

    let backend_path = materialize_backend(&app)?;
    let workdir = app
        .path()
        .executable_dir()
        .ok()
        .unwrap_or_else(|| install_dir_from_backend(&backend_path));

    log_line(
        &app,
        &format!(
            "spawning {} (cwd {}) on port {}",
            backend_path.display(),
            workdir.display(),
            BACKEND_PORT
        ),
    );

    let mut command = Command::new(&backend_path);
    command
        .current_dir(&workdir)
        .env(ENV_PORT, BACKEND_PORT.to_string())
        .env(ENV_HOST, "127.0.0.1")
        .env(ENV_TAURI, "1")
        // A system-wide MCP_TRANSPORT=stdio must not reach the backend: the app needs the port.
        .env("MCP_TRANSPORT", "http")
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());

    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        command.creation_flags(CREATE_NO_WINDOW);
    }

    let mut child = command
        .spawn()
        .map_err(|e| format!("Failed to spawn {}: {e}", backend_path.display()))?;

    let stdout = child.stdout.take();
    let stderr = child.stderr.take();
    state.0.lock().unwrap().replace(child);

    if let Some(out) = stdout {
        let app_handle = app.clone();
        thread::spawn(move || watch_backend_stream(out, app_handle));
    }
    if let Some(err) = stderr {
        let app_handle = app.clone();
        thread::spawn(move || watch_backend_stream(err, app_handle));
    }

    // TCP health-check loop: confirm the child is actually listening.
    // Catches silent startup crashes (frozen-import errors) that leave the
    // process alive but deaf. Emits backend-status for the webapp listener.
    let health_app = app.clone();
    thread::spawn(move || {
        use std::net::{SocketAddr, TcpStream};
        use std::str::FromStr;
        let addr = SocketAddr::from_str(&format!("127.0.0.1:{BACKEND_PORT}")).unwrap();
        for attempt in 0..30 {
            thread::sleep(Duration::from_secs(2));
            match TcpStream::connect_timeout(&addr, Duration::from_secs(2)) {
                Ok(_) => {
                    log_line(
                        &health_app,
                        &format!("Backend health check PASSED on port {BACKEND_PORT} (attempt {})", attempt + 1),
                    );
                    let _ = health_app.emit("backend-status", "ready");
                    return;
                }
                Err(e) => {
                    log_line(
                        &health_app,
                        &format!("Backend health check: {e} (attempt {})", attempt + 1),
                    );
                }
            }
        }
        log_line(
            &health_app,
            &format!("Backend health check FAILED - not listening on port {BACKEND_PORT} after 30 attempts"),
        );
        let _ = health_app.emit("backend-status", "error: backend not reachable");
    });

    Ok(format!("Backend starting on port {BACKEND_PORT}"))
}

fn watch_backend_stream<R: std::io::Read + Send + 'static>(stream: R, app: AppHandle) {
    let reader = BufReader::new(stream);
    let mut ready = false;
    for line in reader.lines().map_while(Result::ok) {
        log_line(&app, &line);
        if !ready
            && (line.contains("Uvicorn running") || line.contains("Application startup complete"))
        {
            ready = true;
            let _ = app.emit("backend-status", "ready");
        }
    }
}

#[cfg(all(test, windows))]
mod tests {
    use super::*;

    #[test]
    fn free_port_reports_a_port_held_by_another_program_and_spares_it() {
        // The holder is this test process: if free_port killed by port, the test would die.
        let holder = TcpListener::bind(("127.0.0.1", 0)).unwrap();
        let port = holder.local_addr().unwrap().port();
        assert!(!free_port(port, &["splatmaker-test-no-such.exe"]));
    }

    #[test]
    fn stop_managed_child_stops_the_server_behind_the_launcher() {
        // cmd is the launcher, ping the server. ping holds the pipe, so it ends only when ping does.
        let mut launcher = Command::new("cmd.exe")
            .args(["/C", "ping -n 20 127.0.0.1"])
            .stdout(Stdio::piped())
            .spawn()
            .unwrap();
        let mut out = BufReader::new(launcher.stdout.take().unwrap());
        let mut line = String::new();
        while !line.contains("127.0.0.1") {
            line.clear();
            assert!(out.read_line(&mut line).unwrap() > 0, "ping did not start");
        }
        let start = std::time::Instant::now();
        stop_managed_child(&BackendProcess(Mutex::new(Some(launcher))));
        let _ = std::io::copy(&mut out, &mut std::io::sink());
        assert!(start.elapsed() < Duration::from_secs(10), "server outlived the launcher");
    }

    #[test]
    fn free_port_stops_a_stale_backend() {
        let image = "splatmaker-test-stale.exe";
        let exe = std::env::temp_dir().join(image);
        fs::copy(r"C:\Windows\System32\PING.EXE", &exe).unwrap();
        let mut stale = Command::new(&exe)
            .args(["-n", "60", "127.0.0.1"])
            .stdout(Stdio::null())
            .spawn()
            .unwrap();
        let port = TcpListener::bind(("127.0.0.1", 0)).unwrap().local_addr().unwrap().port();
        let freed = free_port(port, &[image]);
        let stopped = stale.try_wait().unwrap().is_some();
        let _ = stale.kill();
        let _ = stale.wait();
        let _ = fs::remove_file(&exe);
        assert!(freed);
        assert!(stopped);
    }
}
