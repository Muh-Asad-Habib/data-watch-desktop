//! Daily per-interface history from vnStat, the usual traffic history service on
//! Linux. Linux keeps no per-app history, so these rows carry no app breakdown.

use std::process::Command;

use anyhow::{Context, Result};
use chrono::{Local, NaiveDate, TimeZone};
use dw_core::{AppId, NetKind, NetworkInfo};
use serde_json::Value;

use crate::HistRow;

pub fn os_history(start: i64, end: i64) -> Result<Vec<HistRow>> {
    let out = match Command::new("vnstat").args(["--json", "d"]).output() {
        Ok(o) if o.status.success() => o.stdout,
        // vnStat not installed: nothing to import.
        _ => return Ok(Vec::new()),
    };
    parse(&out, start, end)
}

fn parse(json: &[u8], start: i64, end: i64) -> Result<Vec<HistRow>> {
    let v: Value = serde_json::from_slice(json).context("vnstat json")?;
    // jsonversion 1 reports KiB, version 2 bytes.
    let unit = if v["jsonversion"].as_str() == Some("1") { 1024 } else { 1 };
    let app = AppId { key: "os-history".into(), name: "All apps (vnStat)".into() };
    let mut rows = Vec::new();
    for iface in v["interfaces"].as_array().into_iter().flatten() {
        let name = iface["name"].as_str().unwrap_or_default();
        let Some(net) = network_of(name) else { continue };
        let days = iface["traffic"]["day"].as_array().or(iface["traffic"]["days"].as_array());
        for d in days.into_iter().flatten() {
            let date = &d["date"];
            let (Some(y), Some(m), Some(dd)) = (date["year"].as_i64(), date["month"].as_u64(), date["day"].as_u64()) else {
                continue;
            };
            let Some(ts) = NaiveDate::from_ymd_opt(y as i32, m as u32, dd as u32)
                .and_then(|d| d.and_hms_opt(0, 0, 0))
                .and_then(|t| Local.from_local_datetime(&t).earliest())
                .map(|t| t.timestamp())
            else {
                continue;
            };
            // Only whole days before `end`, so live data is never counted twice.
            if ts < start || ts + 86_400 > end {
                continue;
            }
            let rx = d["rx"].as_u64().unwrap_or(0) * unit;
            let tx = d["tx"].as_u64().unwrap_or(0) * unit;
            if rx + tx > 0 {
                rows.push(HistRow { hour: ts, app: app.clone(), network: net.clone(), rx, tx });
            }
        }
    }
    Ok(rows)
}

fn network_of(iface: &str) -> Option<NetworkInfo> {
    let kind = if iface == "lo" || iface.starts_with("docker") || iface.starts_with("veth") || iface.starts_with("virbr") {
        return None;
    } else if iface.starts_with("wl") {
        NetKind::Wifi
    } else if iface.starts_with("en") || iface.starts_with("eth") {
        NetKind::Ethernet
    } else if iface.starts_with("ww") || iface.starts_with("usb") || iface.starts_with("rmnet") {
        NetKind::Cellular
    } else if iface.starts_with("tun") || iface.starts_with("wg") || iface.starts_with("tailscale") {
        NetKind::Vpn
    } else {
        NetKind::Other
    };
    Some(NetworkInfo { id: format!("if:{iface}"), kind, name: format!("{iface} (vnStat)") })
}

#[cfg(test)]
mod tests {
    #[test]
    fn parses_v2() {
        let j = br#"{"jsonversion":"2","interfaces":[
            {"name":"wlan0","traffic":{"day":[{"date":{"year":2024,"month":1,"day":2},"rx":100,"tx":50}]}},
            {"name":"lo","traffic":{"day":[{"date":{"year":2024,"month":1,"day":2},"rx":9,"tx":9}]}}]}"#;
        let rows = super::parse(j, 0, i64::MAX).unwrap();
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].network.kind, dw_core::NetKind::Wifi);
        assert_eq!(rows[0].rx, 100);
    }
}
