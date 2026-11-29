//! Data Watch daemon: records per-app, per-network usage into SQLite and
//! answers queries from the UI over loopback.

mod engine;
mod service;

use std::fs;
use std::path::PathBuf;
use std::sync::atomic::AtomicBool;

use anyhow::{Context, Result};
use simplelog::{CombinedLogger, ConfigBuilder, LevelFilter, SharedLogger, SimpleLogger, WriteLogger};

const USAGE: &str = "Data Watch daemon

Usage: data-watch-daemon <command>

Commands:
  install     Install and start the background service (needs admin/root)
  uninstall   Stop and remove the background service (needs admin/root)
  run         Run in the foreground (used by systemd/launchd, or for debugging)
";

fn data_dir() -> PathBuf {
    if cfg!(windows) {
        let base = std::env::var_os("ProgramData").map(PathBuf::from).unwrap_or_else(|| PathBuf::from(r"C:\ProgramData"));
        base.join("DataWatch")
    } else if cfg!(target_os = "macos") {
        PathBuf::from("/Library/Application Support/DataWatch")
    } else {
        PathBuf::from("/var/lib/data-watch")
    }
}

fn init_log(console: bool) {
    let dir = data_dir();
    let _ = fs::create_dir_all(&dir);
    let path = dir.join("daemon.log");
    if fs::metadata(&path).is_ok_and(|m| m.len() > 1024 * 1024) {
        let _ = fs::rename(&path, dir.join("daemon.old.log"));
    }
    let cfg = ConfigBuilder::new().set_time_format_rfc3339().build();
    let mut loggers: Vec<Box<dyn SharedLogger>> = Vec::new();
    if let Ok(f) = fs::OpenOptions::new().create(true).append(true).open(&path) {
        loggers.push(WriteLogger::new(LevelFilter::Info, cfg.clone(), f));
    }
    if console {
        loggers.push(SimpleLogger::new(LevelFilter::Info, cfg));
    }
    let _ = CombinedLogger::init(loggers);
}

/// Opens the database, starts the IPC server and runs the collector until `stop`.
fn serve(stop: &AtomicBool) -> Result<()> {
    let dir = data_dir();
    fs::create_dir_all(&dir).with_context(|| format!("creating {}", dir.display()))?;
    let engine = engine::Engine::open(&dir.join("usage.db"))?;
    engine::spawn_server(engine.clone()).context("IPC port 47613 is busy (is the daemon already running?)")?;
    log::info!("daemon {} started", env!("CARGO_PKG_VERSION"));
    engine.run(stop);
    Ok(())
}

static STOP: AtomicBool = AtomicBool::new(false);

#[cfg(unix)]
fn handle_signals() {
    extern "C" fn on_signal(_: libc::c_int) {
        STOP.store(true, std::sync::atomic::Ordering::Relaxed);
    }
    unsafe {
        libc::signal(libc::SIGTERM, on_signal as libc::sighandler_t);
        libc::signal(libc::SIGINT, on_signal as libc::sighandler_t);
    }
}

#[cfg(windows)]
fn handle_signals() {}

fn main() {
    let cmd = std::env::args().nth(1).unwrap_or_default();
    let result = match cmd.as_str() {
        "install" => service::install().map(|_| println!("Data Watch service installed and started.")),
        "uninstall" => service::uninstall().map(|_| println!("Data Watch service removed.")),
        "run" => {
            init_log(true);
            handle_signals();
            serve(&STOP)
        }
        #[cfg(windows)]
        "service" => {
            init_log(false);
            service::dispatch()
        }
        _ => {
            print!("{USAGE}");
            return;
        }
    };
    if let Err(e) = result {
        log::error!("{e:#}");
        eprintln!("error: {e:#}");
        std::process::exit(1);
    }
}
