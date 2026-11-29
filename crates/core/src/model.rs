use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum NetKind {
    Wifi,
    Ethernet,
    /// Phone tethering (USB/Bluetooth) or a built-in mobile broadband modem.
    Cellular,
    Vpn,
    Other,
}

impl NetKind {
    pub const ALL: [NetKind; 5] = [
        NetKind::Wifi,
        NetKind::Ethernet,
        NetKind::Cellular,
        NetKind::Vpn,
        NetKind::Other,
    ];

    pub fn as_str(self) -> &'static str {
        match self {
            NetKind::Wifi => "wifi",
            NetKind::Ethernet => "ethernet",
            NetKind::Cellular => "cellular",
            NetKind::Vpn => "vpn",
            NetKind::Other => "other",
        }
    }

    pub fn parse(s: &str) -> NetKind {
        match s {
            "wifi" => NetKind::Wifi,
            "ethernet" => NetKind::Ethernet,
            "cellular" => NetKind::Cellular,
            "vpn" => NetKind::Vpn,
            _ => NetKind::Other,
        }
    }
}

/// A network the laptop was connected to. `id` is stable across reconnects
/// (e.g. `wifi:HomeSSID`, `lan:aa:bb:cc:dd:ee:ff`).
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct NetworkInfo {
    pub id: String,
    pub kind: NetKind,
    pub name: String,
}

impl NetworkInfo {
    pub const UNKNOWN_WIFI_ID: &'static str = "wifi:?";

    pub fn wifi(ssid: Option<&str>) -> Self {
        match ssid.map(str::trim).filter(|s| !s.is_empty()) {
            Some(s) => NetworkInfo {
                id: format!("wifi:{s}"),
                kind: NetKind::Wifi,
                name: s.to_string(),
            },
            None => NetworkInfo {
                id: Self::UNKNOWN_WIFI_ID.into(),
                kind: NetKind::Wifi,
                name: "Unknown Wi-Fi".into(),
            },
        }
    }

    /// A wired network, identified by its gateway MAC when known so that
    /// different LANs (home, office, campus) are kept apart.
    pub fn ethernet(gateway_mac: Option<&str>, dns_suffix: Option<&str>, adapter: &str) -> Self {
        let suffix = dns_suffix.map(str::trim).filter(|s| !s.is_empty());
        match gateway_mac.filter(|m| !m.is_empty() && *m != "00:00:00:00:00:00") {
            Some(mac) => {
                let mac = mac.to_ascii_lowercase();
                let short = mac.rsplitn(3, ':').take(2).collect::<Vec<_>>();
                let name = match suffix {
                    Some(s) => format!("LAN {s}"),
                    None => format!("LAN …{}:{}", short.get(1).unwrap_or(&""), short.first().unwrap_or(&"")),
                };
                NetworkInfo { id: format!("lan:{mac}"), kind: NetKind::Ethernet, name }
            }
            None => NetworkInfo {
                id: format!("lan:{adapter}"),
                kind: NetKind::Ethernet,
                name: suffix.map(|s| format!("LAN {s}")).unwrap_or_else(|| adapter.to_string()),
            },
        }
    }

    pub fn simple(kind: NetKind, adapter: &str) -> Self {
        let prefix = match kind {
            NetKind::Cellular => "cell",
            NetKind::Vpn => "vpn",
            _ => "other",
        };
        NetworkInfo { id: format!("{prefix}:{adapter}"), kind, name: adapter.to_string() }
    }
}

/// Identifies an application: `key` is the executable path when known,
/// `name` is a human friendly display name.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct AppId {
    pub key: String,
    pub name: String,
}

impl AppId {
    pub const SYSTEM: &'static str = "system";
    pub const OTHER: &'static str = "other";

    pub fn system() -> Self {
        AppId { key: Self::SYSTEM.into(), name: "System".into() }
    }

    /// Traffic seen on an interface that could not be tied to a process
    /// (UDP on Linux, protocol headers, kernel traffic).
    pub fn other() -> Self {
        AppId { key: Self::OTHER.into(), name: "Other (UDP & system)".into() }
    }
}

/// Half-open time range `[start, end)` in unix seconds.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Range {
    pub start: i64,
    pub end: i64,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Bytes {
    pub rx: u64,
    pub tx: u64,
}

impl Bytes {
    pub fn total(&self) -> u64 {
        self.rx + self.tx
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct KindUsage {
    pub kind: NetKind,
    pub bytes: Bytes,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AppUsage {
    pub app: AppId,
    pub bytes: Bytes,
    /// Bytes moved while the app was not the focused (foreground) app.
    pub background: Bytes,
    pub by_kind: Vec<KindUsage>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NetworkUsage {
    pub network: NetworkInfo,
    pub bytes: Bytes,
    pub last_seen: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SeriesPoint {
    /// Start of the bucket (unix seconds).
    pub start: i64,
    pub bytes: Bytes,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Summary {
    pub total: Bytes,
    pub by_kind: Vec<KindUsage>,
    pub top_apps: Vec<AppUsage>,
    pub series: Vec<SeriesPoint>,
}

/// One pending increment produced by the daemon.
#[derive(Debug, Clone, Default)]
pub struct Delta {
    pub bytes: Bytes,
    pub background: Bytes,
}
