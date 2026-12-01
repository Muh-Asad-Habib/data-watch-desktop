//! Usage history kept by Windows itself (Settings > Network & internet > Data usage),
//! read through `ConnectionProfile.GetAttributedNetworkUsageAsync`.

use std::collections::HashMap;

use anyhow::Result;
use chrono::{Local, TimeZone};
use dw_core::{AppId, NetKind, NetworkInfo};
use windows::core::HSTRING;
use windows::Foundation::DateTime;
use windows::Networking::Connectivity::{
    ConnectionProfile, NetworkInformation, NetworkUsageStates, TriStates,
};
use windows::Win32::Storage::FileSystem::QueryDosDeviceW;

use crate::HistRow;

/// 100 ns ticks between 1601-01-01 and 1970-01-01.
const EPOCH_DIFF: i64 = 116_444_736_000_000_000;

fn dt(unix: i64) -> DateTime {
    DateTime { UniversalTime: unix * 10_000_000 + EPOCH_DIFF }
}

pub fn os_history(start: i64, end: i64) -> Result<Vec<HistRow>> {
    let devices = dos_devices();
    let profiles = NetworkInformation::GetConnectionProfiles()?;
    let states = NetworkUsageStates { Roaming: TriStates::DoNotCare, Shared: TriStates::DoNotCare };
    let days = local_days(start, end);
    let tether = super::net::tether_adapters();
    let profiles: Vec<(ConnectionProfile, NetworkInfo)> =
        profiles.into_iter().filter_map(|p| network_of(&p, &tether).map(|n| (p, n))).collect();

    // Every query blocks ~0.3-0.5 s whatever the range (Windows serialises them, so threads do
    // not help). Narrow down whole range -> weeks -> days so idle spans cost a single query.
    let query = |p: &ConnectionProfile, a: i64, b: i64| -> Vec<(String, String, u64, u64)> {
        let Ok(list) = p.GetAttributedNetworkUsageAsync(dt(a), dt(b), states).and_then(|op| op.join()) else {
            return Vec::new();
        };
        list.into_iter()
            .filter_map(|u| {
                let (rx, tx) = (u.BytesReceived().unwrap_or(0), u.BytesSent().unwrap_or(0));
                (rx + tx > 0).then(|| {
                    let id = u.AttributionId().map(|s| s.to_string()).unwrap_or_default();
                    let name = u.AttributionName().map(|s| s.to_string()).unwrap_or_default();
                    (id, name, rx, tx)
                })
            })
            .collect()
    };

    let mut names: HashMap<String, String> = HashMap::new();
    let mut out = Vec::new();
    for (p, net) in &profiles {
        if query(p, start, end).is_empty() {
            continue;
        }
        for week in days.chunks(7) {
            let (wa, wb) = (week[0].0, week[week.len() - 1].1);
            if week.len() > 1 && query(p, wa, wb).is_empty() {
                continue;
            }
            for &(a, b) in week {
                for (id, fallback, rx, tx) in query(p, a, b) {
                    let app = app_of(&id, &fallback, &devices, &mut names);
                    out.push(HistRow { hour: a, app, network: net.clone(), rx, tx });
                }
            }
        }
    }
    Ok(out)
}

/// Local-midnight aligned `[a, b)` ranges covering `[start, end)`.
fn local_days(start: i64, end: i64) -> Vec<(i64, i64)> {
    let mut out = Vec::new();
    let Some(first) = Local.timestamp_opt(start, 0).single() else { return out };
    let mut day = first.date_naive();
    loop {
        let Some(a) = day.and_hms_opt(0, 0, 0).and_then(|t| Local.from_local_datetime(&t).earliest()) else { break };
        let Some(next) = day.succ_opt() else { break };
        let Some(b) = next.and_hms_opt(0, 0, 0).and_then(|t| Local.from_local_datetime(&t).earliest()) else { break };
        let (a, b) = (a.timestamp().max(start), b.timestamp().min(end));
        if a >= end {
            break;
        }
        if b > a {
            out.push((a, b));
        }
        day = next;
    }
    out
}

fn network_of(p: &ConnectionProfile, tether: &HashMap<String, String>) -> Option<NetworkInfo> {
    use windows::Networking::Connectivity::NetworkCostType;
    let name = p.ProfileName().ok()?.to_string();
    if name.trim().is_empty() {
        return None;
    }
    let cost = p.GetConnectionCost().and_then(|c| c.NetworkCostType()).unwrap_or(NetworkCostType::Unknown);
    let metered = cost == NetworkCostType::Fixed || cost == NetworkCostType::Variable;
    if p.IsWlanConnectionProfile().unwrap_or(false) {
        // No gateway MAC here, so "metered" cannot tell a campus Wi-Fi from a phone: name only.
        return Some(NetworkInfo::wifi_from(&dw_core::WifiHints { ssid: Some(&name), ..Default::default() }));
    }
    if p.IsWwanConnectionProfile().unwrap_or(false) {
        return Some(NetworkInfo::simple(NetKind::Cellular, &name));
    }
    let adapter = p.NetworkAdapter().ok();
    let guid = adapter.as_ref().and_then(|a| a.NetworkAdapterId().ok()).map(|g| super::net::guid_string(&g));
    if let Some(friendly) = guid.and_then(|g| tether.get(&g)) {
        // Same id as the live collector so both sources merge.
        return Some(NetworkInfo::simple(NetKind::Cellular, friendly));
    }
    let iana = adapter.and_then(|a| a.IanaInterfaceType().ok()).unwrap_or(0);
    Some(match iana {
        6 if metered => NetworkInfo::simple(NetKind::Cellular, &name),
        6 => NetworkInfo { id: format!("lan:{name}"), kind: NetKind::Ethernet, name: format!("LAN {name}") },
        53 | 131 => NetworkInfo::simple(NetKind::Vpn, &name),
        _ => NetworkInfo::simple(NetKind::Other, &name),
    })
}

/// `\Device\HarddiskVolume3\...` -> `c:\...`, lowercase like the live collector keys.
fn app_of(id: &str, fallback: &str, devices: &[(String, String)], names: &mut HashMap<String, String>) -> AppId {
    let lower = id.to_lowercase();
    let path = devices
        .iter()
        .find_map(|(dev, drive)| lower.strip_prefix(dev.as_str()).filter(|r| r.starts_with('\\')).map(|r| format!("{drive}{r}")));
    match path {
        Some(key) => {
            let name = names
                .entry(key.clone())
                .or_insert_with(|| {
                    super::process::file_description(&key)
                        .or_else(|| (!fallback.is_empty()).then(|| fallback.to_string()))
                        .unwrap_or_else(|| crate::name_from_path(&key))
                })
                .clone();
            AppId { key, name }
        }
        None if lower.is_empty() => AppId::system(),
        // Store apps are attributed by package family name.
        None => AppId { key: lower, name: if fallback.is_empty() { id.to_string() } else { fallback.to_string() } },
    }
}

fn dos_devices() -> Vec<(String, String)> {
    let mut out = Vec::new();
    let mut buf = [0u16; 512];
    for c in b'A'..=b'Z' {
        let drive = format!("{}:", c as char);
        let n = unsafe { QueryDosDeviceW(&HSTRING::from(&drive), Some(&mut buf)) } as usize;
        if n == 0 {
            continue;
        }
        let target = String::from_utf16_lossy(&buf[..n]);
        let target = target.split('\0').next().unwrap_or("").to_lowercase();
        if !target.is_empty() {
            out.push((target, drive.to_lowercase()));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    #[test]
    fn days_split() {
        let d = super::local_days(1_700_000_000, 1_700_000_000 + 3 * 86_400);
        assert!(d.len() >= 3 && d.len() <= 4);
        assert_eq!(d[0].0, 1_700_000_000);
        assert!(d.windows(2).all(|w| w[0].1 == w[1].0));
    }

    #[test]
    #[ignore = "reads the real Windows usage history; slow"]
    fn reads_without_admin() {
        let now = dw_core::now();
        let t = std::time::Instant::now();
        let rows = super::os_history(now - 60 * 86_400, now).unwrap();
        let total: u64 = rows.iter().map(|r| r.rx + r.tx).sum();
        eprintln!("os history rows: {} total {} MB in {:?}", rows.len(), total >> 20, t.elapsed());
    }
}
