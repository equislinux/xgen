//! Timestamp formatting.

use chrono::{Duration, Local, Utc};

pub fn now_rfc3339() -> String {
    Utc::now().format("%Y-%m-%dT%H:%M:%SZ").to_string()
}

pub fn now_backup_stamp() -> String {
    Local::now().format("%Y%m%d%H%M%S").to_string()
}

pub fn today_stamp() -> String {
    Utc::now().format("%Y%m%d").to_string()
}

pub fn cutoff_rfc3339(days: u64) -> String {
    let cutoff = Utc::now() - Duration::days(i64::try_from(days).unwrap_or(i64::MAX));
    cutoff.format("%Y-%m-%dT%H:%M:%SZ").to_string()
}
