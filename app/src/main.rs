#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

mod config;
mod fmt;
mod sys;

use std::cell::RefCell;
use std::collections::VecDeque;
use std::rc::Rc;
use std::sync::mpsc::{self, Receiver, Sender};
use std::time::{Duration, Instant};

use chrono::{Datelike, Local, TimeZone};
use dw_core::{AppUsage, Bytes, NetKind, Range, Summary};
use dw_ipc::{Request, Response, Status};
use slint::winit_030::{winit, WinitWindowAccessor};
use slint::{CloseRequestResponse, ComponentHandle, Image, Model, ModelRc, SharedString, VecModel};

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
    peak: String,
    kinds: Vec<KindRow>,
    bars: Vec<BarPoint>,
    top_apps: Vec<AppRow>,
    apps: Vec<AppRow>,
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
    let id = lang == 1;
    let date = Local::now().date_naive() - chrono::Days::new(days.max(0) as u64);
    let rel = match days {
        0 => Some(if id { "Hari ini" } else { "Today" }),
        1 => Some(if id { "Kemarin" } else { "Yesterday" }),
        _ => None,
    };
    const DAYS_ID: [&str; 7] = ["Sen", "Sel", "Rab", "Kam", "Jum", "Sab", "Min"];
    const DAYS_EN: [&str; 7] = ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"];
    let wd = date.weekday().num_days_from_monday() as usize;
    let d = format!("{}, {}", if id { DAYS_ID[wd] } else { DAYS_EN[wd] }, date.format("%d/%m/%Y"));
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

fn kind_style(kind: NetKind, lang: i32) -> (&'static str, slint::Color) {
    let id = lang == 1;
    match kind {
        NetKind::Wifi => ("Wi-Fi", slint::Color::from_rgb_u8(0x2F, 0x6B, 0xFF)),
        NetKind::Ethernet => ("LAN", slint::Color::from_rgb_u8(0x10, 0xB9, 0x81)),
        NetKind::Cellular => (if id { "Tethering/Seluler" } else { "Tethering/Cellular" }, slint::Color::from_rgb_u8(0xF5, 0x9E, 0x0B)),
        NetKind::Vpn => ("VPN", slint::Color::from_rgb_u8(0x8B, 0x5C, 0xF6)),
        NetKind::Other => (if id { "Lainnya" } else { "Other" }, slint::Color::from_rgb_u8(0x94, 0xA3, 0xB8)),
    }
}

fn frac(v: u64, max: u64) -> f32 {
    if max == 0 { 0.0 } else { (v as f64 / max as f64) as f32 }
}

fn app_rows(list: &[AppUsage], lang: i32) -> Vec<AppRow> {
    let max = list.iter().map(|a| a.bytes.total()).max().unwrap_or(0);
    let bg = if lang == 1 { "latar belakang" } else { "background" };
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
            AppRow {
                name: a.app.name.as_str().into(),
                total: fmt::bytes(a.bytes.total()).into(),
                detail: detail.into(),
                frac: frac(a.bytes.total(), max),
            }
        })
        .collect()
}

fn dashboard(q: DashQuery) -> anyhow::Result<Dash> {
    let (range, step) = range_for(q.range_index, q.day_offset);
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
    let hourly = step < 86_400;
    let bars = summary
        .series
        .iter()
        .map(|p| {
            let t = Local.timestamp_opt(p.start, 0).single();
            let label = t.map(|t| t.format(if hourly { "%H:00" } else { "%d/%m" }).to_string()).unwrap_or_default();
            BarPoint {
                frac: frac(p.bytes.total(), bar_max),
                empty: p.bytes.total() == 0,
                tip: format!(
                    "{label} · {}  (↓ {}  ↑ {})",
                    fmt::bytes(p.bytes.total()),
                    fmt::bytes(p.bytes.rx),
                    fmt::bytes(p.bytes.tx)
                )
                .into(),
                label: label.into(),
            }
        })
        .collect();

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
                color,
                name: n.network.name.as_str().into(),
                total: format!("{}  (↓ {}  ↑ {})", fmt::bytes(n.bytes.total()), fmt::bytes(n.bytes.rx), fmt::bytes(n.bytes.tx)).into(),
                seen: seen.into(),
                frac: frac(n.bytes.total(), net_max),
                current: q.current.contains(&n.network.id),
            }
        })
        .collect();

    Ok(Dash {
        total: summary.total.clone(),
        peak: if bar_max > 0 { fmt::bytes(bar_max) } else { String::new() },
        kinds,
        bars,
        top_apps: app_rows(&summary.top_apps, q.lang),
        apps: app_rows(&apps, q.lang),
        nets: net_rows,
        filter_ids: nets.iter().map(|n| (n.network.id.clone(), n.network.name.clone())).collect(),
    })
}

fn today_total() -> anyhow::Result<Bytes> {
    let m = midnight(now());
    let range = Range { start: m, end: m + 86_400 };
    match dw_ipc::call(&Request::Summary { range, step: 86_400, tz_offset: tz_offset() })? {
        Response::Summary(s) => Ok(s.total),
        _ => Ok(Bytes::default()),
    }
}

fn post(f: impl FnOnce(&mut App) + Send + 'static) {
    let _ = slint::invoke_from_event_loop(move || with_app(f));
}

fn worker(rx: Receiver<Job>) {
    while let Ok(job) = rx.recv() {
        match job {
            Job::Tick => {
                if let Some(pid) = sys::foreground_pid() {
                    // The daemon treats hints older than a few seconds as stale, so always resend.
                    let _ = dw_ipc::call(&Request::Foreground { pid });
                }
                let status = match dw_ipc::call(&Request::Status) {
                    Ok(Response::Status(s)) => Ok(s),
                    Ok(_) => Err("unexpected response".to_string()),
                    Err(e) => Err(e.to_string()),
                };
                post(move |a| a.on_status(status));
            }
            Job::Today => {
                if let Ok(t) = today_total() {
                    post(move |a| a.on_today(t));
                }
            }
            Job::Dashboard(q) => {
                let r = dashboard(q).map_err(|e| e.to_string());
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
                format!("Data Watch service v{} · {} · {}", s.version, s.os, since)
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
        m.set_peak(d.peak.into());
        m.set_total_down(fmt::bytes(d.total.rx).into());
        m.set_total_up(fmt::bytes(d.total.tx).into());
        m.set_kinds(model(d.kinds));
        m.set_bars(model(d.bars));
        m.set_top_apps(model(d.top_apps));
        m.set_apps(model(d.apps));
        m.set_nets(model(d.nets));

        // Keep the selected network filter stable when the list changes.
        let selected = (m.get_net_filter().max(0) as usize).checked_sub(1).and_then(|i| self.filter_ids.get(i).cloned());
        self.filter_ids = d.filter_ids.iter().map(|(id, _)| id.clone()).collect();
        let all = if self.lang() == 1 { "Semua jaringan" } else { "All networks" };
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
        m.global::<L>().set_lang(self.lang());
        m.set_app_icon(self.icon.clone());
        m.set_autostart(self.cfg.autostart);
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
        slint::Timer::single_shot(Duration::from_millis(50), || with_app(|a| a.fit_main()));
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
        self.tray.global::<L>().set_lang(lang);
        if let Some(m) = &self.main {
            m.global::<L>().set_lang(lang);
            m.set_day_label(day_label(m.get_day_offset(), lang).into());
        }
        if let Some(w) = &self.widget {
            w.global::<L>().set_lang(lang);
        }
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
        w.global::<L>().set_lang(self.lang());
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
    let background = std::env::args().any(|a| a == "--background");
    let Some(lock) = sys::single_instance() else {
        return Ok(());
    };

    let (cfg, first_run) = config::load();
    if first_run {
        let _ = sys::set_autostart(cfg.autostart);
        config::save(&cfg);
    }

    let icon = Image::from_rgba8(fmt::icon(64));
    let tray = Tray::new()?;
    tray.global::<L>().set_lang(cfg.lang());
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
        })
    });

    sys::listen(lock, || {
        let _ = slint::invoke_from_event_loop(|| with_app(|a| a.open_main()));
    });

    with_app(move |a| {
        if want_widget {
            a.show_widget();
        }
        if !background {
            a.open_main();
        }
        a.on_tick();
    });

    let timer = slint::Timer::default();
    timer.start(slint::TimerMode::Repeated, TICK, || with_app(|a| a.on_tick()));

    slint::run_event_loop_until_quit()?;
    drop(timer);
    APP.with(|cell| cell.borrow_mut().take());
    Ok(())
}
