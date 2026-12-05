//! Data Watch daemon: records per-app, per-network usage into SQLite and
//! answers queries from the UI over loopback.

mod engine;
mod peer;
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
  import-history [--force] [--db <path>]
              Copy the usage history the OS already keeps (Windows Settings data usage,
              vnStat on Linux) into the database; runs once automatically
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
    restrict_permissions(&dir);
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

/// Usage history is private: new files get 0600 and the data directory 0700. Files left
/// world-readable by older versions are tightened too.
#[cfg(unix)]
fn restrict_permissions(dir: &std::path::Path) {
    use std::os::unix::fs::PermissionsExt;
    unsafe {
        libc::umask(0o077);
    }
    let _ = fs::set_permissions(dir, fs::Permissions::from_mode(0o700));
    if let Ok(entries) = fs::read_dir(dir) {
        for e in entries.flatten() {
            if e.file_type().is_ok_and(|t| t.is_file()) {
                let _ = fs::set_permissions(e.path(), fs::Permissions::from_mode(0o600));
            }
        }
    }
}

#[cfg(windows)]
fn restrict_permissions(_: &std::path::Path) {}

/// Opens the database, starts the IPC server and runs the collector until `stop`.
fn serve(stop: &AtomicBool) -> Result<()> {
    let dir = data_dir();
    fs::create_dir_all(&dir).with_context(|| format!("creating {}", dir.display()))?;
    restrict_permissions(&dir);
    let engine = engine::Engine::open(&dir.join("usage.db"))?;
    engine::spawn_server(engine.clone()).context("IPC port 47613 is busy (is the daemon already running?)")?;
    log::info!("daemon {} started", env!("CARGO_PKG_VERSION"));
    spawn_import();
    engine.run(stop);
    Ok(())
}

/// Runs the history import in a child process so the OS APIs it loads never stay in
/// the daemon's memory. The child exits at once when the import was already done.
fn spawn_import() {
    let Ok(exe) = std::env::current_exe() else { return };
    let mut cmd = std::process::Command::new(exe);
    cmd.arg("import-history").stdin(std::process::Stdio::null()).stdout(std::process::Stdio::null());
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x0800_0000); // CREATE_NO_WINDOW
    }
    match cmd.spawn() {
        Ok(mut child) => {
            let _ = std::thread::Builder::new().name("import".into()).stack_size(64 * 1024).spawn(move || {
                let _ = child.wait();
            });
        }
        Err(e) => log::warn!("history import not started: {e}"),
    }
}

fn import_history(db: PathBuf, force: bool) -> Result<()> {
    let mut store = dw_core::Store::open(&db)?;
    if !force && store.meta("os_import")?.is_some() {
        return Ok(());
    }
    let now = dw_core::now();
    let end = store.meta("first_live")?.unwrap_or_else(|| dw_core::hour_of(now));
    let start = end - dw_core::RETENTION_DAYS * 86_400;
    let rows = dw_collector::os_history(start, end)?;
    if rows.is_empty() {
        log::info!("no OS usage history available");
        return Ok(());
    }
    let n = store.import_history(&rows, now)?;
    log::info!("imported {n} rows of OS usage history");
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
        "import-history" => {
            init_log(true);
            let args: Vec<String> = std::env::args().collect();
            let db = args.iter().position(|a| a == "--db").and_then(|i| args.get(i + 1)).map(PathBuf::from);
            import_history(db.unwrap_or_else(|| data_dir().join("usage.db")), args.iter().any(|a| a == "--force"))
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
