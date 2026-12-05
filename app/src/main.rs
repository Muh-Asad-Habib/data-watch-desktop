#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

mod config;
mod demo;
mod fmt;
mod i18n;
mod snapshot;
mod sys;

use std::cell::RefCell;
use std::collections::{HashMap, VecDeque};
use std::rc::Rc;
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::Arc;
use std::time::{Duration, Instant};

use chrono::{Datelike, Local, TimeZone};
use dw_core::{AppId, AppUsage, Bytes, NetKind, Range, Summary};
use dw_ipc::{Request, Response, Status};
use slint::winit_030::{winit, WinitWindowAccessor};
use slint::{CloseRequestResponse, ComponentHandle, Image, Model, ModelRc, Rgba8Pixel, SharedPixelBuffer, SharedString, VecModel};

use config::Config;

slint::include_modules!();

const TICK: Duration = Duration::from_secs(2);
const SPARK_LEN: usize = 40;
/// Exact "today" totals are re-read this often; in between they are extrapolated from the live rate.
const TODAY_EVERY: u64 = 15;
const DASH_EVERY: u64 = 8;

// ---------------------------------------------------------------- worker

enum Job {
    Tick,
    Today,
    Dashboard(DashQuery),
    Rename { id: String, label: Option<String> },
}

struct DashQuery {
    range_index: i32,
    day_offset: i32,
    filter: Option<String>,
    lang: i32,
    current: Vec<String>,
}

/// Plain (Send) data computed off the UI thread.
struct Dash {
    total: Bytes,
    chart: ChartInfo,
    kinds: Vec<KindRow>,
    bars: Vec<BarPoint>,
    top_apps: Vec<AppItem>,
    apps: Vec<AppItem>,
    nets: Vec<NetRow>,
    filter_ids: Vec<(String, String)>,
}

fn tz_offset() -> i64 {
    Local::now().offset().local_minus_utc() as i64
}

fn midnight(now: i64) -> i64 {
    let tz = tz_offset();
    (now + tz).div_euclid(86_400) * 86_400 - tz
}

fn now() -> i64 {
    chrono::Utc::now().timestamp()
}

/// Oldest day the daemon keeps (its retention is 90 days including today).
const MAX_DAY_OFFSET: i32 = 89;

/// Local midnight `days` days before today (DST-safe).
fn day_start(days: i32) -> i64 {
    let date = Local::now().date_naive() - chrono::Days::new(days.max(0) as u64);
    Local
        .from_local_datetime(&date.and_hms_opt(0, 0, 0).unwrap_or_default())
        .earliest()
        .map(|d| d.timestamp())
        .unwrap_or_else(|| midnight(now()) - days as i64 * 86_400)
}

fn day_label(days: i32, lang: i32) -> String {
    let t = i18n::tr(lang);
    let date = Local::now().date_naive() - chrono::Days::new(days.max(0) as u64);
    let rel = match days {
        0 => Some(t.today),
        1 => Some(t.yesterday),
        _ => None,
    };
    let wd = date.weekday().num_days_from_monday() as usize;
    let d = format!("{}, {}", t.weekday(wd), date.format("%d/%m/%Y"));
    match rel {
        Some(r) => format!("{r} · {d}"),
        None => d,
    }
}

fn range_for(index: i32, day_offset: i32) -> (Range, i64) {
    let m = midnight(now());
    let end = m + 86_400;
    let days = |n: i32| (Range { start: day_start(n - 1), end }, 86_400);
    match index {
        1 => days(7),
        2 => days(30),
        3 => days(90),
        4 => {
            let today = Local::now().date_naive();
            let first = today.with_day0(0).unwrap_or(today);
            let start = Local
                .from_local_datetime(&first.and_hms_opt(0, 0, 0).unwrap_or_default())
                .earliest()
                .map(|d| d.timestamp())
                .unwrap_or(m);
            (Range { start, end }, 86_400)
        }
        _ => {
            let off = day_offset.clamp(0, MAX_DAY_OFFSET);
            (Range { start: day_start(off), end: if off == 0 { end } else { day_start(off - 1) } }, 3_600)
        }
    }
}

/// One clearly separate hue per kind (blue, green, orange, pink, purple, slate).
fn kind_style(kind: NetKind, lang: i32) -> (&'static str, slint::Color) {
    let t = i18n::tr(lang);
    match kind {
        NetKind::Wifi => ("Wi-Fi", slint::Color::from_rgb_u8(0x3B, 0x82, 0xF6)),
        NetKind::Ethernet => ("LAN", slint::Color::from_rgb_u8(0x22, 0xC5, 0x5E)),
        NetKind::Cellular => (t.cellular, slint::Color::from_rgb_u8(0xF9, 0x73, 0x16)),
        NetKind::Hotspot => (t.hotspot, slint::Color::from_rgb_u8(0xEC, 0x48, 0x99)),
        NetKind::Vpn => ("VPN", slint::Color::from_rgb_u8(0xA8, 0x55, 0xF7)),
        NetKind::Other => (t.other, slint::Color::from_rgb_u8(0x94, 0xA3, 0xB8)),
    }
}

fn net_glyph(kind: NetKind) -> &'static str {
    match kind {
        NetKind::Wifi => "wifi",
        NetKind::Ethernet => "lan",
        NetKind::Cellular => "cell",
        NetKind::Hotspot => "hotspot",
        NetKind::Vpn => "lock",
        NetKind::Other => "globe",
    }
}

fn frac(v: u64, max: u64) -> f32 {
    if max == 0 { 0.0 } else { (v as f64 / max as f64) as f32 }
}

/// Percentage of `total`, e.g. "12%" or "<1%".
fn share(v: u64, total: u64) -> String {
    match (v, total) {
        (0, _) | (_, 0) => String::new(),
        _ => {
            let p = v as f64 * 100.0 / total as f64;
            if p < 1.0 { "<1%".into() } else { format!("{p:.0}%") }
        }
    }
}

/// Filled area under `vals` (0..=1) in a `n x 1000` view box, one unit per slot.
fn area_path(vals: &[f32]) -> String {
    if vals.is_empty() {
        return String::new();
    }
    let y = |v: f32| 1000.0 - v.clamp(0.0, 1.0) * 1000.0;
    let mut s = format!("M 0 1000 L 0 {:.1}", y(vals[0]));
    for (i, v) in vals.iter().enumerate() {
        s += &format!(" L {:.2} {:.1}", i as f32 + 0.5, y(*v));
    }
    s += &format!(" L {} {:.1} L {} 1000 Z", vals.len(), y(*vals.last().unwrap()), vals.len());
    s
}

/// Polyline through the centre of every slot, same view box as [`area_path`].
fn line_path(vals: &[f32]) -> String {
    let mut s = String::new();
    for (i, v) in vals.iter().enumerate() {
        let cmd = if i == 0 { "M" } else { " L" };
        s += &format!("{cmd} {:.2} {:.1}", i as f32 + 0.5, 1000.0 - v.clamp(0.0, 1.0) * 1000.0);
    }
    s
}

fn chart_info(series: &[dw_core::SeriesPoint], max: u64, rx_max: u64, tx_max: u64) -> ChartInfo {
    let label = |v: u64| if v > 0 { fmt::bytes(v) } else { String::new() };
    let active: Vec<_> = series.iter().filter(|p| p.bytes.total() > 0).collect();
    let n = active.len().max(1) as u64;
    let avg = |f: fn(&Bytes) -> u64, m: u64| {
        let a = active.iter().map(|p| f(&p.bytes)).sum::<u64>() / n;
        (label(a), frac(a, m))
    };
    let (avg_all, avgf_all) = avg(Bytes::total, max);
    let (avg_down, avgf_down) = avg(|b| b.rx, rx_max);
    let (avg_up, avgf_up) = avg(|b| b.tx, tx_max);
    let top = |f: fn(&Bytes) -> u64| {
        series
            .iter()
            .enumerate()
            .filter(|(_, p)| f(&p.bytes) > 0)
            .max_by_key(|(_, p)| f(&p.bytes))
            .map_or(-1, |(i, _)| i as i32)
    };
    let vals = |f: &dyn Fn(&Bytes) -> f32| -> (SharedString, SharedString) {
        let v: Vec<f32> = series.iter().map(|p| f(&p.bytes)).collect();
        (area_path(&v).into(), line_path(&v).into())
    };
    let (area_total, line_total) = vals(&|b| frac(b.total(), max));
    let (area_rx, line_rx) = vals(&|b| frac(b.rx, max));
    let (area_down, line_down) = vals(&|b| frac(b.rx, rx_max));
    let (area_up, line_up) = vals(&|b| frac(b.tx, tx_max));
    ChartInfo {
        peak: label(max).into(),
        half: label(max / 2).into(),
        peak_down: label(rx_max).into(),
        half_down: label(rx_max / 2).into(),
        peak_up: label(tx_max).into(),
        half_up: label(tx_max / 2).into(),
        avg: avg_all.into(),
        avg_down: avg_down.into(),
        avg_up: avg_up.into(),
        avgf: avgf_all,
        avgf_down,
        avgf_up,
        top: top(Bytes::total),
        top_down: top(|b| b.rx),
        top_up: top(|b| b.tx),
        area_total,
        area_rx,
        area_down,
        area_up,
        line_total,
        line_rx,
        line_down,
        line_up,
    }
}

type Icon = Arc<(u32, u32, Vec<u8>)>;

/// App icons (and Store display names) looked up off the UI thread; `None` marks
/// apps without an icon.
type IconCache = HashMap<String, (Option<Icon>, Option<String>)>;
const ICON_CACHE_MAX: usize = 256;
/// Drawn at 26 logical px; 48 px stays sharp up to 175 % display scaling.
const ICON_PX: u32 = 48;
const APPS_FEW: usize = 8;
const NETS_FEW: usize = 5;

/// Send-able app row; the icon becomes a `slint::Image` on the UI thread.
#[derive(Clone)]
struct AppItem {
    name: String,
    total: String,
    detail: String,
    frac: f32,
    icon: Option<Icon>,
    glyph: &'static str,
    system: bool,
}

/// Avatar gradients (start, end) for apps without an icon.
const TINTS: [((u8, u8, u8), (u8, u8, u8)); 8] = [
    ((0x60, 0xA5, 0xFA), (0x25, 0x63, 0xEB)),
    ((0xFB, 0x92, 0x3C), (0xE1, 0x1D, 0x48)),
    ((0x34, 0xD3, 0x99), (0x05, 0x96, 0x69)),
    ((0xA7, 0x8B, 0xFA), (0x6D, 0x28, 0xD9)),
    ((0xFA, 0xCC, 0x15), (0xEA, 0x58, 0x0C)),
    ((0x22, 0xD3, 0xEE), (0x25, 0x63, 0xEB)),
    ((0xF4, 0x72, 0xB6), (0xBE, 0x18, 0x5D)),
    ((0x94, 0xA3, 0xB8), (0x47, 0x55, 0x69)),
];

/// "Host Process for Windows Services" → "HP", "Steam" → "S".
fn initials(name: &str) -> String {
    const SKIP: [&str; 6] = ["for", "the", "of", "and", "a", "to"];
    let words: Vec<&str> = name
        .split(|c: char| !c.is_alphanumeric())
        .filter(|w| !w.is_empty() && !SKIP.contains(&w.to_lowercase().as_str()))
        .collect();
    let first = |w: &str| w.chars().next().map(|c| c.to_uppercase().collect::<String>()).unwrap_or_default();
    match words.as_slice() {
        [] => "?".into(),
        [one] => first(one),
        [a, b, ..] => {
            // Digits ("PID 1234") and scripts without letter case (CJK, Thai …) read better as one character.
            let cased = |w: &str| w.chars().next().is_some_and(|c| c.is_lowercase() || c.is_uppercase());
            if cased(a) && cased(b) { first(a) + &first(b) } else { first(a) }
        }
    }
}

/// Windows' own programs (svchost, dasHost …) get a small system badge.
fn is_os_component(key: &str) -> bool {
    let root = std::env::var("SystemRoot").unwrap_or_else(|_| "c:\\windows".into()).to_lowercase() + "\\";
    key.starts_with(&root) || key.starts_with("microsoftwindows.") || key.starts_with("microsoft.windows.")
}

impl AppItem {
    fn row(&self) -> AppRow {
        let h = self.name.bytes().fold(0u32, |h, b| h.wrapping_mul(31).wrapping_add(b as u32));
        let ((r, g, b), (r2, g2, b2)) = TINTS[h as usize % TINTS.len()];
        let icon = self.icon.as_ref().map(|i| {
            Image::from_rgba8(SharedPixelBuffer::<Rgba8Pixel>::clone_from_slice(&i.2, i.0, i.1))
        });
        AppRow {
            name: self.name.as_str().into(),
            total: self.total.as_str().into(),
            detail: self.detail.as_str().into(),
            frac: self.frac,
            has_icon: icon.is_some(),
            icon: icon.unwrap_or_default(),
            initial: initials(&self.name).into(),
            glyph: self.glyph.into(),
            tint: slint::Color::from_rgb_u8(r, g, b),
            tint2: slint::Color::from_rgb_u8(r2, g2, b2),
            system: self.system,
        }
    }
}

fn app_rows(list: &[AppUsage], lang: i32, icons: &mut IconCache) -> Vec<AppItem> {
    let max = list.iter().map(|a| a.bytes.total()).max().unwrap_or(0);
    let bg = i18n::tr(lang).background;
    let t = i18n::tr(lang);
    let builtin = |key: &str| match key {
        AppId::SYSTEM => Some(t.app_system.to_string()),
        AppId::OTHER => Some(t.app_other.to_string()),
        AppId::HOTSPOT => Some(t.app_hotspot.to_string()),
        _ => None,
    };
    if icons.len() > ICON_CACHE_MAX {
        icons.clear();
    }
    list.iter()
        .map(|a| {
            let mut detail = format!("↓ {}   ↑ {}", fmt::bytes(a.bytes.rx), fmt::bytes(a.bytes.tx));
            if a.background.total() > 0 {
                detail += &format!("   · {bg} {}", fmt::bytes(a.background.total()));
            }
            let kinds: Vec<&str> = a
                .by_kind
                .iter()
                .filter(|k| k.bytes.total() > 0)
                .map(|k| kind_style(k.kind, lang).0)
                .collect();
            if !kinds.is_empty() {
                detail += &format!("   · {}", kinds.join(", "));
            }
            let (icon, store_name) = icons
                .entry(a.app.key.clone())
                .or_insert_with(|| {
                    (sys::app_icon(&a.app.key, ICON_PX).map(Arc::new), sys::app_display_name(&a.app.key))
                })
                .clone();
            AppItem {
                name: builtin(&a.app.key).or(store_name).unwrap_or_else(|| a.app.name.clone()),
                total: fmt::bytes(a.bytes.total()),
                detail,
                frac: frac(a.bytes.total(), max),
                icon,
                system: is_os_component(&a.app.key),
                glyph: match a.app.key.as_str() {
                    AppId::SYSTEM => "monitor",
                    AppId::OTHER => "globe",
                    AppId::HOTSPOT => "hotspot",
                    "os-history" => "bars",
                    _ => "",
                },
            }
        })
        .collect()
}

fn dashboard(q: DashQuery, icons: &mut IconCache) -> anyhow::Result<Dash> {
    let (range, step) = range_for(q.range_index, q.day_offset);
    let (summary, apps, nets) = if demo::scenario().is_some() {
        (demo::summary(range, step), demo::app_usage(q.filter.as_deref()), demo::net_usage())
    } else {
        let summary = match dw_ipc::call(&Request::Summary { range, step, tz_offset: tz_offset() })? {
            Response::Summary(s) => s,
            _ => Summary::default(),
        };
        let apps = match dw_ipc::call(&Request::Apps { range, network: q.filter.clone() })? {
            Response::Apps(a) => a,
            _ => vec![],
        };
        let nets = match dw_ipc::call(&Request::Networks { range, app: None })? {
            Response::Networks(n) => n,
            _ => vec![],
        };
        (summary, apps, nets)
    };

    let total = summary.total.total();
    let kinds = summary
        .by_kind
        .iter()
        .filter(|k| k.bytes.total() > 0)
        .map(|k| {
            let (label, color) = kind_style(k.kind, q.lang);
            KindRow { label: label.into(), color, value: fmt::bytes(k.bytes.total()).into(), frac: frac(k.bytes.total(), total) }
        })
        .collect();

    let bar_max = summary.series.iter().map(|p| p.bytes.total()).max().unwrap_or(0);
    let rx_max = summary.series.iter().map(|p| p.bytes.rx).max().unwrap_or(0);
    let tx_max = summary.series.iter().map(|p| p.bytes.tx).max().unwrap_or(0);
    let series_total = summary.series.iter().map(|p| p.bytes.total()).sum::<u64>();
    let hourly = step < 86_400;
    let bars: Vec<BarPoint> = summary
        .series
        .iter()
        .map(|p| {
            let t = Local.timestamp_opt(p.start, 0).single();
            let label = t.map(|t| t.format(if hourly { "%H:00" } else { "%d/%m" }).to_string()).unwrap_or_default();
            BarPoint {
                frac: frac(p.bytes.total(), bar_max),
                down: frac(p.bytes.rx, p.bytes.total()),
                rx_frac: frac(p.bytes.rx, rx_max),
                tx_frac: frac(p.bytes.tx, tx_max),
                share: share(p.bytes.total(), series_total).into(),
                empty: p.bytes.total() == 0,
                value: fmt::bytes(p.bytes.total()).into(),
                rx: fmt::bytes(p.bytes.rx).into(),
                tx: fmt::bytes(p.bytes.tx).into(),
                label: label.into(),
            }
        })
        .collect();
    let chart = chart_info(&summary.series, bar_max, rx_max, tx_max);

    let net_max = nets.iter().map(|n| n.bytes.total()).max().unwrap_or(0);
    let net_rows = nets
        .iter()
        .map(|n| {
            let (kind, color) = kind_style(n.network.kind, q.lang);
            let seen = Local
                .timestamp_opt(n.last_seen, 0)
                .single()
                .map(|t| t.format("%d/%m/%Y %H:%M").to_string())
                .unwrap_or_default();
            NetRow {
                id: n.network.id.as_str().into(),
                kind: kind.into(),
                glyph: net_glyph(n.network.kind).into(),
                color,
                name: n.network.name.as_str().into(),
                amount: fmt::bytes(n.bytes.total()).into(),
                total: format!("{}  (↓ {}  ↑ {})", fmt::bytes(n.bytes.total()), fmt::bytes(n.bytes.rx), fmt::bytes(n.bytes.tx)).into(),
                seen: seen.into(),
                frac: frac(n.bytes.total(), net_max),
                current: q.current.contains(&n.network.id),
            }
        })
        .collect();

    Ok(Dash {
        total: summary.total.clone(),
        chart,
        kinds,
        bars,
        top_apps: app_rows(&summary.top_apps[..summary.top_apps.len().min(5)], q.lang, icons),
        apps: app_rows(&apps, q.lang, icons),
        nets: net_rows,
        filter_ids: nets.iter().map(|n| (n.network.id.clone(), n.network.name.clone())).collect(),
    })
}

fn today_total() -> anyhow::Result<Bytes> {
    let m = midnight(now());
    let range = Range { start: m, end: m + 86_400 };
    if demo::scenario().is_some() {
        return Ok(demo::summary(range, 3600).total);
    }
    match dw_ipc::call(&Request::Summary { range, step: 86_400, tz_offset: tz_offset() })? {
        Response::Summary(s) => Ok(s.total),
        _ => Ok(Bytes::default()),
    }
}

fn post(f: impl FnOnce(&mut App) + Send + 'static) {
    let _ = slint::invoke_from_event_loop(move || with_app(f));
}

fn worker(rx: Receiver<Job>) {
    let mut icons = IconCache::new();
    let mut ticks = 0u64;
    let mut dark = None;
    while let Ok(job) = rx.recv() {
        match job {
            Job::Tick => {
                let status = if demo::scenario().is_some() {
                    demo::status()
                } else {
                    if let Some(pid) = sys::foreground_pid() {
                        // The daemon treats hints older than a few seconds as stale, so always resend.
                        let _ = dw_ipc::call(&Request::Foreground { pid });
                    }
                    match dw_ipc::call(&Request::Status) {
                        Ok(Response::Status(s)) => Ok(s),
                        Ok(_) => Err("unexpected response".to_string()),
                        Err(e) => Err(e.to_string()),
                    }
                };
                post(move |a| a.on_status(status));
                if ticks % sys::THEME_POLL_TICKS == 0 {
                    let d = sys::system_dark();
                    if d != dark {
                        dark = d;
                        post(move |a| a.on_system_dark(d.unwrap_or(false)));
                    }
                }
                ticks += 1;
            }
            Job::Today => {
                if let Ok(t) = today_total() {
                    post(move |a| a.on_today(t));
                }
            }
            Job::Dashboard(q) => {
                let r = dashboard(q, &mut icons).map_err(|e| e.to_string());
                post(move |a| a.on_dashboard(r));
            }
            Job::Rename { id, label } => {
                let _ = dw_ipc::call(&Request::RenameNetwork { id, label });
                post(|a| a.request_dashboard());
            }
        }
    }
}

// ---------------------------------------------------------------- app state

struct App {
    cfg: Config,
    tray: Tray,
    main: Option<MainWindow>,
    widget: Option<Widget>,
    jobs: Sender<Job>,
    icon: Image,
    status: Option<Status>,
    spark: VecDeque<u64>,
    today: Bytes,
    today_day: i64,
    today_known: bool,
    last_status: Instant,
    filter_ids: Vec<String>,
    tick: u64,
    dash_pending: bool,
    sys_dark: bool,
    apps_full: Vec<AppItem>,
    nets_full: Vec<NetRow>,
    apps_all: bool,
    nets_all: bool,
}

thread_local! {
    static APP: RefCell<Option<App>> = const { RefCell::new(None) };
}

/// Runs `f` with the app state; if the state is already borrowed (re-entrant
/// callback) the call is deferred to the next event-loop iteration.
fn with_app(f: impl FnOnce(&mut App) + 'static) {
    APP.with(|cell| match cell.try_borrow_mut() {
        Ok(mut g) => {
            if let Some(app) = g.as_mut() {
                f(app);
            }
        }
        Err(_) => slint::Timer::single_shot(Duration::ZERO, move || with_app(f)),
    });
}

fn model<T: Clone + 'static>(v: Vec<T>) -> ModelRc<T> {
    ModelRc::from(Rc::new(VecModel::from(v)))
}

impl App {
    fn lang(&self) -> i32 {
        self.cfg.lang()
    }

    fn dark(&self) -> bool {
        self.cfg.theme == 2 || (self.cfg.theme == 0 && self.sys_dark)
    }

    fn apply_theme(&self) {
        let d = self.dark();
        let theme = Some(if d { winit::window::Theme::Dark } else { winit::window::Theme::Light });
        if let Some(m) = &self.main {
            m.set_dark(d);
            m.window().with_winit_window(|w| w.set_theme(theme));
        }
        if let Some(w) = &self.widget {
            w.set_dark(d);
        }
    }

    fn on_system_dark(&mut self, d: bool) {
        self.sys_dark = d;
        self.apply_theme();
    }

    /// Pushes the app/network lists, collapsed unless the user asked for all rows.
    fn apply_lists(&self) {
        let Some(m) = &self.main else { return };
        let n = if self.apps_all { usize::MAX } else { APPS_FEW };
        m.set_apps_count(self.apps_full.len() as i32);
        m.set_apps_more(self.apps_full.len() > APPS_FEW);
        m.set_apps_all(self.apps_all);
        m.set_apps(model(self.apps_full.iter().take(n).map(AppItem::row).collect()));
        let n = if self.nets_all { usize::MAX } else { NETS_FEW };
        m.set_nets_count(self.nets_full.len() as i32);
        m.set_nets_more(self.nets_full.len() > NETS_FEW);
        m.set_nets_all(self.nets_all);
        m.set_nets(model(self.nets_full.iter().take(n).cloned().collect()));
    }

    fn state(&self) -> i32 {
        match &self.status {
            None => 1,
            Some(s) if !s.collecting => 2,
            Some(_) => 0,
        }
    }

    fn current_ids(&self) -> Vec<String> {
        self.status.as_ref().map(|s| s.current.iter().map(|n| n.id.clone()).collect()).unwrap_or_default()
    }

    fn current_name(&self) -> String {
        self.status
            .as_ref()
            .map(|s| s.current.iter().map(|n| n.name.as_str()).collect::<Vec<_>>().join(" + "))
            .unwrap_or_default()
    }

    fn on_tick(&mut self) {
        self.tick += 1;
        let _ = self.jobs.send(Job::Tick);
        let day = midnight(now());
        if self.widget.is_some() && (day != self.today_day || !self.today_known || self.tick % TODAY_EVERY == 0) {
            if day != self.today_day {
                self.today = Bytes::default();
                self.today_day = day;
            }
            let _ = self.jobs.send(Job::Today);
        }
        if self.main.as_ref().is_some_and(|m| m.window().is_visible()) && self.tick % DASH_EVERY == 0 {
            self.request_dashboard();
        }
        self.save_widget_pos();
    }

    fn on_status(&mut self, status: Result<Status, String>) {
        let dt = self.last_status.elapsed().as_secs_f64().min(10.0);
        self.last_status = Instant::now();
        let was_offline = self.status.is_none();
        self.status = status.ok();
        let rate = self.status.as_ref().map(|s| s.rate.clone()).unwrap_or_default();
        self.today.rx += (rate.rx as f64 * dt) as u64;
        self.today.tx += (rate.tx as f64 * dt) as u64;
        if self.spark.len() >= SPARK_LEN {
            self.spark.pop_front();
        }
        self.spark.push_back(rate.total());
        if was_offline && self.status.is_some() {
            self.today_known = false;
            if self.main.is_some() {
                self.request_dashboard();
            }
        }
        self.apply_status();
    }

    fn apply_status(&self) {
        let state = self.state();
        let net = self.current_name();
        let rate = self.status.as_ref().map(|s| s.rate.clone()).unwrap_or_default();
        let (down, up) = if state == 1 { ("-".to_string(), "-".to_string()) } else { (fmt::rate(rate.rx), fmt::rate(rate.tx)) };
        let tip = match state {
            1 => "Data Watch".to_string(),
            _ => format!("Data Watch\n{}\n↓ {down}  ↑ {up}", if net.is_empty() { "-" } else { &net }),
        };
        self.tray.set_tip(tip.into());

        if let Some(m) = &self.main {
            m.set_state(state);
            m.set_error(self.status.as_ref().and_then(|s| s.error.clone()).unwrap_or_default().into());
            m.set_current_net(net.as_str().into());
            m.set_rate_down(down.as_str().into());
            m.set_rate_up(up.as_str().into());
            let info = self.status.as_ref().map(|s| {
                let since = Local.timestamp_opt(s.started, 0).single().map(|t| t.format("%d/%m/%Y %H:%M").to_string()).unwrap_or_default();
                format!("{} v{} · {} · {}", i18n::tr(self.lang()).service_name, s.version, s.os, since)
            });
            m.set_service_info(info.unwrap_or_default().into());
        }
        if let Some(w) = &self.widget {
            w.set_ok(state == 0);
            w.set_net(net.into());
            w.set_down(down.into());
            w.set_up(up.into());
            if self.today_known {
                w.set_today(fmt::bytes(self.today.total()).into());
            }
            let max = self.spark.iter().copied().max().unwrap_or(0);
            let v: Vec<f32> = self.spark.iter().map(|&r| frac(r, max)).collect();
            w.set_spark(model(v));
        }
    }

    fn on_today(&mut self, t: Bytes) {
        self.today = t;
        self.today_known = true;
        self.today_day = midnight(now());
        self.last_status = Instant::now();
        if let Some(w) = &self.widget {
            w.set_today(fmt::bytes(self.today.total()).into());
        }
    }

    fn request_dashboard(&mut self) {
        let Some(m) = &self.main else { return };
        if self.dash_pending {
            return;
        }
        self.dash_pending = true;
        let idx = m.get_net_filter().max(0) as usize;
        let filter = idx.checked_sub(1).and_then(|i| self.filter_ids.get(i).cloned());
        let _ = self.jobs.send(Job::Dashboard(DashQuery {
            range_index: m.get_range_index(),
            day_offset: m.get_day_offset(),
            filter,
            lang: self.lang(),
            current: self.current_ids(),
        }));
    }

    fn on_dashboard(&mut self, r: Result<Dash, String>) {
        self.dash_pending = false;
        let Some(m) = &self.main else { return };
        let Ok(d) = r else { return };
        m.set_total(fmt::bytes(d.total.total()).into());
        m.set_chart(d.chart);
        m.set_total_down(fmt::bytes(d.total.rx).into());
        m.set_total_up(fmt::bytes(d.total.tx).into());
        m.set_kinds(model(d.kinds));
        m.set_bars(model(d.bars));
        m.set_top_apps(model(d.top_apps.iter().map(AppItem::row).collect()));
        m.set_top_nets(model(d.nets.iter().take(5).cloned().collect()));
        self.apps_full = d.apps;
        self.nets_full = d.nets;
        self.apply_lists();
        let Some(m) = &self.main else { return };

        // Keep the selected network filter stable when the list changes.
        let selected = (m.get_net_filter().max(0) as usize).checked_sub(1).and_then(|i| self.filter_ids.get(i).cloned());
        self.filter_ids = d.filter_ids.iter().map(|(id, _)| id.clone()).collect();
        let all = i18n::tr(self.lang()).all_nets;
        let names: Vec<SharedString> =
            std::iter::once(all.into()).chain(d.filter_ids.iter().map(|(_, n)| n.as_str().into())).collect();
        let same = {
            let old = m.get_net_filter_names();
            old.row_count() == names.len() && names.iter().enumerate().all(|(i, n)| old.row_data(i).as_ref() == Some(n))
        };
        if !same {
            m.set_net_filter_names(model(names));
        }
        let idx = selected.as_ref().and_then(|s| self.filter_ids.iter().position(|i| i == s)).map(|i| i as i32 + 1).unwrap_or(0);
        if idx != m.get_net_filter() {
            m.set_net_filter(idx);
            if selected.is_some() && idx == 0 {
                self.request_dashboard();
            }
        }
    }

    fn open_main(&mut self) {
        if let Some(m) = &self.main {
            let _ = m.show();
            m.window().with_winit_window(|w| {
                w.set_minimized(false);
                w.focus_window();
            });
            return;
        }
        let m = match MainWindow::new() {
            Ok(m) => m,
            Err(_) => return,
        };
        i18n::apply(&m.global::<L>(), &i18n::tr(self.lang()));
        m.set_lang_names(model(i18n::LANGS.iter().map(|s| SharedString::from(*s)).collect()));
        m.set_lang_index(self.lang());
        m.set_theme_mode(self.cfg.theme);
        m.set_dark(self.dark());
        m.set_app_icon(self.icon.clone());
        self.apps_all = false;
        self.nets_all = false;
        m.set_autostart(self.cfg.autostart);
        m.set_autostart_notice(self.cfg.autostart && !self.cfg.autostart_notice_shown && demo::scenario().is_none());
        m.set_fg_supported(sys::foreground_supported());
        m.on_dismiss_notice(|| {
            with_app(|a| {
                a.cfg.autostart_notice_shown = true;
                config::save(&a.cfg);
                if let Some(m) = &a.main {
                    m.set_autostart_notice(false);
                }
            })
        });
        m.set_widget_on(self.widget.is_some());
        m.set_max_day_offset(MAX_DAY_OFFSET);
        m.set_day_label(day_label(0, self.lang()).into());
        m.on_refresh(|| with_app(|a| a.request_dashboard()));
        m.on_set_day(|off| with_app(move |a| a.set_day(off)));
        m.on_pick_bar(|i| {
            with_app(move |a| {
                let Some(m) = &a.main else { return };
                let off = match m.get_range_index() {
                    1 => 6 - i,
                    2 => 29 - i,
                    3 => 89 - i,
                    4 => Local::now().day0() as i32 - i,
                    _ => return,
                };
                m.set_range_index(0);
                a.set_day(off);
            })
        });
        m.on_rename_network(|id, label| {
            with_app(move |a| {
                let label = label.trim();
                let label = (!label.is_empty()).then(|| label.to_string());
                let _ = a.jobs.send(Job::Rename { id: id.to_string(), label });
            })
        });
        m.on_set_autostart(|on| {
            with_app(move |a| {
                a.cfg.autostart = on;
                let _ = sys::set_autostart(on);
                config::save(&a.cfg);
            })
        });
        m.on_set_widget(|on| with_app(move |a| a.set_widget(on)));
        m.on_set_lang(|l| with_app(move |a| a.set_lang(l)));
        m.on_set_theme(|t| {
            with_app(move |a| {
                a.cfg.theme = t.clamp(0, 2);
                config::save(&a.cfg);
                a.apply_theme();
            })
        });
        m.on_toggle_apps(|| {
            with_app(|a| {
                a.apps_all = !a.apps_all;
                a.apply_lists();
            })
        });
        m.on_toggle_nets(|| {
            with_app(|a| {
                a.nets_all = !a.nets_all;
                a.apply_lists();
            })
        });
        m.window().on_close_requested(|| {
            // Destroy the window instead of hiding it so its memory is released.
            slint::Timer::single_shot(Duration::ZERO, || with_app(|a| a.main = None));
            CloseRequestResponse::HideWindow
        });
        let _ = m.show();
        self.main = Some(m);
        self.filter_ids.clear();
        self.apply_status();
        self.request_dashboard();
        slint::Timer::single_shot(Duration::from_millis(50), || {
            with_app(|a| {
                a.apply_theme();
                a.fit_main()
            })
        });
    }

    /// Shrinks and centres the main window when it does not fit the monitor (small/high-DPI screens).
    fn fit_main(&mut self) {
        let Some(m) = &self.main else { return };
        m.window().with_winit_window(|w| {
            let Some(mon) = w.current_monitor().or_else(|| w.primary_monitor()) else { return };
            let (mp, ms, s) = (mon.position(), mon.size(), w.outer_size());
            let (maxw, maxh) = (ms.width * 92 / 100, ms.height * 88 / 100);
            if s.width > maxw || s.height > maxh {
                let (nw, nh) = (s.width.min(maxw), s.height.min(maxh));
                let _ = w.request_inner_size(winit::dpi::PhysicalSize::new(nw, nh));
                w.set_outer_position(winit::dpi::PhysicalPosition::new(
                    mp.x + (ms.width as i32 - nw as i32) / 2,
                    mp.y + (ms.height as i32 - nh as i32) / 3,
                ));
            }
        });
    }

    fn set_day(&mut self, off: i32) {
        let Some(m) = &self.main else { return };
        let off = off.clamp(0, MAX_DAY_OFFSET);
        m.set_day_offset(off);
        m.set_day_label(day_label(off, self.lang()).into());
        // A changed query must not be dropped because an older one is still in flight.
        self.dash_pending = false;
        self.request_dashboard();
    }

    fn set_lang(&mut self, lang: i32) {
        self.cfg.lang = Some(lang);
        config::save(&self.cfg);
        let t = i18n::tr(lang);
        i18n::apply(&self.tray.global::<L>(), &t);
        if let Some(m) = &self.main {
            i18n::apply(&m.global::<L>(), &t);
            m.set_lang_index(lang);
            m.set_day_label(day_label(m.get_day_offset(), lang).into());
        }
        if let Some(w) = &self.widget {
            i18n::apply(&w.global::<L>(), &t);
        }
        self.apply_status();
        self.request_dashboard();
    }

    fn set_widget(&mut self, on: bool) {
        self.cfg.show_widget = on;
        config::save(&self.cfg);
        if on {
            self.show_widget();
        } else {
            self.save_widget_pos();
            // A shown Slint window stays alive until hidden, so hide before dropping.
            if let Some(w) = self.widget.take() {
                let _ = w.hide();
            }
        }
        self.tray.set_widget_on(self.widget.is_some());
        if let Some(m) = &self.main {
            m.set_widget_on(self.widget.is_some());
        }
    }

    fn show_widget(&mut self) {
        if self.widget.is_some() {
            return;
        }
        let Ok(w) = Widget::new() else { return };
        i18n::apply(&w.global::<L>(), &i18n::tr(self.lang()));
        w.set_dark(self.dark());
        w.set_app_icon(self.icon.clone());
        let weak = w.as_weak();
        w.on_drag(move || {
            if let Some(w) = weak.upgrade() {
                w.window().with_winit_window(|ww| {
                    let _ = ww.drag_window();
                });
            }
        });
        w.on_open(|| with_app(|a| a.open_main()));
        w.on_hide_widget(|| with_app(|a| a.set_widget(false)));
        w.window().on_close_requested(|| {
            slint::Timer::single_shot(Duration::ZERO, || with_app(|a| a.set_widget(false)));
            CloseRequestResponse::HideWindow
        });
        if let Some((x, y)) = self.cfg.widget_pos {
            w.window().set_position(slint::PhysicalPosition::new(x, y));
        }
        let _ = w.show();
        self.widget = Some(w);
        self.today_known = false;
        self.apply_status();
        let _ = self.jobs.send(Job::Today);
        // The native window may be created lazily, so pin it once the loop has run.
        slint::Timer::single_shot(Duration::from_millis(200), || with_app(|a| a.pin_widget()));
    }

    fn pin_widget(&mut self) {
        let Some(w) = &self.widget else { return };
        let has_pos = self.cfg.widget_pos.is_some();
        let done = w.window().with_winit_window(|ww| {
            sys::pin(ww);
            if !has_pos {
                if let Some(mon) = ww.current_monitor().or_else(|| ww.primary_monitor()) {
                    let (p, s) = (mon.position(), mon.size());
                    let size = ww.outer_size();
                    let margin = (24.0 * mon.scale_factor()) as i32;
                    let x = p.x + s.width as i32 - size.width as i32 - margin;
                    let y = p.y + margin * 2;
                    return Some((x, y));
                }
            }
            None
        });
        match done {
            None => slint::Timer::single_shot(Duration::from_millis(300), || with_app(|a| a.pin_widget())),
            Some(Some((x, y))) => {
                w.window().set_position(slint::PhysicalPosition::new(x, y));
                self.cfg.widget_pos = Some((x, y));
                config::save(&self.cfg);
            }
            Some(None) => {}
        }
    }

    fn save_widget_pos(&mut self) {
        let Some(w) = &self.widget else { return };
        let p = w.window().position();
        let pos = Some((p.x, p.y));
        if self.cfg.widget_pos.is_some() && pos != self.cfg.widget_pos {
            self.cfg.widget_pos = pos;
            config::save(&self.cfg);
        }
    }

    fn quit(&mut self) {
        self.save_widget_pos();
        config::save(&self.cfg);
        if let Some(w) = self.widget.take() {
            let _ = w.hide();
        }
        if let Some(m) = self.main.take() {
            let _ = m.hide();
        }
        let _ = self.tray.hide();
        let _ = slint::quit_event_loop();
    }
}

fn main() -> anyhow::Result<()> {
    let args: Vec<String> = std::env::args().collect();
    let background = args.iter().any(|a| a == "--background");
    let demo_arg = args.iter().position(|a| a == "--demo").map(|i| args.get(i + 1).cloned().unwrap_or_else(|| "normal".into()));
    demo::init(demo_arg);
    let snap = snapshot::Plan::from_args(&args);
    // Demo/snapshot instances run beside the real app, so they skip the single-instance lock.
    let lock = if demo::scenario().is_some() { None } else { Some(sys::single_instance()) };
    let lock = match lock {
        Some(None) => return Ok(()),
        Some(Some(l)) => Some(l),
        None => None,
    };

    let (mut cfg, first_run) = config::load();
    if demo::scenario().is_some() {
        cfg.show_widget = false;
    } else if first_run {
        let _ = sys::set_autostart(cfg.autostart);
        config::save(&cfg);
    }

    let icon = Image::from_rgba8(fmt::icon(64));
    let tray = Tray::new()?;
    i18n::apply(&tray.global::<L>(), &i18n::tr(cfg.lang()));
    tray.set_img(icon.clone());
    tray.set_widget_on(cfg.show_widget);
    tray.on_open(|| with_app(|a| a.open_main()));
    tray.on_toggle_widget(|| with_app(|a| a.set_widget(a.widget.is_none())));
    tray.on_quit(|| with_app(|a| a.quit()));
    tray.show()?;

    let (jobs, rx) = mpsc::channel();
    std::thread::Builder::new().name("ipc".into()).stack_size(256 * 1024).spawn(move || worker(rx))?;

    let want_widget = cfg.show_widget;
    APP.with(|cell| {
        *cell.borrow_mut() = Some(App {
            cfg,
            tray,
            main: None,
            widget: None,
            jobs,
            icon,
            status: None,
            spark: VecDeque::with_capacity(SPARK_LEN),
            today: Bytes::default(),
            today_day: midnight(now()),
            today_known: false,
            last_status: Instant::now(),
            filter_ids: vec![],
            tick: 0,
            dash_pending: false,
            sys_dark: sys::system_dark().unwrap_or(false),
            apps_full: vec![],
            nets_full: vec![],
            apps_all: false,
            nets_all: false,
        })
    });

    if let Some(lock) = lock {
        sys::listen(lock, || {
            let _ = slint::invoke_from_event_loop(|| with_app(|a| a.open_main()));
        });
    }

    let snapping = snap.is_some();
    with_app(move |a| {
        if want_widget {
            a.show_widget();
        }
        if !snapping && !background {
            a.open_main();
        }
        a.on_tick();
    });
    if let Some(plan) = snap {
        snapshot::run(plan);
    }

    let timer = slint::Timer::default();
    timer.start(slint::TimerMode::Repeated, TICK, || with_app(|a| a.on_tick()));

    slint::run_event_loop_until_quit()?;
    drop(timer);
    APP.with(|cell| cell.borrow_mut().take());
    Ok(())
}
