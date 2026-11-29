//! Shared data model, SQLite storage and aggregation queries.

mod model;
#[cfg(feature = "store")]
mod store;

pub use model::*;
#[cfg(feature = "store")]
pub use store::{Store, UsageKey};

/// Usage history is kept for this many days, same as the Android app.
pub const RETENTION_DAYS: i64 = 90;

/// Floor a unix timestamp (seconds) to the start of its UTC hour.
pub fn hour_of(ts: i64) -> i64 {
    ts.div_euclid(3600) * 3600
}

pub fn now() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0)
}
