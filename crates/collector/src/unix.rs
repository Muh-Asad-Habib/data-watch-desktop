//! Helpers shared by the Linux and macOS backends.

use std::collections::HashMap;
use std::net::IpAddr;
use std::process::{Command, Stdio};

/// Runs a command and returns its stdout when it exits successfully.
pub fn run(cmd: &str, args: &[&str]) -> Option<String> {
    let out = Command::new(cmd)
        .args(args)
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .output()
        .ok()?;
    out.status.success().then(|| String::from_utf8_lossy(&out.stdout).into_owned())
}

/// Interface name -> (index, addresses) for interfaces that are up.
pub fn if_addrs() -> HashMap<String, (u32, Vec<IpAddr>)> {
    let mut out: HashMap<String, (u32, Vec<IpAddr>)> = HashMap::new();
    for i in if_addrs::get_if_addrs().unwrap_or_default() {
        if i.is_loopback() {
            continue;
        }
        let e = out.entry(i.name.clone()).or_insert((i.index.unwrap_or(0), Vec::new()));
        e.1.push(i.ip());
    }
    out
}

/// Decodes `\xNN` escapes used by `iw` and `ipconfig` for non-ASCII SSIDs.
pub fn unescape_ssid(s: &str) -> String {
    let b = s.as_bytes();
    let mut out = Vec::with_capacity(b.len());
    let mut i = 0;
    while i < b.len() {
        if b[i] == b'\\' && i + 3 < b.len() && b[i + 1] == b'x' {
            if let Some(v) = s.get(i + 2..i + 4).and_then(|h| u8::from_str_radix(h, 16).ok()) {
                out.push(v);
                i += 4;
                continue;
            }
        }
        out.push(b[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

/// App for a PID using an executable path resolver.
pub fn app_from_path(pid: u32, path: Option<String>, fallback: Option<String>) -> Option<dw_core::AppId> {
    if pid == 0 {
        return Some(dw_core::AppId::system());
    }
    match path {
        Some(p) if !p.is_empty() => Some(dw_core::AppId { name: crate::name_from_path(&p), key: p }),
        _ => fallback.map(|n| dw_core::AppId { key: format!("proc:{n}"), name: n }),
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn ssid_escapes() {
        assert_eq!(super::unescape_ssid("Caf\\xc3\\xa9"), "Café");
        assert_eq!(super::unescape_ssid("plain"), "plain");
    }
}
