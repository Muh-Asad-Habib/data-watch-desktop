//! Collector loop, pending buffer and IPC handler.

use std::collections::HashMap;
use std::net::TcpListener;
use std::path::Path;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

use anyhow::Result;
use dw_collector::{FlowSource, Iface};
use dw_core::{hour_of, now, AppId, Bytes, Delta, NetworkInfo, Store, UsageKey};
use dw_ipc::{Request, Response, Status};

const POLL: Duration = Duration::from_secs(2);
const CONTEXT_EVERY: Duration = Duration::from_secs(10);
const FLUSH_EVERY: Duration = Duration::from_secs(60);
const RETRY_EVERY: Duration = Duration::from_secs(30);
const PRUNE_EVERY: Duration = Duration::from_secs(6 * 3600);
/// A foreground report older than this is ignored (UI closed or asleep).
const FG_FRESH: Duration = Duration::from_secs(6);
const TOP_APPS: usize = 8;

struct Inner {
    store: Store,
    pending: HashMap<UsageKey, Delta>,
    apps: HashMap<String, AppId>,
    nets: HashMap<String, (NetworkInfo, i64)>,
    status: Status,
    fg: Option<(u32, String, Instant)>,
}

impl Inner {
    fn flush(&mut self) {
        if self.pending.is_empty() && self.nets.is_empty() {
            return;
        }
        let apps: Vec<AppId> = self.apps.values().cloned().collect();
        let nets: Vec<(NetworkInfo, i64)> = self.nets.values().cloned().collect();
        match self.store.record(&apps, &nets, &self.pending) {
            Ok(()) => {
                self.pending.clear();
                self.apps.clear();
                self.nets.clear();
            }
            Err(e) => log::error!("flush failed: {e:#}"),
        }
    }
}

pub struct Engine {
    inner: Mutex<Inner>,
}

impl Engine {
    pub fn open(db: &Path) -> Result<Arc<Self>> {
        let store = Store::open(db)?;
        let _ = store.prune(now());
        let status = Status {
            version: env!("CARGO_PKG_VERSION").into(),
            os: std::env::consts::OS.into(),
            started: now(),
            ..Default::default()
        };
        Ok(Arc::new(Engine {
            inner: Mutex::new(Inner {
                store,
                pending: HashMap::new(),
                apps: HashMap::new(),
                nets: HashMap::new(),
                status,
                fg: None,
            }),
        }))
    }

    pub fn flush(&self) {
        self.inner.lock().unwrap().flush();
    }

    /// Runs the collector until `stop` is set; flushes on exit.
    pub fn run(&self, stop: &AtomicBool) {
        let mut source: Option<Box<dyn FlowSource>> = None;
        let mut last_try: Option<Instant> = None;
        let mut ifaces: Vec<Iface> = Vec::new();
        let mut last_ctx: Option<Instant> = None;
        let mut last_flush = Instant::now();
        let mut last_prune = Instant::now();
        let mut last_poll = Instant::now();

        while !stop.load(Ordering::Relaxed) {
            if source.is_none() && last_try.map_or(true, |t| t.elapsed() >= RETRY_EVERY) {
                last_try = Some(Instant::now());
                match dw_collector::start() {
                    Ok(s) => {
                        log::info!("collector started");
                        source = Some(s);
                        self.set_error(None);
                    }
                    Err(e) => {
                        log::error!("collector failed to start: {e:#}");
                        self.set_error(Some(format!("{e:#}")));
                    }
                }
            }
            if last_ctx.map_or(true, |t| t.elapsed() >= CONTEXT_EVERY) {
                last_ctx = Some(Instant::now());
                ifaces = dw_collector::interfaces();
                let current: Vec<NetworkInfo> = ifaces.iter().filter_map(|i| i.network.clone()).collect();
                let mut g = self.inner.lock().unwrap();
                let ts = now();
                for n in &current {
                    g.nets.insert(n.id.clone(), (n.clone(), ts));
                }
                g.status.current = current;
            }
            if let Some(src) = source.as_mut() {
                match src.poll(&ifaces) {
                    Ok(deltas) => {
                        let secs = last_poll.elapsed().as_secs_f64().max(0.5);
                        self.ingest(&ifaces, deltas, secs);
                    }
                    Err(e) => {
                        log::error!("collector poll failed, restarting: {e:#}");
                        source = None;
                        self.set_error(Some(format!("{e:#}")));
                    }
                }
            }
            last_poll = Instant::now();
            if last_flush.elapsed() >= FLUSH_EVERY {
                last_flush = Instant::now();
                self.flush();
            }
            if last_prune.elapsed() >= PRUNE_EVERY {
                last_prune = Instant::now();
                let g = self.inner.lock().unwrap();
                if let Err(e) = g.store.prune(now()) {
                    log::error!("prune failed: {e:#}");
                }
            }
            sleep_until(stop, POLL);
        }
        self.flush();
        log::info!("collector stopped");
    }

    fn set_error(&self, e: Option<String>) {
        let mut g = self.inner.lock().unwrap();
        g.status.collecting = e.is_none();
        g.status.error = e;
    }

    fn ingest(&self, ifaces: &[Iface], deltas: Vec<dw_collector::FlowDelta>, secs: f64) {
        let default = ifaces.iter().find(|i| i.is_default);
        let mut g = self.inner.lock().unwrap();
        let fg = g.fg.as_ref().filter(|f| f.2.elapsed() < FG_FRESH).map(|f| f.1.clone());
        let hour = hour_of(now());
        let mut rate = Bytes::default();
        for d in deltas {
            let iface = d.iface.and_then(|i| ifaces.iter().find(|f| f.index == i)).or(default);
            let Some(net) = iface.and_then(|i| i.network.as_ref()) else { continue };
            rate.rx += d.rx;
            rate.tx += d.tx;
            let bg = fg.as_ref().is_some_and(|k| *k != d.app.key);
            let e = g.pending.entry((hour, d.app.key.clone(), net.id.clone())).or_default();
            e.bytes.rx += d.rx;
            e.bytes.tx += d.tx;
            if bg {
                e.background.rx += d.rx;
                e.background.tx += d.tx;
            }
            if !g.apps.contains_key(&d.app.key) {
                g.apps.insert(d.app.key.clone(), d.app);
            }
            if !g.nets.contains_key(&net.id) {
                g.nets.insert(net.id.clone(), (net.clone(), now()));
            }
        }
        g.status.rate = Bytes { rx: (rate.rx as f64 / secs) as u64, tx: (rate.tx as f64 / secs) as u64 };
    }

    pub fn handle(&self, req: Request) -> Response {
        if let Request::Foreground { pid } = req {
            let cached = self.inner.lock().unwrap().fg.as_ref().filter(|f| f.0 == pid).map(|f| f.1.clone());
            let key = cached.or_else(|| dw_collector::app_for_pid(pid).map(|a| a.key));
            let mut g = self.inner.lock().unwrap();
            g.fg = key.map(|k| (pid, k, Instant::now()));
            return Response::Ok;
        }
        let mut g = self.inner.lock().unwrap();
        if !matches!(req, Request::Status) {
            g.flush();
        }
        let r = match req {
            Request::Status => return Response::Status(g.status.clone()),
            Request::Summary { range, step, tz_offset } => {
                g.store.summary(range, step, tz_offset, TOP_APPS).map(Response::Summary)
            }
            Request::Apps { range, network } => g.store.apps(range, network.as_deref()).map(Response::Apps),
            Request::Networks { range, app } => g.store.networks(range, app.as_deref()).map(Response::Networks),
            Request::RenameNetwork { id, label } => g
                .store
                .rename_network(&id, label.as_deref())
                .map(|ok| if ok { Response::Ok } else { Response::Error("unknown network".into()) }),
            Request::Foreground { .. } => unreachable!(),
        };
        r.unwrap_or_else(|e| Response::Error(format!("{e:#}")))
    }
}

fn sleep_until(stop: &AtomicBool, d: Duration) {
    let end = Instant::now() + d;
    while !stop.load(Ordering::Relaxed) {
        let left = end.saturating_duration_since(Instant::now());
        if left.is_zero() {
            break;
        }
        thread::sleep(left.min(Duration::from_millis(250)));
    }
}

/// Serves IPC on loopback, one short-lived thread per connection. At most `MAX_CONNS`
/// run at once and each is closed after `dw_ipc::CONN_DEADLINE`, so a client that holds
/// a connection open cannot starve the UI.
pub fn spawn_server(engine: Arc<Engine>) -> Result<()> {
    const MAX_CONNS: usize = 8;
    let listener = TcpListener::bind(dw_ipc::daemon_addr())?;
    let server = listener.local_addr()?;
    let active = Arc::new(AtomicUsize::new(0));
    thread::Builder::new().name("ipc".into()).stack_size(128 * 1024).spawn(move || {
        for conn in listener.incoming() {
            let Ok(conn) = conn else { continue };
            let Ok(peer) = conn.peer_addr() else { continue };
            if !peer.ip().is_loopback() || active.load(Ordering::Acquire) >= MAX_CONNS {
                continue;
            }
            if !crate::peer::allowed(peer, server) {
                log::debug!("ipc: refused connection from {peer}");
                continue;
            }
            active.fetch_add(1, Ordering::AcqRel);
            let (engine, slot) = (engine.clone(), active.clone());
            let spawned = thread::Builder::new().name("ipc-conn".into()).stack_size(256 * 1024).spawn(move || {
                if let Err(e) = dw_ipc::serve(conn, |r| engine.handle(r)) {
                    log::debug!("ipc connection: {e:#}");
                }
                slot.fetch_sub(1, Ordering::AcqRel);
            });
            if spawned.is_err() {
                active.fetch_sub(1, Ordering::AcqRel);
            }
        }
    })?;
    Ok(())
}
