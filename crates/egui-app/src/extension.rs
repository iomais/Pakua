//! The browser add-in that ships with the program: its files are written into
//! `<data dir>/extension` with `token.json` (the key and the real port), which
//! is what the add-in reads so it never has to pair. Ported from Program A's
//! `browser.rs` (`put_extension`).

use std::path::{Path, PathBuf};

const FILES: &[(&str, &[u8])] = &[
    ("background.js", include_bytes!("../../../extension/background.js")),
    ("early.js", include_bytes!("../../../extension/early.js")),
    ("content.js", include_bytes!("../../../extension/content.js")),
    ("yt-core.js", include_bytes!("../../../extension/yt-core.js")),
    ("popup.html", include_bytes!("../../../extension/popup.html")),
    ("popup.js", include_bytes!("../../../extension/popup.js")),
    ("options.html", include_bytes!("../../../extension/options.html")),
    ("options.js", include_bytes!("../../../extension/options.js")),
    ("icons/icon16.png", include_bytes!("../../../extension/icons/icon16.png")),
    ("icons/icon32.png", include_bytes!("../../../extension/icons/icon32.png")),
    ("icons/icon48.png", include_bytes!("../../../extension/icons/icon48.png")),
    ("icons/icon128.png", include_bytes!("../../../extension/icons/icon128.png")),
];
const MANIFEST: &[u8] = include_bytes!("../../../extension/manifest.json");

/// Where the add-in lives: the folder the user points "Load unpacked" at.
pub fn dir() -> PathBuf {
    crate::engine::data_dir().join("extension")
}

/// Write the add-in (only what changed) and its key. Returns the folder.
pub fn install() -> Option<PathBuf> {
    let dir = dir();
    let key = format!(
        "{{\"token\":\"{}\",\"port\":{}}}\n",
        crate::bridge::token(),
        crate::bridge::MAIN_PORT.load(std::sync::atomic::Ordering::Relaxed)
    );
    let mut all: Vec<(&str, &[u8])> = FILES.to_vec();
    all.push(("manifest.json", MANIFEST));
    all.push(("token.json", key.as_bytes()));
    let mut ok = true;
    for (name, data) in all {
        let path = dir.join(name);
        if std::fs::read(&path).map(|have| have == data).unwrap_or(false) {
            continue;
        }
        if let Some(parent) = path.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        // through a new file, so the browser never reads a half one
        let tmp = path.with_extension("pakua-new");
        if std::fs::write(&tmp, data).is_err() || std::fs::rename(&tmp, &path).is_err() {
            ok = false;
        }
    }
    ok.then_some(dir)
}

/// The folder, written if it is not there yet (for the report / a message).
pub fn ensure() -> Option<PathBuf> {
    let d = dir();
    if d.join("manifest.json").is_file() {
        // keep token.json current: the port changes between starts
        let key = format!(
            "{{\"token\":\"{}\",\"port\":{}}}\n",
            crate::bridge::token(),
            crate::bridge::MAIN_PORT.load(std::sync::atomic::Ordering::Relaxed)
        );
        let _ = std::fs::write(d.join("token.json"), key);
        Some(d)
    } else {
        install()
    }
}

#[allow(dead_code)]
fn exists(p: &Path) -> bool {
    p.is_file()
}
