//! Per-user UI settings stored as JSON in the user's config directory.

use std::path::PathBuf;

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Config {
    /// Index into `i18n::LANGS`; `None` follows the system locale.
    pub lang: Option<i32>,
    pub autostart: bool,
    /// The desktop widget is opt-in: shown only after the user turns it on.
    pub show_widget: bool,
    pub widget_pos: Option<(i32, i32)>,
    /// 0 = follow the system, 1 = light, 2 = dark.
    pub theme: i32,
    /// Set once the user has seen the "starts automatically" notice.
    pub autostart_notice_shown: bool,
}

impl Default for Config {
    fn default() -> Self {
        Config { lang: None, autostart: true, show_widget: false, widget_pos: None, theme: 0, autostart_notice_shown: false }
    }
}

impl Config {
    pub fn lang(&self) -> i32 {
        self.lang
            .filter(|l| (0..crate::i18n::LANGS.len() as i32).contains(l))
            .unwrap_or_else(|| crate::i18n::from_locale(&sys_locale::get_locale().unwrap_or_default()))
    }
}

#[cfg(test)]
mod tests {
    use super::Config;

    #[test]
    fn old_config_files_still_load() {
        let c: Config = serde_json::from_str(r#"{"lang":1,"autostart":false,"show_widget":true}"#).unwrap();
        assert_eq!((c.lang(), c.theme, c.show_widget), (1, 0, true));
    }

    #[test]
    fn defaults() {
        let c = Config::default();
        assert_eq!(c.theme, 0);
        assert!(!c.show_widget);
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
    // Demo/snapshot runs must never touch the user's real settings.
    if crate::demo::scenario().is_some() {
        return;
    }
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
