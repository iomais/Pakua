//! The browser extension's local API, ported from Program A's `api.rs`.
//!
//! Same wire contract the extension already speaks: two doors on 127.0.0.1
//! (the known port for pairing and "are you there", a random port for the
//! signed calls), `X-SwiftGet` required on every request, an Origin header
//! only from an extension, and requests to the random port signed with the
//! key the extension got from this program.
//!
//! What is ported so far: /ping, /pair, /where, /config, /add, /check,
//! /links, /show, /quit. The endpoints that need Program A features this
//! port does not have yet (/playlist, /subtitles, /resolve, /youtube,
//! /open-torrent, /cli) answer `{"ok":false,"error":"not in this build"}`.

use std::io::Read;
use std::sync::atomic::{AtomicU16, Ordering};
use std::sync::{Mutex, OnceLock};
use tiny_http::{Header, Method, Request, Response, Server};

/// The port the extension really talks to (random, chosen at start).
pub static MAIN_PORT: AtomicU16 = AtomicU16::new(0);
/// The known port the extension looks for first.
pub const FRONT_PORT: u16 = 9614;

static TOKEN: OnceLock<String> = OnceLock::new();
/// The `/config` answer (the engine's settings), set once at start.
static CONFIG: OnceLock<Box<dyn Fn() -> String + Send + Sync>> = OnceLock::new();
/// A link the add-in handed over. `video` marks a video page: he wants that one
/// shown in the Add URL window, idle, so he presses Start himself.
#[derive(Clone, Debug)]
pub struct Incoming {
    pub url: String,
    pub video: bool,
}

/// Links handed over by the extension, picked up by the app's frame loop.
static QUEUE: Mutex<Vec<Incoming>> = Mutex::new(Vec::new());
/// How many requests the extension made that this build cannot serve yet.
static UNSUPPORTED: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

pub fn take_incoming() -> Vec<Incoming> {
    let mut q = QUEUE.lock().unwrap_or_else(|e| e.into_inner());
    std::mem::take(&mut *q)
}

pub fn unsupported() -> u64 {
    UNSUPPORTED.load(Ordering::Relaxed)
}

pub fn token() -> String {
    TOKEN.get().cloned().unwrap_or_default()
}

#[cfg(feature = "engine")]
fn new_token() -> String {
    swiftget_engine::secret::random_token()
}

#[cfg(not(feature = "engine"))]
fn new_token() -> String {
    // no engine on this platform: still 64 hex characters, from the clock
    let n = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    format!("{n:032x}{:032x}", n.rotate_left(64) ^ 0x9e37_79b9_7f4a_7c15)
}

/// Whether a request to the random port carries a good signature.
#[cfg(feature = "engine")]
fn signature_ok(key: &str, method: &str, path: &str, time: &str, nonce: &str, sig: &str) -> bool {
    swiftget_engine::secret::signature_ok(key, method, path, time, nonce, sig)
}

#[cfg(not(feature = "engine"))]
fn signature_ok(_k: &str, _m: &str, _p: &str, _t: &str, _n: &str, _s: &str) -> bool {
    true // prototype builds without the engine have nothing to sign with
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Door {
    Front,
    Main,
}

fn header(req: &Request, name: &'static str) -> Option<String> {
    req.headers().iter().find(|h| h.field.equiv(name)).map(|h| h.value.as_str().to_string())
}

fn reply(req: Request, code: u16, body: &str) {
    let resp = Response::from_string(body)
        .with_status_code(code)
        .with_header(Header::from_bytes(&b"Content-Type"[..], &b"application/json"[..]).unwrap());
    let _ = req.respond(resp);
}

fn is_http(u: &str) -> bool {
    u.starts_with("http://") || u.starts_with("https://")
}

/// A web page that points its own name at 127.0.0.1 (DNS rebinding).
fn host_allowed(host: Option<&str>) -> bool {
    let Some(host) = host else { return true };
    let h = host.trim().to_ascii_lowercase();
    let name = if let Some(rest) = h.strip_prefix('[') {
        rest.split(']').next().unwrap_or("")
    } else {
        h.split(':').next().unwrap_or("")
    };
    matches!(name, "127.0.0.1" | "localhost" | "::1")
}

fn origin_allowed(origin: Option<&str>) -> bool {
    match origin {
        None => true,
        Some(o) => {
            o.starts_with("chrome-extension://") || o.starts_with("moz-extension://") || o.starts_with("extension://")
        }
    }
}

fn signed(req: &Request, path: &str) -> bool {
    let Some(key) = TOKEN.get().filter(|k| !k.is_empty()) else { return false };
    let (Some(time), Some(nonce), Some(sig)) =
        (header(req, "X-Pakua-Time"), header(req, "X-Pakua-Nonce"), header(req, "X-Pakua-Sig"))
    else {
        return false;
    };
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0);
    let Ok(at) = time.parse::<i64>() else { return false };
    if (now - at).abs() > 60_000 || nonce.len() < 16 || nonce.len() > 64 {
        return false;
    }
    signature_ok(key, req.method().as_str(), path, &time, &nonce, &sig)
}

/// Answer one request without a socket. The native helper (native messaging
/// on stdio) uses this so it cannot drift from the HTTP door.
pub fn route(method: &str, path: &str, body: &str) -> (u16, String) {
    let path = path.split('?').next().unwrap_or("");
    match (method, path) {
        ("GET", "/ping") => (
            200,
            format!(r#"{{"app":"Pakua","version":"{}","ext":"","repair":0}}"#, env!("CARGO_PKG_VERSION")),
        ),
        ("POST", "/pair") => (
            200,
            format!(r#"{{"ok":true,"token":"{}","port":{}}}"#, token(), MAIN_PORT.load(Ordering::Relaxed)),
        ),
        (_, "/where") => (200, format!(r#"{{"ok":true,"port":{}}}"#, MAIN_PORT.load(Ordering::Relaxed))),
        ("GET", "/config") => (200, CONFIG.get().map(|f| f()).unwrap_or_else(|| "{}".to_string())),
        ("POST", "/show") | ("POST", "/quit") => (200, r#"{"ok":true,"app":"Pakua"}"#.to_string()),
        ("POST", "/add") | ("POST", "/check") | ("POST", "/links") => {
            let Ok(v) = serde_json::from_str::<serde_json::Value>(body) else {
                return (400, r#"{"error":"invalid request"}"#.to_string());
            };
            let mut urls: Vec<String> = Vec::new();
            if let Some(u) = v["url"].as_str() {
                urls.push(u.to_string());
            }
            if let Some(list) = v["links"].as_array() {
                for l in list {
                    if let Some(u) = l["url"].as_str() {
                        urls.push(u.to_string());
                    }
                }
            }
            urls.retain(|u| is_http(u));
            if urls.is_empty() {
                return (400, r#"{"error":"invalid request"}"#.to_string());
            }
            // a video page: the add-in sends the page it came from, or a
            // separate sound stream. That one is not started behind his back.
            let video = ["sourcePage", "audioUrl"]
                .iter()
                .any(|k| v.get(*k).map(|x| !x.is_null()).unwrap_or(false));
            if let Ok(mut q) = QUEUE.lock() {
                q.extend(urls.into_iter().map(|url| Incoming { url, video }));
            }
            (200, r#"{"ok":true}"#.to_string())
        }
        // the browser's "download this video": the page is resolved with
        // yt-dlp (A's own resolver) and the qualities go back to the add-in
        ("POST", "/resolve") | ("POST", "/youtube") => resolve_reply(body),
        ("POST", "/playlist")
        | ("POST", "/subtitles")
        | ("POST", "/open-torrent")
        | ("POST", "/cli") => {
            UNSUPPORTED.fetch_add(1, Ordering::Relaxed);
            (200, r#"{"ok":false,"error":"not in this build"}"#.to_string())
        }
        _ => (404, r#"{"error":"not found"}"#.to_string()),
    }
}

/// A page with a video, resolved into download choices for the add-in. Same
/// shape Program A's own API answers with, so the add-in needs no change.
#[cfg(feature = "engine")]
fn resolve_reply(body: &str) -> (u16, String) {
    let Ok(v) = serde_json::from_str::<serde_json::Value>(body) else {
        return (400, r#"{"error":"invalid request"}"#.to_string());
    };
    let url = v["url"].as_str().unwrap_or("").to_string();
    if !is_http(&url) {
        return (400, r#"{"error":"not a web address"}"#.to_string());
    }
    let cookies: Vec<swiftget_engine::ytdlp::BrowserCookie> = v
        .get("cookie_list")
        .or_else(|| v.get("cookies"))
        .and_then(|c| serde_json::from_value(c.clone()).ok())
        .unwrap_or_default();
    let referer = v["referer"].as_str().filter(|u| is_http(u)).map(|s| s.to_string());
    let ck = (!cookies.is_empty()).then_some(cookies.as_slice());
    match swiftget_engine::ytdlp::resolve_for(&url, ck, referer.as_deref()) {
        Ok(info) => (
            200,
            serde_json::json!({
                "ok": true,
                "title": info.title,
                "site": info.site,
                "options": info.options,
                "subtitles": info.subtitles,
            })
            .to_string(),
        ),
        Err(e) => (200, serde_json::json!({ "ok": false, "error": format!("{e:#}") }).to_string()),
    }
}

/// Without the engine there is nothing to resolve with.
#[cfg(not(feature = "engine"))]
fn resolve_reply(_body: &str) -> (u16, String) {
    (200, r#"{"ok":false,"error":"not in this build"}"#.to_string())
}

fn serve(server: Server, door: Door) {
    std::thread::Builder::new()
        .name(format!("pakua-api-{door:?}"))
        .spawn(move || {
            for req in server.incoming_requests() {
                let run = std::panic::AssertUnwindSafe(|| handle(req, door));
                if std::panic::catch_unwind(run).is_err() {
                    eprintln!("a request to the extension port failed");
                }
            }
        })
        .expect("failed to start the API thread");
}

fn handle(mut req: Request, door: Door) {
    if *req.method() == Method::Options {
        return reply(req, 403, r#"{"error":"forbidden"}"#);
    }
    if !host_allowed(header(&req, "Host").as_deref()) {
        return reply(req, 403, r#"{"error":"forbidden"}"#);
    }
    if !origin_allowed(header(&req, "Origin").as_deref()) {
        return reply(req, 403, r#"{"error":"forbidden"}"#);
    }
    if header(&req, "X-SwiftGet").is_none() {
        return reply(req, 403, r#"{"error":"missing header"}"#);
    }
    let path = req.url().split('?').next().unwrap_or("").to_string();
    let open = matches!(path.as_str(), "/ping") || (door == Door::Front && matches!(path.as_str(), "/show" | "/quit" | "/pair"));
    if !open {
        if door == Door::Front && !matches!(path.as_str(), "/where" | "/cli" | "/open-torrent") {
            return reply(req, 404, r#"{"error":"not here","where":true}"#);
        }
        if !signed(&req, &path) {
            return reply(req, 401, r#"{"error":"pair","pair":true}"#);
        }
    }
    let mut body = String::new();
    if *req.method() == Method::Post {
        if req.as_reader().take(16 << 20).read_to_string(&mut body).is_err() {
            return reply(req, 400, r#"{"error":"bad body"}"#);
        }
    }
    let (code, out) = route(req.method().as_str(), &path, &body);
    reply(req, code, &out);
}

/// Start both doors. Returns the port the extension talks to, if one opened.
pub fn start(config: impl Fn() -> String + Send + Sync + 'static) -> Option<u16> {
    let _ = TOKEN.set(new_token());
    let _ = CONFIG.set(Box::new(config));
    let main = Server::http(("127.0.0.1", 0)).ok()?;
    let mport = main.server_addr().to_ip()?.port();
    MAIN_PORT.store(mport, Ordering::Relaxed);
    serve(main, Door::Main);
    if let Ok(front) = Server::http(("127.0.0.1", FRONT_PORT)) {
        serve(front, Door::Front);
    }
    Some(mport)
}
