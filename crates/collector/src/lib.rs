//! Per-process traffic collection and network context detection.
//!
//! * Windows: ETW `Microsoft-Windows-Kernel-Network` (TCP + UDP, per PID, per local address).
//! * Linux: `sock_diag` TCP byte counters per socket + interface counters for the rest (UDP/QUIC).
//! * macOS: a streaming `nettop` child process.

use std::net::IpAddr;

use anyhow::Result;
use dw_core::{AppId, NetworkInfo};

#[cfg(target_os = "linux")]
mod linux;
#[cfg(target_os = "macos")]
mod macos;
#[cfg(unix)]
mod unix;
#[cfg(target_os = "linux")]
mod vnstat;
#[cfg(windows)]
mod win;

#[cfg(target_os = "linux")]
use linux as os;
#[cfg(target_os = "macos")]
use macos as os;
#[cfg(windows)]
use win as os;

/// A network interface that is up right now.
#[derive(Debug, Clone)]
pub struct Iface {
    pub index: u32,
    pub name: String,
    /// `None` for host-only/virtual adapters whose traffic is not internet usage.
    pub network: Option<NetworkInfo>,
    pub addrs: Vec<IpAddr>,
    pub is_default: bool,
}

/// Bytes moved by one app on one interface since the previous poll.
#[derive(Debug, Clone)]
pub struct FlowDelta {
    pub app: AppId,
    /// Interface index; `None` means "attribute to the default interface".
    pub iface: Option<u32>,
    pub rx: u64,
    pub tx: u64,
}

pub trait FlowSource: Send {
    /// Returns traffic since the previous call. `ifaces` is the latest network context.
    fn poll(&mut self, ifaces: &[Iface]) -> Result<Vec<FlowDelta>>;
}

/// Starts the platform collector. Requires administrator/root privileges.
pub fn start() -> Result<Box<dyn FlowSource>> {
    os::start()
}

/// Lists active interfaces with the network each one is connected to; the
/// default-route interface comes first.
pub fn interfaces() -> Vec<Iface> {
    let mut list = os::interfaces();
    list.sort_by_key(|i| (!i.is_default, i.network.is_none(), i.index));
    list
}

/// Resolves a process id to the app it belongs to.
pub fn app_for_pid(pid: u32) -> Option<AppId> {
    os::app_for_pid(pid)
}

pub use dw_core::HistRow;

/// Reads OS usage history in `[start, end)`.
///
/// * Windows: per app, per network profile (the "Data usage" page in Settings), ~60 days.
/// * Linux: per interface from vnStat when it is installed; no per-app split.
/// * macOS: no public history API, returns nothing.
pub fn os_history(start: i64, end: i64) -> Result<Vec<HistRow>> {
    #[cfg(windows)]
    return win::os_history(start, end);
    #[cfg(target_os = "linux")]
    return vnstat::os_history(start, end);
    #[cfg(target_os = "macos")]
    {
        let _ = (start, end);
        Ok(Vec::new())
    }
}

/// Turns an executable path into a display name, e.g. `/Applications/Safari.app/Contents/MacOS/Safari` -> `Safari`.
pub fn name_from_path(path: &str) -> String {
    if let Some(i) = path.find(".app/") {
        let bundle = &path[..i];
        if let Some(name) = bundle.rsplit('/').next() {
            return name.to_string();
        }
    }
    let file = path.rsplit(['/', '\\']).next().unwrap_or(path);
    let stem = file
        .strip_suffix(".exe")
        .or_else(|| file.strip_suffix(".EXE"))
        .unwrap_or(file);
    stem.to_string()
}

/// Normalises a MAC address to lowercase, colon separated, two digits per octet.
pub fn normalize_mac(mac: &str) -> Option<String> {
    let parts: Vec<&str> = mac.trim().split([':', '-']).collect();
    if parts.len() != 6 {
        return None;
    }
    let mut out = Vec::with_capacity(6);
    for p in parts {
        let v = u8::from_str_radix(p, 16).ok()?;
        out.push(format!("{v:02x}"));
    }
    let s = out.join(":");
    (s != "00:00:00:00:00:00" && s != "ff:ff:ff:ff:ff:ff").then_some(s)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names() {
        assert_eq!(name_from_path("/Applications/Safari.app/Contents/MacOS/Safari"), "Safari");
        assert_eq!(name_from_path(r"C:\Program Files\Mozilla Firefox\firefox.exe"), "firefox");
        assert_eq!(name_from_path("/usr/bin/curl"), "curl");
    }

    #[test]
    fn macs() {
        assert_eq!(normalize_mac("a:b:c:d:e:f").unwrap(), "0a:0b:0c:0d:0e:0f");
        assert_eq!(normalize_mac("AA-BB-CC-DD-EE-FF").unwrap(), "aa:bb:cc:dd:ee:ff");
        assert!(normalize_mac("00:00:00:00:00:00").is_none());
        assert!(normalize_mac("incomplete").is_none());
    }
}
