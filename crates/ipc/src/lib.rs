//! JSON-lines protocol over loopback TCP between the daemon and the UI.
//!
//! Loopback TCP is used instead of a named pipe / unix socket so that a
//! service running as SYSTEM/root can be reached by unprivileged users on
//! every OS without ACL juggling. Only read-only queries plus two harmless
//! writes (foreground hint, network label) are exposed. On Linux the daemon
//! additionally only answers connections owned by root or a logged-in user.

use std::io::{BufRead, BufReader, Read, Write};
use std::net::{SocketAddr, TcpStream};
use std::time::{Duration, Instant};

use anyhow::{bail, Context, Result};
use dw_core::*;
use serde::{Deserialize, Serialize};

pub const DAEMON_PORT: u16 = 47613;
/// Port bound by the UI to enforce a single running instance.
pub const UI_LOCK_PORT: u16 = 47614;
/// Requests larger than this are rejected by the daemon.
pub const MAX_LINE: usize = 16 * 1024;
/// A connection is closed once it has been open this long, so a stuck client cannot hold
/// one of the daemon's few connection slots.
pub const CONN_DEADLINE: Duration = Duration::from_secs(15);

/// `DW_DAEMON_PORT` points the UI at another local server (demo data for screenshots).
pub fn daemon_addr() -> SocketAddr {
    let port = std::env::var("DW_DAEMON_PORT").ok().and_then(|p| p.parse().ok()).unwrap_or(DAEMON_PORT);
    SocketAddr::from(([127, 0, 0, 1], port))
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Request {
    Status,
    Summary { range: Range, step: i64, tz_offset: i64 },
    Apps { range: Range, network: Option<String> },
    Networks { range: Range, app: Option<String> },
    /// The UI reports the currently focused process so background traffic can be split out.
    Foreground { pid: u32 },
    RenameNetwork { id: String, label: Option<String> },
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Status {
    pub version: String,
    pub os: String,
    /// False when the collector could not start (e.g. missing privileges).
    pub collecting: bool,
    pub error: Option<String>,
    /// Networks the machine is connected to right now; the first one is the default route.
    pub current: Vec<NetworkInfo>,
    /// Live throughput in bytes per second.
    pub rate: Bytes,
    pub started: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", content = "data", rename_all = "snake_case")]
pub enum Response {
    Status(Status),
    Summary(Summary),
    Apps(Vec<AppUsage>),
    Networks(Vec<NetworkUsage>),
    Ok,
    Error(String),
}

/// Short-lived client: one connection per request keeps both sides simple
/// and avoids holding sockets open while the UI is hidden.
pub fn call(req: &Request) -> Result<Response> {
    let mut stream = TcpStream::connect_timeout(&daemon_addr(), Duration::from_millis(500))
        .context("daemon not reachable")?;
    stream.set_read_timeout(Some(Duration::from_secs(10)))?;
    stream.set_write_timeout(Some(Duration::from_secs(2)))?;
    let mut line = serde_json::to_string(req)?;
    line.push('\n');
    stream.write_all(line.as_bytes())?;
    let mut reader = BufReader::new(stream);
    let mut out = String::new();
    reader.read_line(&mut out)?;
    if out.is_empty() {
        bail!("daemon closed the connection");
    }
    let resp: Response = serde_json::from_str(&out)?;
    if let Response::Error(e) = resp {
        bail!(e);
    }
    Ok(resp)
}

/// Serves one connection: reads request lines and writes response lines until the client
/// closes it or [`CONN_DEADLINE`] passes.
pub fn serve(stream: TcpStream, mut handle: impl FnMut(Request) -> Response) -> Result<()> {
    let deadline = Instant::now() + CONN_DEADLINE;
    stream.set_write_timeout(Some(Duration::from_secs(5)))?;
    let mut writer = stream.try_clone()?;
    let mut reader = BufReader::new(stream.take(MAX_LINE as u64 * 8));
    let mut line = String::new();
    loop {
        let left = deadline.saturating_duration_since(Instant::now());
        if left.is_zero() {
            bail!("connection deadline reached");
        }
        reader.get_ref().get_ref().set_read_timeout(Some(left.min(Duration::from_secs(5))))?;
        line.clear();
        if reader.read_line(&mut line)? == 0 {
            return Ok(());
        }
        let resp = if line.len() > MAX_LINE {
            Response::Error("request too large".into())
        } else {
            match serde_json::from_str::<Request>(&line) {
                Ok(req) => handle(req),
                Err(e) => Response::Error(format!("bad request: {e}")),
            }
        };
        let mut out = serde_json::to_string(&resp)?;
        out.push('\n');
        writer.write_all(out.as_bytes())?;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::net::TcpListener;

    #[test]
    fn roundtrip() {
        let req = Request::Apps { range: Range { start: 0, end: 10 }, network: Some("wifi:x".into()) };
        let s = serde_json::to_string(&req).unwrap();
        assert!(s.contains("\"type\":\"apps\""));
        let back: Request = serde_json::from_str(&s).unwrap();
        assert!(matches!(back, Request::Apps { .. }));

        let l = TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = l.local_addr().unwrap();
        let t = std::thread::spawn(move || {
            let (s, _) = l.accept().unwrap();
            serve(s, |r| match r {
                Request::Status => Response::Ok,
                _ => Response::Error("x".into()),
            })
            .unwrap();
        });
        let mut c = TcpStream::connect(addr).unwrap();
        c.write_all(b"{\"type\":\"status\"}\nnot json\n").unwrap();
        c.shutdown(std::net::Shutdown::Write).unwrap();
        let mut out = String::new();
        c.read_to_string(&mut out).unwrap();
        t.join().unwrap();
        let lines: Vec<&str> = out.lines().collect();
        assert_eq!(lines[0], "{\"type\":\"ok\"}");
        assert!(lines[1].contains("bad request"));
    }
}
