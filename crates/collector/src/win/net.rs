//! Windows network context: adapters, Wi-Fi SSID, gateway MAC and default route.

use std::collections::HashMap;
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr};

use dw_core::{NetKind, NetworkInfo, WifiHints};
use windows::core::GUID;
use windows::Win32::Foundation::{HANDLE, WIN32_ERROR};
use windows::Win32::NetworkManagement::IpHelper::*;
use windows::Win32::NetworkManagement::Ndis::IfOperStatusUp;
use windows::Win32::NetworkManagement::WiFi::*;
use windows::Win32::Networking::WinSock::{AF_INET, AF_INET6, AF_UNSPEC, SOCKADDR, SOCKADDR_IN, SOCKADDR_IN6};

use crate::Iface;

const IF_TYPE_ETHERNET: u32 = 6;
const IF_TYPE_PPP: u32 = 23;
const IF_TYPE_LOOPBACK: u32 = 24;
const IF_TYPE_PROP_VIRTUAL: u32 = 53;
const IF_TYPE_WIFI: u32 = 71;
const IF_TYPE_TUNNEL: u32 = 131;
const IF_TYPE_WWANPP: u32 = 243;
const IF_TYPE_WWANPP2: u32 = 244;

/// Adapter descriptions of phone tethering (USB RNDIS/NCM, iPhone USB, Bluetooth PAN).
pub fn is_tether_desc(desc: &str) -> bool {
    let d = desc.to_lowercase();
    [
        "remote ndis", "rndis", "ncm", "apple mobile device ethernet", "iphone", "android", "personal area network",
        "samsung mobile usb", "usb tethering", "mobile broadband",
    ]
    .iter()
    .any(|w| d.contains(w))
}

/// The virtual adapter Windows Mobile Hotspot / hosted network shares the connection on.
pub fn is_hosted_ap_desc(desc: &str) -> bool {
    let d = desc.to_lowercase();
    d.contains("wi-fi direct virtual adapter") || d.contains("hosted network virtual adapter")
}

pub fn interfaces() -> Vec<Iface> {
    let ssids = wifi_ssids();
    let neighbours = gateway_macs();
    let metered = metered_adapters();
    let default = default_index();
    let mut out = Vec::new();
    for a in adapters() {
        let network = classify(&a, &ssids, &neighbours, &metered);
        out.push(Iface {
            index: a.index,
            name: a.friendly.clone(),
            network,
            addrs: a.addrs,
            is_default: Some(a.index) == default,
        });
    }
    out
}

struct Adapter {
    index: u32,
    guid: String,
    friendly: String,
    description: String,
    dns_suffix: String,
    if_type: u32,
    addrs: Vec<IpAddr>,
    gateway: Option<IpAddr>,
}

fn classify(
    a: &Adapter,
    ssids: &HashMap<String, String>,
    macs: &HashMap<(u32, IpAddr), String>,
    metered: &HashMap<String, bool>,
) -> Option<NetworkInfo> {
    let d = a.description.to_lowercase();
    let has = |words: &[&str]| words.iter().any(|w| d.contains(w));
    if is_hosted_ap_desc(&a.description) {
        // Shares this machine's connection: no gateway of its own, only an address.
        return (a.gateway.is_none() && !a.addrs.is_empty()).then(|| NetworkInfo::shared(&a.friendly));
    }
    let gw_ip = a.gateway.map(|g| g.to_string());
    let gw_mac = a.gateway.and_then(|g| macs.get(&(a.index, g)));
    let kind = if a.if_type == IF_TYPE_WIFI {
        NetKind::Wifi
    } else if matches!(a.if_type, IF_TYPE_WWANPP | IF_TYPE_WWANPP2)
        || is_tether_desc(&a.description)
        // iPhone USB tethering keeps its hotspot gateway address.
        || gw_ip.as_deref() == Some("172.20.10.1")
    {
        NetKind::Cellular
    } else if matches!(a.if_type, IF_TYPE_PROP_VIRTUAL | IF_TYPE_TUNNEL | IF_TYPE_PPP)
        || has(&["tap-windows", "wireguard", "wintun", "vpn", "openvpn", "tailscale", "zerotier", "fortinet", "cisco anyconnect"])
    {
        NetKind::Vpn
    } else if a.if_type == IF_TYPE_ETHERNET {
        NetKind::Ethernet
    } else {
        NetKind::Other
    };
    if a.gateway.is_none() && kind != NetKind::Vpn {
        // Host-only adapters (Hyper-V, WSL, VirtualBox) carry no internet traffic.
        return None;
    }
    if kind == NetKind::Vpn && has(&["hyper-v", "virtualbox", "vmware"]) {
        return None;
    }
    let suffix = (!a.dns_suffix.is_empty()).then_some(a.dns_suffix.as_str());
    Some(match kind {
        NetKind::Wifi => NetworkInfo::wifi_from(&WifiHints {
            ssid: ssids.get(&a.guid).map(String::as_str),
            gateway_mac: gw_mac.map(String::as_str),
            gateway_ip: gw_ip.as_deref(),
            // Windows marks Android hotspots (DHCP ANDROID_METERED) as metered by itself.
            metered: metered.get(&a.guid).copied().unwrap_or(false),
            vendor_phone: false,
        }),
        NetKind::Ethernet => NetworkInfo::ethernet(gw_mac.map(String::as_str), suffix, &a.friendly),
        k => NetworkInfo::simple(k, &a.friendly),
    })
}

fn adapters() -> Vec<Adapter> {
    list_adapters(true)
}

/// Adapter GUID -> friendly name of every tethering adapter, connected or not
/// (history covers phones that are unplugged now).
pub fn tether_adapters() -> HashMap<String, String> {
    list_adapters(false).into_iter().filter(|a| is_tether_desc(&a.description)).map(|a| (a.guid, a.friendly)).collect()
}

fn list_adapters(up_only: bool) -> Vec<Adapter> {
    let flags = GAA_FLAG_INCLUDE_GATEWAYS | GAA_FLAG_SKIP_ANYCAST | GAA_FLAG_SKIP_MULTICAST | GAA_FLAG_SKIP_DNS_SERVER;
    let mut size: u32 = 16 * 1024;
    let mut buf: Vec<u64>;
    loop {
        buf = vec![0u64; (size as usize).div_ceil(8)];
        let r = unsafe {
            GetAdaptersAddresses(AF_UNSPEC.0 as u32, flags, None, Some(buf.as_mut_ptr().cast()), &mut size)
        };
        match r {
            0 => break,
            111 => continue, // ERROR_BUFFER_OVERFLOW
            _ => return Vec::new(),
        }
    }
    let mut out = Vec::new();
    let mut p = buf.as_ptr() as *const IP_ADAPTER_ADDRESSES_LH;
    unsafe {
        while let Some(a) = p.as_ref() {
            p = a.Next;
            if (up_only && a.OperStatus != IfOperStatusUp) || a.IfType == IF_TYPE_LOOPBACK {
                continue;
            }
            let mut addrs = Vec::new();
            let mut u = a.FirstUnicastAddress;
            while let Some(ua) = u.as_ref() {
                if let Some(ip) = sockaddr_ip(ua.Address.lpSockaddr) {
                    addrs.push(ip);
                }
                u = ua.Next;
            }
            let mut gateway = None;
            let mut g = a.FirstGatewayAddress;
            while let Some(ga) = g.as_ref() {
                let ip = sockaddr_ip(ga.Address.lpSockaddr);
                if gateway.is_none() || matches!(ip, Some(IpAddr::V4(_))) {
                    gateway = ip.or(gateway);
                }
                g = ga.Next;
            }
            let index = match a.Anonymous1.Anonymous.IfIndex {
                0 => a.Ipv6IfIndex,
                i => i,
            };
            out.push(Adapter {
                index,
                guid: a.AdapterName.to_string().unwrap_or_default().trim_matches(['{', '}']).to_uppercase(),
                friendly: a.FriendlyName.to_string().unwrap_or_default(),
                description: a.Description.to_string().unwrap_or_default(),
                dns_suffix: a.DnsSuffix.to_string().unwrap_or_default(),
                if_type: a.IfType,
                addrs,
                gateway,
            });
        }
    }
    out
}

unsafe fn sockaddr_ip(sa: *const SOCKADDR) -> Option<IpAddr> {
    let fam = sa.as_ref()?.sa_family;
    if fam == AF_INET {
        let s = &*(sa as *const SOCKADDR_IN);
        Some(IpAddr::V4(Ipv4Addr::from(u32::from_be(s.sin_addr.S_un.S_addr))))
    } else if fam == AF_INET6 {
        let s = &*(sa as *const SOCKADDR_IN6);
        Some(IpAddr::V6(Ipv6Addr::from(s.sin6_addr.u.Byte)))
    } else {
        None
    }
}

pub fn guid_string(g: &GUID) -> String {
    format!(
        "{:08X}-{:04X}-{:04X}-{:02X}{:02X}-{:02X}{:02X}{:02X}{:02X}{:02X}{:02X}",
        g.data1, g.data2, g.data3, g.data4[0], g.data4[1], g.data4[2], g.data4[3], g.data4[4], g.data4[5], g.data4[6], g.data4[7]
    )
}

/// Adapter GUID -> SSID of the connected Wi-Fi network (falls back to the profile name).
fn wifi_ssids() -> HashMap<String, String> {
    let mut out = HashMap::new();
    unsafe {
        let mut ver = 0u32;
        let mut h = HANDLE::default();
        if WlanOpenHandle(2, None, &mut ver, &mut h) != 0 {
            return out;
        }
        let mut list: *mut WLAN_INTERFACE_INFO_LIST = std::ptr::null_mut();
        if WlanEnumInterfaces(h, None, &mut list) == 0 && !list.is_null() {
            let n = (*list).dwNumberOfItems as usize;
            let infos = std::slice::from_raw_parts((*list).InterfaceInfo.as_ptr(), n);
            for info in infos {
                if info.isState != wlan_interface_state_connected {
                    continue;
                }
                let mut size = 0u32;
                let mut data: *mut core::ffi::c_void = std::ptr::null_mut();
                if WlanQueryInterface(
                    h,
                    &info.InterfaceGuid,
                    wlan_intf_opcode_current_connection,
                    None,
                    &mut size,
                    &mut data,
                    None,
                ) != 0
                    || data.is_null()
                {
                    continue;
                }
                let attrs = &*(data as *const WLAN_CONNECTION_ATTRIBUTES);
                let ssid = &attrs.wlanAssociationAttributes.dot11Ssid;
                let len = (ssid.uSSIDLength as usize).min(32);
                let mut name = String::from_utf8_lossy(&ssid.ucSSID[..len]).into_owned();
                if name.trim().is_empty() {
                    let p = &attrs.strProfileName;
                    let end = p.iter().position(|c| *c == 0).unwrap_or(p.len());
                    name = String::from_utf16_lossy(&p[..end]);
                }
                WlanFreeMemory(data);
                out.insert(guid_string(&info.InterfaceGuid), name);
            }
            WlanFreeMemory(list as *const _);
        }
        WlanCloseHandle(h, None);
    }
    out
}

/// (interface index, neighbour IP) -> MAC, used to identify LANs by their gateway.
fn gateway_macs() -> HashMap<(u32, IpAddr), String> {
    let mut out = HashMap::new();
    unsafe {
        let mut table: *mut MIB_IPNET_TABLE2 = std::ptr::null_mut();
        if GetIpNetTable2(AF_UNSPEC, &mut table) != WIN32_ERROR(0) || table.is_null() {
            return out;
        }
        let rows = std::slice::from_raw_parts((*table).Table.as_ptr(), (*table).NumEntries as usize);
        for r in rows {
            if r.PhysicalAddressLength != 6 {
                continue;
            }
            let ip = match r.Address.si_family {
                f if f == AF_INET => IpAddr::V4(Ipv4Addr::from(u32::from_be(r.Address.Ipv4.sin_addr.S_un.S_addr))),
                f if f == AF_INET6 => IpAddr::V6(Ipv6Addr::from(r.Address.Ipv6.sin6_addr.u.Byte)),
                _ => continue,
            };
            let m = &r.PhysicalAddress[..6];
            let mac = format!("{:02x}:{:02x}:{:02x}:{:02x}:{:02x}:{:02x}", m[0], m[1], m[2], m[3], m[4], m[5]);
            if let Some(mac) = crate::normalize_mac(&mac) {
                out.insert((r.InterfaceIndex, ip), mac);
            }
        }
        FreeMibTable(table as *const _);
    }
    out
}

/// Adapter GUID (uppercase, no braces) -> connection is metered (fixed or variable cost).
fn metered_adapters() -> HashMap<String, bool> {
    use windows::Networking::Connectivity::{NetworkCostType, NetworkInformation};
    let mut out = HashMap::new();
    let Ok(profiles) = NetworkInformation::GetConnectionProfiles() else { return out };
    for p in profiles {
        let Ok(id) = p.NetworkAdapter().and_then(|a| a.NetworkAdapterId()) else { continue };
        let cost = p.GetConnectionCost().and_then(|c| c.NetworkCostType()).unwrap_or(NetworkCostType::Unknown);
        let m = cost == NetworkCostType::Fixed || cost == NetworkCostType::Variable;
        *out.entry(guid_string(&id)).or_insert(false) |= m;
    }
    out
}

/// Interface octet counters `(in, out)`; used for the shared hotspot whose
/// forwarded traffic never reaches a local process.
pub fn if_octets(index: u32) -> Option<(u64, u64)> {
    let mut row = MIB_IF_ROW2 { InterfaceIndex: index, ..Default::default() };
    (unsafe { GetIfEntry2(&mut row) } == WIN32_ERROR(0)).then_some((row.InOctets, row.OutOctets))
}

fn default_index() -> Option<u32> {
    let mut idx = 0u32;
    let dest = u32::from_ne_bytes([1, 1, 1, 1]);
    (unsafe { GetBestInterface(dest, &mut idx) } == 0).then_some(idx)
}

#[cfg(test)]
mod tests {
    #[test]
    fn tether_and_ap_descriptions() {
        use super::{is_hosted_ap_desc, is_tether_desc};
        assert!(is_tether_desc("Samsung Mobile USB Remote NDIS Network Device"));
        assert!(is_tether_desc("UsbNcm Host Device"));
        assert!(is_tether_desc("Bluetooth Device (Personal Area Network) #2"));
        assert!(is_tether_desc("Apple Mobile Device Ethernet"));
        assert!(!is_tether_desc("Realtek PCIe GbE Family Controller"));
        assert!(!is_tether_desc("Intel(R) Wi-Fi 6 AX201 160MHz"));
        assert!(is_hosted_ap_desc("Microsoft Wi-Fi Direct Virtual Adapter #2"));
        assert!(!is_hosted_ap_desc("Intel(R) Wi-Fi 6 AX201 160MHz"));
    }
    #[test]
    fn lists_interfaces() {
        let list = crate::interfaces();
        for i in &list {
            eprintln!("{} #{} default={} {:?} {:?}", i.name, i.index, i.is_default, i.network, i.addrs);
        }
    }
}
