//! The link to Program A's engine (`swiftget-engine`).
//!
//! On Windows the prototype runs on A's real `Manager`: the list is
//! `Manager::snapshot()`, Add URL calls `Manager::add` + `start`, and
//! Resume / Stop / Delete / Delete Completed call A's own pause, start and
//! remove. Nothing of A is modified and nothing of A's UI is used: the engine
//! crate is a library dependency only.
//!
//! On Linux (and any non-Windows target) this module compiles to no-ops: the
//! engine needs `native-tls`, which wants OpenSSL headers that this build box
//! does not have, so the Linux build keeps running on the mirrored model in
//! `model.rs` and the screenshots stay reproducible here.

use std::path::PathBuf;

use crate::model::{DownloadId, DownloadKind, DownloadRecord, Status};

#[cfg(feature = "engine")]
pub use win::EngineLink;

/// The engine settings this port reads and writes: the fields of Program A's
/// `Settings` that B's configuration dialog can actually reach.
#[derive(Clone, Debug)]
pub struct EngineSettings {
    pub user_agent: String,
    /// Where new downloads go. Empty means "leave A's own folder alone".
    pub download_dir: std::path::PathBuf,
    pub show_complete_dialog: bool,
    pub clipboard_monitor: bool,
    pub connections: u32,
    pub max_active: u32,
    pub speed_limit_kb: u64,
    pub retries: u32,
    pub category_folders: bool,
    pub show_progress_window: bool,
    pub browser_port: u16,
}

impl Default for EngineSettings {
    fn default() -> Self {
        EngineSettings {
            user_agent: String::new(),
            download_dir: std::path::PathBuf::new(),
            show_complete_dialog: true,
            clipboard_monitor: false,
            connections: 8,
            max_active: 0,
            speed_limit_kb: 0,
            retries: 3,
            category_folders: true,
            show_progress_window: false,
            browser_port: 9614,
        }
    }
}

/// Where the program keeps its downloads and settings.
#[cfg(feature = "engine")]
pub fn data_dir() -> PathBuf {
    crate::model::data_root()
}

/// No engine on this platform: a scratch folder, so the Linux build behaves
/// the same way when the add-in is written.
#[cfg(not(feature = "engine"))]
pub fn data_dir() -> PathBuf {
    crate::model::data_root()
}

/// A's own queue: everything that is not in a queue of its own lives in it,
/// and it is the one A starts by itself.
#[cfg(feature = "engine")]
pub fn main_queue() -> u64 {
    swiftget_engine::config::MAIN_QUEUE
}

#[cfg(not(feature = "engine"))]
pub fn main_queue() -> u64 {
    1
}

#[cfg(feature = "engine")]
mod win {
    use super::*;
    use std::sync::Arc;
    use swiftget_engine::manager::Manager;
    use swiftget_engine::model as em;

    /// A's running manager plus the runtime that drives it.
    pub struct EngineLink {
        pub rt: tokio::runtime::Runtime,
        pub mgr: Arc<Manager>,
        pub dir: PathBuf,
    }

    fn status(s: em::Status) -> Status {
        match s {
            em::Status::Queued => Status::Queued,
            em::Status::Connecting => Status::Connecting,
            em::Status::Downloading => Status::Downloading,
            em::Status::Assembling => Status::Assembling,
            em::Status::Paused => Status::Paused,
            em::Status::Completed => Status::Completed,
            em::Status::Failed => Status::Failed,
        }
    }

    fn kind(k: em::DownloadKind) -> DownloadKind {
        match k {
            em::DownloadKind::Http => DownloadKind::Http,
            em::DownloadKind::Hls => DownloadKind::Hls,
            em::DownloadKind::Dash => DownloadKind::Dash,
            em::DownloadKind::Torrent => DownloadKind::Torrent,
        }
    }

    /// A's `DownloadView` in the shape this list paints.
    pub fn record(v: &em::DownloadView) -> DownloadRecord {
        DownloadRecord {
            id: v.id,
            url: v.url.clone(),
            final_url: None,
            file_name: v.file_name.clone(),
            save_dir: v.save_path.parent().map(|p| p.to_path_buf()).unwrap_or_default(),
            kind: kind(v.kind),
            total_size: v.total_size,
            downloaded: v.downloaded,
            status: status(v.status),
            error: v.error.clone(),
            connections: v.active_connections,
            segments: v.segments.clone(),
            category: v.category.clone(),
            added_at: v.added_at,
            finished_at: v.finished_at,
            last_try: v.last_try,
            queue: v.queue,
            description: v.description.clone(),
            group: v.group,
        }
    }

    impl EngineLink {
        /// Open A's manager over A's own data directory (or `--data-dir`).
        pub fn open(data_dir: Option<PathBuf>) -> Option<EngineLink> {
            let dir = data_dir.unwrap_or_else(crate::model::data_root);
            let rt = tokio::runtime::Builder::new_multi_thread().enable_all().build().ok()?;
            match Manager::new(rt.handle().clone(), dir.clone()) {
                Ok(mgr) => Some(EngineLink { rt, mgr, dir }),
                Err(e) => {
                    eprintln!("engine: {e}");
                    None
                }
            }
        }

        /// The list, plus each running download's speed.
        pub fn snapshot(&self) -> (Vec<DownloadRecord>, Vec<(DownloadId, f64)>) {
            let views = self.mgr.snapshot();
            let records = views.iter().map(record).collect();
            let speeds = views.iter().map(|v| (v.id, v.speed)).collect();
            (records, speeds)
        }

        pub fn add(&self, url: &str) -> Option<DownloadId> {
            let url = url.trim();
            if url.is_empty() {
                return None;
            }
            // the count is passed, not left to the engine's own default: what
            // Options shows is what this download gets
            let req = em::NewDownload {
                url: url.to_string(),
                connections: Some(self.mgr.settings().connections()),
                ..Default::default()
            };
            let id = self.mgr.add(req);
            self.mgr.start(id);
            Some(id)
        }

        /// Add with a name of our own (a duplicate gets a numbered one).
        pub fn add_named(&self, url: &str, name: Option<String>) -> Option<DownloadId> {
            let url = url.trim();
            if url.is_empty() {
                return None;
            }
            let req = em::NewDownload { url: url.to_string(), file_name: name, ..Default::default() };
            let id = self.mgr.add(req);
            self.mgr.start(id);
            Some(id)
        }

        /// Add with a name and a folder of our own (Add URL's "Save to").
        /// The folder does not have to exist: the engine creates it when the
        /// download starts.
        pub fn add_named_to(
            &self,
            url: &str,
            name: Option<String>,
            dir: Option<std::path::PathBuf>,
        ) -> Option<DownloadId> {
            let url = url.trim();
            if url.is_empty() {
                return None;
            }
            let req = em::NewDownload { url: url.to_string(), file_name: name, save_dir: dir, ..Default::default() };
            let id = self.mgr.add(req);
            self.mgr.start(id);
            Some(id)
        }

        /// Is this address already in the list?
        pub fn find_url(&self, url: &str) -> bool {
            self.mgr.find_url(url.trim()).is_some()
        }

        pub fn start(&self, id: DownloadId) {
            self.mgr.start(id);
        }
        pub fn pause(&self, id: DownloadId) {
            self.mgr.pause(id);
        }
        pub fn remove(&self, id: DownloadId) {
            self.mgr.remove(id, false);
        }
        pub fn remove_completed(&self) {
            self.mgr.remove_completed();
        }
        pub fn start_all(&self) {
            self.mgr.start_all();
        }
        pub fn pause_all(&self) {
            self.mgr.pause_all();
        }
        pub fn events(&self) -> usize {
            self.mgr.take_events().len()
        }

        /// A's settings, in the shape the dialog reads.
        pub fn settings(&self) -> EngineSettings {
            let s = self.mgr.settings();
            EngineSettings {
                user_agent: s.user_agent,
                show_complete_dialog: s.show_complete_dialog,
                clipboard_monitor: s.clipboard_monitor,
                connections: s.connections,
                max_active: s.max_active,
                speed_limit_kb: s.speed_limit_kb,
                retries: s.retries,
                category_folders: s.category_folders,
                show_progress_window: s.show_progress_window,
                browser_port: s.browser_port,
                download_dir: s.download_dir.clone(),
            }
        }

        /// Write the dialog's values back through A's own save path.
        pub fn apply_settings(&self, e: &EngineSettings) -> bool {
            let mut s = self.mgr.settings();
            s.user_agent = e.user_agent.clone();
            // only when the dialog actually carries a folder: an empty value
            // must never wipe A's own choice
            if !e.download_dir.as_os_str().is_empty() {
                s.download_dir = e.download_dir.clone();
            }
            s.show_complete_dialog = e.show_complete_dialog;
            s.clipboard_monitor = e.clipboard_monitor;
            s.connections = e.connections;
            s.max_active = e.max_active;
            s.speed_limit_kb = e.speed_limit_kb;
            s.retries = e.retries;
            s.category_folders = e.category_folders;
            s.show_progress_window = e.show_progress_window;
            s.browser_port = e.browser_port;
            self.mgr.set_settings(s).is_ok()
        }

        /// A's queues: id, name, files at a time.
        pub fn queues(&self) -> Vec<(u64, String, u32)> {
            self.mgr.settings().queues.iter().map(|q| (q.id, q.name.clone(), q.max_parallel)).collect()
        }
        pub fn new_queue(&self, name: &str) -> Option<u64> {
            self.mgr.add_queue(name, 1, None).ok()
        }
        pub fn delete_queue(&self, id: u64) -> bool {
            self.mgr.delete_queue(id).is_ok()
        }
        pub fn start_queue(&self, id: u64) {
            self.mgr.start_queue(id)
        }
        pub fn stop_queue(&self, id: u64) {
            self.mgr.stop_queue(id)
        }
    }
}

#[cfg(not(feature = "engine"))]
pub struct EngineLink {
    pub dir: PathBuf,
}

#[cfg(not(feature = "engine"))]
impl EngineLink {
    pub fn open(_data_dir: Option<PathBuf>) -> Option<EngineLink> {
        None
    }
    pub fn snapshot(&self) -> (Vec<DownloadRecord>, Vec<(DownloadId, f64)>) {
        (Vec::new(), Vec::new())
    }
    pub fn add(&self, _url: &str) -> Option<DownloadId> {
        None
    }
    pub fn add_named_to(
        &self,
        _url: &str,
        _name: Option<String>,
        _dir: Option<std::path::PathBuf>,
    ) -> Option<DownloadId> {
        None
    }
    pub fn add_named(&self, _url: &str, _name: Option<String>) -> Option<DownloadId> {
        None
    }
    pub fn find_url(&self, _url: &str) -> bool {
        false
    }
    pub fn start(&self, _id: DownloadId) {}
    pub fn pause(&self, _id: DownloadId) {}
    pub fn remove(&self, _id: DownloadId) {}
    pub fn remove_completed(&self) {}
    pub fn start_all(&self) {}
    pub fn pause_all(&self) {}
    pub fn events(&self) -> usize {
        0
    }
    pub fn settings(&self) -> EngineSettings {
        EngineSettings::default()
    }
    pub fn apply_settings(&self, _e: &EngineSettings) -> bool {
        false
    }
    pub fn queues(&self) -> Vec<(u64, String, u32)> {
        Vec::new()
    }
    pub fn new_queue(&self, _name: &str) -> Option<u64> {
        None
    }
    pub fn delete_queue(&self, _id: u64) -> bool {
        false
    }
    pub fn start_queue(&self, _id: u64) {}
    pub fn stop_queue(&self, _id: u64) {}
}

/// What the browser extension needs to know from Options, read from the
/// engine's own settings (Program A's `api::config_json`).
#[cfg(feature = "engine")]
pub fn config_json() -> String {
    let s = swiftget_engine::Settings::load(&crate::model::data_root().join("settings.json"));
    let split = |t: &str| t.split_whitespace().map(|x| x.to_string()).collect::<Vec<_>>();
    serde_json::json!({
        "ok": true,
        "captureExts": split(&s.capture_exts.to_ascii_lowercase()),
        "skipSites": split(&s.skip_sites),
        "skipAddresses": s.skip_addresses,
        "skipKey": s.skip_key,
        "forceKey": s.force_key,
        "mp3Kbps": s.mp3_kbps,
        "torrents": s.torrent_main,
        "panel": {
            "enabled": s.panel_enabled,
            "skipSites": split(&s.panel_skip_sites),
            "minVideoKb": s.panel_min_video_kb,
            "minAudioKb": s.panel_min_audio_kb,
        },
    })
    .to_string()
}

/// Without the engine there are no Program A settings: empty lists.
#[cfg(not(feature = "engine"))]
pub fn config_json() -> String {
    r#"{"ok":true,"captureExts":[],"skipSites":[],"skipAddresses":[],"skipKey":"","forceKey":"","mp3Kbps":0,"torrents":false,"panel":{"enabled":false,"skipSites":[],"minVideoKb":0,"minAudioKb":0}}"#.to_string()
}
