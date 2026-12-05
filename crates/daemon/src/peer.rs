//! Who is on the other end of an IPC connection.

use std::net::SocketAddr;

/// Linux: only root and users with a login session (`/run/user/<uid>`) may talk to the
/// daemon, so other local accounts and system services cannot read the usage history.
#[cfg(target_os = "linux")]
pub fn allowed(peer: SocketAddr, server: SocketAddr) -> bool {
    let Some(uid) = owner_uid(peer, server) else { return false };
    uid == 0 || session_user(uid)
}

#[cfg(not(target_os = "linux"))]
pub fn allowed(_peer: SocketAddr, _server: SocketAddr) -> bool {
    true
}

#[cfg(target_os = "linux")]
fn session_user(uid: u32) -> bool {
    let run_user = std::path::Path::new("/run/user");
    if run_user.is_dir() {
        return run_user.join(uid.to_string()).is_dir();
    }
    // No logind (e.g. some minimal distros): accept regular accounts.
    uid >= 1000 && uid != 65534
}

#[cfg(target_os = "linux")]
fn owner_uid(peer: SocketAddr, server: SocketAddr) -> Option<u32> {
    ["/proc/net/tcp", "/proc/net/tcp6"]
        .iter()
        .filter_map(|p| std::fs::read_to_string(p).ok())
        .find_map(|t| find_uid(&t, peer, server))
}

/// Finds the uid of the socket whose local end is `peer` and remote end is `server` in a
/// `/proc/net/tcp{,6}` table.
#[cfg_attr(not(target_os = "linux"), allow(dead_code))]
fn find_uid(table: &str, peer: SocketAddr, server: SocketAddr) -> Option<u32> {
    table.lines().skip(1).find_map(|line| {
        let f: Vec<&str> = line.split_whitespace().collect();
        if f.len() < 8 || parse_addr(f[1])? != peer || parse_addr(f[2])? != server {
            return None;
        }
        f[7].parse().ok()
    })
}

/// `0100007F:B9ED` (IPv4) or 32 hex digits (IPv6), address in kernel byte order.
#[cfg_attr(not(target_os = "linux"), allow(dead_code))]
fn parse_addr(s: &str) -> Option<SocketAddr> {
    let (ip, port) = s.split_once(':')?;
    let port = u16::from_str_radix(port, 16).ok()?;
    let ip: std::net::IpAddr = match ip.len() {
        8 => std::net::Ipv4Addr::from(u32::from_str_radix(ip, 16).ok()?.to_ne_bytes()).into(),
        32 => {
            let mut b = [0u8; 16];
            for (i, chunk) in b.chunks_mut(4).enumerate() {
                let w = u32::from_str_radix(&ip[i * 8..i * 8 + 8], 16).ok()?;
                chunk.copy_from_slice(&w.to_ne_bytes());
            }
            let v6 = std::net::Ipv6Addr::from(b);
            v6.to_ipv4_mapped().map(Into::into).unwrap_or(v6.into())
        }
        _ => return None,
    };
    Some(SocketAddr::new(ip, port))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[cfg(target_endian = "little")]
    fn proc_net_tcp() {
        let t = "  sl  local_address rem_address   st tx_queue rx_queue tr tm->when retrnsmt   uid  timeout inode\n\
   0: 0100007F:B9ED 0100007F:A5FD 01 00000000:00000000 00:00000000 00000000  1000        0 12345 1\n\
   1: 0100007F:A5FD 0100007F:B9ED 01 00000000:00000000 00:00000000 00000000     0        0 12346 1\n";
        let peer: SocketAddr = "127.0.0.1:47597".parse().unwrap();
        let server: SocketAddr = "127.0.0.1:42493".parse().unwrap();
        assert_eq!(find_uid(t, peer, server), Some(1000));
        assert_eq!(find_uid(t, server, peer), Some(0));
        assert_eq!(find_uid(t, peer, peer), None);
        let v6 =
            "x\n 0: 0000000000000000FFFF00000100007F:B9ED 0000000000000000FFFF00000100007F:A5FD 01 0:0 0:0 0 42 0 1\n";
        assert_eq!(find_uid(v6, peer, server), Some(42));
    }
}
