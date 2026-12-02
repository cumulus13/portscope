//! Small formatting helpers (sizes, durations, timestamps, truncation).

use chrono::{DateTime, Local, Utc};
use std::time::{SystemTime, UNIX_EPOCH};

/// `1536` → `1.5 KiB`.
pub fn human_bytes(bytes: u64) -> String {
    const UNITS: [&str; 5] = ["B", "KiB", "MiB", "GiB", "TiB"];
    if bytes < 1024 {
        return format!("{bytes} B");
    }
    let mut value = bytes as f64;
    let mut unit = 0;
    while value >= 1024.0 && unit < UNITS.len() - 1 {
        value /= 1024.0;
        unit += 1;
    }
    format!("{value:.1} {}", UNITS[unit])
}

/// `7384` → `2h 3m`.
pub fn human_duration(secs: u64) -> String {
    let d = secs / 86_400;
    let h = (secs % 86_400) / 3_600;
    let m = (secs % 3_600) / 60;
    let s = secs % 60;
    if d > 0 {
        format!("{d}d {h}h")
    } else if h > 0 {
        format!("{h}h {m}m")
    } else if m > 0 {
        format!("{m}m {s}s")
    } else {
        format!("{s}s")
    }
}

/// `12_345` ms → `12.3 s`.
pub fn human_cpu(ms: u64) -> String {
    if ms < 1_000 {
        format!("{ms} ms")
    } else if ms < 60_000 {
        format!("{:.1} s", ms as f64 / 1000.0)
    } else {
        human_duration(ms / 1000)
    }
}

/// Unix seconds → local `YYYY-MM-DD HH:MM:SS +HH:MM`.
pub fn format_local(ts: i64) -> String {
    match DateTime::<Utc>::from_timestamp(ts, 0) {
        Some(dt) => dt.with_timezone(&Local).format("%Y-%m-%d %H:%M:%S %:z").to_string(),
        None => "-".to_string(),
    }
}

/// Current local time as `HH:MM:SS`.
pub fn clock_now() -> String {
    Local::now().format("%H:%M:%S").to_string()
}

/// Current unix time in seconds.
pub fn now_unix() -> i64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs() as i64).unwrap_or(0)
}

/// Shorten `s` to at most `max` characters, keeping both ends (`C:\Pro…\app.exe`).
pub fn truncate_middle(s: &str, max: usize) -> String {
    let chars: Vec<char> = s.chars().collect();
    if chars.len() <= max || max < 5 {
        return s.to_string();
    }
    let keep = max - 1;
    let head = keep / 2;
    let tail = keep - head;
    let mut out: String = chars[..head].iter().collect();
    out.push('…');
    out.extend(chars[chars.len() - tail..].iter());
    out
}

/// Shorten `s` to at most `max` characters, keeping the start.
pub fn truncate_end(s: &str, max: usize) -> String {
    let chars: Vec<char> = s.chars().collect();
    if chars.len() <= max || max < 2 {
        return s.to_string();
    }
    let mut out: String = chars[..max - 1].iter().collect();
    out.push('…');
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bytes() {
        assert_eq!(human_bytes(0), "0 B");
        assert_eq!(human_bytes(1023), "1023 B");
        assert_eq!(human_bytes(1536), "1.5 KiB");
        assert_eq!(human_bytes(5 * 1024 * 1024), "5.0 MiB");
    }

    #[test]
    fn durations() {
        assert_eq!(human_duration(5), "5s");
        assert_eq!(human_duration(125), "2m 5s");
        assert_eq!(human_duration(7_384), "2h 3m");
        assert_eq!(human_duration(190_000), "2d 4h");
    }

    #[test]
    fn cpu() {
        assert_eq!(human_cpu(250), "250 ms");
        assert_eq!(human_cpu(12_345), "12.3 s");
        assert_eq!(human_cpu(3_700_000), "1h 1m");
    }

    #[test]
    fn truncation() {
        assert_eq!(truncate_middle("short", 10), "short");
        let t = truncate_middle("C:\\Program Files\\Something\\app.exe", 16);
        assert_eq!(t.chars().count(), 16);
        assert!(t.contains('…'));
        assert!(t.ends_with("app.exe"));
        assert_eq!(truncate_end("abcdefghij", 5), "abcd…");
    }

    #[test]
    fn timestamps_do_not_panic() {
        assert_ne!(format_local(1_700_000_000), "-");
        assert!(now_unix() > 1_700_000_000);
        assert_eq!(clock_now().len(), 8);
    }
}
