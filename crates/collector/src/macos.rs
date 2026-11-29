//! macOS backend: a long-running `nettop` child streams per-process deltas.

use std::collections::HashMap;
use std::io::{BufRead, BufReader};
use std::net::IpAddr;
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

use anyhow::Result;
use dw_core::{AppId, NetKind, NetworkInfo};

use crate::unix::{if_addrs, run, unescape_ssid};
use crate::{FlowDelta, FlowSource, Iface};

type Acc = HashMap<(u32, String), (u64, u64)>;

struct Shared {
    acc: Mutex<Acc>,
    child: Mutex<Option<Child>>,
    stop: AtomicBool,
}

pub struct MacOs {
    shared: Arc<Shared>,
    apps: HashMap<(u32, String), (AppId, u64)>,
    tick: u64,
}

pub fn start() -> Result<Box<dyn FlowSource>> {
    let shared = Arc::new(Shared { acc: Mutex::new(HashMap::new()), child: Mutex::new(None), stop: AtomicBool::new(false) });
    let s = shared.clone();
    thread::Builder::new().name("nettop".into()).stack_size(64 * 1024).spawn(move || reader(s))?;
    Ok(Box::new(MacOs { shared, apps: HashMap::new(), tick: 0 }))
}

fn reader(s: Arc<Shared>) {
    while !s.stop.load(Ordering::Relaxed) {
        let child = Command::new("/usr/bin/nettop")
            .args(["-P", "-L", "0", "-x", "-d", "-n", "-t", "external", "-J", "bytes_in,bytes_out", "-s", "2"])
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn();
        let mut child = match child {
            Ok(c) => c,
            Err(e) => {
                log::error!("nettop: {e}");
                thread::sleep(Duration::from_secs(10));
                continue;
            }
        };
        let out = child.stdout.take();
        *s.child.lock().unwrap() = Some(child);
        if let Some(out) = out {
            read_stream(BufReader::new(out), &s.acc);
        }
        if let Some(mut c) = s.child.lock().unwrap().take() {
            let _ = c.kill();
            let _ = c.wait();
        }
        if !s.stop.load(Ordering::Relaxed) {
            thread::sleep(Duration::from_secs(5));
        }
    }
}

fn read_stream(r: impl BufRead, acc: &Mutex<Acc>) {
    let mut cols: Option<(usize, usize)> = None;
    let mut samples = 0u32;
    for line in r.lines() {
        let Ok(line) = line else { break };
        let f: Vec<&str> = line.split(',').collect();
        if let (Some(i), Some(o)) = (f.iter().position(|c| *c == "bytes_in"), f.iter().position(|c| *c == "bytes_out")) {
            cols = Some((i, o));
            samples += 1;
            continue;
        }
        // The first sample holds totals since each process started, not deltas.
        let (Some((ci, co)), true) = (cols, samples > 1) else { continue };
        let Some((rx, tx)) = f.get(ci).zip(f.get(co)) else { continue };
        let (Ok(rx), Ok(tx)) = (rx.trim().parse::<u64>(), tx.trim().parse::<u64>()) else { continue };
        if rx == 0 && tx == 0 {
            continue;
        }
        let Some((name, pid)) = f.iter().enumerate().filter(|(i, _)| *i != ci && *i != co).find_map(|(_, c)| proc_field(c))
        else {
            continue;
        };
        let mut a = acc.lock().unwrap();
        let e = a.entry((pid, name.to_string())).or_default();
        e.0 += rx;
        e.1 += tx;
    }
}

/// Parses nettop's `name.pid` column, skipping the timestamp column.
fn proc_field(c: &str) -> Option<(&str, u32)> {
    let (name, pid) = c.rsplit_once('.')?;
    if name.is_empty() || name.chars().all(|ch| ch.is_ascii_digit() || ch == ':') {
        return None;
    }
    Some((name, pid.parse().ok()?))
}

impl FlowSource for MacOs {
    fn poll(&mut self, _ifaces: &[Iface]) -> Result<Vec<FlowDelta>> {
        self.tick += 1;
        let drained = std::mem::take(&mut *self.shared.acc.lock().unwrap());
        let mut out = Vec::with_capacity(drained.len());
        for ((pid, name), (rx, tx)) in drained {
            let tick = self.tick;
            let app = match self.apps.get_mut(&(pid, name.clone())) {
                Some((a, seen)) => {
                    *seen = tick;
                    a.clone()
                }
                None => {
                    let a = app_for_pid(pid)
                        .unwrap_or_else(|| AppId { key: format!("proc:{name}"), name: name.clone() });
                    self.apps.insert((pid, name), (a.clone(), tick));
                    a
                }
            };
            out.push(FlowDelta { app, iface: None, rx, tx });
        }
        let tick = self.tick;
        self.apps.retain(|_, (_, seen)| tick - *seen < 60);
        Ok(out)
    }
}

impl Drop for MacOs {
    fn drop(&mut self) {
        self.shared.stop.store(true, Ordering::Relaxed);
        if let Some(c) = self.shared.child.lock().unwrap().as_mut() {
            let _ = c.kill();
        }
    }
}

pub fn app_for_pid(pid: u32) -> Option<AppId> {
    let mut buf = vec![0u8; libc::PROC_PIDPATHINFO_MAXSIZE as usize];
    let n = unsafe { libc::proc_pidpath(pid as i32, buf.as_mut_ptr().cast(), buf.len() as u32) };
    let path = (n > 0).then(|| String::from_utf8_lossy(&buf[..n as usize]).into_owned());
    path.as_ref()?;
    crate::unix::app_from_path(pid, path, None)
}

// ---------------------------------------------------------------- context

fn hardware_ports() -> HashMap<String, String> {
    let mut out = HashMap::new();
    let Some(t) = run("/usr/sbin/networksetup", &["-listallhardwareports"]) else { return out };
    let mut port = None;
    for l in t.lines() {
        if let Some(p) = l.strip_prefix("Hardware Port: ") {
            port = Some(p.trim().to_string());
        } else if let (Some(d), Some(p)) = (l.strip_prefix("Device: "), port.take()) {
            out.insert(d.trim().to_string(), p);
        }
    }
    out
}

fn default_route() -> (Option<String>, Option<IpAddr>) {
    let Some(t) = run("/sbin/route", &["-n", "get", "default"]) else { return (None, None) };
    let field = |k: &str| t.lines().find_map(|l| l.trim().strip_prefix(k).map(|v| v.trim().to_string()));
    (field("interface:"), field("gateway:").and_then(|g| g.parse().ok()))
}

fn ssid(dev: &str) -> Option<String> {
    static VERBOSE: std::sync::Once = std::sync::Once::new();
    // Since macOS 14 the SSID is redacted unless verbose mode is enabled (root only).
    VERBOSE.call_once(|| {
        let _ = run("/usr/sbin/ipconfig", &["setverbose", "1"]);
    });
    if let Some(t) = run("/usr/sbin/ipconfig", &["getsummary", dev]) {
        if let Some(s) = t.lines().find_map(|l| l.trim().strip_prefix("SSID : ")) {
            let s = unescape_ssid(s.trim());
            if !s.is_empty() && s != "<redacted>" {
                return Some(s);
            }
        }
    }
    run("/usr/sbin/networksetup", &["-getairportnetwork", dev])
        .and_then(|t| t.trim().strip_prefix("Current Wi-Fi Network: ").map(str::to_string))
}

fn arp_mac(ip: IpAddr) -> Option<String> {
    let t = run("/usr/sbin/arp", &["-n", &ip.to_string()])?;
    let after = t.split(" at ").nth(1)?;
    crate::normalize_mac(after.split_whitespace().next()?)
}

fn is_global(a: &IpAddr) -> bool {
    match a {
        IpAddr::V4(v) => !v.is_link_local(),
        IpAddr::V6(v) => (v.segments()[0] & 0xffc0) != 0xfe80,
    }
}

pub fn interfaces() -> Vec<Iface> {
    let ports = hardware_ports();
    let (default, gateway) = default_route();
    let mut out = Vec::new();
    for (name, (index, addrs)) in if_addrs() {
        let port = ports.get(&name).map(|p| p.to_lowercase()).unwrap_or_default();
        let is_default = default.as_deref() == Some(name.as_str());
        let kind = if port.contains("wi-fi") || port.contains("airport") {
            Some(NetKind::Wifi)
        } else if port.contains("iphone") || port.contains("bluetooth pan") || port.contains("android") {
            Some(NetKind::Cellular)
        } else if ["utun", "ipsec", "ppp", "tun", "tap", "wg"].iter().any(|p| name.starts_with(p)) {
            addrs.iter().any(is_global).then_some(NetKind::Vpn)
        } else if port.contains("ethernet") || port.contains("lan") || port.contains("thunderbolt") || port.contains("usb") {
            Some(NetKind::Ethernet)
        } else {
            None
        };
        let network = kind.map(|k| match k {
            NetKind::Wifi => NetworkInfo::wifi(ssid(&name).as_deref()),
            NetKind::Ethernet => {
                let mac = if is_default { gateway.and_then(arp_mac) } else { None };
                NetworkInfo::ethernet(mac.as_deref(), None, ports.get(&name).map(String::as_str).unwrap_or(&name))
            }
            k => NetworkInfo::simple(k, ports.get(&name).map(String::as_str).unwrap_or(&name)),
        });
        out.push(Iface { index, name, network, addrs, is_default });
    }
    out
}

#[cfg(test)]
mod tests {
    #[test]
    fn nettop_lines() {
        let data = "time,,bytes_in,bytes_out,\n12:00:00.1,Safari.42,100,5,\n\
                    time,,bytes_in,bytes_out,\n12:00:02.1,Safari.42,10,2,\n12:00:02.1,com.apple.WebKit.Net.99,7,0,\n";
        let acc = std::sync::Mutex::new(Default::default());
        super::read_stream(data.as_bytes(), &acc);
        let acc = acc.into_inner().unwrap();
        assert_eq!(acc[&(42, "Safari".to_string())], (10, 2));
        assert_eq!(acc[&(99, "com.apple.WebKit.Net".to_string())], (7, 0));
    }
}
