use std::collections::HashMap;
use std::path::Path;

use anyhow::{Context, Result};
use rusqlite::{params, Connection, OptionalExtension};

use crate::model::*;

/// Key of one stored row: (UTC hour, app key, network id).
pub type UsageKey = (i64, String, String);

pub struct Store {
    conn: Connection,
}

impl Store {
    pub fn open(path: &Path) -> Result<Self> {
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir).with_context(|| format!("create {}", dir.display()))?;
        }
        let conn = Connection::open(path).with_context(|| format!("open {}", path.display()))?;
        Self::init(conn)
    }

    pub fn open_in_memory() -> Result<Self> {
        Self::init(Connection::open_in_memory()?)
    }

    fn init(conn: Connection) -> Result<Self> {
        // The daemon and the one-off history import may write at the same time.
        conn.busy_timeout(std::time::Duration::from_secs(10))?;
        // Small page cache keeps the daemon's memory footprint low.
        conn.execute_batch(
            "PRAGMA journal_mode=WAL;
             PRAGMA synchronous=NORMAL;
             PRAGMA cache_size=-512;
             PRAGMA foreign_keys=OFF;
             CREATE TABLE IF NOT EXISTS meta(
                 k TEXT PRIMARY KEY,
                 v INTEGER NOT NULL
             ) WITHOUT ROWID;
             CREATE TABLE IF NOT EXISTS apps(
                 key TEXT PRIMARY KEY,
                 name TEXT NOT NULL
             ) WITHOUT ROWID;
             CREATE TABLE IF NOT EXISTS networks(
                 id TEXT PRIMARY KEY,
                 kind TEXT NOT NULL,
                 name TEXT NOT NULL,
                 label TEXT,
                 last_seen INTEGER NOT NULL DEFAULT 0
             ) WITHOUT ROWID;
             CREATE TABLE IF NOT EXISTS usage(
                 hour INTEGER NOT NULL,
                 app TEXT NOT NULL,
                 network TEXT NOT NULL,
                 rx INTEGER NOT NULL DEFAULT 0,
                 tx INTEGER NOT NULL DEFAULT 0,
                 rx_bg INTEGER NOT NULL DEFAULT 0,
                 tx_bg INTEGER NOT NULL DEFAULT 0,
                 PRIMARY KEY(hour, app, network)
             ) WITHOUT ROWID;
             CREATE INDEX IF NOT EXISTS usage_network ON usage(network, hour);
             CREATE INDEX IF NOT EXISTS usage_app ON usage(app, hour);
             PRAGMA user_version=1;",
        )?;
        // Databases from before the meta table: live data starts at the oldest row.
        conn.execute(
            "INSERT OR IGNORE INTO meta(k, v) SELECT 'first_live', hour FROM usage ORDER BY hour LIMIT 1",
            [],
        )?;
        Ok(Store { conn })
    }

    pub fn meta(&self, key: &str) -> Result<Option<i64>> {
        Ok(self.conn.query_row("SELECT v FROM meta WHERE k=?1", [key], |r| r.get(0)).optional()?)
    }

    /// Imports usage the OS recorded before this app started counting. Only periods
    /// before the first live hour are kept so nothing is counted twice, and existing
    /// imported rows are overwritten so running it again is harmless.
    pub fn import_history(&mut self, rows: &[crate::HistRow], now: i64) -> Result<usize> {
        let tx = self.conn.transaction()?;
        tx.execute("INSERT OR IGNORE INTO meta(k, v) VALUES('first_live', ?1)", [crate::hour_of(now)])?;
        let cutoff: i64 = tx.query_row("SELECT v FROM meta WHERE k='first_live'", [], |r| r.get(0))?;
        let mut merged: HashMap<UsageKey, (u64, u64)> = HashMap::new();
        {
            let mut app_stmt = tx.prepare_cached("INSERT OR IGNORE INTO apps(key, name) VALUES(?1, ?2)")?;
            let mut net_stmt = tx.prepare_cached(
                "INSERT INTO networks(id, kind, name, last_seen) VALUES(?1, ?2, ?3, ?4)
                 ON CONFLICT(id) DO UPDATE SET last_seen=MAX(last_seen, excluded.last_seen)",
            )?;
            for r in rows.iter().filter(|r| r.hour < cutoff) {
                let hour = crate::hour_of(r.hour);
                app_stmt.execute(params![r.app.key, r.app.name])?;
                net_stmt.execute(params![r.network.id, r.network.kind.as_str(), r.network.name, hour])?;
                let e = merged.entry((hour, r.app.key.clone(), r.network.id.clone())).or_default();
                e.0 += r.rx;
                e.1 += r.tx;
            }
            let mut usage_stmt = tx.prepare_cached(
                "INSERT INTO usage(hour, app, network, rx, tx) VALUES(?1, ?2, ?3, ?4, ?5)
                 ON CONFLICT(hour, app, network) DO UPDATE SET rx=excluded.rx, tx=excluded.tx",
            )?;
            for ((hour, app, net), (rx, txb)) in &merged {
                usage_stmt.execute(params![hour, app, net, *rx as i64, *txb as i64])?;
            }
        }
        tx.execute("INSERT OR REPLACE INTO meta(k, v) VALUES('os_import', ?1)", [now])?;
        tx.commit()?;
        Ok(merged.len())
    }

    /// Writes a batch of increments together with the apps and networks they reference.
    pub fn record(
        &mut self,
        apps: &[AppId],
        networks: &[(NetworkInfo, i64)],
        deltas: &HashMap<UsageKey, Delta>,
    ) -> Result<()> {
        let tx = self.conn.transaction()?;
        if let Some(first) = deltas.keys().map(|k| k.0).min() {
            tx.execute("INSERT OR IGNORE INTO meta(k, v) VALUES('first_live', ?1)", [first])?;
        }
        {
            let mut app_stmt = tx.prepare_cached(
                "INSERT INTO apps(key, name) VALUES(?1, ?2)
                 ON CONFLICT(key) DO UPDATE SET name=excluded.name",
            )?;
            for app in apps {
                app_stmt.execute(params![app.key, app.name])?;
            }
            let mut net_stmt = tx.prepare_cached(
                "INSERT INTO networks(id, kind, name, last_seen) VALUES(?1, ?2, ?3, ?4)
                 ON CONFLICT(id) DO UPDATE SET kind=excluded.kind, name=excluded.name,
                   last_seen=MAX(last_seen, excluded.last_seen)",
            )?;
            for (net, seen) in networks {
                net_stmt.execute(params![net.id, net.kind.as_str(), net.name, seen])?;
            }
            let mut usage_stmt = tx.prepare_cached(
                "INSERT INTO usage(hour, app, network, rx, tx, rx_bg, tx_bg)
                 VALUES(?1, ?2, ?3, ?4, ?5, ?6, ?7)
                 ON CONFLICT(hour, app, network) DO UPDATE SET
                   rx=rx+excluded.rx, tx=tx+excluded.tx,
                   rx_bg=rx_bg+excluded.rx_bg, tx_bg=tx_bg+excluded.tx_bg",
            )?;
            for ((hour, app, net), d) in deltas {
                usage_stmt.execute(params![
                    hour,
                    app,
                    net,
                    d.bytes.rx as i64,
                    d.bytes.tx as i64,
                    d.background.rx as i64,
                    d.background.tx as i64
                ])?;
            }
        }
        tx.commit()?;
        Ok(())
    }

    /// Deletes usage older than [`crate::RETENTION_DAYS`].
    pub fn prune(&self, now: i64) -> Result<usize> {
        let cutoff = now - crate::RETENTION_DAYS * 86_400;
        let n = self.conn.execute("DELETE FROM usage WHERE hour < ?1", [cutoff])?;
        self.conn.execute(
            "DELETE FROM apps WHERE key NOT IN (SELECT DISTINCT app FROM usage)",
            [],
        )?;
        Ok(n)
    }

    /// Sets a user label for a network; `None` or empty restores the detected name.
    pub fn rename_network(&self, id: &str, label: Option<&str>) -> Result<bool> {
        let label = label.map(str::trim).filter(|s| !s.is_empty());
        Ok(self.conn.execute("UPDATE networks SET label=?2 WHERE id=?1", params![id, label])? > 0)
    }

    pub fn network(&self, id: &str) -> Result<Option<NetworkInfo>> {
        Ok(self
            .conn
            .query_row(
                "SELECT id, kind, COALESCE(label, name) FROM networks WHERE id=?1",
                [id],
                |r| {
                    Ok(NetworkInfo {
                        id: r.get(0)?,
                        kind: NetKind::parse(&r.get::<_, String>(1)?),
                        name: r.get(2)?,
                    })
                },
            )
            .optional()?)
    }

    /// Totals, split per network kind, top apps and a time series bucketed by
    /// `step` seconds aligned to local time via `tz_offset` (seconds east of UTC).
    pub fn summary(&self, range: Range, step: i64, tz_offset: i64, top_n: usize) -> Result<Summary> {
        let step = step.max(3600);
        let mut by_kind: HashMap<NetKind, Bytes> = HashMap::new();
        let mut stmt = self.conn.prepare_cached(
            "SELECT n.kind, SUM(u.rx), SUM(u.tx) FROM usage u
             JOIN networks n ON n.id = u.network
             WHERE u.hour >= ?1 AND u.hour < ?2 GROUP BY n.kind",
        )?;
        let rows = stmt.query_map([range.start, range.end], |r| {
            Ok((r.get::<_, String>(0)?, r.get::<_, i64>(1)?, r.get::<_, i64>(2)?))
        })?;
        for row in rows {
            let (kind, rx, tx) = row?;
            let b = by_kind.entry(NetKind::parse(&kind)).or_default();
            b.rx += rx as u64;
            b.tx += tx as u64;
        }
        let total = by_kind.values().fold(Bytes::default(), |a, b| Bytes { rx: a.rx + b.rx, tx: a.tx + b.tx });
        let by_kind = NetKind::ALL
            .iter()
            .filter_map(|k| by_kind.get(k).map(|b| KindUsage { kind: *k, bytes: b.clone() }))
            .collect();

        let mut points: HashMap<i64, Bytes> = HashMap::new();
        let mut stmt = self.conn.prepare_cached(
            "SELECT ((hour + ?3) / ?4) * ?4 - ?3 AS b, SUM(rx), SUM(tx) FROM usage
             WHERE hour >= ?1 AND hour < ?2 GROUP BY b",
        )?;
        let rows = stmt.query_map(params![range.start, range.end, tz_offset, step], |r| {
            Ok((r.get::<_, i64>(0)?, r.get::<_, i64>(1)?, r.get::<_, i64>(2)?))
        })?;
        for row in rows {
            let (b, rx, tx) = row?;
            points.insert(b, Bytes { rx: rx as u64, tx: tx as u64 });
        }
        let mut series = Vec::new();
        let mut t = (range.start + tz_offset).div_euclid(step) * step - tz_offset;
        while t < range.end && series.len() < 400 {
            series.push(SeriesPoint { start: t, bytes: points.remove(&t).unwrap_or_default() });
            t += step;
        }

        let mut top_apps = self.apps(range, None)?;
        top_apps.truncate(top_n);
        Ok(Summary { total, by_kind, top_apps, series })
    }

    /// Usage per app, optionally limited to one network, biggest first.
    pub fn apps(&self, range: Range, network: Option<&str>) -> Result<Vec<AppUsage>> {
        let mut stmt = self.conn.prepare_cached(
            "SELECT u.app, COALESCE(a.name, u.app), n.kind,
                    SUM(u.rx), SUM(u.tx), SUM(u.rx_bg), SUM(u.tx_bg)
             FROM usage u
             LEFT JOIN apps a ON a.key = u.app
             JOIN networks n ON n.id = u.network
             WHERE u.hour >= ?1 AND u.hour < ?2 AND (?3 IS NULL OR u.network = ?3)
             GROUP BY u.app, n.kind",
        )?;
        let rows = stmt.query_map(params![range.start, range.end, network], |r| {
            Ok((
                r.get::<_, String>(0)?,
                r.get::<_, String>(1)?,
                r.get::<_, String>(2)?,
                [r.get::<_, i64>(3)?, r.get::<_, i64>(4)?, r.get::<_, i64>(5)?, r.get::<_, i64>(6)?],
            ))
        })?;
        let mut map: HashMap<String, AppUsage> = HashMap::new();
        for row in rows {
            let (key, name, kind, [rx, tx, rx_bg, tx_bg]) = row?;
            let e = map.entry(key.clone()).or_insert_with(|| AppUsage {
                app: AppId { key, name },
                bytes: Bytes::default(),
                background: Bytes::default(),
                by_kind: Vec::new(),
            });
            e.bytes.rx += rx as u64;
            e.bytes.tx += tx as u64;
            e.background.rx += rx_bg as u64;
            e.background.tx += tx_bg as u64;
            e.by_kind.push(KindUsage { kind: NetKind::parse(&kind), bytes: Bytes { rx: rx as u64, tx: tx as u64 } });
        }
        let mut list: Vec<AppUsage> = map.into_values().collect();
        for a in &mut list {
            a.by_kind.sort_by_key(|k| std::cmp::Reverse(k.bytes.total()));
        }
        list.sort_by(|a, b| b.bytes.total().cmp(&a.bytes.total()).then_with(|| a.app.name.cmp(&b.app.name)));
        Ok(list)
    }

    /// Usage per network, optionally limited to one app, biggest first.
    pub fn networks(&self, range: Range, app: Option<&str>) -> Result<Vec<NetworkUsage>> {
        let mut stmt = self.conn.prepare_cached(
            "SELECT n.id, n.kind, COALESCE(n.label, n.name), n.last_seen, SUM(u.rx), SUM(u.tx)
             FROM usage u JOIN networks n ON n.id = u.network
             WHERE u.hour >= ?1 AND u.hour < ?2 AND (?3 IS NULL OR u.app = ?3)
             GROUP BY n.id
             ORDER BY SUM(u.rx) + SUM(u.tx) DESC, 3",
        )?;
        let rows = stmt.query_map(params![range.start, range.end, app], |r| {
            Ok(NetworkUsage {
                network: NetworkInfo {
                    id: r.get(0)?,
                    kind: NetKind::parse(&r.get::<_, String>(1)?),
                    name: r.get(2)?,
                },
                last_seen: r.get(3)?,
                bytes: Bytes { rx: r.get::<_, i64>(4)? as u64, tx: r.get::<_, i64>(5)? as u64 },
            })
        })?;
        Ok(rows.collect::<rusqlite::Result<_>>()?)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::HistRow;

    fn delta(rx: u64, tx: u64, tx_bg: u64) -> Delta {
        Delta { bytes: Bytes { rx, tx }, background: Bytes { rx: 0, tx: tx_bg } }
    }

    #[test]
    fn records_and_aggregates() {
        let mut s = Store::open_in_memory().unwrap();
        let home = NetworkInfo::wifi(Some("Home"));
        let lan = NetworkInfo::ethernet(Some("AA:BB:CC:DD:EE:FF"), None, "Ethernet");
        assert_eq!(lan.id, "lan:aa:bb:cc:dd:ee:ff");
        assert_eq!(lan.name, "LAN …ee:ff");
        let chrome = AppId { key: "c:/chrome.exe".into(), name: "Google Chrome".into() };
        let sync = AppId { key: "c:/sync.exe".into(), name: "Sync".into() };
        let h = 1_700_000_000 / 3600 * 3600;
        let mut d = HashMap::new();
        d.insert((h, chrome.key.clone(), home.id.clone()), delta(1000, 100, 0));
        d.insert((h, chrome.key.clone(), lan.id.clone()), delta(500, 50, 0));
        d.insert((h + 3600, sync.key.clone(), home.id.clone()), delta(10, 4000, 4000));
        s.record(&[chrome.clone(), sync.clone()], &[(home.clone(), h), (lan.clone(), h)], &d).unwrap();
        s.record(&[], &[], &d).unwrap();

        let r = Range { start: h, end: h + 7200 };
        let sum = s.summary(r, 3600, 0, 5).unwrap();
        assert_eq!(sum.total, Bytes { rx: 3020, tx: 8300 });
        assert_eq!(sum.series.len(), 2);
        assert_eq!(sum.series[1].bytes.tx, 8000);
        assert_eq!(sum.top_apps[0].app.key, "c:/sync.exe");

        let apps = s.apps(r, Some(&home.id)).unwrap();
        assert_eq!(apps.len(), 2);
        assert_eq!(apps[0].background.tx, 8000);

        let nets = s.networks(r, Some(&chrome.key)).unwrap();
        assert_eq!(nets[0].network.id, home.id);
        assert_eq!(nets[0].bytes.rx, 2000);

        assert!(s.rename_network(&lan.id, Some("Office")).unwrap());
        assert_eq!(s.network(&lan.id).unwrap().unwrap().name, "Office");

        assert_eq!(s.prune(h + 91 * 86_400).unwrap(), 3);
        assert!(s.apps(r, None).unwrap().is_empty());
    }

    #[test]
    fn imports_only_before_live_data() {
        let mut s = Store::open_in_memory().unwrap();
        let home = NetworkInfo::wifi(Some("Home"));
        let app = AppId { key: "c:/a.exe".into(), name: "A".into() };
        let live = 1_700_000_000 / 3600 * 3600;
        let mut d = HashMap::new();
        d.insert((live, app.key.clone(), home.id.clone()), delta(7, 3, 0));
        s.record(&[app.clone()], &[(home.clone(), live)], &d).unwrap();
        assert_eq!(s.meta("first_live").unwrap(), Some(live));

        let row = |hour, rx| HistRow { hour, app: app.clone(), network: home.clone(), rx, tx: 1 };
        let rows = [row(live - 86_400, 100), row(live - 86_400 + 60, 5), row(live, 999)];
        assert_eq!(s.import_history(&rows, live + 10).unwrap(), 1);
        // Running it again must not double the totals.
        s.import_history(&rows, live + 20).unwrap();
        let all = Range { start: 0, end: live + 3600 };
        assert_eq!(s.summary(all, 3600, 0, 5).unwrap().total, Bytes { rx: 112, tx: 5 });
        assert_eq!(s.meta("os_import").unwrap(), Some(live + 20));
    }

    #[test]
    fn unknown_wifi() {
        let n = NetworkInfo::wifi(Some("  "));
        assert_eq!(n.id, NetworkInfo::UNKNOWN_WIFI_ID);
    }
}
