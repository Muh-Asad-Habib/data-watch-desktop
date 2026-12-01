//! Windows backend: ETW kernel network events attributed per PID and per local address.

mod history;
mod net;
mod process;

use std::collections::HashMap;
use std::net::IpAddr;
use std::sync::{Arc, Mutex, RwLock};
use std::time::{Duration, Instant};

use anyhow::{Context, Result};
use dw_core::AppId;
use ferrisetw::parser::Parser;
use ferrisetw::provider::Provider;
use ferrisetw::schema_locator::SchemaLocator;
use ferrisetw::trace::{stop_trace_by_name, UserTrace};
use ferrisetw::EventRecord;

use crate::{FlowDelta, FlowSource, Iface};

pub use history::os_history;
pub use net::interfaces;
pub use process::app_for_pid;

const SESSION: &str = "DataWatchNet";
const KERNEL_NETWORK: &str = "7dd42a49-5329-4832-8dfd-43d979153a88";
/// Local address -> interface index; `u32::MAX` marks virtual adapters to ignore.
type AddrMap = HashMap<IpAddr, u32>;

#[derive(Default)]
struct Shared {
    addrs: RwLock<AddrMap>,
    /// (pid, interface index or 0) -> (rx, tx)
    acc: Mutex<HashMap<(u32, u32), (u64, u64)>>,
    /// Names are resolved when a PID is first seen so short-lived processes still get one.
    apps: Mutex<HashMap<u32, (AppId, Instant)>>,
}

struct EtwSource {
    shared: Arc<Shared>,
    /// Shared hotspot interface -> last `(in, out)` octet counters.
    hosted: HashMap<u32, (u64, u64)>,
    _trace: UserTrace,
}

pub fn start() -> Result<Box<dyn FlowSource>> {
    let _ = stop_trace_by_name(SESSION);
    let shared = Arc::new(Shared::default());
    let cb_shared = shared.clone();
    let provider = Provider::by_guid(KERNEL_NETWORK)
        // KERNEL_NETWORK_KEYWORD_IPV4 | KERNEL_NETWORK_KEYWORD_IPV6
        .any(0x30)
        .add_callback(move |rec: &EventRecord, sl: &SchemaLocator| on_event(&cb_shared, rec, sl))
        .build();
    let trace = UserTrace::new()
        .named(SESSION.into())
        .enable(provider)
        .start_and_process()
        .map_err(|e| anyhow::anyhow!("{e:?}"))
        .context("cannot start ETW session (run as administrator)")?;
    Ok(Box::new(EtwSource { shared, hosted: HashMap::new(), _trace: trace }))
}

fn on_event(shared: &Shared, rec: &EventRecord, sl: &SchemaLocator) {
    // TCP send/recv: v4 10/11, v6 26/27. UDP send/recv: v4 42/43, v6 58/59.
    let recv = match rec.event_id() {
        10 | 26 | 42 | 58 => false,
        11 | 27 | 43 | 59 => true,
        _ => return,
    };
    let Ok(schema) = sl.event_schema(rec) else { return };
    let p = Parser::create(rec, &schema);
    let Ok(pid) = p.try_parse::<u32>("PID") else { return };
    let Ok(size) = p.try_parse::<u32>("size") else { return };
    let saddr: Option<IpAddr> = p.try_parse("saddr").ok();
    let daddr: Option<IpAddr> = p.try_parse("daddr").ok();
    if saddr.is_some_and(|a| a.is_loopback()) || daddr.is_some_and(|a| a.is_loopback()) {
        return;
    }
    let ifindex = {
        let map = shared.addrs.read().unwrap();
        saddr
            .and_then(|a| map.get(&a))
            .or_else(|| daddr.and_then(|a| map.get(&a)))
            .copied()
            .unwrap_or(0)
    };
    if ifindex == u32::MAX {
        return;
    }
    {
        let mut acc = shared.acc.lock().unwrap();
        let e = acc.entry((pid, ifindex)).or_default();
        if recv {
            e.0 += size as u64;
        } else {
            e.1 += size as u64;
        }
    }
    let known = shared.apps.lock().unwrap().contains_key(&pid);
    if !known {
        let app = app_for_pid(pid).unwrap_or_else(|| AppId { key: format!("pid:{pid}"), name: format!("PID {pid}") });
        shared.apps.lock().unwrap().insert(pid, (app, Instant::now()));
    }
}

impl FlowSource for EtwSource {
    fn poll(&mut self, ifaces: &[Iface]) -> Result<Vec<FlowDelta>> {
        let map: AddrMap = ifaces
            .iter()
            .flat_map(|i| {
                let idx = if i.network.is_some() { i.index } else { u32::MAX };
                i.addrs.iter().map(move |a| (*a, idx))
            })
            .collect();
        *self.shared.addrs.write().unwrap() = map;

        let acc = std::mem::take(&mut *self.shared.acc.lock().unwrap());
        let mut apps = self.shared.apps.lock().unwrap();
        let now = Instant::now();
        let mut out = Vec::with_capacity(acc.len());
        for ((pid, ifindex), (rx, tx)) in acc {
            let app = match apps.get_mut(&pid) {
                Some((app, seen)) => {
                    *seen = now;
                    app.clone()
                }
                None => AppId::other(),
            };
            out.push(FlowDelta { app, iface: (ifindex != 0).then_some(ifindex), rx, tx });
        }
        // Forget PIDs idle for a while so a reused PID gets re-resolved.
        apps.retain(|_, (_, seen)| now.duration_since(*seen) < Duration::from_secs(120));
        drop(apps);
        out.extend(hosted_deltas(&mut self.hosted, ifaces));
        Ok(out)
    }
}

/// Traffic of devices joined to the hotspot this PC shares. Seen from the
/// adapter, what it sends out is what the clients download.
fn hosted_deltas(prev: &mut HashMap<u32, (u64, u64)>, ifaces: &[Iface]) -> Vec<FlowDelta> {
    let mut out = Vec::new();
    let mut seen = HashMap::new();
    for i in ifaces {
        if !i.network.as_ref().is_some_and(|n| n.id.starts_with("share:")) {
            continue;
        }
        let Some(cur) = net::if_octets(i.index) else { continue };
        seen.insert(i.index, cur);
        if let Some(&(pin, pout)) = prev.get(&i.index) {
            let (rx, tx) = (cur.1.saturating_sub(pout), cur.0.saturating_sub(pin));
            if rx + tx > 0 {
                out.push(FlowDelta { app: AppId::hotspot_clients(), iface: Some(i.index), rx, tx });
            }
        }
    }
    *prev = seen;
    out
}
