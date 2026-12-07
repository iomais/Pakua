//! The window: Program B's (IDM-classic) chrome, painted over Program A's list.
//!
//! Everything is painted by hand at fixed pixel sizes so the geometry matches
//! B's window: title bar, menu bar, icon toolbar, the Categories tree, the
//! download list with its funnelled column headers, and the status bar. Every
//! colour comes from `theme::Palette`, every size from `theme::Metrics`; the
//! layout numbers below are the only place a pixel offset is written down.

use crate::icons::{self, Tb, TreeIcon};
use crate::model::{self, DownloadRecord, Origin, Status, Store};
use crate::theme::{Metrics, Palette};
use egui::{
    Align2, Color32, CornerRadius, FontFamily, FontId, Galley, Painter, Pos2, Rect, Stroke, StrokeKind, Vec2,
};
use std::path::PathBuf;
use std::sync::Arc;

// ---- layout (measured from B's published main-window screenshot) ----------

const CAPTION_H: f32 = 30.0;
const MENUBAR_H: f32 = 18.0;
const TOOLBAR_H: f32 = 61.0;
const BODY_GAP: f32 = 11.0;
const TREE_X: f32 = 8.0;
const TREE_W: f32 = 142.0;
const LIST_GAP: f32 = 2.0;
const SCROLLBAR_H: f32 = 12.0;
const STATUSBAR_H: f32 = 31.0;

/// The toolbar, left to right: the button, its label, whether it is live, and
/// the x of the button's centre and of its split arrow (measured from B's
/// window, so the buttons land on the same pixels).
const TOOLBAR: &[(Tb, &str, bool, f32, Option<f32>)] = &[
    (Tb::AddUrl, "Add URL", true, 30.0, None),
    (Tb::AddTorrent, "Add Torrent", true, 100.0, Some(142.0)),
    (Tb::Resume, "Resume", false, 181.0, None),
    (Tb::Stop, "Stop", false, 248.0, None),
    (Tb::StopAll, "Stop All", false, 313.0, None),
    (Tb::Delete, "Delete", false, 379.0, None),
    (Tb::DeleteCompleted, "Delete Completed", true, 462.0, None),
    (Tb::Options, "Options", true, 543.0, None),
    (Tb::Scheduler, "Scheduler", true, 610.0, None),
    (Tb::StartQueue, "Start Queue", true, 679.0, Some(721.0)),
    (Tb::StopQueue, "Stop Queue", false, 763.0, Some(805.0)),
];

/// Which of A's commands a menu item stands for, by the label it shows.
fn cmd_of_label(label: &str) -> Option<crate::commands::Cmd> {
    use crate::commands::Cmd;
    Some(match label {
        "Add URL…" | "New Download…" => Cmd::AddUrl,
        "Add Torrent…" => Cmd::AddTorrent,
        "Add to browser…" => Cmd::AddToBrowser,
        "Batch Download…" => Cmd::AddBatch,
        "Grabber…" => Cmd::Grabber,
        "Scheduler…" => Cmd::Scheduler,
        "Import List…" => Cmd::ImportList,
        "Start" => Cmd::Resume,
        "Stop" => Cmd::Stop,
        "Stop All" => Cmd::StopAll,
        "Start Queue" => Cmd::StartQueue,
        "Stop Queue" => Cmd::StopQueue,
        "Delete" => Cmd::Delete,
        "Delete Completed" => Cmd::DeleteCompleted,
        "Refresh" => Cmd::Find,
        "Check for Updates…" => Cmd::CheckUpdate,
        "About Pakua" => Cmd::About,
        _ => return None,
    })
}

/// Which of A's commands each toolbar button stands for.
fn cmd_of(tb: Tb) -> crate::commands::Cmd {
    use crate::commands::Cmd;
    match tb {
        Tb::AddUrl => Cmd::AddUrl,
        Tb::AddTorrent => Cmd::AddTorrent,
        Tb::Resume => Cmd::Resume,
        Tb::Stop => Cmd::Stop,
        Tb::StopAll => Cmd::StopAll,
        Tb::Delete => Cmd::Delete,
        Tb::DeleteCompleted => Cmd::DeleteCompleted,
        Tb::Options => Cmd::Options,
        Tb::Scheduler => Cmd::Scheduler,
        Tb::StartQueue => Cmd::StartQueue,
        Tb::StopQueue => Cmd::StopQueue,
    }
}

const MENUS: [&str; 5] = ["Tasks", "File", "Downloads", "View", "Help"];

/// What a click can land on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Hot {
    Menu(usize),
    MenuItem(usize),
    Tb(usize),
    TbArrow(usize),
    Tree(usize),
    TreeClose,
    Row(usize),
    Header(usize),
    CapBar,
    CapMin,
    CapMax,
    CapClose,
}

/// Which part of the tree is chosen.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Filter {
    All,
    Unfinished,
    Finished,
    Queues,
    Category(usize),
}

impl Filter {
    fn keeps(self, r: &DownloadRecord, categories: &[String]) -> bool {
        match self {
            Filter::All => true,
            Filter::Unfinished => r.status.is_unfinished(),
            Filter::Finished => r.status == Status::Completed,
            Filter::Queues => r.queue.is_some(),
            Filter::Category(i) => categories.get(i).is_some_and(|c| *c == r.category),
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Col {
    Source,
    Name,
    Queue,
    Size,
    Status,
    TimeLeft,
    Rate,
    LastTry,
    Added,
    Description,
}

/// (column, header, width, funnel glyph, right-aligned)
const COLS: &[(Col, &str, f32, bool, bool)] = &[
    (Col::Source, "Source", 66.0, true, false),
    (Col::Name, "File Name", 149.0, true, false),
    (Col::Queue, "Q", 19.0, false, false),
    (Col::Size, "Size", 75.0, true, true),
    (Col::Status, "Status", 64.0, true, false),
    (Col::TimeLeft, "Time left", 74.0, true, false),
    (Col::Rate, "Transfer rate", 94.0, true, false),
    (Col::LastTry, "Last Try", 64.0, true, false),
    (Col::Added, "Added", 124.0, true, false),
    (Col::Description, "Description", 200.0, true, false),
];

/// Dialogs belong to the main window: they open centred on it instead of
/// wherever the window manager drops a new top-level window (the top-left of
/// the desktop, which is what the user saw).
fn centred_on_main(ctx: &egui::Context, vb: egui::ViewportBuilder, size: [f32; 2]) -> egui::ViewportBuilder {
    match ctx.input(|i| i.viewport().outer_rect) {
        Some(o) => {
            // A dialog belongs inside the main window: centre it, keep every
            // edge within the window, and when the dialog is bigger than the
            // window, shrink it to fit rather than let it hang outside.
            let w = size[0].min(o.width()).max(200.0);
            let h = size[1].min(o.height()).max(120.0);
            let x = (o.center().x - w * 0.5).clamp(o.left(), (o.right() - w).max(o.left()));
            let y = (o.center().y - h * 0.5).clamp(o.top(), (o.bottom() - h).max(o.top()));
            vb.with_inner_size([w, h]).with_position([x, y])
        }
        None => vb,
    }
}

/// Which window the prototype shows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Win {
    Main,
    Progress,
    AddUrl,
    Options,
    Scheduler,
}

/// What the prototype was asked to do at start-up.
#[derive(Clone, Debug)]
pub struct Options {
    pub window: Win,
    pub data_dir: Option<PathBuf>,
    pub sample: PathBuf,
    /// Save a PNG of the window here and quit (headless run).
    pub shot: Option<PathBuf>,
    /// Open this menu for the screenshot (0 = Tasks).
    pub open_menu: Option<usize>,
    pub dark: bool,
    /// Whether the progress window starts with its details showing.
    pub details: bool,
}

/// What a real Windows machine has to report back: the overlay and the log
/// file carry the same numbers, because a release build has no console.
struct Diag {
    last_click: String,
    last_hover: String,
    last_did: String,
    log_path: Option<PathBuf>,
}

impl Diag {
    fn new() -> Self {
        let path = diag_log_path();
        // keep the file readable: one session per run, very old runs trimmed away
        if let Ok(meta) = std::fs::metadata(&path) {
            if meta.len() > 1_000_000 {
                let _ = std::fs::remove_file(&path);
            }
        }
        Diag {
            last_click: "none".into(),
            last_hover: "none".into(),
            last_did: "nothing".into(),
            log_path: Some(path),
        }
    }

    fn write(&self, line: &str) {
        use std::io::Write;
        if let Some(p) = &self.log_path {
            if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(p) {
                let ts = std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .map(|d| d.as_secs())
                    .unwrap_or(0);
                let _ = writeln!(f, "{ts} {line}");
            }
        }
    }
}

/// Next to the exe when that folder is writable (a portable copy), otherwise
/// the per-user data folder, otherwise the temp folder.
fn diag_log_path() -> PathBuf {
    let mut dirs: Vec<PathBuf> = Vec::new();
    if let Some(d) = std::env::current_exe().ok().and_then(|p| p.parent().map(|d| d.to_path_buf())) {
        dirs.push(d);
    }
    if let Ok(local) = std::env::var("LOCALAPPDATA") {
        dirs.push(PathBuf::from(local).join("Pakua"));
    }
    dirs.push(std::env::temp_dir());
    for d in dirs {
        let p = d.join("pakua-diag.log");
        if std::fs::OpenOptions::new().create(true).append(true).open(&p).is_ok() {
            return p;
        }
    }
    PathBuf::from("pakua-diag.log")
}

pub struct Skin {
    pal: Palette,
    met: Metrics,
    store: Store,
    filter: Filter,
    sort: (Col, bool),
    /// every row the user has selected: a click picks one, Ctrl adds and
    /// removes, a drag sweeps a range, Ctrl+A takes all
    selected: Vec<u64>,
    /// the row a sweep started on
    sel_anchor: Option<usize>,
    /// a sweep is in progress
    drag_sel: bool,
    /// the sweep has left the row it started on
    drag_moved: bool,
    open_menu: Option<usize>,
    /// the open menu popup rect, so a press outside it can close the menu
    menu_popup: Option<egui::Rect>,
    show_tree: bool,
    show_statusbar: bool,
    hits: Vec<(Rect, Hot)>,
    hot: Option<Hot>,
    tree_rows: Vec<(String, usize, TreeIcon, Filter, bool, u64)>,
    hscroll: f32,
    vscroll: f32,
    /// the list's bottom scroll bar: its rect and how far it can travel
    hbar: Option<(Rect, f32)>,
    hbar_drag: bool,
    /// Which tab the progress window shows (0 status, 1 speed, 2 completion).
    prog_tab: usize,
    /// How far the progress window's connections table is scrolled, 0 to 1.
    prog_scroll: f32,
    /// Whether the progress window shows its segment bar and connections table.
    prog_details: bool,
    frames: u64,
    opts: Options,
    progress_open: Option<u64>,
    addurl_open: bool,
    addurl: crate::addurl::AddUrl,
    options_open: bool,
    sched_open: bool,
    last_cmd: Option<crate::commands::Cmd>,
    live: Option<crate::engine::EngineLink>,
    diag: Diag,
    opts_state: crate::options::State,
    sched_state: crate::sched::State,
}

impl Skin {
    pub fn new(cc: &eframe::CreationContext<'_>, opts: Options) -> Self {
        let mut met = Metrics::CLASSIC;
        met.font_ui = 11.5;
        met.font_ui_bold = 11.5;
        met.font_small = 11.0;
        let opts_window_addurl = opts.window == Win::AddUrl;
        install_fonts(&cc.egui_ctx);
        // Screenshots are pixel-for-pixel against B's published sizes, so they
        // stay at 1.0. A real window follows the display: at 125% or 150% the
        // whole skin scales, which is what B does too.
        if opts.shot.is_some() {
            cc.egui_ctx.set_pixels_per_point(1.0);
        }
        // On Windows this opens A's real manager; elsewhere it is None and the
        // mirrored model in model.rs carries the list.
        let live = crate::engine::EngineLink::open(opts.data_dir.clone());
        let mut store = Store::load(opts.data_dir.as_deref(), &opts.sample);
        if let Some(l) = &live {
            let (recs, sp) = l.snapshot();
            store.apply_engine(recs, sp, l.dir.clone());
        }
        let mut me = Skin {
            pal: Palette::CLASSIC,
            met,
            store,
            filter: Filter::All,
            sort: (Col::Added, true),
            selected: Vec::new(),
            sel_anchor: None,
            drag_sel: false,
            drag_moved: false,
            open_menu: opts.open_menu,
            menu_popup: None,
            show_tree: true,
            show_statusbar: true,
            hits: Vec::new(),
            hot: None,
            tree_rows: Vec::new(),
            hscroll: 0.0,
            vscroll: 0.0,
            hbar: None,
            hbar_drag: false,
            prog_tab: 0,
            prog_scroll: 0.0,
            prog_details: opts.details,
            frames: 0,
            opts,
            progress_open: None,
            addurl_open: opts_window_addurl,
            options_open: false,
            sched_open: false,
            last_cmd: None,
            live,
            diag: Diag::new(),
            opts_state: crate::options::State::default(),
            sched_state: crate::sched::State::default(),
            addurl: crate::addurl::AddUrl {
                url: "https://releases.ubuntu.com/26.04/ubuntu-26.04-desktop-amd64.iso".into(),
                ..Default::default()
            },
        };
        me.rebuild_tree();
        // one line at startup: where the log is, and what scale the window took
        let ppp = cc.egui_ctx.pixels_per_point();
        let log = me.diag.log_path.as_ref().map(|p| p.display().to_string()).unwrap_or_default();
        me.diag.write(&format!("start ppp={ppp:.3} log={log}"));
        // what the engine will really use, so a slow download can be read off
        // the log: the saved connection count and every per-host limit the
        // engine remembers after a server refused connections
        #[cfg(feature = "engine")]
        let edir = crate::engine::data_dir();
        #[cfg(not(feature = "engine"))]
        let edir = crate::model::data_root();
        let read = |name: &str| {
            std::fs::read_to_string(edir.join(name))
                .ok()
                .and_then(|t| serde_json::from_str::<serde_json::Value>(&t).ok())
        };
        let conn = read("settings.json")
            .and_then(|j| j.get("connections").map(|c| c.to_string()))
            .unwrap_or_else(|| "unset".into());
        let learned = read("server-limits.json").map(|j| j.to_string()).unwrap_or_else(|| "none".into());
        me.diag.write(&format!("connections saved={conn} learned={learned}"));
        me
    }

    // ---- data ----

    fn rebuild_tree(&mut self) {
        let cats = self.store.categories();
        let count = |f: Filter, cats: &[String]| self.store.records.iter().filter(|r| f.keeps(r, cats)).count();
        let mut rows = Vec::new();
        // the counts the reference shows: on the three summary rows only
        rows.push(("All Downloads".to_string(), 0, TreeIcon::Folder, Filter::All, true, count(Filter::All, &cats) as u64));
        for (i, c) in cats.iter().enumerate() {
            rows.push((c.clone(), 1, TreeIcon::Cat(icons::CatIcon::of(c)), Filter::Category(i), false, 0));
        }
        rows.push(("Unfinished".into(), 0, TreeIcon::FolderIn, Filter::Unfinished, false, count(Filter::Unfinished, &cats) as u64));
        rows.push(("Finished".into(), 0, TreeIcon::FolderDone, Filter::Finished, false, count(Filter::Finished, &cats) as u64));
        rows.push(("Queues".into(), 0, TreeIcon::FolderQueue, Filter::Queues, false, 0));
        self.tree_rows = rows;
    }

    fn rows(&self) -> Vec<DownloadRecord> {
        let cats = self.store.categories();
        let mut v: Vec<DownloadRecord> = self.store.records.iter().filter(|r| self.filter.keeps(r, &cats)).cloned().collect();
        let (col, asc) = self.sort;
        v.sort_by(|a, b| {
            let o = match col {
                Col::Source => a.is_web().cmp(&b.is_web()),
                Col::Name => a.file_name.to_lowercase().cmp(&b.file_name.to_lowercase()),
                Col::Queue => a.queue.cmp(&b.queue),
                Col::Size => a.total_size.unwrap_or(0).cmp(&b.total_size.unwrap_or(0)),
                Col::Status => a.status.label().cmp(b.status.label()),
                Col::TimeLeft => a.downloaded.cmp(&b.downloaded),
                Col::Rate => 0.cmp(&0),
                Col::LastTry => a.last_try.cmp(&b.last_try),
                Col::Added => a.added_at.cmp(&b.added_at),
                Col::Description => a.description.cmp(&b.description),
            };
            if asc {
                o
            } else {
                o.reverse()
            }
        });
        v
    }

    fn activate(&mut self, hot: Hot, ctx: &egui::Context) {
        self.diag.last_did = format!("{hot:?}");
        match hot {
            Hot::Menu(i) => {
                self.open_menu = if self.open_menu == Some(i) { None } else { Some(i) };
            }
            Hot::MenuItem(i) => {
                // The View toggles and File > Exit change the window itself;
                // every other item is one of A's commands and goes through the
                // same dispatch the toolbar uses.
                let menu = self.open_menu.unwrap_or(0);
                let label = menu_items(menu).get(i).map(|it| it.0).unwrap_or("");
                match label {
                    "Categories" => self.show_tree = !self.show_tree,
                    "Status Bar" => self.show_statusbar = !self.show_statusbar,
                    "Exit" => self.dispatch(crate::commands::Cmd::Quit, ctx),
                    other => {
                        if let Some(cmd) = cmd_of_label(other) {
                            self.dispatch(cmd, ctx);
                        }
                    }
                }
                self.open_menu = None;
            }
            Hot::Tree(i) => {
                if let Some(row) = self.tree_rows.get(i) {
                    self.filter = row.3;
                    self.selected.clear();
                }
            }
            Hot::TreeClose => self.show_tree = false,
            Hot::Row(i) => {
                // the release of a sweep is a click on the row it ended on:
                // it must not throw away the rows the sweep just took
                if !(self.drag_sel && self.drag_moved) {
                    let id = self.rows().get(i).map(|r| r.id);
                    // Ctrl comes from the click's own event as well: a quick
                    // Ctrl+click puts the press and the release in one frame,
                    // where the current modifier state is already back to none
                    let ctrl = ctx.input(|i| {
                        i.modifiers.ctrl
                            || i.modifiers.command
                            || i.events.iter().any(|e| {
                                matches!(e, egui::Event::PointerButton { button: egui::PointerButton::Primary, pressed: false, modifiers, .. }
                                    if modifiers.ctrl || modifiers.command)
                            })
                    });
                    if ctrl {
                        match self.selected.iter().position(|s| Some(*s) == id) {
                            Some(at) => {
                                self.selected.remove(at);
                            }
                            None => {
                                if let Some(id) = id {
                                    self.selected.push(id);
                                }
                            }
                        }
                    } else {
                        self.selected = id.into_iter().collect();
                    }
                }
                self.sel_anchor = Some(i);
            }
            Hot::Header(i) => {
                let col = COLS[i].0;
                self.sort = if self.sort.0 == col { (col, !self.sort.1) } else { (col, true) };
            }
            Hot::CapBar => {}
            Hot::CapMin => {
                if !crate::tray::to_tray(ctx) {
                    ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(true));
                }
            }
            Hot::CapMax => toggle_maximized(ctx),
            Hot::CapClose => ctx.send_viewport_cmd(egui::ViewportCommand::Close),
            _ => {}
        }
    }

    // ---- painting helpers ----

    fn galley(&self, ctx: &egui::Context, text: &str, size: f32, bold: bool) -> Arc<Galley> {
        let family = if bold { FontFamily::Name("bold".into()) } else { FontFamily::Proportional };
        ctx.fonts_mut(|f| f.layout_no_wrap(text.to_owned(), FontId::new(size, family), Color32::PLACEHOLDER))
    }

    fn label(&self, ctx: &egui::Context, p: &Painter, pos: Pos2, text: &str, size: f32, color: Color32, bold: bool) {
        let g = self.galley(ctx, text, size, bold);
        p.galley(pos, g, color);
    }

    fn label_clipped(
        &self,
        ctx: &egui::Context,
        p: &Painter,
        pos: Pos2,
        clip: Rect,
        text: &str,
        size: f32,
        color: Color32,
        bold: bool,
    ) {
        let g = self.galley(ctx, text, size, bold);
        p.with_clip_rect(clip).galley(pos, g, color);
    }

    /// The text, cut and given a trailing "…" when it does not fit `max_w`.
    fn elide(&self, ctx: &egui::Context, text: &str, size: f32, max_w: f32) -> String {
        if self.galley(ctx, text, size, false).size().x <= max_w {
            return text.to_string();
        }
        let chars: Vec<char> = text.chars().collect();
        let mut n = chars.len();
        while n > 1 {
            n -= 1;
            let cut: String = chars[..n].iter().collect();
            let s = format!("{cut}…");
            if self.galley(ctx, &s, size, false).size().x <= max_w {
                return s;
            }
        }
        "…".to_string()
    }

    // ---- the window ----

    pub fn render(&mut self, ctx: &egui::Context, full: Rect, painter: Painter) {
        let pal = self.pal;
        let p = painter;
        // the engine is the source of truth: pull its snapshot before painting
        if self.opts.window == Win::Main {
            if let Some(l) = &self.live {
                let (recs, sp) = l.snapshot();
                let dir = l.dir.clone();
                let grew = recs.len() != self.store.records.len();
                self.store.apply_engine(recs, sp, dir);
                if grew {
                    self.rebuild_tree();
                }
            }
        }
        // the engine keeps downloading between clicks: repaint while there is
        // something to show, so a status change is never left waiting for a
        // mouse move
        let busy = self.store.records.iter().any(|r| {
            matches!(r.status, crate::model::Status::Queued | crate::model::Status::Connecting | crate::model::Status::Assembling)
        });
        ctx.request_repaint_after(std::time::Duration::from_millis(if self.store.downloading() > 0 || busy {
            200
        } else {
            900
        }));
        if self.opts.window == Win::Options {
            p.rect_filled(full, CornerRadius::ZERO, pal.window);
            crate::options::paint(ctx, &p, full, &self.pal, &self.met, &self.opts_state);
            self.screenshot_tick(ctx);
            return;
        }
        if self.opts.window == Win::Scheduler {
            p.rect_filled(full, CornerRadius::ZERO, pal.window);
            crate::sched::paint(ctx, &p, full, &self.pal, &self.met, &self.sched_state, &[]);
            self.screenshot_tick(ctx);
            return;
        }
        if self.opts.window == Win::AddUrl {
            p.rect_filled(full, CornerRadius::ZERO, pal.window);
            let st = self.addurl.clone();
            crate::addurl::paint(ctx, &p, full, &st, &self.pal, &self.met);
            self.screenshot_tick(ctx);
            return;
        }
        if self.opts.window == Win::Progress {
            let rec = self
                .store
                .records
                .iter()
                .find(|r| r.status.is_running())
                .or_else(|| self.store.records.first())
                .cloned();
            if let Some(rec) = rec {
                let _ = crate::progress::paint(
                    ctx,
                    &p,
                    full,
                    &rec,
                    &self.store,
                    &self.pal,
                    &self.met,
                    self.prog_tab,
                    self.prog_scroll,
                    self.prog_details,
                );
            } else {
                p.rect_filled(full, CornerRadius::ZERO, pal.window);
            }
            self.screenshot_tick(ctx);
            return;
        }
        p.rect_filled(full, CornerRadius::ZERO, pal.window);

        // hover comes from the rects painted last frame
        let ptr = ctx.input(|i| i.pointer.hover_pos());
        self.hot = ptr.and_then(|pp| self.hits.iter().rev().find(|(r, _)| r.contains(pp)).map(|(_, h)| *h));
        let clicked = ctx.input(|i| i.pointer.primary_clicked());

        // the list's scroll bars: the wheel moves the rows, dragging the bottom
        // bar moves across the columns
        if let Some((bar, max_off)) = self.hbar {
            let pressed = ctx.input(|i| i.pointer.primary_pressed());
            let down = ctx.input(|i| i.pointer.primary_down());
            let pos = ctx.input(|i| i.pointer.interact_pos());
            if pressed && pos.map(|p| bar.expand(2.0).contains(p)).unwrap_or(false) {
                self.hbar_drag = true;
            }
            if !down {
                self.hbar_drag = false;
            }
            if self.hbar_drag {
                // the bar follows the pointer itself: no easing, no snapping,
                // and a repaint every frame so it cannot lag behind the drag
                if let Some(p) = pos {
                    // A quarter of the easing it had: the bar still settles
                    // into place instead of stopping dead, but it tracks the
                    // pointer closely. One repaint per frame keeps it moving.
                    let frac = ((p.x - bar.left()) / bar.width().max(1.0)).clamp(0.0, 1.0);
                    let target = frac * max_off;
                    self.hscroll += (target - self.hscroll) * 0.25;
                }
                ctx.request_repaint();
            }
        }
        let wheel = ctx.input(|i| i.smooth_scroll_delta.y);
        if wheel != 0.0 && ptr.map(|p| p.y > 100.0).unwrap_or(false) {
            self.vscroll = (self.vscroll - wheel / 30.0).max(0.0);
            ctx.request_repaint();
        }
        if std::env::var_os("PAKUA_DEBUG_CLICK").is_some() {
            ctx.input(|i| {
                for e in &i.events {
                    eprintln!("[ev] {e:?}");
                }
            });
        }
        // every change of what is under the pointer goes to the log: it is the
        // first thing to read when a click lands somewhere other than it looks
        let hover = self.hot.map(|h| format!("{h:?}")).unwrap_or_else(|| "none".to_string());
        if hover != self.diag.last_hover {
            self.diag.last_hover = hover.clone();
            let line = self.diag_line(ctx, full, ptr);
            self.diag.write(&format!("hover {hover} | {line}"));
        }
        self.hits.clear();

        let cap = Rect::from_min_size(full.min, Vec2::new(full.width(), CAPTION_H));
        let mb = Rect::from_min_size(Pos2::new(full.left(), cap.bottom()), Vec2::new(full.width(), MENUBAR_H));
        let tb = Rect::from_min_size(Pos2::new(full.left(), mb.bottom()), Vec2::new(full.width(), TOOLBAR_H));
        let body_top = tb.bottom() + BODY_GAP;
        let sb_h = if self.show_statusbar { STATUSBAR_H } else { 0.0 };
        let body_bottom = full.bottom() - sb_h;
        let body = Rect::from_min_max(Pos2::new(full.left(), body_top), Pos2::new(full.right(), body_bottom));

        self.paint_caption(ctx, &p, cap);
        self.paint_menubar(ctx, &p, mb);
        self.paint_toolbar(ctx, &p, tb);

        let list_left = if self.show_tree { TREE_X + TREE_W + LIST_GAP } else { TREE_X };
        if self.show_tree {
            let tree = Rect::from_min_max(Pos2::new(TREE_X, body.top()), Pos2::new(TREE_X + TREE_W, body.bottom() - 1.0));
            self.paint_tree(ctx, &p, tree);
        }
        let list = Rect::from_min_max(
            Pos2::new(list_left, body.top()),
            Pos2::new(full.right() - TREE_X, body.bottom() - 1.0),
        );
        self.paint_list(ctx, &p, list);

        if self.show_statusbar {
            let sb = Rect::from_min_size(Pos2::new(full.left(), full.bottom() - STATUSBAR_H), Vec2::new(full.width(), STATUSBAR_H));
            self.paint_statusbar(ctx, &p, sb);
        }

        if let Some(open) = self.open_menu {
            self.paint_menu(ctx, &p, mb, open);
        }

        // Escape closes an open menu
        if self.open_menu.is_some() && ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
            self.open_menu = None;
        }

        if clicked {
            // hit-test the frame that is on screen right now: a click can
            // arrive without a hover frame before it (first click after the
            // window takes focus), and last frame's rects may be gone.
            // The result always REPLACES the hovered target: a stale hover
            // kept the menu open and re-fired the item it was last over.
            let mut dismissed = false;
            if let Some(pp) = ptr.or_else(|| ctx.input(|i| i.pointer.interact_pos())) {
                // topmost wins: the popup is painted last, so it is tested
                // first, and a menu item is not shadowed by the toolbar under it
                self.hot = self.hits.iter().rev().find(|(r, _)| r.contains(pp)).map(|(_, h)| *h);
                // a press outside the open popup closes it, and is spent on that
                // close: it must not also press whatever sat underneath
                if self.open_menu.is_some() {
                    let inside = self.menu_popup.map(|r| r.contains(pp)).unwrap_or(false);
                    if !inside && !matches!(self.hot, Some(Hot::Menu(_))) {
                        dismissed = true;
                        self.open_menu = None;
                    }
                }
            }
            if dismissed {
                self.hot = None;
            }
            self.diag.last_click = self.hot.map(|h| format!("{h:?}")).unwrap_or_else(|| "none".to_string());
            let line = self.diag_line(ctx, full, ptr);
            self.diag.write(&format!("click | {line}"));
            if std::env::var_os("PAKUA_DEBUG_CLICK").is_some() {
                eprintln!("[dbg] {line}");
                for (r, h) in &self.hits {
                    eprintln!("[dbg]   {h:?} {r:?}");
                }
            }
            if let Some(h) = self.hot {
                self.activate(h, ctx);
            } else {
                self.open_menu = None;
            }
            // a click anywhere that is not the open menu or its titles closes it
            if self.open_menu.is_some() && !matches!(self.hot, Some(Hot::MenuItem(_)) | Some(Hot::Menu(_))) {
                self.open_menu = None;
            }
        }

        // a sweep over the list: every row the pointer passes over is taken,
        // and rows it comes back off are dropped again
        let (down, pressed, released) = ctx.input(|i| {
            (i.pointer.primary_down(), i.pointer.primary_pressed(), i.pointer.primary_released())
        });
        if let Some(pos) = ctx.input(|i| i.pointer.interact_pos()) {
            let over_row = self
                .hits
                .iter()
                .rev()
                .find(|(r, h)| matches!(h, Hot::Row(_)) && r.contains(pos))
                .and_then(|(_, h)| match h {
                    Hot::Row(i) => Some(*i),
                    _ => None,
                });
            // a sweep starts on the row the button went down on, not on
            // whatever row an earlier click left as the anchor. Ctrl+click
            // adds and removes rows, so it never starts a sweep: the sweep
            // would replace the selection the click is meant to add to.
            if pressed && over_row.is_some() {
                let ctrl = ctx.input(|i| i.modifiers.ctrl || i.modifiers.command);
                self.drag_sel = !ctrl;
                self.drag_moved = false;
                self.sel_anchor = over_row;
            }
            if self.drag_sel {
                if let Some(i) = over_row {
                    let a = self.sel_anchor.unwrap_or(i);
                    if i != a {
                        self.drag_moved = true;
                    }
                    let (lo, hi) = if a <= i { (a, i) } else { (i, a) };
                    let rows = self.rows();
                    self.selected = rows.iter().skip(lo).take(hi - lo + 1).map(|r| r.id).collect();
                }
            }
            if released || !down {
                self.drag_sel = false;
            }
        }
        // Ctrl+A takes the whole list; the modifiers come from the key event
        // itself, because a quick tap releases Ctrl inside the same frame
        if ctx.input(|i| {
            i.events.iter().any(|e| {
                matches!(e, egui::Event::Key { key: egui::Key::A, pressed: true, modifiers, .. }
                    if modifiers.ctrl || modifiers.command)
            })
        }) {
            self.selected = self.rows().iter().map(|r| r.id).collect();
        }

        // a double-click opens the progress window as its own window
        if let Some(h) = self.hot {
            if let Hot::Row(_) = h {
                if ctx.input(|i| i.pointer.button_double_clicked(egui::PointerButton::Primary)) {
                    self.progress_open = self.selected.last().copied();
                }
            }
        }
        if let Some(Hot::Tb(i)) = self.hot {
            if ctx.input(|i| i.pointer.primary_clicked()) && self.tb_enabled(TOOLBAR[i].0) {
                self.dispatch(cmd_of(TOOLBAR[i].0), ctx);
            }
        }
        if self.sched_open && self.opts.window == Win::Main {
            let pal = self.pal;
            let met = self.met;
            let queues = self.live.as_ref().map(|l| l.queues()).unwrap_or_default();
            let mut st = self.sched_state.clone();
            let mut close = false;
            let mut done: Option<crate::sched::Act> = None;
            let vb = egui::ViewportBuilder::default()
                .with_inner_size([651.0, 530.0])
                .with_decorations(false)
                .with_title("Scheduler");
            let vb = centred_on_main(ctx, vb, [651.0, 530.0]);
            ctx.show_viewport_immediate(egui::ViewportId::from_hash_of("sched"), vb, |ui, _c| {
                let r = ui.max_rect();
                let p2 = ui.painter().clone();
                let bar = Rect::from_min_size(r.min, Vec2::new(r.width(), crate::sched::CAPTION_H));
                caption_behavior(ui, bar, true, false);
                if let Some(which) = caption_act(ui.ctx(), bar) {
                    if which == 2 {
                        close = true;
                    } else {
                        caption_command(ui.ctx(), which, false);
                    }
                }
                let (hits, retries_box) = crate::sched::paint(ui.ctx(), &p2, r, &pal, &met, &st, &queues);
                let c = ui.ctx().clone();
                if c.input(|i| i.key_pressed(egui::Key::Escape)) || c.input(|i| i.viewport().close_requested()) {
                    close = true;
                }
                // the same real interactions as the Options window
                for (i, (rect, act)) in hits.iter().enumerate() {
                    if !ui.interact(*rect, ui.id().with(("sch", i)), egui::Sense::click()).clicked() {
                        continue;
                    }
                    match act {
                        crate::sched::Act::Queue(i) => st.sel = *i,
                        crate::sched::Act::Tab(i) => st.tab = *i,
                        crate::sched::Act::Toggle(i) => {
                            if let Some(v) = st.checks.get_mut(*i) {
                                *v = !*v;
                            }
                        }
                        crate::sched::Act::Mode(m) => st.mode = *m,
                        crate::sched::Act::DateCombo => st.date_open = !st.date_open,
                        crate::sched::Act::DatePick(i) => {
                            st.date_day = *i;
                            st.date_open = false;
                        }
                        crate::sched::Act::DateClose => st.date_open = false,
                        crate::sched::Act::ShutCombo => st.shut_open = !st.shut_open,
                        crate::sched::Act::ShutPick(i) => {
                            st.shut = *i;
                            st.shut_open = false;
                        }
                        crate::sched::Act::ShutClose => st.shut_open = false,
                        crate::sched::Act::PickFile => {
                            // A's own picker on Windows; off Windows there is no
                            // native dialog, so the field stays empty
                            #[cfg(windows)]
                            if let Some(p) = rfd::FileDialog::new().pick_file() {
                                st.open_file = p.display().to_string();
                            }
                        }
                        crate::sched::Act::SpinStart(d) => {
                            st.start_min = (*d as i32 + st.start_min as i32).rem_euclid(24 * 60) as u32
                        }
                        crate::sched::Act::SpinStop(d) => {
                            st.stop_min = (*d as i32 + st.stop_min as i32).rem_euclid(24 * 60) as u32
                        }
                        crate::sched::Act::Close => close = true,
                        other => done = Some(*other),
                    }
                }
                // the retries field is a real text box, and it is put last so
                // it takes the click before the check box row under it
                // the retries field is a real text box, typed into the way B's is
                if !retries_box.is_negative() {
                    ui.put(
                        retries_box.shrink(2.0),
                        egui::TextEdit::singleline(&mut st.retries)
                            .frame(egui::Frame::NONE)
                            .margin(egui::Margin::ZERO)
                            .font(egui::FontId::proportional(met.font_ui)),
                    );
                }
            });
            self.sched_state = st;
            // the queue buttons act on A's own queues, through A's manager
            if let Some(act) = done {
                if let Some(l) = &self.live {
                    let sel = self.sched_state.sel.min(queues.len().saturating_sub(1));
                    let id = queues.get(sel).map(|(id, _, _)| *id);
                    match act {
                        crate::sched::Act::NewQueue => {
                            let name = format!("Queue {}", queues.len() + 1);
                            l.new_queue(&name);
                        }
                        crate::sched::Act::Delete => {
                            if let Some(id) = id {
                                l.delete_queue(id);
                            }
                        }
                        crate::sched::Act::StartNow => {
                            if let Some(id) = id {
                                l.start_queue(id);
                            }
                        }
                        crate::sched::Act::Stop => {
                            if let Some(id) = id {
                                l.stop_queue(id);
                            }
                        }
                        _ => {}
                    }
                }
            }
            if close {
                self.sched_open = false;
            }
        }

        if self.options_open && self.opts.window == Win::Main {
            let pal = self.pal;
            let met = self.met;
            let mut st = self.opts_state.clone();
            let mut close = false;
            let mut save = false;
            let vb = egui::ViewportBuilder::default()
                .with_inner_size([523.0, 584.0])
                .with_decorations(false)
                .with_title("Pakua Configuration");
            let vb = centred_on_main(ctx, vb, [523.0, 584.0]);
            ctx.show_viewport_immediate(egui::ViewportId::from_hash_of("options"), vb, |ui, _c| {
                let r = ui.max_rect();
                let p2 = ui.painter().clone();
                let bar = Rect::from_min_size(r.min, Vec2::new(r.width(), crate::options::CAPTION_H));
                caption_behavior(ui, bar, true, false);
                if let Some(which) = caption_act(ui.ctx(), bar) {
                    if which == 2 {
                        close = true;
                    } else {
                        caption_command(ui.ctx(), which, false);
                    }
                }
                let hits = crate::options::paint(ui.ctx(), &p2, r, &pal, &met, &st);
                let c = ui.ctx().clone();
                // the open list takes the arrow keys and Enter; Escape closes
                // the list first and the window only when no list is open
                if st.dup_open {
                    let n = crate::options::DUPS.len();
                    if c.input(|i| i.key_pressed(egui::Key::ArrowDown)) {
                        st.dup = (st.dup + 1) % n;
                    }
                    if c.input(|i| i.key_pressed(egui::Key::ArrowUp)) {
                        st.dup = (st.dup + n - 1) % n;
                    }
                    if c.input(|i| i.key_pressed(egui::Key::Enter)) {
                        st.dup_open = false;
                    }
                }
                if c.input(|i| i.key_pressed(egui::Key::Escape)) {
                    if st.dup_open {
                        st.dup_open = false;
                    } else {
                        close = true;
                    }
                }
                if c.input(|i| i.viewport().close_requested()) {
                    close = true;
                }
                // every painted target becomes a real egui interaction, in
                // this viewport's own Ui: the click lands on the widget itself,
                // at any DPI, instead of on a second hit test of our own
                let mut clicked: Option<crate::options::Act> = None;
                for (i, (rect, act)) in hits.iter().enumerate() {
                    // the Save to folder box is a text field, not a button
                    if matches!(act, crate::options::Act::DirField) {
                        continue;
                    }
                    if ui.interact(*rect, ui.id().with(("opt", i)), egui::Sense::click()).clicked() {
                        clicked = Some(*act);
                    }
                }
                // the Save to page's folder box: typed straight in, and a folder
                // that does not exist yet is fine - it is made at download time
                if let Some((box_rect, _)) = hits
                    .iter()
                    .find(|(_, a)| matches!(a, crate::options::Act::DirField))
                {
                    let mut field_ui = ui.new_child(
                        egui::UiBuilder::new()
                            .max_rect(*box_rect)
                            .layout(egui::Layout::left_to_right(egui::Align::Center)),
                    );
                    let edit_w = (box_rect.width() - 10.0).max(40.0);
                    let edit = egui::TextEdit::singleline(&mut st.dir)
                        .frame(egui::Frame::NONE)
                        .desired_width(edit_w)
                        .margin(egui::Margin::symmetric(4, 2));
                    field_ui.add_sized([edit_w, box_rect.height()], edit);
                }
                if let Some(act) = clicked {
                    // anything but the list itself shuts it, without a change
                    if !matches!(
                        act,
                        crate::options::Act::DuplicateCombo | crate::options::Act::DupPick(_) | crate::options::Act::DupClose
                    ) {
                        st.dup_open = false;
                    }
                    match act {
                        crate::options::Act::Tab(i) => st.page = i,
                        crate::options::Act::Check(i) => {
                            if let Some(v) = st.checks.get_mut(i) {
                                *v = !*v;
                            }
                        }
                        crate::options::Act::DuplicateCombo => st.dup_open = !st.dup_open,
                        crate::options::Act::DupPick(i) => {
                            st.dup = i.min(crate::options::DUPS.len() - 1);
                            st.dup_open = false;
                        }
                        crate::options::Act::DupClose => st.dup_open = false,
                        crate::options::Act::UserAgent => st.ua_auto = !st.ua_auto,
                        crate::options::Act::GenCheck(i) => {
                            if let Some(v) = st.gen.get_mut(i) {
                                *v = !*v;
                                if i == 5 {
                                    // "Minimize to the notification area"
                                    crate::tray::set_option(*v);
                                }
                            }
                        }
                        crate::options::Act::BrowserCheck(i) => {
                            if let Some(v) = st.browsers.get_mut(i) {
                                *v = !*v;
                            }
                        }
                        crate::options::Act::SaveCheck(i) => {
                            if let Some(v) = st.save_checks.get_mut(i) {
                                *v = !*v;
                            }
                        }
                        crate::options::Act::CategoryCombo => {
                            st.combo_open = if st.combo_open == Some(0) { None } else { Some(0) }
                        }
                        crate::options::Act::CategoryPick(i) => {
                            st.category = i.min(crate::options::CATEGORIES.len() - 1);
                            st.combo_open = None;
                        }
                        crate::options::Act::CategoryClose => st.combo_open = None,
                        crate::options::Act::DirBrowse => {
                            if let Some(dir) = crate::nativehost::pick_folder() {
                                st.dir = dir.display().to_string();
                            }
                        }
                        crate::options::Act::DirField => {}
                        crate::options::Act::Info(msg) => Skin::info_box("Pakua - Options", msg),
                        crate::options::Act::RegRadio(i) => st.reg_system = i == 0,
                        crate::options::Act::SitesRadio(i) => st.sites_cookie = i.min(1),
                        crate::options::Act::ConnAllow => st.conn_allow = !st.conn_allow,
                        crate::options::Act::ConnUp => {
                            let top = if st.conn_allow { 64 } else { 32 };
                            st.conn = (st.conn + 1).min(top);
                        }
                        crate::options::Act::ConnDown => st.conn = st.conn.saturating_sub(1).max(1),
                        crate::options::Act::ConnLimits => st.conn_limits = !st.conn_limits,
                        crate::options::Act::ConnWarn => st.conn_warn = !st.conn_warn,
                        crate::options::Act::RemoteOn => st.remote_on = !st.remote_on,
                        crate::options::Act::ProxyTop => st.proxy_top = !st.proxy_top,
                        crate::options::Act::ProxyRadio(i) => st.proxy_radio = i.min(3),
                        crate::options::Act::ProxyProto(i) => {
                            if let Some(v) = st.proxy_proto.get_mut(i) {
                                *v = !*v;
                            }
                        }
                        crate::options::Act::ProxyPasv => st.pasv = !st.pasv,
                        crate::options::Act::AcctCheck(i) => {
                            if let Some(v) = st.acct.get_mut(i) {
                                *v = !*v;
                            }
                        }
                        crate::options::Act::SoundCheck(i) => {
                            if let Some(v) = st.sounds.get_mut(i) {
                                *v = !*v;
                            }
                        }
                        crate::options::Act::ArchCheck(i) => {
                            if let Some(v) = st.arch.get_mut(i) {
                                *v = !*v;
                            }
                        }
                        crate::options::Act::ComboOpen(id) => {
                            st.combo_open = if st.combo_open == Some(id) { None } else { Some(id) }
                        }
                        crate::options::Act::ComboPick(id, i) => {
                            match id {
                                1..=3 => {
                                    if let Some(v) = st.reg.get_mut(id - 1) {
                                        *v = i;
                                    }
                                }
                                4 => st.arch_combo = i.min(crate::options::ARCHIVE_DEST.len() - 1),
                                5 => st.sites_browser = i.min(crate::options::BROWSERS.len() - 1),
                                6 => st.adapter = i.min(crate::options::ADAPTERS.len() - 1),
                                7 => st.dns = i.min(crate::options::DNS.len() - 1),
                                8 => st.remote_listen = i.min(crate::options::LISTEN.len() - 1),
                                _ => {}
                            }
                            st.combo_open = None;
                        }
                        crate::options::Act::ComboClose => st.combo_open = None,
                        crate::options::Act::Ok => {
                            save = true;
                            close = true;
                        }
                        crate::options::Act::EditProgress => Skin::info_box(
                            "Customize \"Download progress\" dialog",
                            "Program A's progress window has no settings of its own: it shows the file name, size, speed and time left, and that layout is fixed.\n\nThis port draws that same window, so there is nothing to set here yet.",
                        ),
                        crate::options::Act::EditVirus => Skin::info_box(
                            "Virus checking settings",
                            "Program A does not scan downloads, so it has no virus-checking settings to show.\n\nNothing is scanned by this program.",
                        ),
                        crate::options::Act::Help => Skin::info_box(
                            "Pakua - Options",
                            "Downloads: what the program shows when a download starts or finishes, and how a duplicate link is handled.\n\nThe other tabs are Program A's settings; they are not drawn in this port yet.",
                        ),
                        _ => {}
                    }
                }
            });
            self.opts_state = st;
            if save {
                // only the boxes that have a Program A setting are written, and
                // over A's current values, so nothing else is clobbered
                if let Some(l) = &self.live {
                    let mut e = l.settings();
                    e.show_complete_dialog = self.opts_state.checks[2];
                    if !self.opts_state.ua_auto && !self.opts_state.ua.trim().is_empty() {
                        e.user_agent = self.opts_state.ua.trim().to_string();
                    }
                    // the Save to folder, straight into A's own setting; an
                    // empty box leaves A's choice alone
                    let folder = self.opts_state.dir.trim().to_string();
                    if !folder.is_empty() {
                        e.download_dir = std::path::PathBuf::from(folder);
                    }
                    // the connection count, as the spinner shows it
                    e.connections = self.opts_state.conn;
                    let ok = l.apply_settings(&e);
                    self.diag.write(&format!("options save ok={ok}"));
                }
            }
            if close {
                self.options_open = false;
            }
        }

        if self.addurl_open && self.opts.window == Win::Main {
            let pal = self.pal;
            let met = self.met;
            let mut st = self.addurl.clone();
            let mut close = false;
            let mut submit: Option<String> = None;
            let vb = egui::ViewportBuilder::default()
                .with_inner_size([560.0, 150.0])
                .with_decorations(false)
                .with_title("Enter new address to download");
            let vb = centred_on_main(ctx, vb, [560.0, 150.0]);
            // Everything a click can land on is decided INSIDE this closure:
            // that is the child viewport's own input. Reading the pointer after
            // the closure reads the parent window's pointer, which never sees a
            // click in the dialog - that was the "buttons do nothing" bug.
            ctx.show_viewport_immediate(egui::ViewportId::from_hash_of("addurl"), vb, |ui, _c| {
                let c = ui.ctx().clone();
                let r = ui.max_rect();
                let p2 = ui.painter().clone();
                let bar = Rect::from_min_size(r.min, Vec2::new(r.width(), crate::addurl::CAPTION_H));
                caption_behavior(ui, bar, true, false);
                if let Some(which) = caption_act(&c, bar) {
                    if which == 2 {
                        close = true;
                    } else {
                        caption_command(&c, which, false);
                    }
                }
                let acts = crate::addurl::paint(&c, &p2, r, &st, &pal, &met);

                // the address box is a real text field laid over the painted one
                if let Some((box_rect, _)) = acts.iter().find(|(_, a)| matches!(a, crate::addurl::Act::Address)) {
                    let mut field_ui = ui.new_child(
                        egui::UiBuilder::new()
                            .max_rect(*box_rect)
                            .layout(egui::Layout::left_to_right(egui::Align::Center)),
                    );
                    // stop the text before the painted history arrow at the end,
                    // or the last characters run under it
                    let edit_w = (box_rect.width() - 26.0).max(40.0);
                    let edit = egui::TextEdit::singleline(&mut st.url)
                        .frame(egui::Frame::NONE)
                        .desired_width(edit_w)
                        .margin(egui::Margin::symmetric(4, 2));
                    let resp = field_ui.add_sized([edit_w, box_rect.height()], edit);
                    // take the keyboard as soon as the dialog is up
                    if c.memory(|m| m.focused()).is_none() {
                        resp.request_focus();
                    }
                    if c.input(|i| i.key_pressed(egui::Key::Enter)) && !st.url.trim().is_empty() {
                        submit = Some(st.url.trim().to_string());
                        close = true;
                    }
                }

                // the Save to box is a real text field too
                if let Some((box_rect, _)) = acts.iter().find(|(_, a)| matches!(a, crate::addurl::Act::SaveTo)) {
                    let mut field_ui = ui.new_child(
                        egui::UiBuilder::new()
                            .max_rect(*box_rect)
                            .layout(egui::Layout::left_to_right(egui::Align::Center)),
                    );
                    let edit_w = (box_rect.width() - 10.0).max(40.0);
                    let edit = egui::TextEdit::singleline(&mut st.save_to)
                        .frame(egui::Frame::NONE)
                        .desired_width(edit_w)
                        .margin(egui::Margin::symmetric(4, 2));
                    field_ui.add_sized([edit_w, box_rect.height()], edit);
                }

                // the caption's own X
                let cross = egui::Rect::from_center_size(
                    egui::Pos2::new(r.right() - 16.0, r.top() + 12.0),
                    egui::Vec2::splat(20.0),
                );
                if let Some(pos) = c.input(|i| i.pointer.interact_pos()) {
                    if c.input(|i| i.pointer.primary_clicked()) {
                        if std::env::var_os("PAKUA_DEBUG_CLICK").is_some() {
                            eprintln!("[dbg] addurl ppp={} rect={:?} ptr=[{} {}]", c.pixels_per_point(), r, pos.x, pos.y);
                            for (rect, act) in &acts {
                                eprintln!("[dbg] addurl   {act:?} {:?}", rect);
                            }
                            eprintln!("[dbg] addurl   cross {:?}", cross);
                        }
                        if cross.contains(pos) {
                            close = true;
                        }
                        for (rect, act) in &acts {
                            if !rect.contains(pos) {
                                continue;
                            }
                            match act {
                                crate::addurl::Act::Auth => st.auth = !st.auth,
                                crate::addurl::Act::Browse => {
                                    if let Some(dir) = crate::nativehost::pick_folder() {
                                        st.save_to = dir.display().to_string();
                                    }
                                }
                                crate::addurl::Act::Cancel => close = true,
                                crate::addurl::Act::Ok => {
                                    if st.url.trim().is_empty() {
                                        st.error = Some("Invalid address".into());
                                    } else {
                                        submit = Some(st.url.trim().to_string());
                                        close = true;
                                    }
                                }
                                _ => {}
                            }
                        }
                    }
                }
                if c.input(|i| i.key_pressed(egui::Key::Escape)) || c.input(|i| i.viewport().close_requested()) {
                    close = true;
                }
            });
            self.addurl = st;
            // A refused address, or no engine behind the dialog, is said in the
            // dialog and the dialog stays open: pressing OK never closes on
            // nothing, which is what made it look like a dead button.
            let mut refused = false;
            if let Some(url) = submit {
                // A asks before a duplicate goes in, and a duplicate that is
                // wanted gets a numbered name instead of a second plain row
                let to = self.addurl.save_to.trim().to_string();
                let dir = if to.is_empty() { None } else { Some(std::path::PathBuf::from(to)) };
                let mut said = None;
                match &self.live {
                    Some(l) => {
                        let dup = l.find_url(&url);
                        if !dup || confirm_duplicate() {
                            let name = if dup { numbered_name(&url, &self.store.records) } else { None };
                            if l.add_named_to(&url, name, dir).is_none() {
                                said = Some("The download engine did not accept this address");
                            }
                        }
                    }
                    None => said = Some("The download engine is not running, so nothing started"),
                }
                if let Some(message) = said {
                    self.addurl.error = Some(message.to_string());
                    self.addurl.url = url;
                    refused = true;
                }
                // the download window comes back to the front and stays there
                ctx.send_viewport_cmd(egui::ViewportCommand::Visible(true));
                ctx.send_viewport_cmd(egui::ViewportCommand::Focus);
                ctx.request_repaint();
            }
            if close && !refused {
                self.addurl_open = false;
            } else if refused {
                self.addurl_open = true;
            }
        }


        if let Some(id) = self.progress_open {
            let rec = self.store.records.iter().find(|r| r.id == id).cloned();
            if let Some(rec) = rec {
                let store = self.store.clone();
                let pal = self.pal;
                let met = self.met;
                let mut close = false;
                let mut details = self.prog_details;
                let mut act: Option<usize> = None;
                let want = crate::progress::size(details);
                let vb = egui::ViewportBuilder::default()
                    .with_inner_size([want.x, want.y])
                    .with_decorations(false)
                    .with_title("Pakua");
                let vb = centred_on_main(ctx, vb, [want.x, want.y]);
                let mut cur_tab = self.prog_tab;
                let mut scroll = self.prog_scroll;
                ctx.show_viewport_immediate(egui::ViewportId::from_hash_of("progress"), vb, |ui, _class| {
                    let r = ui.max_rect();
                    let p2 = ui.painter().clone();
                    let bar = Rect::from_min_size(r.min, Vec2::new(r.width(), crate::progress::CAPTION_H));
                    caption_behavior(ui, bar, true, false);
                    caption_act(ui.ctx(), bar);
                    let hits = crate::progress::paint(ui.ctx(), &p2, r, &rec, &store, &pal, &met, cur_tab, scroll, details);
                    let (pos, clicked, down) = ui.ctx().input(|i| {
                        (i.pointer.interact_pos(), i.pointer.primary_clicked(), i.pointer.primary_down())
                    });
                    let wheel = ui.ctx().input(|i| i.smooth_scroll_delta.y);
                    if let Some(pos) = pos {
                        // the three buttons under the bar: hide/show the details,
                        // pause or resume this download, cancel it
                        if clicked {
                            for (rect, idx) in &hits.buttons {
                                if rect.contains(pos) {
                                    act = Some(*idx);
                                    if *idx == 0 {
                                        details = !details;
                                        let want = crate::progress::size(details);
                                        ui.ctx().send_viewport_cmd(egui::ViewportCommand::InnerSize(want));
                                        ui.ctx().request_repaint();
                                    }
                                }
                            }
                        }
                        // the tabs are real: a click on one switches the page
                        if clicked && act.is_none() {
                            for (rect, idx) in &hits.tabs {
                                if rect.contains(pos) && *idx != cur_tab {
                                    cur_tab = *idx;
                                    ui.ctx().request_repaint();
                                }
                            }
                        }
                        // the connections table turns: drag its bar, or wheel over it
                        if hits.max_scroll > 0.0 {
                            let travel = (hits.track.height() - hits.thumb_h).max(1.0);
                            if down && hits.track.contains(pos) {
                                scroll = ((pos.y - hits.track.top() - hits.thumb_h * 0.5) / travel).clamp(0.0, 1.0);
                                ui.ctx().request_repaint();
                            } else if wheel != 0.0 && hits.table.contains(pos) {
                                scroll = (scroll - wheel / hits.max_scroll).clamp(0.0, 1.0);
                                ui.ctx().request_repaint();
                            }
                        }
                    }
                    if ui.ctx().input(|i| i.key_pressed(egui::Key::Escape))
                        || ui.ctx().input(|i| i.viewport().close_requested())
                    {
                        close = true;
                    }
                });
                self.prog_tab = cur_tab;
                self.prog_scroll = scroll;
                self.prog_details = details;
                match act {
                    // 1 is the engine's own pause and start, 2 is its delete
                    Some(1) => {
                        if let Some(l) = &self.live {
                            if rec.status.is_running() {
                                l.pause(id);
                            } else {
                                l.start(id);
                            }
                        }
                    }
                    Some(2) => {
                        if let Some(l) = &self.live {
                            l.remove(id);
                        }
                        close = true;
                    }
                    _ => {}
                }
                if close {
                    self.progress_open = None;
                }
            }
        }

        // the diagnostic strip: only in a real window, never in a --shot
        if self.opts.shot.is_none() {
            if std::env::var_os("PAKUA_DEBUG_HUD").is_some() {
                self.paint_diag(ctx, &p, full, ptr);
            }
        }

        self.screenshot_tick(ctx);
    }

    /// Links handed over by the browser add-in. An ordinary file link starts at
    /// once, the way it always has. A video page is different: the window comes
    /// to the front with the address filled in and nothing pressed, because the
    /// choice of quality and the start are his.
    fn take_incoming(&mut self, ctx: &egui::Context) {
        for inc in crate::bridge::take_incoming() {
            if inc.video {
                self.addurl = crate::addurl::AddUrl { url: inc.url, ..Default::default() };
                self.addurl_open = true;
                ctx.send_viewport_cmd(egui::ViewportCommand::Visible(true));
                ctx.send_viewport_cmd(egui::ViewportCommand::Focus);
                ctx.request_repaint();
            } else if let Some(l) = &self.live {
                if let Some(id) = l.add(&inc.url) {
                    l.start(id);
                }
            }
        }
    }

    /// The numbers the overlay shows and the log keeps, on one line.
    fn diag_line(&self, ctx: &egui::Context, full: Rect, ptr: Option<Pos2>) -> String {
        let ppp = ctx.pixels_per_point();
        let (w, h) = (full.width(), full.height());
        let ptr = match ptr {
            Some(q) => format!("{:.0},{:.0}", q.x, q.y),
            None => "none".to_string(),
        };
        format!(
            "ppp={ppp:.3} win={w:.0}x{h:.0}pt {:.0}x{:.0}px ptr={ptr} hit={} did={}",
            w * ppp,
            h * ppp,
            self.diag.last_click,
            self.diag.last_did
        )
    }

    /// A dark strip over the bottom-left of the window. A release build has no
    /// console, so these numbers have to be on screen and in the log file.
    fn paint_diag(&self, ctx: &egui::Context, p: &Painter, full: Rect, ptr: Option<Pos2>) {
        let line = self.diag_line(ctx, full, ptr);
        let g = galley(ctx, &line, 11.0, false);
        let pad = 4.0;
        let strip = Rect::from_min_size(
            Pos2::new(full.left() + 6.0, full.bottom() - STATUSBAR_H - g.size().y - pad * 2.0 - 4.0),
            Vec2::new(g.size().x + pad * 2.0, g.size().y + pad * 2.0),
        );
        p.rect_filled(strip, CornerRadius::same(2), Color32::from_black_alpha(175));
        p.galley(Pos2::new(strip.left() + pad, strip.top() + pad), g, Color32::WHITE);
    }

    /// One frame in: ask egui for the painted pixels and write them.
    fn screenshot_tick(&mut self, ctx: &egui::Context) {
        self.frames += 1;
        if let Some(path) = self.opts.shot.clone() {
            if self.frames == 3 {
                let ctx2 = ctx.clone();
                let p2 = path.clone();
                ctx.request_screenshot(move |img| {
                    save_png(&p2, &img);
                    ctx2.send_viewport_cmd(egui::ViewportCommand::Close);
                });
            }
            ctx.request_repaint();
        }
    }

    fn paint_caption(&mut self, ctx: &egui::Context, p: &Painter, r: Rect) {
        let hot = match self.hot {
            Some(Hot::CapMin) => Some(0usize),
            Some(Hot::CapMax) => Some(1),
            Some(Hot::CapClose) => Some(2),
            _ => None,
        };
        paint_caption(ctx, p, r, &format!("Pakua {}", env!("CARGO_PKG_VERSION")), &self.pal, &self.met, hot);
        let btns = caption_buttons(r);
        // the whole bar is a target: a press anywhere on it is a window drag,
        // never a click that landed on nothing
        self.hits.push((Rect::from_min_max(r.min, Pos2::new(btns[0].left(), r.bottom())), Hot::CapBar));
        for (i, h) in [Hot::CapMin, Hot::CapMax, Hot::CapClose].iter().enumerate() {
            self.hits.push((btns[i], *h));
        }
    }

    fn paint_menubar(&mut self, ctx: &egui::Context, p: &Painter, r: Rect) {
        let pal = self.pal;
        p.rect_filled(r, CornerRadius::ZERO, pal.menubar);
        p.line_segment(
            [Pos2::new(r.left(), r.bottom()), Pos2::new(r.right(), r.bottom())],
            Stroke::new(1.0, pal.menubar_line),
        );
        let alt = ctx.input(|i| i.modifiers.alt);
        let mut x = r.left() + 6.0;
        for (i, name) in MENUS.iter().enumerate() {
            let g = self.galley(ctx, name, self.met.font_ui, false);
            let w = g.size().x + 12.0;
            let item = Rect::from_min_size(Pos2::new(x, r.top()), Vec2::new(w, r.height()));
            self.hits.push((item, Hot::Menu(i)));
            if self.open_menu == Some(i) {
                p.rect_filled(item, CornerRadius::ZERO, pal.menubar_open);
            } else if self.hot == Some(Hot::Menu(i)) {
                p.rect_filled(item, CornerRadius::ZERO, pal.menubar_hot);
            }
            let tx = x + 6.0;
            let ty = r.center().y - g.size().y * 0.5;
            p.galley(Pos2::new(tx, ty), g.clone(), pal.menu_text);
            // access keys: B underlines the first letter (Alt shows the rest)
            if alt || i == 0 {
                p.line_segment(
                    [Pos2::new(tx, ty + g.size().y - 1.0), Pos2::new(tx + 6.0, ty + g.size().y - 1.0)],
                    Stroke::new(1.0, pal.menu_text),
                );
            }
            x += w;
        }
    }

    /// A small window that says what a button does: used where Program A has
    /// nothing to configure, so the button answers instead of doing nothing.
    fn info_box(title: &str, text: &str) {
        #[cfg(windows)]
        {
            rfd::MessageDialog::new()
                .set_title(title)
                .set_description(text)
                .set_level(rfd::MessageLevel::Info)
                .show();
        }
        #[cfg(not(windows))]
        {
            let _ = (title, text);
        }
    }

    /// A toolbar button is live when its action has a target: B greys the
    /// rest, and they come back the moment there is something to act on.
    fn tb_enabled(&self, tb: Tb) -> bool {
        use crate::model::Status;
        let picked: Vec<Status> = self
            .selected
            .iter()
            .filter_map(|id| self.store.records.iter().find(|r| r.id == *id).map(|r| r.status))
            .collect();
        let queued = self.store.records.iter().any(|r| matches!(r.status, Status::Queued));
        let running = self.store.downloading() > 0;
        match tb {
            Tb::Resume => picked.iter().any(|s| matches!(s, Status::Paused | Status::Failed | Status::Queued)),
            Tb::Stop => picked.iter().any(|s| s.is_running() || matches!(s, Status::Queued)),
            Tb::StopAll => running || queued,
            Tb::Delete => !picked.is_empty(),
            Tb::StopQueue => self.live.is_some() && (running || queued),
            _ => TOOLBAR.iter().find(|t| t.0 == tb).map(|t| t.2).unwrap_or(false),
        }
    }

    fn paint_toolbar(&mut self, ctx: &egui::Context, p: &Painter, r: Rect) {
        let pal = self.pal;
        p.rect_filled(r, CornerRadius::ZERO, pal.window);
        // the classic two-line top edge and the dark bottom edge
        p.line_segment([r.left_top(), r.right_top()], Stroke::new(1.0, pal.toolbar_line));
        p.line_segment(
            [Pos2::new(r.left(), r.top() + 1.0), Pos2::new(r.right(), r.top() + 1.0)],
            Stroke::new(1.0, pal.toolbar_line_light),
        );
        p.line_segment(
            [Pos2::new(r.left(), r.bottom() - 1.0), Pos2::new(r.right(), r.bottom() - 1.0)],
            Stroke::new(1.0, Color32::from_rgb(0x80, 0x80, 0x80)),
        );

        let glyph = 36.0;
        for (i, (which, name, _enabled, cx, arrow)) in TOOLBAR.iter().enumerate() {
            let enabled = &self.tb_enabled(*which);
            let g = self.galley(ctx, name, self.met.font_small, false);
            let w = (g.size().x + 18.0).max(44.0);
            let btn = Rect::from_min_size(
                Pos2::new(r.left() + cx - w * 0.5, r.top() + 3.0),
                Vec2::new(w, r.height() - 6.0),
            );
            self.hits.push((btn, Hot::Tb(i)));
            if self.hot == Some(Hot::Tb(i)) {
                p.rect_filled(btn, CornerRadius::same(3), pal.toolbar_hot);
            }
            icons::toolbar(
                p,
                Rect::from_min_size(Pos2::new(r.left() + cx - glyph * 0.5, btn.top() + 2.0), Vec2::splat(glyph)),
                *which,
                *enabled,
            );
            let label_color = if *enabled { pal.text } else { pal.text_disabled };
            p.galley(
                Pos2::new(btn.center().x - g.size().x * 0.5, btn.bottom() - g.size().y - 1.0),
                g,
                label_color,
            );
            // B's toolbar carries no split arrows, and he asked for them gone:
            // the button's own click covers the whole cell
            let _ = arrow;
        }
    }

    fn paint_tree(&mut self, ctx: &egui::Context, p: &Painter, r: Rect) {
        let pal = self.pal;
        p.rect_filled(r, CornerRadius::ZERO, pal.tree);
        p.rect_stroke(r, CornerRadius::ZERO, Stroke::new(1.0, pal.tree_frame), StrokeKind::Inside);

        // the group box's title row
        self.label(ctx, p, Pos2::new(r.left() + 8.0, r.top() + 4.0), "Categories", self.met.font_ui, pal.text, true);
        let close = Rect::from_min_size(Pos2::new(r.right() - 20.0, r.top() + 2.0), Vec2::splat(16.0));
        self.hits.push((close, Hot::TreeClose));
        icons::cross(p, close.center(), 3.5, 1.0, pal.text);
        let title_line = r.top() + 22.0;
        p.line_segment(
            [Pos2::new(r.left() + 1.0, title_line), Pos2::new(r.right() - 1.0, title_line)],
            Stroke::new(1.0, Color32::from_rgb(0xe3, 0xe3, 0xe3)),
        );

        let rows: Vec<_> = self.tree_rows.clone();
        let mut y = title_line + 4.0;
        let dotted = Stroke::new(1.0, pal.tree_lines);
        for (i, (name, depth, icon, filter, bold, count)) in rows.iter().enumerate() {
            let row = Rect::from_min_size(Pos2::new(r.left() + 1.0, y), Vec2::new(r.width() - 2.0, self.met.tree_row));
            self.hits.push((row, Hot::Tree(i)));
            let chosen = self.filter == *filter;
            let hi = Rect::from_min_max(
                Pos2::new(row.left() + 40.0 + *depth as f32 * 17.0, row.top()),
                Pos2::new(row.right(), row.bottom()),
            );
            if chosen {
                // a chosen row in a list that does not have the keyboard focus
                p.rect_filled(hi, CornerRadius::ZERO, pal.selection_inactive);
            } else if self.hot == Some(Hot::Tree(i)) {
                p.rect_filled(row, CornerRadius::ZERO, pal.subtle_hot);
            }
            let indent = *depth as f32 * 17.0;
            // the +/- box on a root row, the dotted connectors on children
            if *depth == 0 {
                let ex = Rect::from_min_size(Pos2::new(row.left() + 3.0, row.top() + 3.5), Vec2::splat(9.0));
                icons::expander(p, ex, true, &pal);
            } else {
                for k in 0..4 {
                    let yy = row.top() + 2.0 + k as f32 * 4.0;
                    p.line_segment([Pos2::new(row.left() + 21.0, yy), Pos2::new(row.left() + 21.0, yy + 2.0)], dotted);
                }
                p.line_segment(
                    [Pos2::new(row.left() + 21.0, row.center().y), Pos2::new(row.left() + 33.0, row.center().y)],
                    dotted,
                );
            }
            let icon_at = Pos2::new(row.left() + 16.0 + indent, row.top() + 0.5);
            icons::tree(p, icon_at, *icon);
            let text_x = icon_at.x + 20.0;
            let g = self.galley(ctx, name, self.met.font_ui, *bold);
            p.with_clip_rect(row).galley(Pos2::new(text_x, row.center().y - g.size().y * 0.5), g.clone(), pal.text);
            if *count > 0 {
                let cx = text_x + g.size().x + 3.0;
                let c = self.galley(ctx, &format!("({count})"), self.met.font_ui, false);
                p.with_clip_rect(row).galley(Pos2::new(cx, row.center().y - c.size().y * 0.5), c, pal.text);
            }
            y += self.met.tree_row;
        }
    }

    fn paint_list(&mut self, ctx: &egui::Context, p: &Painter, r: Rect) {
        let pal = self.pal;
        let frame = Rect::from_min_max(r.min, Pos2::new(r.right(), r.bottom() - SCROLLBAR_H));
        p.rect_filled(frame, CornerRadius::ZERO, pal.list);
        p.rect_stroke(frame, CornerRadius::ZERO, Stroke::new(1.0, pal.list_frame), StrokeKind::Inside);

        let header = Rect::from_min_size(
            Pos2::new(frame.left() + 1.0, frame.top() + 1.0),
            Vec2::new(frame.width() - 2.0, self.met.list_header - 1.0),
        );
        p.rect_filled(header, CornerRadius::ZERO, pal.header);
        p.line_segment(
            [Pos2::new(header.left(), header.bottom()), Pos2::new(header.right(), header.bottom())],
            Stroke::new(1.0, pal.header_line),
        );

        let scroll = self.hscroll;
        let mut x = header.left() - scroll;
        // the header cannot paint past the list's own border, whatever column
        // happens to sit half outside it
        let hp = p.with_clip_rect(header);
        for (i, (col, title, w, funnel, right)) in COLS.iter().enumerate() {
            let cell = Rect::from_min_size(Pos2::new(x, header.top()), Vec2::new(*w, header.height()));
            if cell.right() > header.left() && cell.left() < header.right() {
                self.hits.push((cell, Hot::Header(i)));
                if self.hot == Some(Hot::Header(i)) {
                    p.rect_filled(cell, CornerRadius::ZERO, pal.subtle_hot);
                }
                let g = self.galley(ctx, title, self.met.font_small, false);
                let tx = if *funnel { cell.left() + 6.0 } else { cell.center().x - g.size().x * 0.5 };
                hp.with_clip_rect(cell).galley(
                    Pos2::new(tx, cell.center().y - g.size().y * 0.5),
                    g,
                    pal.menu_text,
                );
                if *funnel {
                    icons::funnel(p, cell, Color32::from_rgb(0x9a, 0x9a, 0x9a));
                }
                hp.line_segment(
                    [Pos2::new(cell.right(), cell.top() + 3.0), Pos2::new(cell.right(), cell.bottom() - 3.0)],
                    Stroke::new(1.0, pal.header_sep),
                );
            }
            x += *w;
        }

        // the rows
        let rows = self.rows();
        let rows_rect = Rect::from_min_max(
            Pos2::new(frame.left() + 1.0, header.bottom() + 1.0),
            Pos2::new(frame.right() - 1.0, frame.bottom() - 1.0),
        );
        let visible = ((rows_rect.height() / self.met.list_row).ceil() as usize).max(1);
        let first = (self.vscroll as usize).min(rows.len().saturating_sub(1));
        let clip = p.with_clip_rect(rows_rect);
        for (n, rec) in rows.iter().enumerate().skip(first).take(visible + 1) {
            let y = rows_rect.top() + (n - first) as f32 * self.met.list_row;
            let row = Rect::from_min_size(Pos2::new(rows_rect.left(), y), Vec2::new(rows_rect.width(), self.met.list_row));
            if row.top() >= rows_rect.bottom() {
                break;
            }
            self.hits.push((row, Hot::Row(n)));
            let chosen = self.selected.contains(&rec.id);
            if chosen {
                clip.rect_filled(row, CornerRadius::ZERO, pal.selection);
            } else if self.hot == Some(Hot::Row(n)) {
                clip.rect_filled(row, CornerRadius::ZERO, Color32::from_rgb(0xf7, 0xfb, 0xff));
            }
            let ink = if chosen { pal.selection_text } else { pal.text };
            let mut cx = rows_rect.left() - scroll;
            for (col, _t, w, _f, right) in COLS.iter() {
                let cell = Rect::from_min_size(Pos2::new(cx, row.top()), Vec2::new(*w, row.height()));
                if cell.right() > rows_rect.left() && cell.left() < rows_rect.right() {
                    let inner = Rect::from_min_max(Pos2::new(cell.left() + 2.0, cell.top()), Pos2::new(cell.right() - 2.0, cell.bottom()));
                    let cp = clip.with_clip_rect(inner);
                    let text = |s: String| {
                        if s.is_empty() {
                            return;
                        }
                        let avail = inner.width() - 4.0;
                        let s = self.elide(ctx, &s, self.met.font_ui, avail);
                        let g = self.galley(ctx, &s, self.met.font_ui, false);
                        let tx = if *right { (inner.right() - g.size().x).max(inner.left()) } else { inner.left() + 4.0 };
                        cp.galley(Pos2::new(tx, row.center().y - g.size().y * 0.5), g, ink);
                    };
                    match col {
                        Col::Source => {
                            let chip = Rect::from_min_size(
                                Pos2::new(cell.left() + 10.0, row.center().y - 6.5),
                                Vec2::new(if rec.is_web() { 28.0 } else { 26.0 }, 13.0),
                            );
                            if rec.is_web() {
                                icons::chip(&clip, chip, "Web", pal.chip_web, pal.chip_text);
                            } else {
                                icons::chip(&clip, chip, "TOR", pal.chip_torrent, pal.chip_text);
                            }
                        }
                        Col::Name => {
                            icons::file_icon(&clip, Pos2::new(cell.left() + 6.0, row.center().y - 8.0), &rec.file_name);
                            let avail = cell.right() - 4.0 - (cell.left() + 24.0);
                            let name = self.elide(ctx, &rec.file_name, self.met.font_ui, avail);
                            let g = self.galley(ctx, &name, self.met.font_ui, false);
                            clip.with_clip_rect(Rect::from_min_max(Pos2::new(cell.left() + 24.0, cell.top()), Pos2::new(cell.right() - 2.0, cell.bottom())))
                                .galley(Pos2::new(cell.left() + 24.0, row.center().y - g.size().y * 0.5), g, ink);
                        }
                        Col::Queue => {
                            if let Some(q) = rec.queue {
                                text(format!("{q}"));
                            }
                        }
                        Col::Size => text(rec.total_size.map(model::fmt_size).unwrap_or_else(|| "—".into())),
                        Col::Status => text(model::status_text(rec)),
                        Col::TimeLeft => text(model::eta_text(rec, self.store.speed(rec.id))),
                        Col::Rate => {
                            // the reference leaves both empty on a row that
                            // is not running
                            let s = match self.store.speed(rec.id) {
                                Some(s) if rec.status.is_running() => model::fmt_speed(s),
                                _ => String::new(),
                            };
                            text(s)
                        }
                        Col::LastTry => text(model::fmt_stamp(rec.last_try.or(Some(rec.added_at)))),
                        Col::Added => text(model::fmt_stamp(Some(rec.added_at))),
                        Col::Description => text(rec.description.clone().unwrap_or_default()),
                    }
                    if !chosen {
                        p.line_segment(
                            [Pos2::new(cell.right(), cell.top()), Pos2::new(cell.right(), cell.bottom())],
                            Stroke::new(1.0, pal.list_grid),
                        );
                    }
                }
                cx += *w;
            }
            if !chosen {
                p.line_segment(
                    [Pos2::new(rows_rect.left(), row.bottom()), Pos2::new(rows_rect.right(), row.bottom())],
                    Stroke::new(1.0, pal.list_grid),
                );
            }
        }

        // the horizontal scroll bar
        let bar = Rect::from_min_max(Pos2::new(frame.left() + 1.0, frame.bottom() - SCROLLBAR_H), Pos2::new(frame.right() - 1.0, frame.bottom() - 1.0));
        let total: f32 = COLS.iter().map(|c| c.2).sum();
        let frac = (rows_rect.width() / total).clamp(0.05, 1.0);
        let thumb_w = (bar.width() * frac).max(24.0);
        let max_off = (total - rows_rect.width()).max(0.0);
        let tx = bar.left() + (bar.width() - thumb_w) * if max_off > 0.0 { self.hscroll / max_off } else { 0.0 };
        // the reference's bar is a thin dark thumb on the panel's own colour
        let thumb = Rect::from_min_size(Pos2::new(tx, bar.center().y - 1.5), Vec2::new(thumb_w, 3.0));
        p.rect_filled(thumb, CornerRadius::ZERO, Color32::from_rgb(0x8a, 0x8a, 0x8a));
        self.hbar = Some((bar, max_off));
    }

    /// Run one of A's commands. The ones this slice can answer act; the rest
    /// are recorded and shown in the status bar with A's callback name, so the
    /// wiring is visible instead of dead.
    fn dispatch(&mut self, cmd: crate::commands::Cmd, ctx: &egui::Context) {
        self.diag.last_did = format!("cmd {cmd:?}");
        self.diag.write(&format!("cmd {cmd:?}"));
        if std::env::var_os("PAKUA_DEBUG_CLICK").is_some() {
            eprintln!("[dbg] cmd {cmd:?}");
        }
        use crate::commands::Cmd;
        match cmd {
            Cmd::AddUrl => self.addurl_open = true,
            Cmd::AddTorrent => {
                // A's own torrent path: a .torrent file (or a magnet link)
                // handed to the manager as a download, which sorts out the kind
                #[cfg(windows)]
                {
                    if let Some(p) = rfd::FileDialog::new().add_filter("Torrent", &["torrent"]).pick_file() {
                        self.diag.write(&format!("add torrent file {}", p.display()));
                        if let Some(l) = &self.live {
                            l.add(&p.to_string_lossy());
                        }
                    }
                }
                // no native picker off Windows: the address dialog takes the
                // path or a magnet link and routes it through the same call
                #[cfg(not(windows))]
                {
                    self.addurl_open = true;
                }
            }
            Cmd::Options => {
                self.options_open = true;
                // read A's own values, so the boxes show what is really set
                if let Some(l) = &self.live {
                    let s = l.settings();
                    self.opts_state.checks[2] = s.show_complete_dialog;
                    if !s.user_agent.is_empty() {
                        self.opts_state.ua = s.user_agent.clone();
                    }
                    self.opts_state.ua_auto = true;
                    self.opts_state.conn = s.connections;
                }
            }
            Cmd::Scheduler => self.sched_open = true,
            Cmd::AddToBrowser => crate::nativehost::add_to_browser(ctx),
            // A's own actions, on A's own manager: the list shows the result
            // on the next frame, because its snapshot is the truth
            // the row actions go over every selected row
            Cmd::Resume => {
                if let Some(l) = &self.live {
                    for id in self.selected.clone() {
                        l.start(id);
                    }
                }
            }
            Cmd::Stop => {
                if let Some(l) = &self.live {
                    for id in self.selected.clone() {
                        l.pause(id);
                    }
                }
            }
            Cmd::StopAll => {
                if let Some(l) = &self.live {
                    l.pause_all();
                }
            }
            // A's "queue" is one of its named queues; the toolbar and the menu
            // act on the main one, the queue A starts by itself
            Cmd::StartQueue => {
                if let Some(l) = &self.live {
                    l.start_queue(crate::engine::main_queue());
                }
            }
            Cmd::StopQueue => {
                if let Some(l) = &self.live {
                    l.stop_queue(crate::engine::main_queue());
                }
            }
            Cmd::Delete => {
                if let Some(l) = &self.live {
                    for id in self.selected.clone() {
                        l.remove(id);
                    }
                    self.selected.clear();
                }
            }
            Cmd::DeleteCompleted => {
                if let Some(l) = &self.live {
                    l.remove_completed();
                }
            }
            Cmd::Quit => ctx.send_viewport_cmd(egui::ViewportCommand::Close),
            _ => {}
        }
        self.last_cmd = Some(cmd);
        // the action changed something in the engine: show it now
        ctx.request_repaint();
    }

    fn paint_statusbar(&mut self, ctx: &egui::Context, p: &Painter, r: Rect) {
        let pal = self.pal;
        p.line_segment(
            [Pos2::new(r.left(), r.top()), Pos2::new(r.right(), r.top())],
            Stroke::new(1.0, Color32::from_rgb(0xdc, 0xdc, 0xdc)),
        );
        let down = self.store.downloading();
        let speed = self.store.total_speed();
        let left = format!("{} downloads", self.store.records.len());
        self.label(ctx, p, Pos2::new(r.left() + 8.0, r.center().y - 7.0), &left, self.met.font_ui, pal.text, false);
        if let Some(cmd) = self.last_cmd {
            let line = format!("{}: {}", cmd.callback(), cmd.state());
            let g = self.galley(ctx, &line, self.met.font_ui, false);
            let x = r.left() + 8.0 + self.galley(ctx, &left, self.met.font_ui, false).size().x + 18.0;
            p.galley(Pos2::new(x, r.center().y - g.size().y * 0.5), g, pal.text_disabled);
        }
        let right = if down > 0 {
            format!("{down} downloading, {}", model::fmt_speed(speed))
        } else {
            "0 downloading".to_string()
        };
        let g = self.galley(ctx, &right, self.met.font_ui, false);
        p.galley(Pos2::new(r.right() - 8.0 - g.size().x, r.center().y - g.size().y * 0.5), g, pal.text);
    }

    fn paint_menu(&mut self, ctx: &egui::Context, p: &Painter, mb: Rect, open: usize) {
        let pal = self.pal;
        let items = menu_items(open);
        // where the title starts (same walk as the menu bar)
        let mut x = mb.left() + 6.0;
        for (i, name) in MENUS.iter().enumerate() {
            let g = self.galley(ctx, name, self.met.font_ui, false);
            if i == open {
                break;
            }
            x += g.size().x + 12.0;
        }
        let w = 196.0;
        let h: f32 = items.iter().map(|it| if it.0 == "-" { 7.0 } else { 22.0 }).sum::<f32>() + 4.0;
        let pop = Rect::from_min_size(Pos2::new(x, mb.bottom()), Vec2::new(w, h));
        self.menu_popup = Some(pop);
        p.rect_filled(pop, CornerRadius::ZERO, pal.menu);
        p.rect_stroke(pop, CornerRadius::ZERO, Stroke::new(1.0, pal.menu_border), StrokeKind::Inside);
        let mut y = pop.top() + 2.0;
        for (i, (label, enabled)) in items.iter().enumerate() {
            if *label == "-" {
                p.line_segment(
                    [Pos2::new(pop.left() + 6.0, y + 3.0), Pos2::new(pop.right() - 6.0, y + 3.0)],
                    Stroke::new(1.0, pal.menu_sep),
                );
                y += 7.0;
                continue;
            }
            let row = Rect::from_min_size(Pos2::new(pop.left() + 1.0, y), Vec2::new(w - 2.0, 22.0));
            self.hits.push((row, Hot::MenuItem(i)));
            if self.hot == Some(Hot::MenuItem(i)) && *enabled {
                p.rect_filled(row, CornerRadius::same(4), pal.menu_hot);
            }
            let checked = match (open, *label) {
                (3, "Categories") => self.show_tree,
                (3, "Status Bar") => self.show_statusbar,
                _ => false,
            };
            if checked {
                let c = Pos2::new(row.left() + 12.0, row.center().y);
                let pts = vec![
                    Pos2::new(c.x - 4.0, c.y),
                    Pos2::new(c.x - 1.0, c.y + 3.0),
                    Pos2::new(c.x + 4.5, c.y - 3.5),
                ];
                for seg in pts.windows(2) {
                    p.line_segment([seg[0], seg[1]], Stroke::new(1.6, pal.menu_text));
                }
            }
            let color = if *enabled { pal.menu_text } else { pal.menu_text_disabled };
            self.label(ctx, p, Pos2::new(row.left() + 26.0, row.center().y - 7.0), label, self.met.font_ui, color, false);
            y += 22.0;
        }
    }
}

impl eframe::App for Skin {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        // links the browser add-in handed over since the last frame
        self.take_incoming(&ctx);
        // a double click on the notification-area icon brings the window back
        if self.opts.window == Win::Main {
            crate::tray::poll_restore(&ctx);
        }
        let painter = ui.painter().clone();
        let full = ui.max_rect();
        // the painted title bar has to behave like one in this window too: a
        // standalone dialog has no other place to get dragged from
        let cap_h = match self.opts.window {
            Win::AddUrl => crate::addurl::CAPTION_H,
            Win::Options => crate::options::CAPTION_H,
            Win::Scheduler => crate::sched::CAPTION_H,
            Win::Progress => crate::progress::CAPTION_H,
            Win::Main => CAPTION_H,
        };
        let bar = Rect::from_min_size(full.min, Vec2::new(full.width(), cap_h));
        let is_main = self.opts.window == Win::Main;
        caption_behavior(ui, bar, is_main, is_main);
        if !is_main {
            if let Some(which) = caption_act(&ctx, bar) {
                caption_command(&ctx, which, false);
            }
        }
        if self.opts.window == Win::Main {
            // the main window is the one B lets you resize by its border
            resize_behavior(ui, full);
        }
        // a click or a key changes what is painted, and the change is made
        // after the paint: repaint once more at once, or the row stays white
        // until the idle tick (up to 900 ms) or the next mouse move
        if ctx.input(|i| !i.events.is_empty()) {
            ctx.request_repaint();
        }
        self.render(&ctx, full, painter);
    }
}

/// The prototype's menu contents: A's commands go here as they are wired.
fn menu_items(menu: usize) -> &'static [(&'static str, bool)] {
    match menu {
        0 => &[
            ("Add URL…", true),
            ("Add Torrent…", true),
            ("Batch Download…", true),
            ("-", false),
            ("Grabber…", true),
            ("Scheduler…", true),
            ("Add to browser…", true),
        ],
        1 => &[
            ("New Download…", true),
            ("Import List…", false),
            ("-", false),
            ("Exit", true),
        ],
        2 => &[
            ("Start", true),
            ("Stop", true),
            ("Stop All", true),
            ("-", false),
            ("Start Queue", true),
            ("Stop Queue", true),
            ("-", false),
            ("Delete", true),
            ("Delete Completed", true),
        ],
        3 => &[
            ("Categories", true),
            ("Status Bar", true),
            ("-", false),
            ("Refresh", true),
        ],
        _ => &[("Help", true), ("Check for Updates…", false), ("-", false), ("About Pakua", true)],
    }
}

/// A laid-out line of text in the skin's font (bold uses the bold family).
pub fn galley(ctx: &egui::Context, text: &str, size: f32, bold: bool) -> Arc<Galley> {
    let family = if bold { FontFamily::Name("bold".into()) } else { FontFamily::Proportional };
    ctx.fonts_mut(|f| f.layout_no_wrap(text.to_owned(), FontId::new(size, family), Color32::PLACEHOLDER))
}

/// One line of text, painted.
pub fn text_at(ctx: &egui::Context, p: &Painter, pos: Pos2, text: &str, size: f32, color: Color32, bold: bool) {
    let g = galley(ctx, text, size, bold);
    p.galley(pos, g, color);
}

/// The title bar both windows wear: the mark, the title, and the three
/// buttons (hovered one first, so its face sits under the glyph).
pub fn paint_caption(
    ctx: &egui::Context,
    p: &Painter,
    r: Rect,
    title: &str,
    pal: &Palette,
    met: &Metrics,
    hot: Option<usize>,
) {
    p.rect_filled(r, CornerRadius::ZERO, pal.caption);
    let icon = Rect::from_min_size(Pos2::new(r.left() + 7.0, r.top() + 5.0), Vec2::splat(18.0));
    crate::icons::logo(ctx, p, icon, true);
    text_at(ctx, p, Pos2::new(r.left() + 30.0, r.center().y - 7.0), title, met.font_ui, pal.caption_text, false);

    let bw = 46.0;
    for i in 0..3 {
        let br = Rect::from_min_size(Pos2::new(r.right() - bw * (3 - i) as f32, r.top()), Vec2::new(bw, r.height()));
        let is_hot = hot == Some(i);
        // hover: minimize green, maximize orange, close red, each with a white
        // glyph; the plain bar keeps the caption colour and dark glyphs
        let (fill, ink) = match i {
            0 if is_hot => (pal.caption_min, pal.caption_close_text),
            1 if is_hot => (pal.caption_max, pal.caption_close_text),
            2 if is_hot => (pal.caption_close, pal.caption_close_text),
            _ => (pal.caption, pal.caption_text),
        };
        if is_hot {
            p.rect_filled(br, CornerRadius::ZERO, fill);
        }
        let c = br.center();
        match i {
            0 => {
                p.line_segment([Pos2::new(c.x - 5.0, c.y + 1.0), Pos2::new(c.x + 5.0, c.y + 1.0)], Stroke::new(1.0, ink));
            }
            1 => {
                p.rect_stroke(
                    Rect::from_center_size(c, Vec2::splat(9.0)),
                    CornerRadius::ZERO,
                    Stroke::new(1.0, ink),
                    StrokeKind::Middle,
                );
            }
            _ => icons::cross(p, c, 4.5, 1.0, ink),
        }
    }
}

fn install_fonts(ctx: &egui::Context) {
    let mut fonts = egui::FontDefinitions::default();
    // The skin is measured in Segoe UI pixels. Use the real thing when the OS
    // has it (Windows), then fall back through what a Linux box usually has,
    // and finally to egui's built-in font: a missing file must never leave the
    // "bold" family undefined, which is what breaks the text on Windows.
    let mut add = |name: &str, paths: &[&str]| -> bool {
        for path in paths {
            if let Ok(bytes) = std::fs::read(path) {
                fonts.font_data.insert(name.to_owned(), Arc::new(egui::FontData::from_owned(bytes)));
                return true;
            }
        }
        false
    };
    let regular = add(
        "ui",
        &[
            r"C:\Windows\Fonts\segoeui.ttf",
            r"C:\Windows\Fonts\arial.ttf",
            r"C:\Windows\Fonts\tahoma.ttf",
            "/usr/share/fonts/truetype/liberation/LiberationSans-Regular.ttf",
            "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf",
        ],
    );
    let bold = add(
        "ui-bold",
        &[
            r"C:\Windows\Fonts\segoeuib.ttf",
            r"C:\Windows\Fonts\arialbd.ttf",
            r"C:\Windows\Fonts\tahomabd.ttf",
            "/usr/share/fonts/truetype/liberation/LiberationSans-Bold.ttf",
            "/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf",
        ],
    );
    if regular {
        let prop = fonts.families.entry(FontFamily::Proportional).or_default();
        prop.insert(0, "ui".into());
    }
    let mut fam: Vec<String> = Vec::new();
    if bold {
        fam.push("ui-bold".into());
    }
    if regular {
        fam.push("ui".into());
    }
    if fam.is_empty() {
        fam.push("Ubuntu-Light".into());
    }
    fonts.families.insert(FontFamily::Name("bold".into()), fam);
    // The one icon font: Material Symbols, carried inside the program so every
    // glyph looks the same on any machine.
    fonts
        .font_data
        .insert("material".into(), Arc::new(egui::FontData::from_static(icons::msym::FONT)));
    fonts
        .families
        .insert(FontFamily::Name("material".into()), vec!["material".into()]);
    ctx.set_fonts(fonts);
}

fn save_png(path: &PathBuf, img: &egui::ColorImage) {
    let [w, h] = img.resolution();
    let mut buf = Vec::with_capacity(w * h * 4);
    for px in img.pixels().iter() {
        buf.extend_from_slice(&px.to_array());
    }
    if let Some(dir) = path.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    match image::save_buffer(path, &buf, w as u32, h as u32, image::ColorType::Rgba8) {
        Ok(()) => println!("wrote {}", path.display()),
        Err(e) => eprintln!("could not write {}: {e}", path.display()),
    }
}

/// The status bar's own note about where the list came from (used by
/// `--print-origin` for the README's honesty section).
pub fn origin_note(store: &Store) -> String {
    match &store.origin {
        Origin::File(p) => format!("A's downloads.json: {}", p.display()),
        Origin::Sample => "sample list in A's format (no downloads.json found)".into(),
        Origin::Engine(d) => format!("A's engine (Manager), data dir: {}", d.display()),
        Origin::None => "no list".into(),
    }
}

pub fn align_top_left() -> Align2 {
    Align2::LEFT_TOP
}

/// The three caption buttons, left to right: minimize, maximize, close.
/// Which of the three caption buttons the pointer is over. A child window paints
/// its own caption outside the main window's hit list, so it asks here: without
/// this the buttons work but give no hover feedback, which reads as dead.
pub fn caption_hot(ctx: &egui::Context, bar: Rect) -> Option<usize> {
    let p = ctx.input(|i| i.pointer.hover_pos())?;
    caption_buttons(bar).iter().position(|b| b.contains(p))
}

pub fn caption_buttons(r: Rect) -> [Rect; 3] {
    let bw = 46.0;
    let mut out = [Rect::NOTHING; 3];
    for (i, slot) in out.iter_mut().enumerate() {
        *slot = Rect::from_min_size(Pos2::new(r.right() - bw * (3 - i) as f32, r.top()), Vec2::new(bw, r.height()));
    }
    out
}

/// What a hand-painted title bar owes the user: press and drag anywhere on it
/// to move the window, double-click to maximize, and the plain arrow cursor.
/// Called from inside the viewport's own `Ui`, so the commands land on it.
pub fn caption_behavior(ui: &mut egui::Ui, bar: Rect, resizable: bool, to_tray: bool) {
    let ctx = ui.ctx().clone();
    let btns = caption_buttons(bar);
    if let Some(p) = ctx.input(|i| i.pointer.hover_pos()) {
        if bar.contains(p) {
            ctx.set_cursor_icon(egui::CursorIcon::Default);
        }
    }
    // the outer 6px stays free: that band is the window's own resize border
    let drag = Rect::from_min_max(Pos2::new(bar.left() + 6.0, bar.top() + 6.0), Pos2::new(btns[0].left(), bar.bottom()));
    let resp = ui.interact(drag, ui.id().with("pakua-caption"), egui::Sense::click_and_drag());
    if resp.drag_started() {
        ctx.send_viewport_cmd(egui::ViewportCommand::StartDrag);
    }
    if resizable && resp.double_clicked() {
        toggle_maximized(&ctx);
    }
    // the three buttons answer here too, through the same ui the drag uses, so
    // a click on them never depends on a hit list from an earlier frame
    for (i, b) in btns.iter().enumerate() {
        let r = ui.interact(*b, ui.scope_id().with(("pakua-cap-btn", i)), egui::Sense::click());
        if r.clicked() {
            caption_command(&ctx, i, to_tray);
        }
    }
}

/// A press on one of the three caption buttons: 0 minimize, 1 maximize, 2 close.
/// The caller acts on it, so a child viewport can clear its own flag: sending
/// Close alone would let the next frame rebuild the window it just closed.
pub fn caption_act(ctx: &egui::Context, bar: Rect) -> Option<usize> {
    if !ctx.input(|i| i.pointer.primary_clicked()) {
        return None;
    }
    let p = ctx.input(|i| i.pointer.interact_pos())?;
    let btns = caption_buttons(bar);
    btns.iter().position(|b| b.contains(p))
}

/// Do what a caption button means, on THIS viewport.
pub fn caption_command(ctx: &egui::Context, which: usize, to_tray: bool) {
    match which {
        0 => {
            // a dialog or the progress window goes to the taskbar, where it can
            // be brought back; the notification area is the main window's alone,
            // and the icon there restores the main window, not a child viewport
            if !(to_tray && crate::tray::to_tray(ctx)) {
                ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(true));
            }
        }
        1 => toggle_maximized(ctx),
        _ => ctx.send_viewport_cmd(egui::ViewportCommand::Close),
    }
}

/// The window's own resize border. `decorations(false)` means the OS draws no
/// frame, so the edges and corners are hit areas that start a real resize, with
/// the matching cursor over them.
pub fn resize_behavior(ui: &mut egui::Ui, full: Rect) {
    const B: f32 = 6.0;
    let ctx = ui.ctx().clone();
    let Some(p) = ctx.input(|i| i.pointer.hover_pos()) else { return };
    if !full.contains(p) {
        return;
    }
    let west = p.x - full.left() <= B;
    let east = full.right() - p.x <= B;
    let north = p.y - full.top() <= B;
    let south = full.bottom() - p.y <= B;
    let hit = match (north, south, west, east) {
        (true, _, true, _) => Some((egui::ResizeDirection::NorthWest, egui::CursorIcon::ResizeNwSe)),
        (true, _, _, true) => Some((egui::ResizeDirection::NorthEast, egui::CursorIcon::ResizeNeSw)),
        (_, true, true, _) => Some((egui::ResizeDirection::SouthWest, egui::CursorIcon::ResizeNeSw)),
        (_, true, _, true) => Some((egui::ResizeDirection::SouthEast, egui::CursorIcon::ResizeNwSe)),
        (true, _, _, _) => Some((egui::ResizeDirection::North, egui::CursorIcon::ResizeVertical)),
        (_, true, _, _) => Some((egui::ResizeDirection::South, egui::CursorIcon::ResizeVertical)),
        (_, _, true, _) => Some((egui::ResizeDirection::West, egui::CursorIcon::ResizeHorizontal)),
        (_, _, _, true) => Some((egui::ResizeDirection::East, egui::CursorIcon::ResizeHorizontal)),
        _ => None,
    };
    if let Some((dir, icon)) = hit {
        ctx.set_cursor_icon(icon);
        if ctx.input(|i| i.pointer.any_pressed()) {
            ctx.send_viewport_cmd(egui::ViewportCommand::BeginResize(dir));
        }
    }
}

/// Maximize when the window is not maximized, restore it when it is.
pub fn toggle_maximized(ctx: &egui::Context) {
    let now = ctx.input(|i| i.viewport().maximized.unwrap_or(false));
    ctx.send_viewport_cmd(egui::ViewportCommand::Maximized(!now));
}


/// A duplicate address asks first: "Add it again under a new name?".
#[cfg(windows)]
fn confirm_duplicate() -> bool {
    rfd::MessageDialog::new()
        .set_title("Pakua")
        .set_description("This address is already in the download list.\n\nAdd it again under a new name?")
        .set_buttons(rfd::MessageButtons::YesNo)
        .show()
        == rfd::MessageDialogResult::Yes
}

#[cfg(not(windows))]
fn confirm_duplicate() -> bool {
    true
}

/// "file (1).iso": the next number for a name already in the list.
fn numbered_name(url: &str, records: &[crate::model::DownloadRecord]) -> Option<String> {
    let last = url.trim_end_matches('/').rsplit('/').next().unwrap_or("download");
    let base = last.split(['?', '#']).next().unwrap_or(last);
    if base.is_empty() {
        return None;
    }
    let (stem, ext) = match base.rsplit_once('.') {
        Some((s, e)) if !s.is_empty() && e.len() <= 5 => (s, format!(".{e}")),
        _ => (base, String::new()),
    };
    let taken = records.iter().filter(|r| r.file_name.starts_with(stem)).count();
    Some(format!("{stem} ({}){ext}", taken.max(1)))
}
