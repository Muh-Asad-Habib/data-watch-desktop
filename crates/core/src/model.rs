use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum NetKind {
    Wifi,
    Ethernet,
    /// Phone tethering (USB/Bluetooth) or a built-in mobile broadband modem.
    Cellular,
    /// A Wi-Fi hotspot: either a phone hotspot this machine joined, or the
    /// hotspot this machine shares with other devices (`share:` ids).
    Hotspot,
    Vpn,
    Other,
}

impl NetKind {
    pub const ALL: [NetKind; 6] = [
        NetKind::Wifi,
        NetKind::Ethernet,
        NetKind::Cellular,
        NetKind::Hotspot,
        NetKind::Vpn,
        NetKind::Other,
    ];

    pub fn as_str(self) -> &'static str {
        match self {
            NetKind::Wifi => "wifi",
            NetKind::Ethernet => "ethernet",
            NetKind::Cellular => "cellular",
            NetKind::Hotspot => "hotspot",
            NetKind::Vpn => "vpn",
            NetKind::Other => "other",
        }
    }

    pub fn parse(s: &str) -> NetKind {
        match s {
            "wifi" => NetKind::Wifi,
            "ethernet" => NetKind::Ethernet,
            "cellular" => NetKind::Cellular,
            "hotspot" => NetKind::Hotspot,
            "vpn" => NetKind::Vpn,
            _ => NetKind::Other,
        }
    }
}

/// What a collector knows about the Wi-Fi network it is joined to.
#[derive(Debug, Clone, Default)]
pub struct WifiHints<'a> {
    pub ssid: Option<&'a str>,
    /// MAC of the default gateway or the access point BSSID.
    pub gateway_mac: Option<&'a str>,
    pub gateway_ip: Option<&'a str>,
    /// The OS marks the connection as metered / costed.
    pub metered: bool,
    /// The access point advertised itself as a phone (e.g. DHCP vendor `ANDROID_METERED`).
    pub vendor_phone: bool,
}

/// SSID fragments phones use for their default hotspot names.
const PHONE_SSID_HINTS: [&str; 22] = [
    "hotspot", "galaxy", "samsung", "iphone", "ipad", "android", "pixel", "redmi", "xiaomi", "poco",
    "oppo", "vivo", "realme", "infinix", "tecno", "itel", "huawei", "honor", "oneplus", "motorola",
    "nokia", "asus_",
];

/// Guesses whether a Wi-Fi network is a phone hotspot. Strong signals (iOS
/// gateway address, Android vendor class) win on their own. Being metered only
/// counts when the gateway MAC is not a vendor-assigned router MAC, because
/// users also mark campus/office Wi-Fi as metered. A phone-like SSID needs a
/// randomised (locally administered) MAC so a home router named "Samsung" is
/// not misread.
pub fn is_phone_hotspot(h: &WifiHints) -> bool {
    if h.vendor_phone || h.gateway_ip.map(str::trim) == Some("172.20.10.1") {
        return true;
    }
    let local_mac = h.gateway_mac.map(mac_is_local).unwrap_or(false);
    let router_mac = h.gateway_mac.is_some() && !local_mac;
    let ssid = h.ssid.unwrap_or("").to_lowercase();
    let named = PHONE_SSID_HINTS.iter().any(|k| ssid.contains(k))
        || ssid.starts_with("sm-")
        || ssid.contains("'s ")
        || ssid.contains("’s ");
    if h.metered && (!router_mac || named) {
        return true;
    }
    named && !router_mac
}

/// True for locally administered MACs (bit 1 of the first octet), which phones
/// use for their hotspot while real routers use vendor-assigned ones.
pub fn mac_is_local(mac: &str) -> bool {
    let first = mac.trim().split([':', '-']).next().unwrap_or("");
    u8::from_str_radix(first, 16).map(|b| b & 0x02 != 0).unwrap_or(false)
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

    /// Wi-Fi network classified with [`is_phone_hotspot`]; the id stays `wifi:<SSID>`
    /// so history recorded before the hotspot detection carries on.
    pub fn wifi_from(h: &WifiHints) -> Self {
        let mut n = Self::wifi(h.ssid);
        if is_phone_hotspot(h) {
            n.kind = NetKind::Hotspot;
        }
        n
    }

    /// The hotspot this machine shares (Windows Mobile Hotspot, Linux AP mode,
    /// macOS Internet Sharing).
    pub fn shared(adapter: &str) -> Self {
        NetworkInfo { id: format!("share:{adapter}"), kind: NetKind::Hotspot, name: "Hotspot".into() }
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
    pub const HOTSPOT: &'static str = "hotspot-clients";

    /// Traffic of devices using the hotspot this machine shares.
    pub fn hotspot_clients() -> Self {
        AppId { key: Self::HOTSPOT.into(), name: "Hotspot devices".into() }
    }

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

#[cfg(test)]
mod tests {
    use super::*;

    fn h<'a>(ssid: &'a str, mac: Option<&'a str>) -> WifiHints<'a> {
        WifiHints { ssid: Some(ssid), gateway_mac: mac, ..Default::default() }
    }

    #[test]
    fn galaxy_s25_hotspot() {
        assert!(is_phone_hotspot(&h("Galaxy S25 1A2B", Some("da:12:34:56:78:9a"))));
        assert!(is_phone_hotspot(&h("SM-S931B", None)));
        assert!(is_phone_hotspot(&WifiHints { ssid: Some("Rumah"), metered: true, ..Default::default() }));
        assert!(is_phone_hotspot(&WifiHints { ssid: Some("x"), vendor_phone: true, ..Default::default() }));
    }

    #[test]
    fn iphone_gateway() {
        let w = WifiHints { ssid: Some("Budi"), gateway_ip: Some("172.20.10.1"), ..Default::default() };
        assert!(is_phone_hotspot(&w));
        assert!(is_phone_hotspot(&h("Budi’s iPhone", Some("6e:aa:bb:cc:dd:ee"))));
    }

    #[test]
    fn metered_campus_wifi_is_wifi() {
        let w = WifiHints {
            ssid: Some("STUDENT-CENTER@UNISMUH"),
            gateway_mac: Some("4c:5e:0c:f6:69:60"),
            gateway_ip: Some("10.11.1.1"),
            metered: true,
            vendor_phone: false,
        };
        assert!(!is_phone_hotspot(&w));
        // A metered S25 hotspot with a randomised MAC and a custom name.
        let s25 = WifiHints { ssid: Some("Asad"), gateway_mac: Some("ca:9e:11:22:33:44"), metered: true, ..Default::default() };
        assert!(is_phone_hotspot(&s25));
    }

    #[test]
    fn home_router_named_samsung_is_wifi() {
        assert!(!is_phone_hotspot(&h("Samsung Home", Some("00:1a:2b:3c:4d:5e"))));
        assert!(!is_phone_hotspot(&h("IndiHome-5G", Some("da:12:34:56:78:9a"))));
        let n = NetworkInfo::wifi_from(&h("Samsung Home", Some("00:1a:2b:3c:4d:5e")));
        assert_eq!((n.id.as_str(), n.kind), ("wifi:Samsung Home", NetKind::Wifi));
    }

    #[test]
    fn hotspot_ids() {
        let n = NetworkInfo::wifi_from(&h("Galaxy S25", None));
        assert_eq!((n.id.as_str(), n.kind), ("wifi:Galaxy S25", NetKind::Hotspot));
        assert_eq!(NetworkInfo::shared("wlan1").id, "share:wlan1");
        assert_eq!(NetKind::parse(NetKind::Hotspot.as_str()), NetKind::Hotspot);
        assert!(mac_is_local("DA-12-34-56-78-9A"));
        assert!(!mac_is_local("00:1a:2b:3c:4d:5e"));
    }
}
