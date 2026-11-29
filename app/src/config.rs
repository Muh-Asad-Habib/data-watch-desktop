//! Per-user UI settings stored as JSON in the user's config directory.

use std::path::PathBuf;

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Config {
    /// 0 = English, 1 = Bahasa Indonesia; `None` follows the system locale.
    pub lang: Option<i32>,
    pub autostart: bool,
    /// The desktop widget is opt-in: shown only after the user turns it on.
    pub show_widget: bool,
    pub widget_pos: Option<(i32, i32)>,
}

impl Default for Config {
    fn default() -> Self {
        Config { lang: None, autostart: true, show_widget: false, widget_pos: None }
    }
}

impl Config {
    pub fn lang(&self) -> i32 {
        self.lang.unwrap_or_else(|| {
            let loc = sys_locale::get_locale().unwrap_or_default().to_ascii_lowercase();
            i32::from(loc.starts_with("id") || loc.starts_with("in"))
        })
    }
}

fn dir() -> Option<PathBuf> {
    let env = |k: &str| std::env::var_os(k).filter(|v| !v.is_empty()).map(PathBuf::from);
    if cfg!(windows) {
        env("APPDATA").map(|d| d.join("DataWatch"))
    } else if cfg!(target_os = "macos") {
        env("HOME").map(|d| d.join("Library/Application Support/DataWatch"))
    } else {
        env("XDG_CONFIG_HOME")
            .or_else(|| env("HOME").map(|h| h.join(".config")))
            .map(|d| d.join("data-watch"))
    }
}

fn path() -> Option<PathBuf> {
    dir().map(|d| d.join("config.json"))
}

/// Returns the config and whether this is the first run (no file yet).
pub fn load() -> (Config, bool) {
    match path().and_then(|p| std::fs::read(p).ok()) {
        Some(data) => (serde_json::from_slice(&data).unwrap_or_default(), false),
        None => (Config::default(), true),
    }
}

pub fn save(cfg: &Config) {
    let Some(p) = path() else { return };
    if let Some(d) = p.parent() {
        let _ = std::fs::create_dir_all(d);
    }
    if let Ok(data) = serde_json::to_vec_pretty(cfg) {
        let tmp = p.with_extension("tmp");
        if std::fs::write(&tmp, data).is_ok() {
            let _ = std::fs::rename(tmp, p);
        }
    }
}
