//! The helper the browser itself starts for the add-in ("native messaging"),
//! ported from Program A's `crates/host`. The add-in talks to this, never over
//! the network; this helper hands each request to the program on 127.0.0.1,
//! signed with the key the program wrote next to it, and gives the answer back.
//!
//! Messages: 4 bytes of length (this computer's order) then JSON, both ways.

use serde_json::{json, Value};
use std::io::{Read, Write};
use std::net::TcpStream;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

const MAX_OUT: usize = 1000 * 1024;
const MAX_IN: usize = 64 << 20;

fn main() {
    let link = Arc::new(Link::find());
    let out = Arc::new(Mutex::new(std::io::stdout()));
    let mut input = std::io::stdin().lock();
    while let Some(msg) = read_message(&mut input) {
        let (out, link) = (out.clone(), link.clone());
        std::thread::spawn(move || {
            let answer = answer(&link, &msg);
            let data = serde_json::to_string(&answer).unwrap_or_default();
            let mut o = out.lock().unwrap_or_else(|e| e.into_inner());
            let _ = o.write_all(&(data.len() as u32).to_ne_bytes());
            let _ = o.write_all(data.as_bytes());
            let _ = o.flush();
        });
    }
}

fn read_message(input: &mut impl Read) -> Option<Value> {
    let mut len = [0u8; 4];
    input.read_exact(&mut len).ok()?;
    let len = u32::from_ne_bytes(len) as usize;
    if len > MAX_IN {
        return None;
    }
    let mut buf = vec![0u8; len];
    input.read_exact(&mut buf).ok()?;
    Some(serde_json::from_slice(&buf).unwrap_or(Value::Null))
}

/// What the program wrote next to this helper when it put it here.
struct Link {
    port: u16,
    token: String,
    app: Option<PathBuf>,
}

impl Link {
    fn find() -> Link {
        let here = std::env::current_exe().ok().and_then(|e| e.parent().map(|d| d.to_path_buf()));
        let v = here
            .as_ref()
            .and_then(|d| std::fs::read(d.join("link.json")).ok())
            .and_then(|b| serde_json::from_slice::<Value>(&b).ok())
            .unwrap_or(Value::Null);
        Link {
            port: v["port"].as_u64().unwrap_or(0) as u16,
            token: v["token"].as_str().unwrap_or("").to_string(),
            app: v["app"].as_str().map(PathBuf::from),
        }
    }
}

fn answer(link: &Link, msg: &Value) -> Value {
    let id = msg["id"].clone();
    let method = msg["method"].as_str().unwrap_or("GET").to_ascii_uppercase();
    let path = msg["path"].as_str().unwrap_or("").to_string();
    if path == "/hello" {
        return json!({ "id": id, "hello": true, "version": env!("CARGO_PKG_VERSION") });
    }
    let body = msg["body"].as_str().unwrap_or("").to_string();
    let wait = Duration::from_millis(msg["ms"].as_u64().unwrap_or(15000).clamp(500, 300_000));
    let mut link = Link { port: link.port, token: link.token.clone(), app: link.app.clone() };
    let mut tried = forward(&link, &method, &path, &body, wait);
    if tried.is_err() && msg["start"].as_bool().unwrap_or(false) {
        // the program is closed and the user asked for a download: open it
        if let Some(app) = link.app.clone() {
            let _ = std::process::Command::new(app).spawn();
            let until = Instant::now() + Duration::from_secs(20);
            while Instant::now() < until {
                std::thread::sleep(Duration::from_millis(400));
                link = Link::find();
                if forward(&link, &method, &path, &body, wait).is_ok() {
                    return json!({ "id": id, "status": 200, "body": r#"{"ok":true}"# });
                }
            }
        }
        return json!({ "id": id, "error": "down" });
    }
    match tried.as_mut() {
        Ok((status, text)) => {
            if text.len() > MAX_OUT {
                json!({ "id": id, "error": "big" })
            } else {
                json!({ "id": id, "status": *status, "body": text })
            }
        }
        Err(_) => json!({ "id": id, "error": "down" }),
    }
}

fn hex(b: &[u8]) -> String {
    b.iter().map(|x| format!("{x:02x}")).collect()
}

/// One signed request to the program; the answer's status and body.
fn forward(link: &Link, method: &str, path: &str, body: &str, wait: Duration) -> Result<(u16, String), ()> {
    if link.port == 0 || link.token.is_empty() {
        return Err(());
    }
    let mut s = TcpStream::connect_timeout(&([127, 0, 0, 1], link.port).into(), Duration::from_millis(800)).map_err(|_| ())?;
    let _ = s.set_read_timeout(Some(wait + Duration::from_secs(5)));
    let time = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis())
        .unwrap_or(0)
        .to_string();
    let nonce = format!("{:032x}", std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_nanos()).unwrap_or(0) ^ (std::process::id() as u128));
    let key = ring::hmac::Key::new(ring::hmac::HMAC_SHA256, link.token.as_bytes());
    let msg = format!("{method}\n{path}\n{time}\n{nonce}");
    let sig = hex(ring::hmac::sign(&key, msg.as_bytes()).as_ref());
    let head = format!(
        "{method} {path} HTTP/1.1\r\nHost: 127.0.0.1\r\nX-SwiftGet: 1\r\nX-Pakua-Time: {time}\r\nX-Pakua-Nonce: {nonce}\r\nX-Pakua-Sig: {sig}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
        body.len()
    );
    s.write_all(head.as_bytes()).map_err(|_| ())?;
    s.write_all(body.as_bytes()).map_err(|_| ())?;
    let mut out = String::new();
    let _ = s.read_to_string(&mut out);
    let status = out.split_whitespace().nth(1).and_then(|c| c.parse().ok()).unwrap_or(0);
    let body = out.split("\r\n\r\n").nth(1).unwrap_or("").to_string();
    Ok((status, body))
}
