//! The data behind the list: a thin adapter over Program A's model.
//!
//! A's engine crate (`swiftget-engine`) owns the real `DownloadRecord`,
//! `Status`, `DownloadKind` and the on-disk list (`downloads.json`, a JSON
//! array of records, written by `swiftget_engine::store::save_downloads`).
//! This module mirrors exactly the fields the list shows, with the same
//! names and the same serde representation, so the prototype reads A's real
//! file without touching A's code. See `README.md` for what is stubbed and
//! why the engine crate is not linked here (it needs native-tls/OpenSSL,
//! which this Linux build box has no headers for).

use chrono::{DateTime, Local, Utc};
use serde::Deserialize;
use std::collections::HashMap;
use std::path::{Path, PathBuf};

pub type DownloadId = u64;

/// A's built-in categories, in A's order (config.rs `default_categories`).
pub const A_DEFAULT_CATEGORIES: [&str; 6] = ["Compressed", "Documents", "Music", "Programs", "Video", "Images"];

/// Mirrors `swiftget_engine::model::Status` (same variant names, same order).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
pub enum Status {
    Queued,
    Connecting,
    Downloading,
    Assembling,
    Paused,
    Completed,
    Failed,
}

impl Status {
    pub fn label(self) -> &'static str {
        match self {
            Status::Queued => "Queued",
            Status::Connecting => "Connecting…",
            Status::Downloading => "Downloading",
            Status::Assembling => "Assembling…",
            Status::Paused => "Paused",
            Status::Completed => "Complete",
            Status::Failed => "Error",
        }
    }
    pub fn is_running(self) -> bool {
        matches!(self, Status::Connecting | Status::Downloading | Status::Assembling)
    }
    pub fn is_unfinished(self) -> bool {
        !matches!(self, Status::Completed)
    }
}

/// Mirrors `swiftget_engine::model::DownloadKind`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
pub enum DownloadKind {
    Http,
    Hls,
    Dash,
    Torrent,
}

/// The subset of `swiftget_engine::model::DownloadRecord` the list reads.
/// Field names and types are A's; unknown fields in A's file are ignored.
#[derive(Debug, Clone, Deserialize)]
pub struct DownloadRecord {
    pub id: DownloadId,
    pub url: String,
    #[serde(default)]
    pub final_url: Option<String>,
    pub file_name: String,
    #[serde(default)]
    pub save_dir: PathBuf,
    pub kind: DownloadKind,
    #[serde(default)]
    pub total_size: Option<u64>,
    #[serde(default)]
    pub downloaded: u64,
    pub status: Status,
    #[serde(default)]
    pub error: Option<String>,
    #[serde(default)]
    pub connections: u32,
    /// (start, position, end, active) of every segment the engine is running.
    /// Empty on a list that came from the sample file, which has no engine.
    #[serde(default)]
    pub segments: Vec<(u64, u64, u64, bool)>,
    #[serde(default)]
    pub category: String,
    pub added_at: DateTime<Utc>,
    #[serde(default)]
    pub finished_at: Option<DateTime<Utc>>,
    #[serde(default)]
    pub last_try: Option<DateTime<Utc>>,
    #[serde(default)]
    pub queue: Option<u64>,
    #[serde(default)]
    pub description: Option<String>,
    #[serde(default)]
    pub group: Option<u64>,
}

impl DownloadRecord {
    /// 0.0..=1.0, or None when the server never said how big the file is.
    pub fn progress(&self) -> Option<f32> {
        let total = self.total_size?;
        if total == 0 {
            return None;
        }
        Some((self.downloaded as f64 / total as f64).clamp(0.0, 1.0) as f32)
    }
    pub fn is_web(&self) -> bool {
        !matches!(self.kind, DownloadKind::Torrent)
    }
}

/// Where the list came from, so the UI can say so in the status bar.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Origin {
    /// A's real `downloads.json`, at this path.
    File(PathBuf),
    /// A's format, but a sample file shipped with the prototype.
    Sample,
    /// A's running `Manager` (the engine, Windows build), over this dir.
    Engine(PathBuf),
    /// Nothing found: the list is empty.
    None,
}

/// Live per-download numbers. In A these come from the running
/// `Manager` (speed, ETA, connections busy); the prototype has no manager,
/// so this is the stub boundary: filled from a small table for the sample
/// data, empty for a real file (columns then show "—").
#[derive(Debug, Clone, Default)]
pub struct Live {
    pub speed_bps: HashMap<DownloadId, f64>,
}

/// The list the UI paints.
#[derive(Debug, Clone)]
pub struct Store {
    pub records: Vec<DownloadRecord>,
    pub live: Live,
    pub origin: Origin,
}

impl Store {
    /// Read A's list: an explicit `--data-dir`, else A's own default data
    /// directory (`%APPDATA%\Pakua\Pakua\data` on Windows), else the
    /// sample file shipped with the prototype.
    pub fn load(data_dir: Option<&Path>, sample: &Path) -> Store {
        let mut tried: Vec<PathBuf> = Vec::new();
        if let Some(d) = data_dir {
            tried.push(d.join("downloads.json"));
        }
        if let Some(d) = Some(data_root()) {
            tried.push(d.join("downloads.json"));
        }
        for path in tried {
            match std::fs::read(&path) {
                Ok(text) => match serde_json::from_slice::<Vec<DownloadRecord>>(&text) {
                    Ok(records) => return Store { records, live: Live::default(), origin: Origin::File(path) },
                    Err(e) => eprintln!("{}: {e}", path.display()),
                },
                Err(e) => eprintln!("{}: {e}", path.display()),
            }
        }
        match std::fs::read(sample) {
            Ok(text) => match serde_json::from_slice::<Vec<DownloadRecord>>(&text) {
                Ok(records) => Store { records, live: sample_live(), origin: Origin::Sample },
                Err(e) => {
                    eprintln!("sample list {}: {e}", sample.display());
                    Store { records: Vec::new(), live: Live::default(), origin: Origin::None }
                }
            },
            Err(_) => Store { records: Vec::new(), live: Live::default(), origin: Origin::None },
        }
    }

    /// Replace the list with the engine's snapshot: A's real downloads and
    /// their live speeds. The UI keeps painting the same struct, so the look
    /// does not change when the engine is behind it.
    pub fn apply_engine(&mut self, records: Vec<DownloadRecord>, speeds: Vec<(DownloadId, f64)>, dir: PathBuf) {
        self.records = records;
        self.live = Live { speed_bps: speeds.into_iter().collect() };
        self.origin = Origin::Engine(dir);
    }

    pub fn speed(&self, id: DownloadId) -> Option<f64> {
        self.live.speed_bps.get(&id).copied()
    }
    pub fn downloading(&self) -> usize {
        self.records.iter().filter(|r| r.status.is_running()).count()
    }
    pub fn total_speed(&self) -> f64 {
        self.records.iter().filter_map(|r| self.speed(r.id)).sum()
    }
    /// The category names A's tree shows: A's own defaults
    /// (`swiftget_engine::config::default_categories()`), plus any custom
    /// one a record carries.
    pub fn categories(&self) -> Vec<String> {
        let mut v: Vec<String> = A_DEFAULT_CATEGORIES.iter().map(|s| s.to_string()).collect();
        for r in &self.records {
            if !r.category.is_empty() && !v.contains(&r.category) {
                v.push(r.category.clone());
            }
        }
        v.sort();
        v.dedup();
        v
    }
}

/// Where the program keeps its downloads and settings:
/// `directories::ProjectDirs::from("com", "Pakua", "Pakua")`, written out
/// without pulling the crate in, so the same three platform layouts.
pub fn data_root() -> PathBuf {
    let home = || std::env::var_os("HOME").map(PathBuf::from);
    if cfg!(windows) {
        if let Some(appdata) = std::env::var_os("APPDATA").map(PathBuf::from) {
            return appdata.join("Pakua").join("Pakua").join("data");
        }
    } else if cfg!(target_os = "macos") {
        if let Some(h) = home() {
            return h.join("Library").join("Application Support").join("com.Pakua.Pakua");
        }
    } else {
        let base = match std::env::var_os("XDG_DATA_HOME").map(PathBuf::from) {
            Some(d) => d,
            None => match home() {
                Some(h) => h.join(".local").join("share"),
                None => std::env::temp_dir(),
            },
        };
        return base.join("pakua");
    }
    std::env::temp_dir().join("pakua")
}

/// A second place a download list can live on this machine, checked once at
/// startup so a list already on disk is picked up. Nothing else reads it, and
/// it is left untouched.
fn old_data_root() -> Option<PathBuf> {
    let home = std::env::var_os("HOME").map(PathBuf::from);
    if cfg!(windows) {
        let appdata = std::env::var_os("APPDATA").map(PathBuf::from)?;
        Some(appdata.join("Ezoo").join("EzooDownload").join("data"))
    } else if cfg!(target_os = "macos") {
        Some(home?.join("Library").join("Application Support").join("com.Pakua.Pakua"))
    } else {
        let base = match std::env::var_os("XDG_DATA_HOME").map(PathBuf::from) {
            Some(d) => d,
            None => home?.join(".local").join("share"),
        };
        Some(base.join("pakuadownload"))
    }
}

/// Copies a download list and settings found in that second place into the
/// program's own folder, once: anything already there wins, and the other
/// folder is left as it was.
pub fn migrate_old_data() {
    let (Some(old), new) = (old_data_root(), data_root()) else { return };
    if !old.is_dir() {
        return;
    }
    let _ = std::fs::create_dir_all(&new);
    for name in ["downloads.json", "settings.json", "queues.json"] {
        let from = old.join(name);
        let to = new.join(name);
        if from.is_file() && !to.exists() {
            let _ = std::fs::copy(&from, &to);
        }
    }
}

/// The sample list's speeds, so the running row shows a transfer rate and a
/// time left the way A's manager would report them.
fn sample_live() -> Live {
    let mut speed_bps = HashMap::new();
    speed_bps.insert(7u64, 1_747_000.0);
    Live { speed_bps }
}

// ---- what the columns print -------------------------------------------------

/// "180.00 MB", "6.00 GB", "912 bytes" (two decimals, as the list shows them).
pub fn fmt_size(n: u64) -> String {
    const KB: f64 = 1024.0;
    let f = n as f64;
    if f < KB {
        return format!("{n} bytes");
    }
    let units = ["KB", "MB", "GB", "TB"];
    let mut v = f / KB;
    let mut i = 0;
    while v >= KB && i + 1 < units.len() {
        v /= KB;
        i += 1;
    }
    format!("{v:.2} {}", units[i])
}

/// "1.666 MB/sec", "820.4 KB/sec".
pub fn fmt_speed(bps: f64) -> String {
    const KB: f64 = 1024.0;
    if bps >= KB * KB {
        format!("{:.3} MB/sec", bps / (KB * KB))
    } else if bps >= KB {
        format!("{:.1} KB/sec", bps / KB)
    } else {
        format!("{bps:.0} B/sec")
    }
}

/// "1 hour(s) 12 min(s)", "3 min(s) 05 sec(s)", "12 sec(s)".
pub fn fmt_eta(seconds: f64) -> String {
    let t = seconds.max(0.0).round() as u64;
    let (h, m, s) = (t / 3600, (t % 3600) / 60, t % 60);
    if h > 0 {
        format!("{h} hour(s) {m} min(s)")
    } else if m > 0 {
        format!("{m} min(s) {s:02} sec(s)")
    } else {
        format!("{s} sec(s)")
    }
}

/// "Nov 07 23:06:04 2026", the local time of a UTC stamp.
pub fn fmt_stamp(t: Option<DateTime<Utc>>) -> String {
    match t {
        Some(t) => t.with_timezone(&Local).format("%b %d %H:%M:%S %Y").to_string(),
        None => String::new(),
    }
}

/// The status column: a percentage while it runs (as the list shows it),
/// the status word otherwise.
pub fn status_text(rec: &DownloadRecord) -> String {
    if rec.status.is_running() {
        match rec.progress() {
            Some(p) => format!("{:.2}%", p * 100.0),
            None => rec.status.label().to_string(),
        }
    } else {
        rec.status.label().to_string()
    }
}

/// Time left, from the live speed; None when A's manager isn't there to say.
pub fn eta_text(rec: &DownloadRecord, speed: Option<f64>) -> String {
    let (Some(total), Some(speed)) = (rec.total_size, speed) else {
        return String::new();
    };
    if speed <= 0.0 || !rec.status.is_running() {
        return String::new();
    }
    let left = total.saturating_sub(rec.downloaded) as f64;
    fmt_eta(left / speed)
}

/// The three-letter tag the file-type icon shows ("PDF", "ZIP", ...).
pub fn ext_tag(file_name: &str) -> String {
    let ext = file_name.rsplit_once('.').map(|(_, e)| e).unwrap_or("");
    let mut s: String = ext.chars().filter(|c| c.is_ascii_alphanumeric()).take(4).collect();
    s.make_ascii_uppercase();
    if s.is_empty() {
        s.push_str("FILE");
    }
    s
}
