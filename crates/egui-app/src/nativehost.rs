//! The browser helper (`pakua-host.exe`) and the "Add to browser" entry, both
//! ported from Program A's `nativehost.rs` / `browser.rs`.
//!
//! Nothing here is required for the add-in to work: it reads `token.json` from
//! its own folder and talks to the local API. This is the other road, the one
//! the browsers take themselves (native messaging), which a busy port cannot
//! close.

use std::path::{Path, PathBuf};

/// The helper's name for the browsers.
pub const NAME: &str = "com.pakua.download";

/// Where each browser looks for helpers (the key's default value is the
/// helper's description file). Opera and Vivaldi read Chrome's.
#[cfg(windows)]
const CHROMIUM_KEYS: &[&str] = &[
    r"HKCU\Software\Google\Chrome\NativeMessagingHosts\com.pakua.download",
    r"HKCU\Software\Chromium\NativeMessagingHosts\com.pakua.download",
    r"HKCU\Software\Microsoft\Edge\NativeMessagingHosts\com.pakua.download",
    r"HKCU\Software\BraveSoftware\Brave-Browser\NativeMessagingHosts\com.pakua.download",
];

fn host_file_name() -> &'static str {
    if cfg!(windows) {
        "pakua-host.exe"
    } else {
        "pakua-host"
    }
}

/// At start: the helper into the data folder, and the browsers told where it
/// is. Returns the helper's path when it is in place.
pub fn install(data_dir: &Path) -> Option<PathBuf> {
    let exe = std::env::current_exe().ok()?;
    let src = exe.parent()?.join(host_file_name());
    if !src.is_file() {
        return None; // a build without the helper: the add-in keeps the port
    }
    let bytes = std::fs::read(&src).ok()?;
    let dir = data_dir.join("host");
    std::fs::create_dir_all(&dir).ok()?;
    let host = put_helper(&dir, &bytes)?;
    // the add-in folder of this program: Chrome names an add-in loaded from a
    // folder after that folder, so its id is known before it ever says it
    let ids = [chrome_id_for_path(&crate::extension::dir())];
    let _ = write_if_changed(&dir.join("chromium.json"), chromium_manifest(&host, &ids).as_bytes());
    #[cfg(windows)]
    {
        let chromium = dir.join("chromium.json").display().to_string();
        for key in CHROMIUM_KEYS {
            point(key, &chromium);
        }
    }
    Some(host)
}

/// Put text on the Windows clipboard right now. egui's own `copy_text` hands
/// the text to the platform at the end of the frame, and this frame ends only
/// after the modal message box closes - so while the dialog was up, the path
/// was not on the clipboard yet. A direct write settles it before anything
/// blocks. Returns false when the write could not be made.
#[cfg(windows)]
fn set_clipboard(text: &str) -> bool {
    use std::os::windows::process::CommandExt;
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    let quoted = text.replace('\'', "''");
    let script = format!("Set-Clipboard -Value '{quoted}'");
    std::process::Command::new("powershell")
        .args(["-NoProfile", "-NonInteractive", "-WindowStyle", "Hidden", "-Command", &script])
        .creation_flags(CREATE_NO_WINDOW)
        .status()
        .map(|s| s.success())
        .unwrap_or(false)
}

/// "Add to browser": the add-in folder on the clipboard, the browsers'
/// extensions page open, and the steps in a message box.
#[cfg(windows)]
pub fn add_to_browser(ctx: &egui::Context) {
    let Some(dir) = crate::extension::ensure() else { return };
    let path = dir.display().to_string();
    let copied = set_clipboard(&path);
    ctx.copy_text(path.clone());
    let mut opened: Vec<&str> = Vec::new();
    for (name, exe, url) in installed_browsers() {
        if std::process::Command::new(&exe).arg(url).spawn().is_ok() {
            opened.push(name);
        }
    }
    let head = if opened.is_empty() {
        "No Chrome or Edge was found here. Open your browser's extensions page yourself:".to_string()
    } else {
        format!("{} opened its extensions page.", opened.join(" and "))
    };
    let copy_line = if copied {
        "3. Paste the folder path (Ctrl+V - it is already copied) and click \"Select folder\"."
    } else {
        "3. Select the folder path below, copy it (Ctrl+C), paste it in the picker and click \"Select folder\"."
    };
    let text = format!(
        "{head}\n\n1. Turn on \"Developer mode\".\n2. Click \"Load unpacked\".\n{copy_line}\n\nFolder (selectable):\n{path}\n\nبالعربية: شغّل وضع المطوّر (Developer mode)، اضغط Load unpacked، والصق مسار المجلد (Ctrl+V) فهو منسوخ بالفعل."
    );
    rfd::MessageDialog::new()
        .set_title("Add Pakua to your browser")
        .set_description(text)
        .set_level(rfd::MessageLevel::Info)
        .show();
}

/// Off Windows there is nothing to register: the folder path is enough.
#[cfg(not(windows))]
pub fn add_to_browser(ctx: &egui::Context) {
    if let Some(dir) = crate::extension::ensure() {
        ctx.copy_text(dir.display().to_string());
    }
}

/// The Chromium browsers on this machine, with the page each opens.
#[cfg(windows)]
fn installed_browsers() -> Vec<(&'static str, PathBuf, &'static str)> {
    let var = |n: &str| std::env::var(n).unwrap_or_default();
    let (pf, pf86, local) = (var("ProgramFiles"), var("ProgramFiles(x86)"), var("LOCALAPPDATA"));
    let mut out = Vec::new();
    let chrome = [
        format!(r"{pf}\Google\Chrome\Application\chrome.exe"),
        format!(r"{pf86}\Google\Chrome\Application\chrome.exe"),
        format!(r"{local}\Google\Chrome\Application\chrome.exe"),
    ];
    if let Some(p) = chrome.iter().find(|p| Path::new(p).is_file()) {
        out.push(("Chrome", PathBuf::from(p), "chrome://extensions"));
    }
    let edge = [
        format!(r"{pf86}\Microsoft\Edge\Application\msedge.exe"),
        format!(r"{pf}\Microsoft\Edge\Application\msedge.exe"),
    ];
    if let Some(p) = edge.iter().find(|p| Path::new(p).is_file()) {
        out.push(("Edge", PathBuf::from(p), "edge://extensions"));
    }
    let brave = [
        format!(r"{pf}\BraveSoftware\Brave-Browser\Application\brave.exe"),
        format!(r"{pf86}\BraveSoftware\Brave-Browser\Application\brave.exe"),
    ];
    if let Some(p) = brave.iter().find(|p| Path::new(p).is_file()) {
        out.push(("Brave", PathBuf::from(p), "chrome://extensions"));
    }
    out
}

/// The key of a browser points at `file`.
#[cfg(windows)]
fn point(key: &str, file: &str) {
    use std::os::windows::process::CommandExt;
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    let _ = std::process::Command::new("reg")
        .args(["add", key, "/ve", "/t", "REG_SZ", "/d", file, "/f"])
        .creation_flags(CREATE_NO_WINDOW)
        .status();
}

/// The helper as a file named by its contents: the copy a browser keeps open
/// is never written over, so an update never has to wait for the browser.
fn put_helper(dir: &Path, bytes: &[u8]) -> Option<PathBuf> {
    let sum = ring::digest::digest(&ring::digest::SHA256, bytes);
    let tag: String = sum.as_ref().iter().take(6).map(|b| format!("{b:02x}")).collect();
    let name = if cfg!(windows) {
        format!("pakua-host-{tag}.exe")
    } else {
        format!("pakua-host-{tag}")
    };
    let path = dir.join(&name);
    if std::fs::read(&path).map(|have| have != bytes).unwrap_or(true) {
        let tmp = dir.join(format!("{name}.new"));
        if std::fs::write(&tmp, bytes).and_then(|_| std::fs::rename(&tmp, &path)).is_err() {
            let _ = std::fs::remove_file(&tmp);
            return None;
        }
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let _ = std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755));
        }
    }
    if let Ok(rd) = std::fs::read_dir(dir) {
        for e in rd.flatten() {
            let n = e.file_name().to_string_lossy().to_string();
            if n.starts_with("pakua-host-") && n != name {
                let _ = std::fs::remove_file(e.path());
            }
        }
    }
    Some(path)
}

fn write_if_changed(path: &Path, data: &[u8]) -> std::io::Result<()> {
    if std::fs::read(path).map(|have| have == data).unwrap_or(false) {
        return Ok(());
    }
    let tmp = path.with_extension("new");
    std::fs::write(&tmp, data)?;
    std::fs::rename(&tmp, path)
}

fn chromium_manifest(host: &Path, ids: &[String]) -> String {
    let origins: Vec<String> = ids.iter().map(|i| format!("chrome-extension://{i}/")).collect();
    serde_json::to_string_pretty(&serde_json::json!({
        "name": NAME,
        "description": "Pakua",
        "path": host.display().to_string(),
        "type": "stdio",
        "allowed_origins": origins,
    }))
    .unwrap_or_default()
}

/// The id Chrome gives an add-in loaded from `folder` (its full path, the
/// drive letter in capitals, hashed as Windows keeps the path: UTF-16).
pub fn chrome_id_for_path(folder: &Path) -> String {
    let mut s = folder.display().to_string();
    if s.len() >= 2 && s.as_bytes()[1] == b':' {
        let up = s[..1].to_ascii_uppercase();
        s.replace_range(..1, &up);
    }
    let bytes: Vec<u8> = if cfg!(windows) {
        s.encode_utf16().flat_map(|u| u.to_le_bytes()).collect()
    } else {
        s.into_bytes()
    };
    chrome_id(&bytes)
}

fn chrome_id(input: &[u8]) -> String {
    let sum = ring::digest::digest(&ring::digest::SHA256, input);
    sum.as_ref()
        .iter()
        .take(16)
        .flat_map(|b| [b >> 4, b & 15])
        .map(|n| (b'a' + n) as char)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ids_as_chrome_makes_them() {
        // Chromium's own test value (crx_file id_util)
        assert_eq!(chrome_id(b"test"), "jpignaibiiemhngfjkcpokkamffknabf");
        assert_eq!(
            chrome_id_for_path(Path::new(r"c:\x\extension")),
            chrome_id_for_path(Path::new(r"C:\x\extension"))
        );
    }
}

/// A folder picker for the "Save to" box. Same dialog crate the message boxes
/// use, so it needs the same platform gate.
#[cfg(windows)]
pub fn pick_folder() -> Option<std::path::PathBuf> {
    rfd::FileDialog::new().pick_folder()
}

#[cfg(not(windows))]
pub fn pick_folder() -> Option<std::path::PathBuf> {
    None
}
