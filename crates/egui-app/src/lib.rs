//! Program B's look (egui) over Program A's engine, plus the pieces the
//! browser add-in talks to: the local API (`bridge`), the add-in files the
//! program writes (`extension`) and the helper the browser starts
//! (`bin/host.rs`).
//!
//! Kept as a library so the app and the helper share one router and the app's
//! link step stays small enough to finish in one build window.

pub mod addurl;
pub mod app;
pub mod bridge;
pub mod commands;
pub mod engine;
pub mod extension;
pub mod icons;
pub mod model;
pub mod nativehost;
pub mod options;
pub mod progress;
pub mod sched;
pub mod theme;
pub mod tray;
