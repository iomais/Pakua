//! Every glyph the chrome draws, as vectors: the toolbar's outline icons, the
//! tree's 16 px system-style icons, the file-type tags in the list, the
//! column-header funnels and the source chips.
//!
//! Written from scratch for this prototype (no artwork is copied from B):
//! each icon is a few strokes and fills in a two-colour gradient, drawn into
//! a rect the painter owns.

#![allow(dead_code)]

use crate::theme::Palette;
use egui::{Align2, Color32, CornerRadius, FontFamily, FontId, Painter, Pos2, Rect, Shape, Stroke, StrokeKind, Vec2};

fn lerp_c(a: Color32, b: Color32, t: f32) -> Color32 {
    let t = t.clamp(0.0, 1.0);
    let f = |x: u8, y: u8| (x as f32 + (y as f32 - x as f32) * t) as u8;
    Color32::from_rgb(f(a.r(), b.r()), f(a.g(), b.g()), f(a.b(), b.b()))
}

/// A gradient along y, between `c0` (top) and `c1` (bottom) of `band`.
fn grad(c0: Color32, c1: Color32, band: (f32, f32), y: f32) -> Color32 {
    let (y0, y1) = band;
    lerp_c(c0, c1, (y - y0) / (y1 - y0).max(0.001))
}

/// A polyline whose colour runs from `c0` to `c1` down the icon.
fn poly(p: &Painter, pts: &[Pos2], w: f32, c0: Color32, c1: Color32, band: (f32, f32)) {
    for seg in pts.windows(2) {
        let mid = (seg[0].y + seg[1].y) * 0.5;
        p.line_segment([seg[0], seg[1]], Stroke::new(w, grad(c0, c1, band, mid)));
    }
    // round the joins so a thick line reads as one stroke
    for pt in pts.iter().skip(1).take(pts.len().saturating_sub(2)) {
        p.circle_filled(*pt, w * 0.5, grad(c0, c1, band, pt.y));
    }
}

/// A vertical gradient bar with rounded ends (the plus, teeth, fingers).
fn vbar(p: &Painter, x: f32, y0: f32, y1: f32, w: f32, c0: Color32, c1: Color32, band: (f32, f32)) {
    let steps = ((y1 - y0) / 2.0).ceil().max(1.0) as i32;
    for i in 0..steps {
        let a = y0 + (y1 - y0) * i as f32 / steps as f32;
        let b = y0 + (y1 - y0) * (i + 1) as f32 / steps as f32;
        let c = grad(c0, c1, band, (a + b) * 0.5);
        let r = Rect::from_min_max(Pos2::new(x - w * 0.5, a), Pos2::new(x + w * 0.5, b));
        p.rect_filled(r, CornerRadius::same((w * 0.5).min(2.5) as u8), c);
    }
}

fn hbar(p: &Painter, y: f32, x0: f32, x1: f32, h: f32, c: Color32) {
    let r = Rect::from_min_max(Pos2::new(x0, y - h * 0.5), Pos2::new(x1, y + h * 0.5));
    p.rect_filled(r, CornerRadius::same((h * 0.5).min(2.5) as u8), c);
}

/// A thick arc (the magnet's horseshoe), drawn as a polyline.
fn arc(p: &Painter, c: Pos2, r: f32, from: f32, to: f32, w: f32, c0: Color32, c1: Color32, band: (f32, f32)) {
    let n = 24;
    let mut pts = Vec::with_capacity(n + 1);
    for i in 0..=n {
        let a = from + (to - from) * i as f32 / n as f32;
        pts.push(Pos2::new(c.x + r * a.cos(), c.y + r * a.sin()));
    }
    poly(p, &pts, w, c0, c1, band);
}

fn triangle(p: &Painter, c: Pos2, w: f32, h: f32, color: Color32) {
    let pts = vec![
        Pos2::new(c.x - w * 0.5, c.y - h * 0.5),
        Pos2::new(c.x + w * 0.5, c.y - h * 0.5),
        Pos2::new(c.x, c.y + h * 0.5),
    ];
    p.add(Shape::convex_polygon(pts, color, Stroke::NONE));
}

/// A tick, used inside the "delete completed" and "scheduler" icons.
fn tick(p: &Painter, c: Pos2, s: f32, w: f32, color: Color32) {
    let pts = vec![
        Pos2::new(c.x - s * 0.5, c.y),
        Pos2::new(c.x - s * 0.1, c.y + s * 0.4),
        Pos2::new(c.x + s * 0.6, c.y - s * 0.45),
    ];
    poly(p, &pts, w, color, color, (c.y - s, c.y + s));
}

/// The toolbar's icons, by name.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tb {
    AddUrl,
    AddTorrent,
    Resume,
    Stop,
    StopAll,
    Delete,
    DeleteCompleted,
    Options,
    Scheduler,
    StartQueue,
    StopQueue,
}

/// One toolbar glyph, in a 36x36 box.
pub fn toolbar(p: &Painter, rect: Rect, which: Tb, enabled: bool) {
    let (name, ink) = match which {
        Tb::AddUrl => ("add_link", Color32::from_rgb(0x2f, 0x9e, 0x5f)),
        Tb::AddTorrent => ("cloud_download", Color32::from_rgb(0x5b, 0x45, 0xb8)),
        Tb::Resume => ("play_arrow", Color32::from_rgb(0x2e, 0x9d, 0x52)),
        Tb::Stop => ("stop", Color32::from_rgb(0xc0, 0x3a, 0x2a)),
        Tb::StopAll => ("stop_circle", Color32::from_rgb(0x6a, 0x6a, 0x6a)),
        Tb::Delete => ("delete", Color32::from_rgb(0xa0, 0x33, 0x2a)),
        Tb::DeleteCompleted => ("delete_sweep", Color32::from_rgb(0x8a, 0x6a, 0x2a)),
        Tb::Options => ("settings", Color32::from_rgb(0x4a, 0x6a, 0x8a)),
        Tb::Scheduler => ("schedule", Color32::from_rgb(0x3a, 0x6a, 0x4a)),
        Tb::StartQueue => ("play_circle", Color32::from_rgb(0x2f, 0x6f, 0xd0)),
        Tb::StopQueue => ("pause_circle", Color32::from_rgb(0x8a, 0x4a, 0x2a)),
    };
    let color = if enabled { ink } else { Color32::from_rgb(0xa8, 0xa8, 0xa8) };
    msym::draw(p, rect.shrink(6.0), name, color);
}

/// A drop-down arrow (the split buttons' other half).
pub fn split_arrow(p: &Painter, rect: Rect, color: Color32) {
    msym::draw(p, rect.expand(3.0), "arrow_drop_down", color);
}

/// The column headers' funnel.
pub fn funnel(p: &Painter, rect: Rect, color: Color32) {
    let r = Rect::from_center_size(Pos2::new(rect.right() - 12.0, rect.center().y), Vec2::splat(13.0));
    msym::draw(p, r, "filter_alt", color);
}

/// The source chip: "Web" (green) or "TOR" (purple).
pub fn chip(p: &Painter, rect: Rect, text: &str, fill: Color32, text_color: Color32) {
    p.rect_filled(rect, CornerRadius::same((rect.height() * 0.5) as u8), fill);
    p.text(
        rect.center(),
        Align2::CENTER_CENTER,
        text,
        FontId::proportional(9.0),
        text_color,
    );
}

/// The 16 px file-type icon: a page with a coloured tag of the extension.
pub fn file_icon(p: &Painter, at: Pos2, file_name: &str) {
    let tag = crate::model::ext_tag(file_name);
    let color = match tag.as_str() {
        "PDF" => Color32::from_rgb(0xd9, 0x3a, 0x2b),
        "ZIP" | "RAR" | "7Z" | "TAR" | "GZ" => Color32::from_rgb(0xe0, 0xa9, 0x2e),
        "MP3" | "WAV" | "FLAC" | "OGG" => Color32::from_rgb(0x2e, 0x9d, 0x52),
        "MKV" | "MP4" | "AVI" | "MOV" | "WEBM" => Color32::from_rgb(0x2f, 0x6f, 0xd0),
        "MSI" | "EXE" | "DMG" => Color32::from_rgb(0x7e, 0x4f, 0xd0),
        "ISO" | "IMG" => Color32::from_rgb(0xb0, 0x6a, 0x2e),
        "CSV" | "TXT" | "DOC" | "XLS" => Color32::from_rgb(0x4a, 0x90, 0xd9),
        _ => Color32::from_rgb(0x8a, 0x8a, 0x8a),
    };
    msym::draw(p, Rect::from_min_size(at, Vec2::new(15.0, 16.0)), "draft", color);
}

/// The tree's icons.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TreeIcon {
    Folder,
    FolderIn,
    FolderDone,
    FolderQueue,
    Cat(CatIcon),
}

/// A's built-in categories.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CatIcon {
    Archive,
    Doc,
    Disc,
    Window,
    Film,
    Photo,
    Magnet,
}

impl CatIcon {
    /// A's category name to its icon.
    pub fn of(name: &str) -> CatIcon {
        match name {
            "Compressed" => CatIcon::Archive,
            "Documents" => CatIcon::Doc,
            "Music" => CatIcon::Disc,
            "Programs" => CatIcon::Window,
            "Video" => CatIcon::Film,
            "Images" => CatIcon::Photo,
            _ => CatIcon::Magnet,
        }
    }
}

pub fn tree(p: &Painter, at: Pos2, which: TreeIcon) {
    let (name, color) = match which {
        TreeIcon::Folder => ("folder", Color32::from_rgb(0xd8, 0xb0, 0x4a)),
        TreeIcon::FolderIn => ("folder_open", Color32::from_rgb(0x2e, 0x9d, 0x52)),
        TreeIcon::FolderDone => ("folder_check", Color32::from_rgb(0x1f, 0x7a, 0x3b)),
        TreeIcon::FolderQueue => ("folder_copy", Color32::from_rgb(0x2f, 0x6f, 0xd0)),
        TreeIcon::Cat(k) => cat_icon(k),
    };
    msym::draw(p, Rect::from_min_size(at, Vec2::splat(17.0)), name, color);
}

/// A's built-in categories, as the Material glyph that stands for each.
fn cat_icon(which: CatIcon) -> (&'static str, Color32) {
    match which {
        CatIcon::Archive => ("folder_zip", Color32::from_rgb(0x8a, 0x94, 0xa0)),
        CatIcon::Doc => ("description", Color32::from_rgb(0x4a, 0x90, 0xd9)),
        CatIcon::Disc => ("album", Color32::from_rgb(0x8a, 0x8a, 0x96)),
        CatIcon::Window => ("apps", Color32::from_rgb(0x3f, 0x7a, 0xc8)),
        CatIcon::Film => ("movie", Color32::from_rgb(0x3a, 0x3a, 0x44)),
        CatIcon::Photo => ("image", Color32::from_rgb(0x2e, 0x9d, 0x52)),
        CatIcon::Magnet => ("link", Color32::from_rgb(0x5b, 0x45, 0xb8)),
    }
}

/// The tree's +/- expander box.
pub fn expander(p: &Painter, rect: Rect, open: bool, pal: &Palette) {
    p.rect_filled(rect, CornerRadius::ZERO, Color32::from_rgb(0xff, 0xff, 0xff));
    p.rect_stroke(rect, CornerRadius::ZERO, Stroke::new(1.0, Color32::from_rgb(0x8a, 0x8a, 0x8a)), StrokeKind::Middle);
    msym::draw(p, rect, if open { "remove" } else { "add" }, pal.text);
}

/// A close cross (the categories panel's, the caption's).
pub fn cross(p: &Painter, c: Pos2, s: f32, w: f32, color: Color32) {
    let _ = w;
    msym::draw(p, Rect::from_center_size(c, Vec2::splat(s * 3.2)), "close", color);
}

/// Material Symbols, the one icon font the whole program draws with. The font
/// is Google's Material Symbols Outlined (Apache-2.0), cut down to the icons
/// this program uses.
pub mod msym {
    use super::*;

    pub const FONT: &[u8] = include_bytes!("../assets/MaterialSymbolsOutlined.ttf");

    /// The icons in the cut-down font, by name.
    const ICONS: &[(&str, char)] = &[
        ("add_link", '\u{e178}'),
        ("cloud_download", '\u{e2c0}'),
        ("play_arrow", '\u{e037}'),
        ("stop", '\u{e047}'),
        ("stop_circle", '\u{ef71}'),
        ("delete", '\u{e92e}'),
        ("delete_sweep", '\u{e16c}'),
        ("settings", '\u{e8b8}'),
        ("schedule", '\u{efd6}'),
        ("play_circle", '\u{e1c4}'),
        ("pause_circle", '\u{e1a2}'),
        ("folder", '\u{e2c7}'),
        ("folder_open", '\u{e2c8}'),
        ("folder_check", '\u{f3d7}'),
        ("folder_copy", '\u{ebbd}'),
        ("folder_zip", '\u{eb2c}'),
        ("description", '\u{e873}'),
        ("album", '\u{e019}'),
        ("apps", '\u{e5c3}'),
        ("movie", '\u{e404}'),
        ("image", '\u{e3f4}'),
        ("link", '\u{e250}'),
        ("close", '\u{e5cd}'),
        ("expand_more", '\u{e5cf}'),
        ("chevron_right", '\u{e5cc}'),
        ("arrow_drop_down", '\u{e5c5}'),
        ("arrow_drop_up", '\u{e5c7}'),
        ("filter_alt", '\u{ef4f}'),
        ("draft", '\u{e66d}'),
        ("language", '\u{ea07}'),
        ("calendar_month", '\u{ebcc}'),
        ("inventory_2", '\u{e1a1}'),
        ("volume_up", '\u{e050}'),
        ("volume_off", '\u{e04f}'),
        ("key", '\u{e73c}'),
        ("shield", '\u{e9e0}'),
        ("hub", '\u{e9f4}'),
        ("smartphone", '\u{e7ba}'),
        ("insert_drive_file", '\u{e66d}'),
        ("add", '\u{e145}'),
        ("remove", '\u{e15b}'),
        ("refresh", '\u{e5d5}'),
        ("search", '\u{ef7a}'),
        ("save", '\u{e161}'),
        ("upload", '\u{f09b}'),
        ("download", '\u{f090}'),
        ("edit", '\u{f097}'),
        ("info", '\u{e88e}'),
        ("warning", '\u{f083}'),
        ("check_circle", '\u{f0be}'),
        ("error", '\u{f8b6}'),
        ("sort", '\u{e164}'),
        ("arrow_upward", '\u{e5d8}'),
        ("arrow_downward", '\u{e5db}'),
        ("bookmark", '\u{e8e7}'),
        ("timer", '\u{e425}'),
        ("cloud", '\u{f15c}'),
        ("sync", '\u{e627}'),
        ("pause", '\u{e034}'),
        ("task_alt", '\u{e2e6}'),
        ("check_circle_outline", '\u{f0be}'),
        ("link_off", '\u{e16f}'),
        ("history", '\u{e8b3}'),
        ("queue", '\u{e03c}'),
        ("playlist_play", '\u{e05f}'),
        ("playlist_remove", '\u{eb80}'),
        ("file_copy", '\u{e173}'),
        ("content_cut", '\u{e14e}'),
        ("folder_special", '\u{e617}'),
        ("folder_shared", '\u{e2c9}'),
        ("note", '\u{e66d}'),
        ("print", '\u{e8ad}'),
        ("share", '\u{e80d}'),
        ("visibility", '\u{e8f4}'),
        ("visibility_off", '\u{e8f5}'),
        ("lock", '\u{e899}'),
        ("open_in_new", '\u{e89e}'),
        ("speed", '\u{e9e4}'),
        ("download_done", '\u{f091}'),
        ("download_for_offline", '\u{f000}'),
        ("cloud_download", '\u{e2c0}'),
        ("restart_alt", '\u{f053}'),
        ("pending", '\u{ef64}'),
        ("cancel", '\u{e888}'),
    ];

    /// The codepoint for an icon name, if the font has it.
    pub fn code(name: &str) -> Option<char> {
        ICONS.iter().find(|(n, _)| *n == name).map(|(_, c)| *c)
    }

    /// Draws one icon, sized to `rect` and centred in it.
    pub fn draw(p: &Painter, rect: Rect, name: &str, color: Color32) {
        let Some(ch) = code(name) else { return };
        let ctx = p.ctx();
        let size = (rect.height() * 1.34).max(8.0);
        let g = ctx.fonts_mut(|f| {
            f.layout_no_wrap(ch.to_string(), FontId::new(size, FontFamily::Name("material".into())), color)
        });
        let pos = Pos2::new(rect.center().x - g.size().x * 0.5, rect.center().y - g.size().y * 0.5);
        p.galley(pos, g, color);
    }
}

/// The program's mark: `tile` for the white rounded tile, else the mark on
/// transparency. It is a placeholder design, kept in one place so it can be
/// swapped by replacing the two PNGs in `assets/`.
pub fn logo(ctx: &egui::Context, p: &Painter, rect: Rect, tile: bool) {
    let handle = texture(ctx, tile);
    p.image(handle.id(), rect, Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)), Color32::WHITE);
}

/// The window icon, in the form eframe wants it.
pub fn icon_data() -> egui::IconData {
    let img = image::load_from_memory(include_bytes!("../assets/logo-tile.png"))
        .expect("logo-tile.png")
        .to_rgba8();
    let (w, h) = img.dimensions();
    egui::IconData { rgba: img.into_raw(), width: w, height: h }
}

fn texture(ctx: &egui::Context, tile: bool) -> egui::TextureHandle {
    thread_local! {
        static CACHE: std::cell::RefCell<[Option<egui::TextureHandle>; 2]> =
            const { std::cell::RefCell::new([None, None]) };
    }
    CACHE.with(|c| {
        let mut cache = c.borrow_mut();
        let i = if tile { 0 } else { 1 };
        if cache[i].is_none() {
            let bytes: &[u8] = if tile {
                include_bytes!("../assets/logo-tile.png")
            } else {
                include_bytes!("../assets/logo-mark.png")
            };
            let img = image::load_from_memory(bytes).expect("logo png").to_rgba8();
            let (w, h) = img.dimensions();
            let ci = egui::ColorImage::from_rgba_unmultiplied([w as usize, h as usize], &img.into_raw());
            cache[i] = Some(ctx.load_texture(
                if tile { "logo-tile" } else { "logo-mark" },
                ci,
                egui::TextureOptions::LINEAR,
            ));
        }
        cache[i].clone().expect("logo texture")
    })
}
