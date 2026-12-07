//! Pakua, egui skin prototype (milestone 1).
//!
//! Program B's IDM-classic chrome, painted with egui, over Program A's
//! download model. Run it normally for the window; run it with `--shot` for
//! a headless PNG (see README).
//! On Windows a release build is a GUI program: no console window behind it.
#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]


use pakua::{app, bridge, engine, extension, icons, model, nativehost};
use std::path::PathBuf;

fn main() -> eframe::Result {
    // the program was called something else before: bring an existing download
    // list across once, so nothing is lost
    model::migrate_old_data();
    let mut opts = app::Options {
        window: app::Win::Main,
        data_dir: None,
        sample: PathBuf::from(concat!(env!("CARGO_MANIFEST_DIR"), "/data/downloads.json")),
        shot: None,
        open_menu: None,
        dark: false,
        details: true,
    };
    // the browser extension's local API, ported from Program A's api.rs
    if !std::env::args().any(|a| a == "--shot" || a == "--where" || a == "-h" || a == "--help") {
        let _ = bridge::start(engine::config_json);
        // the add-in next to the program, with its key: no pairing detour
        let _ = extension::install();
        // the helper the browsers can start themselves, and the browsers told
        // where it is (off the start path: it writes files and runs reg.exe)
        {
            let dir = engine::data_dir();
            std::thread::spawn(move || {
                let _ = nativehost::install(&dir);
            });
        }
    }
    let mut args = std::env::args().skip(1);
    while let Some(a) = args.next() {
        match a.as_str() {
            "--data-dir" => opts.data_dir = args.next().map(PathBuf::from),
            "--sample" => {
                if let Some(p) = args.next() {
                    opts.sample = PathBuf::from(p);
                }
            }
            "--shot" => opts.shot = args.next().map(PathBuf::from),
            "--menu" => opts.open_menu = args.next().and_then(|v| v.parse().ok()),
            "--window" => {
                opts.window = match args.next().as_deref() {
                    Some("progress") => app::Win::Progress,
                    Some("addurl") => app::Win::AddUrl,
                    Some("options") => app::Win::Options,
                    Some("scheduler") => app::Win::Scheduler,
                    _ => app::Win::Main,
                }
            }
            "--no-details" => opts.details = false,
            "--where" => {
                let store = model::Store::load(opts.data_dir.as_deref(), &opts.sample);
                println!("{}", app::origin_note(&store));
                println!("{} records", store.records.len());
                return Ok(());
            }
            "-h" | "--help" => {
                println!("pakua [--data-dir DIR] [--sample FILE] [--shot PNG] [--menu N] [--window main|progress|addurl|options|scheduler] [--no-details] [--where]");
                return Ok(());
            }
            _ => {}
        }
    }

    let size = match opts.window {
        app::Win::Progress => [546.0, pakua::progress::size(opts.details).y],
        app::Win::AddUrl => [560.0, 118.0],
        app::Win::Options => [523.0, 584.0],
        app::Win::Scheduler => [651.0, 530.0],
        app::Win::Main => [930.0, 500.0],
    };
    let native = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size(size)
            .with_decorations(false)
            .with_resizable(true)
            .with_title("Pakua")
            .with_icon(icons::icon_data()),
        ..Default::default()
    };
    let opts2 = opts.clone();
    eframe::run_native(
        "Pakua",
        native,
        Box::new(move |cc| Ok(Box::new(app::Skin::new(cc, opts2.clone())))),
    )
}
