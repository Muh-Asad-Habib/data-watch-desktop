//! Fake data for UI testing: `DW_DEMO=<scenario>` (or `--demo <scenario>`)
//! replaces every daemon call. Scenarios: `normal`, `empty`, `huge`,
//! `hotspot`, `offline`, `nocollect`.

use std::sync::OnceLock;

use dw_core::{AppId, AppUsage, Bytes, KindUsage, NetKind, NetworkInfo, NetworkUsage, Range, SeriesPoint, Summary};
use dw_ipc::Status;

static SCENARIO: OnceLock<Option<String>> = OnceLock::new();

pub fn init(arg: Option<String>) {
    let s = arg.or_else(|| std::env::var("DW_DEMO").ok()).filter(|s| !s.is_empty());
    let _ = SCENARIO.set(s.map(|s| if s == "1" { "normal".into() } else { s }));
}

pub fn scenario() -> Option<&'static str> {
    SCENARIO.get().and_then(|s| s.as_deref())
}

const KB: u64 = 1024;
const MB: u64 = KB * 1024;
const GB: u64 = MB * 1024;
const TB: u64 = GB * 1024;

fn net(id: &str, kind: NetKind, name: &str) -> NetworkInfo {
    NetworkInfo { id: id.into(), kind, name: name.into() }
}

fn networks(s: &str) -> Vec<NetworkInfo> {
    let mut v = vec![
        net("wifi:Galaxy S25 Asad", NetKind::Hotspot, "Galaxy S25 Asad"),
        net("wifi:IndiHome-5G", NetKind::Wifi, "IndiHome-5G"),
        net("lan:00:1a:2b:3c:4d:5e", NetKind::Ethernet, "LAN kampus.ac.id"),
        net("cell:Remote NDIS", NetKind::Cellular, "Remote NDIS based Internet Sharing Device"),
        net("share:Local Area Connection* 10", NetKind::Hotspot, "Hotspot"),
        net("vpn:WireGuard", NetKind::Vpn, "WireGuard"),
        net("other:Bluetooth PAN", NetKind::Other, "Bluetooth PAN"),
    ];
    if s == "huge" {
        for i in 0..40 {
            let kind = NetKind::ALL[i % NetKind::ALL.len()];
            let name = format!("Jaringan Wi-Fi Kantor Cabang Lantai {i} Dengan Nama Sangat Panjang Sekali_5GHz");
            v.push(net(&format!("wifi:{name}"), kind, &name));
        }
        v.push(net("wifi:مقهى الإنترنت", NetKind::Wifi, "مقهى الإنترنت"));
        v.push(net("wifi:咖啡店免费无线网络", NetKind::Wifi, "咖啡店免费无线网络"));
    }
    v
}

fn apps(s: &str) -> Vec<AppId> {
    let a = |k: &str, n: &str| AppId { key: k.into(), name: n.into() };
    let mut v = vec![
        a(r"c:\program files\google\chrome\application\chrome.exe", "Google Chrome"),
        a(r"c:\program files (x86)\microsoft\edge\application\msedge.exe", "Microsoft Edge"),
        a(r"c:\windows\system32\svchost.exe", "Host Process for Windows Services"),
        a("microsoft.windowsstore_8wekyb3d8bbwe", "microsoft.windowsstore_8wekyb3d8bbwe"),
        a(r"c:\windows\explorer.exe", "Windows Explorer"),
        a(AppId::HOTSPOT, "Hotspot devices"),
        a(r"c:\games\steam\steam.exe", "Steam"),
        a(r"c:\users\me\appdata\local\discord\app-1.0\discord.exe", "Discord"),
        a(r"d:\tools\zoom meeting client.exe", "Zoom Meeting Client"),
        a(AppId::SYSTEM, "System"),
        a(AppId::OTHER, "Other (UDP & system)"),
        a("pid:4242", "pid 4242"),
    ];
    if s == "huge" {
        for i in 0..150 {
            v.push(a(&format!(r"c:\apps\tool{i}.exe"), &format!("Aplikasi Pengolah Data Statistik Versi {i} Profesional Enterprise Edition")));
        }
        v.push(a(r"c:\apps\wechat.exe", "微信"));
        v.push(a(r"c:\apps\telegram.exe", "تيليجرام"));
        v.push(a(r"c:\apps\123.exe", "123"));
    }
    v
}

fn scale(s: &str) -> u64 {
    if s == "huge" { 3 * TB } else { 2 * GB }
}

/// Deterministic pseudo-random sequence so snapshots are reproducible.
fn rnd(seed: u64) -> u64 {
    let mut x = seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ 0xD1B5_4A32_D192_ED03;
    x ^= x >> 29;
    x = x.wrapping_mul(0xBF58_476D_1CE4_E5B9);
    x ^ (x >> 32)
}

fn split(total: u64, seed: u64) -> Bytes {
    let tx = total / (4 + rnd(seed) % 6);
    Bytes { rx: total - tx, tx }
}

pub fn summary(range: Range, step: i64) -> Summary {
    let s = scenario().unwrap_or("normal");
    if s == "empty" {
        let series = (range.start..range.end).step_by(step.max(1) as usize).map(|t| SeriesPoint { start: t, bytes: Bytes::default() }).collect();
        return Summary { series, ..Default::default() };
    }
    let unit = scale(s) / 24;
    let series: Vec<SeriesPoint> = (range.start..range.end)
        .step_by(step.max(1) as usize)
        .enumerate()
        .map(|(i, t)| {
            let zero = rnd(i as u64 + 7) % 7 == 0;
            let v = if zero { 0 } else { unit * (1 + rnd(i as u64) % 12) / 3 };
            SeriesPoint { start: t, bytes: split(v, i as u64) }
        })
        .collect();
    let total = series.iter().fold(Bytes::default(), |a, p| Bytes { rx: a.rx + p.bytes.rx, tx: a.tx + p.bytes.tx });
    let weights = [40u64, 20, 15, 12, 8, 5];
    let by_kind = NetKind::ALL
        .iter()
        .zip(weights)
        .map(|(k, w)| KindUsage { kind: *k, bytes: Bytes { rx: total.rx * w / 100, tx: total.tx * w / 100 } })
        .collect();
    let top_apps = app_usage(None).into_iter().take(5).collect();
    Summary { total, by_kind, top_apps, series }
}

pub fn app_usage(_net: Option<&str>) -> Vec<AppUsage> {
    let s = scenario().unwrap_or("normal");
    if s == "empty" {
        return vec![];
    }
    let base = scale(s);
    apps(s)
        .into_iter()
        .enumerate()
        .map(|(i, app)| {
            let total = base / (i as u64 + 1) + KB * (i as u64 % 3);
            let bytes = split(total, i as u64);
            let background = Bytes { rx: bytes.rx / 3, tx: bytes.tx / 3 };
            AppUsage { app, bytes, background, by_kind: vec![] }
        })
        .collect()
}

pub fn net_usage() -> Vec<NetworkUsage> {
    let s = scenario().unwrap_or("normal");
    if s == "empty" {
        return vec![];
    }
    let base = scale(s);
    let now = dw_core::now();
    networks(s)
        .into_iter()
        .enumerate()
        .map(|(i, network)| NetworkUsage { network, bytes: split(base / (i as u64 + 1), i as u64 + 3), last_seen: now - i as i64 * 3600 })
        .collect()
}

pub fn status() -> Result<Status, String> {
    let s = scenario().unwrap_or("normal");
    if s == "offline" {
        return Err("connection refused".into());
    }
    let nets = networks(s);
    let current = match s {
        "hotspot" => vec![nets[0].clone(), nets[4].clone()],
        "empty" => vec![],
        _ => vec![nets[1].clone()],
    };
    Ok(Status {
        version: env!("CARGO_PKG_VERSION").into(),
        os: "windows".into(),
        collecting: s != "nocollect",
        error: (s == "nocollect").then(|| "ETW session could not be started (access denied). Run the service as SYSTEM.".into()),
        current,
        rate: if s == "huge" { Bytes { rx: 987 * MB, tx: 123 * MB } } else { Bytes { rx: 1500 * KB, tx: 220 * KB } },
        started: dw_core::now() - 86_400 * 3,
    })
}
