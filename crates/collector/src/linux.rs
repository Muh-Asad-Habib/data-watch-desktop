//! Linux backend.
//!
//! TCP bytes per socket come from `sock_diag` (`tcp_info.bytes_received/bytes_acked`),
//! sockets are tied to processes through `/proc/*/fd`. The final counters of sockets that
//! close between two polls arrive through the `sock_diag` TCP destroy multicast groups.
//! Whatever an interface moved beyond that (UDP/QUIC, headers) is reported as "Other".

use std::collections::{HashMap, HashSet};
use std::fs;
use std::io;
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr};
use std::os::fd::{AsRawFd, FromRawFd, OwnedFd};
use std::path::Path;

use anyhow::{bail, Result};
use dw_core::{AppId, NetKind, NetworkInfo, WifiHints};

use crate::unix::{if_addrs, run, unescape_ssid};
use crate::{FlowDelta, FlowSource, Iface};

const NETLINK_SOCK_DIAG: i32 = 4;
const SOCK_DIAG_BY_FAMILY: u16 = 20;
const NLM_F_REQUEST_DUMP: u16 = 0x301;
const NLMSG_ERROR: u16 = 2;
const NLMSG_DONE: u16 = 3;
const INET_DIAG_INFO: u16 = 2;
const MSG_LEN: usize = 72;
const PID_IDLE_SECS: u64 = 120;
// 1 << (SKNLGRP_INET_TCP_DESTROY - 1) | 1 << (SKNLGRP_INET6_TCP_DESTROY - 1)
const TCP_DESTROY_GROUPS: u32 = 1 | 1 << 2;

struct Sock {
    rx: u64,
    tx: u64,
    inode: u32,
    local: IpAddr,
}

pub struct Linux {
    nl: OwnedFd,
    destroy: Option<OwnedFd>,
    socks: HashMap<u64, Sock>,
    inode_pid: HashMap<u32, u32>,
    apps: HashMap<u32, (AppId, u64)>,
    iface_prev: HashMap<String, (u64, u64)>,
    started: bool,
    tick: u64,
}

pub fn start() -> Result<Box<dyn FlowSource>> {
    let fd = unsafe { libc::socket(libc::AF_NETLINK, libc::SOCK_DGRAM | libc::SOCK_CLOEXEC, NETLINK_SOCK_DIAG) };
    if fd < 0 {
        bail!("netlink socket: {}", io::Error::last_os_error());
    }
    let nl = unsafe { OwnedFd::from_raw_fd(fd) };
    let tv = libc::timeval { tv_sec: 2, tv_usec: 0 };
    unsafe {
        libc::setsockopt(
            fd,
            libc::SOL_SOCKET,
            libc::SO_RCVTIMEO,
            (&tv as *const libc::timeval).cast(),
            std::mem::size_of::<libc::timeval>() as u32,
        );
    }
    let destroy = destroy_listener();
    if let Err(e) = &destroy {
        log::warn!("tcp destroy events unavailable ({e}); bytes of short-lived sockets go to Other");
    }
    let mut me = Linux {
        nl,
        destroy: destroy.ok(),
        socks: HashMap::new(),
        inode_pid: HashMap::new(),
        apps: HashMap::new(),
        iface_prev: HashMap::new(),
        started: false,
        tick: 0,
    };
    me.socks = me.dump()?;
    Ok(Box::new(me))
}

impl Linux {
    /// Final counters of TCP sockets destroyed since the last call: cookie -> sock.
    /// Destroy messages carry no inode, the caller takes it from the last dump.
    fn drain_destroyed(&self) -> HashMap<u64, Sock> {
        let mut out = HashMap::new();
        let Some(fd) = &self.destroy else { return out };
        let mut buf = vec![0u8; 64 * 1024];
        loop {
            let n = unsafe { libc::recv(fd.as_raw_fd(), buf.as_mut_ptr().cast(), buf.len(), libc::MSG_DONTWAIT) };
            if n < 0 {
                // EAGAIN: queue drained. ENOBUFS: the queue overflowed, events were dropped
                // and those bytes fall back to "Other"; keep reading what is left.
                if io::Error::last_os_error().raw_os_error() == Some(libc::ENOBUFS) {
                    continue;
                }
                return out;
            }
            if n == 0 {
                return out;
            }
            for_each_nlmsg(&buf[..n as usize], |ty, payload| {
                if ty == SOCK_DIAG_BY_FAMILY {
                    parse_msg(payload, &mut out);
                }
                true
            });
        }
    }

    /// Dumps every TCP socket with its byte counters: cookie -> (rx, tx, inode, local addr).
    fn dump(&mut self) -> Result<HashMap<u64, Sock>> {
        let mut out = HashMap::new();
        for family in [libc::AF_INET as u8, libc::AF_INET6 as u8] {
            self.dump_family(family, &mut out)?;
        }
        Ok(out)
    }

    fn dump_family(&self, family: u8, out: &mut HashMap<u64, Sock>) -> Result<()> {
        let mut req = [0u8; 72];
        req[0..4].copy_from_slice(&72u32.to_ne_bytes());
        req[4..6].copy_from_slice(&SOCK_DIAG_BY_FAMILY.to_ne_bytes());
        req[6..8].copy_from_slice(&NLM_F_REQUEST_DUMP.to_ne_bytes());
        req[16] = family;
        req[17] = libc::IPPROTO_TCP as u8;
        req[18] = 1 << (INET_DIAG_INFO - 1);
        req[20..24].copy_from_slice(&u32::MAX.to_ne_bytes());
        let mut addr: libc::sockaddr_nl = unsafe { std::mem::zeroed() };
        addr.nl_family = libc::AF_NETLINK as u16;
        let sent = unsafe {
            libc::sendto(
                self.nl.as_raw_fd(),
                req.as_ptr().cast(),
                req.len(),
                0,
                (&addr as *const libc::sockaddr_nl).cast(),
                std::mem::size_of::<libc::sockaddr_nl>() as u32,
            )
        };
        if sent < 0 {
            bail!("netlink send: {}", io::Error::last_os_error());
        }
        let mut buf = vec![0u8; 32 * 1024];
        loop {
            let n = unsafe { libc::recv(self.nl.as_raw_fd(), buf.as_mut_ptr().cast(), buf.len(), 0) };
            if n < 0 {
                bail!("netlink recv: {}", io::Error::last_os_error());
            }
            let data = &buf[..n as usize];
            let mut done = false;
            let mut failed = false;
            for_each_nlmsg(data, |ty, payload| match ty {
                NLMSG_DONE => {
                    done = true;
                    false
                }
                NLMSG_ERROR => {
                    failed = true;
                    false
                }
                _ => {
                    parse_msg(payload, out);
                    true
                }
            });
            if failed {
                bail!("netlink dump error");
            }
            if done {
                return Ok(());
            }
        }
    }

    fn resolve_inodes(&mut self, inodes: &HashSet<u32>) {
        let Ok(dir) = fs::read_dir("/proc") else { return };
        let mut found = 0;
        for e in dir.flatten() {
            let Some(pid) = e.file_name().to_str().and_then(|s| s.parse::<u32>().ok()) else { continue };
            let Ok(fds) = fs::read_dir(e.path().join("fd")) else { continue };
            for fd in fds.flatten() {
                let Ok(link) = fs::read_link(fd.path()) else { continue };
                let Some(inode) = link
                    .to_str()
                    .and_then(|s| s.strip_prefix("socket:["))
                    .and_then(|s| s.strip_suffix(']'))
                    .and_then(|s| s.parse::<u32>().ok())
                else {
                    continue;
                };
                if inodes.contains(&inode) {
                    self.inode_pid.insert(inode, pid);
                    found += 1;
                    if found == inodes.len() {
                        return;
                    }
                }
            }
        }
    }

    fn app(&mut self, pid: u32) -> AppId {
        let tick = self.tick;
        if let Some((app, seen)) = self.apps.get_mut(&pid) {
            *seen = tick;
            return app.clone();
        }
        let app = app_for_pid(pid).unwrap_or_else(AppId::other);
        self.apps.insert(pid, (app.clone(), tick));
        app
    }
}

fn u32_at(b: &[u8], off: usize) -> u32 {
    u32::from_ne_bytes([b[off], b[off + 1], b[off + 2], b[off + 3]])
}

/// Calls `f(type, payload)` for every netlink message in `data` until it returns false.
fn for_each_nlmsg(data: &[u8], mut f: impl FnMut(u16, &[u8]) -> bool) {
    let mut off = 0;
    while off + 16 <= data.len() {
        let len = u32_at(data, off) as usize;
        let ty = u16::from_ne_bytes([data[off + 4], data[off + 5]]);
        if len < 16 || off + len > data.len() || !f(ty, &data[off + 16..off + len]) {
            return;
        }
        off += (len + 3) & !3;
    }
}

/// Netlink socket subscribed to TCP socket destruction; needs CAP_NET_ADMIN.
fn destroy_listener() -> Result<OwnedFd> {
    let fd = unsafe {
        libc::socket(libc::AF_NETLINK, libc::SOCK_DGRAM | libc::SOCK_CLOEXEC | libc::SOCK_NONBLOCK, NETLINK_SOCK_DIAG)
    };
    if fd < 0 {
        bail!("netlink socket: {}", io::Error::last_os_error());
    }
    let owned = unsafe { OwnedFd::from_raw_fd(fd) };
    let rcvbuf: libc::c_int = 1 << 20;
    unsafe {
        libc::setsockopt(
            fd,
            libc::SOL_SOCKET,
            libc::SO_RCVBUF,
            (&rcvbuf as *const libc::c_int).cast(),
            std::mem::size_of::<libc::c_int>() as u32,
        );
    }
    let mut addr: libc::sockaddr_nl = unsafe { std::mem::zeroed() };
    addr.nl_family = libc::AF_NETLINK as u16;
    addr.nl_groups = TCP_DESTROY_GROUPS;
    let r = unsafe {
        libc::bind(fd, (&addr as *const libc::sockaddr_nl).cast(), std::mem::size_of::<libc::sockaddr_nl>() as u32)
    };
    if r < 0 {
        bail!("bind: {}", io::Error::last_os_error());
    }
    Ok(owned)
}

fn u64_at(b: &[u8], off: usize) -> u64 {
    let mut a = [0u8; 8];
    a.copy_from_slice(&b[off..off + 8]);
    u64::from_ne_bytes(a)
}

fn parse_msg(m: &[u8], out: &mut HashMap<u64, Sock>) {
    if m.len() < MSG_LEN {
        return;
    }
    let local = match m[0] as i32 {
        libc::AF_INET => IpAddr::V4(Ipv4Addr::new(m[8], m[9], m[10], m[11])),
        libc::AF_INET6 => {
            let mut a = [0u8; 16];
            a.copy_from_slice(&m[8..24]);
            let v6 = Ipv6Addr::from(a);
            v6.to_ipv4_mapped().map(IpAddr::V4).unwrap_or(IpAddr::V6(v6))
        }
        _ => return,
    };
    if local.is_loopback() || local.is_unspecified() {
        return;
    }
    let cookie = u32_at(m, 44) as u64 | (u32_at(m, 48) as u64) << 32;
    let inode = u32_at(m, 68);
    let mut off = MSG_LEN;
    while off + 4 <= m.len() {
        let len = u16::from_ne_bytes([m[off], m[off + 1]]) as usize;
        let ty = u16::from_ne_bytes([m[off + 2], m[off + 3]]);
        if len < 4 || off + len > m.len() {
            break;
        }
        if ty == INET_DIAG_INFO && len >= 4 + 136 {
            let info = &m[off + 4..off + len];
            out.insert(cookie, Sock { tx: u64_at(info, 120), rx: u64_at(info, 128), inode, local });
            return;
        }
        off += (len + 3) & !3;
    }
}

impl FlowSource for Linux {
    fn poll(&mut self, ifaces: &[Iface]) -> Result<Vec<FlowDelta>> {
        self.tick += 1;
        let mut now = self.dump()?;
        // Drained after the dump: a socket destroyed in between shows up in both, and its
        // final counters win.
        let mut closed = self.drain_destroyed();
        let first = !self.started;
        self.started = true;

        closed.retain(|c, s| {
            now.remove(c);
            // Only sockets seen before can be tied to a process; the rest stays "Other".
            match self.socks.get(c) {
                Some(p) => {
                    s.inode = p.inode;
                    true
                }
                None => false,
            }
        });
        // A socket whose owner already closed it reports inode 0; keep the last known one.
        for (c, s) in now.iter_mut() {
            if s.inode == 0 {
                if let Some(p) = self.socks.get(c) {
                    s.inode = p.inode;
                }
            }
        }

        // local address -> (ifindex, counted)
        let mut by_addr: HashMap<IpAddr, (u32, bool)> = HashMap::new();
        for i in ifaces {
            for a in &i.addrs {
                by_addr.insert(*a, (i.index, i.network.is_some()));
            }
        }
        let default = ifaces.iter().find(|i| i.is_default).map(|i| i.index);

        let unknown: HashSet<u32> = now
            .values()
            .filter(|s| s.inode != 0 && !self.inode_pid.contains_key(&s.inode))
            .map(|s| s.inode)
            .collect();
        if !unknown.is_empty() && !first {
            self.resolve_inodes(&unknown);
            // Remember misses so a socket we cannot place does not trigger a /proc scan every poll.
            for i in unknown {
                self.inode_pid.entry(i).or_insert(u32::MAX);
            }
        }

        let mut acc: HashMap<(u32, Option<u32>), (u64, u64)> = HashMap::new();
        if !first {
            for (cookie, s) in now.iter().chain(closed.iter()) {
                let (prx, ptx) = self.socks.get(cookie).map(|p| (p.rx, p.tx)).unwrap_or((0, 0));
                let (rx, tx) = (s.rx.saturating_sub(prx), s.tx.saturating_sub(ptx));
                if rx == 0 && tx == 0 {
                    continue;
                }
                let iface = match by_addr.get(&s.local) {
                    Some((_, false)) => continue,
                    Some((idx, true)) => Some(*idx),
                    None => None,
                };
                let pid = self.inode_pid.get(&s.inode).copied().unwrap_or(u32::MAX);
                let e = acc.entry((pid, iface)).or_default();
                e.0 += rx;
                e.1 += tx;
            }
        }
        let live: HashSet<u32> = now.values().map(|s| s.inode).collect();
        self.inode_pid.retain(|i, _| live.contains(i));
        self.socks = now;

        let mut attributed: HashMap<u32, (u64, u64)> = HashMap::new();
        let mut out = Vec::new();
        for ((pid, iface), (rx, tx)) in acc {
            let app = if pid == u32::MAX { AppId::other() } else { self.app(pid) };
            if let Some(idx) = iface.or(default) {
                let e = attributed.entry(idx).or_default();
                e.0 += rx;
                e.1 += tx;
            }
            out.push(FlowDelta { app, iface, rx, tx });
        }

        // Interface counters minus what was attributed = UDP, QUIC and everything else.
        // Traffic forwarded for hotspot clients also passes the upstream interface, so it is
        // reported once as "Hotspot devices" and taken off the default interface's remainder.
        let mut prev = HashMap::new();
        let mut hosted = (0u64, 0u64);
        let mut rest = Vec::new();
        for i in ifaces.iter().filter(|i| i.network.is_some()) {
            let Some(cur) = iface_counters(&i.name) else { continue };
            let shared = i.network.as_ref().is_some_and(|n| n.id.starts_with("share:"));
            if let (false, Some(p)) = (first, self.iface_prev.get(&i.name)) {
                let (arx, atx) = attributed.get(&i.index).copied().unwrap_or_default();
                let rx = cur.0.saturating_sub(p.0).saturating_sub(arx);
                let tx = cur.1.saturating_sub(p.1).saturating_sub(atx);
                if shared {
                    // What the AP sends is what its clients download.
                    hosted.0 += tx;
                    hosted.1 += rx;
                    if rx > 0 || tx > 0 {
                        out.push(FlowDelta { app: AppId::hotspot_clients(), iface: Some(i.index), rx: tx, tx: rx });
                    }
                } else {
                    rest.push((i.index, rx, tx));
                }
            }
            prev.insert(i.name.clone(), cur);
        }
        for (idx, mut rx, mut tx) in rest {
            if Some(idx) == default {
                rx = rx.saturating_sub(hosted.0);
                tx = tx.saturating_sub(hosted.1);
            }
            if rx > 0 || tx > 0 {
                out.push(FlowDelta { app: AppId::other(), iface: Some(idx), rx, tx });
            }
        }
        self.iface_prev = prev;

        let tick = self.tick;
        self.apps.retain(|_, (_, seen)| tick - *seen < PID_IDLE_SECS / 2);
        Ok(out)
    }
}

fn iface_counters(name: &str) -> Option<(u64, u64)> {
    let read = |f: &str| -> Option<u64> {
        fs::read_to_string(format!("/sys/class/net/{name}/statistics/{f}")).ok()?.trim().parse().ok()
    };
    Some((read("rx_bytes")?, read("tx_bytes")?))
}

pub fn app_for_pid(pid: u32) -> Option<AppId> {
    let path = fs::read_link(format!("/proc/{pid}/exe"))
        .ok()
        .map(|p| p.to_string_lossy().trim_end_matches(" (deleted)").to_string());
    let comm = fs::read_to_string(format!("/proc/{pid}/comm")).ok().map(|s| s.trim().to_string());
    if path.is_none() && comm.is_none() {
        return None;
    }
    crate::unix::app_from_path(pid, path, comm)
}

// ---------------------------------------------------------------- context

struct Routes {
    default: Option<String>,
    gateways: HashMap<String, IpAddr>,
}

fn routes() -> Routes {
    let mut r = Routes { default: None, gateways: HashMap::new() };
    let mut best = u32::MAX;
    if let Ok(t) = fs::read_to_string("/proc/net/route") {
        for line in t.lines().skip(1) {
            let f: Vec<&str> = line.split_whitespace().collect();
            if f.len() < 7 {
                continue;
            }
            let gw = u32::from_str_radix(f[2], 16).unwrap_or(0);
            if gw != 0 {
                r.gateways
                    .entry(f[0].to_string())
                    .or_insert(IpAddr::V4(Ipv4Addr::from(gw.to_ne_bytes())));
            }
            let metric = f[6].parse().unwrap_or(u32::MAX - 1);
            if f[1] == "00000000" && metric < best {
                best = metric;
                r.default = Some(f[0].to_string());
            }
        }
    }
    if let Ok(t) = fs::read_to_string("/proc/net/ipv6_route") {
        for line in t.lines() {
            let f: Vec<&str> = line.split_whitespace().collect();
            if f.len() < 10 || f[1] != "00" || f[0].chars().any(|c| c != '0') {
                continue;
            }
            let dev = f[9];
            if dev == "lo" {
                continue;
            }
            if let Ok(v) = u128::from_str_radix(f[4], 16) {
                if v != 0 {
                    r.gateways.entry(dev.to_string()).or_insert(IpAddr::V6(Ipv6Addr::from(v)));
                }
            }
            if r.default.is_none() {
                r.default = Some(dev.to_string());
            }
        }
    }
    r
}

fn arp_mac(ip: IpAddr) -> Option<String> {
    let t = fs::read_to_string("/proc/net/arp").ok()?;
    let ip = ip.to_string();
    t.lines()
        .skip(1)
        .map(|l| l.split_whitespace().collect::<Vec<_>>())
        .find(|f| f.len() >= 4 && f[0] == ip)
        .and_then(|f| crate::normalize_mac(f[3]))
}

fn ssid(dev: &str) -> Option<String> {
    if let Some(out) = run("iw", &["dev", dev, "link"]) {
        if let Some(s) = out.lines().find_map(|l| l.trim().strip_prefix("SSID: ")) {
            return Some(unescape_ssid(s));
        }
    }
    if let Some(s) = run("iwgetid", &[dev, "-r"]).map(|s| s.trim().to_string()).filter(|s| !s.is_empty()) {
        return Some(s);
    }
    run("nmcli", &["-t", "-g", "GENERAL.CONNECTION", "device", "show", dev])
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
}

#[derive(Debug, PartialEq, Eq)]
enum Metered {
    No,
    Yes,
    Guessed,
}

/// `nmcli -g GENERAL.METERED`: "yes", "no", "yes (guessed)", "no (guessed)", "unknown".
fn parse_metered(s: &str) -> Metered {
    match s.trim() {
        "yes (guessed)" => Metered::Guessed,
        "yes" => Metered::Yes,
        _ => Metered::No,
    }
}

fn nm_metered(dev: &str) -> Metered {
    run("nmcli", &["-t", "-g", "GENERAL.METERED", "device", "show", dev]).map(|s| parse_metered(&s)).unwrap_or(Metered::No)
}

/// True when the Wi-Fi interface runs as an access point (hostapd / NetworkManager hotspot).
fn is_ap(dev: &str) -> bool {
    run("iw", &["dev", dev, "info"]).is_some_and(|s| s.lines().any(|l| l.trim() == "type AP"))
}

fn dns_suffix() -> Option<String> {
    let t = fs::read_to_string("/etc/resolv.conf").ok()?;
    t.lines()
        .find_map(|l| l.strip_prefix("search ").or_else(|| l.strip_prefix("domain ")))
        .and_then(|s| s.split_whitespace().next())
        .map(str::to_string)
}

fn kind_of(name: &str) -> Option<NetKind> {
    let sys = Path::new("/sys/class/net").join(name);
    if sys.join("wireless").exists() || sys.join("phy80211").exists() {
        return Some(NetKind::Wifi);
    }
    let driver = fs::read_link(sys.join("device/driver"))
        .ok()
        .and_then(|p| p.file_name().map(|f| f.to_string_lossy().into_owned()))
        .unwrap_or_default();
    if matches!(driver.as_str(), "rndis_host" | "cdc_ether" | "cdc_ncm" | "ipheth" | "qmi_wwan" | "cdc_mbim" | "option")
        || name.starts_with("wwan")
        || name.starts_with("usb")
        || name.starts_with("bnep")
    {
        return Some(NetKind::Cellular);
    }
    let vpn_prefixes = ["tun", "tap", "wg", "ppp", "tailscale", "zt", "nordlynx", "proton", "ipsec", "vpn"];
    if sys.join("tun_flags").exists() || vpn_prefixes.iter().any(|p| name.starts_with(p)) {
        return Some(NetKind::Vpn);
    }
    if sys.join("device").exists() {
        return Some(NetKind::Ethernet);
    }
    None
}

pub fn interfaces() -> Vec<Iface> {
    let r = routes();
    let mut out = Vec::new();
    for (name, (index, addrs)) in if_addrs() {
        let gateway = r.gateways.get(&name).copied();
        let kind = kind_of(&name);
        let network = match kind {
            Some(NetKind::Wifi) if gateway.is_none() && is_ap(&name) => Some(NetworkInfo::shared(&name)),
            Some(NetKind::Vpn) => Some(NetworkInfo::simple(NetKind::Vpn, &name)),
            _ if gateway.is_none() => None,
            Some(NetKind::Wifi) => {
                let ssid = ssid(&name);
                let mac = gateway.and_then(arp_mac);
                let ip = gateway.map(|g| g.to_string());
                let metered = nm_metered(&name);
                Some(NetworkInfo::wifi_from(&WifiHints {
                    ssid: ssid.as_deref(),
                    gateway_mac: mac.as_deref(),
                    gateway_ip: ip.as_deref(),
                    metered: metered == Metered::Yes,
                    // NetworkManager guesses "metered" from the Android DHCP vendor class.
                    vendor_phone: metered == Metered::Guessed,
                }))
            }
            Some(NetKind::Ethernet) | None => {
                // A virtual interface with a gateway is a bridge/bond carrying the real LAN.
                let mac = gateway.and_then(arp_mac);
                let suffix = (r.default.as_deref() == Some(name.as_str())).then(dns_suffix).flatten();
                Some(NetworkInfo::ethernet(mac.as_deref(), suffix.as_deref(), &name))
            }
            Some(k) => Some(NetworkInfo::simple(k, &name)),
        };
        out.push(Iface { index, is_default: r.default.as_deref() == Some(name.as_str()), name, network, addrs });
    }
    out
}

#[cfg(test)]
mod tests {
    use super::{for_each_nlmsg, parse_metered, parse_msg, Metered, INET_DIAG_INFO, SOCK_DIAG_BY_FAMILY};
    use std::collections::HashMap;

    #[test]
    fn destroy_message() {
        let mut msg = vec![0u8; 72];
        msg[0] = libc::AF_INET as u8;
        msg[8..12].copy_from_slice(&[192, 168, 1, 5]);
        msg[44..48].copy_from_slice(&7u32.to_ne_bytes());
        msg[48..52].copy_from_slice(&1u32.to_ne_bytes());
        let mut info = vec![0u8; 232];
        info[120..128].copy_from_slice(&1000u64.to_ne_bytes());
        info[128..136].copy_from_slice(&5000u64.to_ne_bytes());
        msg.extend_from_slice(&((4 + info.len()) as u16).to_ne_bytes());
        msg.extend_from_slice(&INET_DIAG_INFO.to_ne_bytes());
        msg.extend_from_slice(&info);
        let mut nl = Vec::new();
        nl.extend_from_slice(&((16 + msg.len()) as u32).to_ne_bytes());
        nl.extend_from_slice(&SOCK_DIAG_BY_FAMILY.to_ne_bytes());
        nl.extend_from_slice(&[0u8; 10]);
        nl.extend_from_slice(&msg);

        let mut out = HashMap::new();
        for_each_nlmsg(&nl, |ty, p| {
            assert_eq!(ty, SOCK_DIAG_BY_FAMILY);
            parse_msg(p, &mut out);
            true
        });
        let s = &out[&(7 | 1 << 32)];
        assert_eq!((s.rx, s.tx, s.inode), (5000, 1000, 0));
    }

    #[test]
    fn nmcli_metered() {
        assert_eq!(parse_metered("yes (guessed)\n"), Metered::Guessed);
        assert_eq!(parse_metered("yes"), Metered::Yes);
        assert_eq!(parse_metered("no (guessed)"), Metered::No);
        assert_eq!(parse_metered("unknown"), Metered::No);
    }
}
