//! Every glyph the chrome draws, as vectors: the toolbar's outline icons, the
//! tree's 16 px system-style icons, the file-type tags in the list, the
//! column-header funnels and the source chips.
//!
//! Written from scratch for this prototype (no artwork is copied from B):
//! each icon is a few strokes and fills in a two-colour gradient, drawn into
//! a rect the painter owns.

use crate::theme::Palette;
use egui::{Align2, Color32, CornerRadius, FontId, Painter, Pos2, Rect, Shape, Stroke, StrokeKind, Vec2};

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
    let c = rect.center();
    let band = (rect.top() + 4.0, rect.bottom() - 4.0);
    // B's classic toolbar is inked with each icon's own two colours; a
    // disabled one is a flat grey.
    let (top, bottom) = match which {
        Tb::AddUrl => (Color32::from_rgb(0x8d, 0xdc, 0x6a), Color32::from_rgb(0x2f, 0x9e, 0x5f)),
        Tb::AddTorrent => (Color32::from_rgb(0x9d, 0x8b, 0xf2), Color32::from_rgb(0x5b, 0x45, 0xb8)),
        Tb::Resume => (Color32::from_rgb(0x7a, 0xcf, 0x86), Color32::from_rgb(0x2e, 0x9d, 0x52)),
        Tb::Stop => (Color32::from_rgb(0xe8, 0x8a, 0x7a), Color32::from_rgb(0xc0, 0x3a, 0x2a)),
        Tb::StopAll => (Color32::from_rgb(0x9a, 0x9a, 0x9a), Color32::from_rgb(0x6a, 0x6a, 0x6a)),
        Tb::Delete => (Color32::from_rgb(0xb0, 0xb0, 0xb0), Color32::from_rgb(0x82, 0x82, 0x82)),
        Tb::DeleteCompleted => (Color32::from_rgb(0xc2, 0x8a, 0xe0), Color32::from_rgb(0x7a, 0x3f, 0xa8)),
        Tb::Options => (Color32::from_rgb(0x8f, 0x8f, 0xf2), Color32::from_rgb(0x4a, 0x4a, 0xc0)),
        Tb::Scheduler => (Color32::from_rgb(0xd0, 0x8f, 0x8f), Color32::from_rgb(0xa0, 0x4a, 0x4a)),
        Tb::StartQueue => (Color32::from_rgb(0x7f, 0xd0, 0xe8), Color32::from_rgb(0x2f, 0x7f, 0xd0)),
        Tb::StopQueue => (Color32::from_rgb(0x9a, 0x9a, 0x9a), Color32::from_rgb(0x6a, 0x6a, 0x6a)),
    };
    let (top, bottom) = if enabled {
        (top, bottom)
    } else {
        (Color32::from_rgb(0xbd, 0xbd, 0xbd), Color32::from_rgb(0x9a, 0x9a, 0x9a))
    };
    let ink = |y: f32| grad(top, bottom, band, y);
    let w = 2.2;

    match which {
        Tb::AddUrl => {
            // an outlined cross
            let (a, b) = (12.0, 4.2);
            let pts = vec![
                Pos2::new(c.x - b, c.y - a),
                Pos2::new(c.x + b, c.y - a),
                Pos2::new(c.x + b, c.y - b),
                Pos2::new(c.x + a, c.y - b),
                Pos2::new(c.x + a, c.y + b),
                Pos2::new(c.x + b, c.y + b),
                Pos2::new(c.x + b, c.y + a),
                Pos2::new(c.x - b, c.y + a),
                Pos2::new(c.x - b, c.y + b),
                Pos2::new(c.x - a, c.y + b),
                Pos2::new(c.x - a, c.y - b),
                Pos2::new(c.x - b, c.y - b),
                Pos2::new(c.x - b, c.y - a),
            ];
            poly(p, &pts, w, top, bottom, band);
        }
        Tb::AddTorrent => {
            // B's magnet: the horseshoe opens to the lower left, both pole
            // ends squared off, drawn as one outline like the other glyphs
            let (ro, ri, leg) = (8.8, 3.8, 7.2);
            let rot = std::f32::consts::FRAC_PI_4;
            let (s, co) = (rot.sin(), rot.cos());
            let turn = |x: f32, y: f32| Pos2::new(c.x + x * co - y * s, c.y + x * s + y * co);
            let n = 24;
            let mut pts = Vec::new();
            // over the top, outside
            for i in 0..=n {
                let a = std::f32::consts::PI + std::f32::consts::PI * i as f32 / n as f32;
                pts.push(turn(ro * a.cos(), ro * a.sin()));
            }
            pts.push(turn(ro, leg));
            pts.push(turn(ri, leg));
            // back along the inside
            for i in 0..=n {
                let a = std::f32::consts::TAU - std::f32::consts::PI * i as f32 / n as f32;
                pts.push(turn(ri * a.cos(), ri * a.sin()));
            }
            pts.push(turn(-ri, leg));
            pts.push(turn(-ro, leg));
            pts.push(turn(-ro, 0.0));
            poly(p, &pts, w, top, bottom, band);
            // the two pole ends: a heavier bar across the mouth of each leg
            for sx in [-1.0f32, 1.0] {
                let a = turn(sx * ro, leg);
                let b = turn(sx * ri, leg);
                p.line_segment([a, b], Stroke::new(w + 0.9, ink(leg + 4.0)));
            }
        }
        Tb::Resume => {
            p.circle_stroke(c, 11.0, Stroke::new(w, ink(c.y - 10.0)));
            poly(p, &[Pos2::new(c.x, c.y - 6.0), Pos2::new(c.x, c.y + 6.0)], w, top, bottom, band);
            poly(
                p,
                &[Pos2::new(c.x - 4.0, c.y + 2.5), Pos2::new(c.x, c.y + 6.5), Pos2::new(c.x + 4.0, c.y + 2.5)],
                w,
                top,
                bottom,
                band,
            );
        }
        Tb::Stop => {
            p.circle_stroke(c, 11.0, Stroke::new(w, ink(c.y - 10.0)));
            p.rect_filled(Rect::from_center_size(c, Vec2::splat(9.5)), CornerRadius::same(1), ink(c.y));
        }
        Tb::StopAll => {
            // a flat hand, outlined
            let palm = Rect::from_min_max(Pos2::new(c.x - 7.5, c.y + 1.0), Pos2::new(c.x + 7.5, c.y + 12.0));
            p.rect_stroke(palm, CornerRadius::same(3), Stroke::new(w, ink(c.y + 6.0)), StrokeKind::Middle);
            for i in 0..4 {
                let x = c.x - 5.0 + i as f32 * 3.3;
                let h = if i == 0 { 5.5 } else if i == 3 { 7.0 } else { 8.5 };
                poly(p, &[Pos2::new(x, c.y + 1.0), Pos2::new(x, c.y + 1.0 - h)], w - 0.4, top, bottom, band);
            }
            poly(p, &[Pos2::new(c.x - 7.5, c.y + 4.0), Pos2::new(c.x - 11.0, c.y + 7.5)], w - 0.4, top, bottom, band);
        }
        Tb::Delete | Tb::DeleteCompleted => {
            let y0 = c.y - 9.0;
            hbar(p, y0, c.x - 9.0, c.x + 9.0, 2.0, ink(y0));
            poly(
                p,
                &[
                    Pos2::new(c.x - 3.5, y0 - 1.0),
                    Pos2::new(c.x - 3.5, y0 - 3.5),
                    Pos2::new(c.x + 3.5, y0 - 3.5),
                    Pos2::new(c.x + 3.5, y0 - 1.0),
                ],
                1.8,
                top,
                bottom,
                band,
            );
            let body = vec![
                Pos2::new(c.x - 6.5, y0 + 1.5),
                Pos2::new(c.x - 5.5, c.y + 11.0),
                Pos2::new(c.x + 5.5, c.y + 11.0),
                Pos2::new(c.x + 6.5, y0 + 1.5),
            ];
            poly(p, &body, w - 0.2, top, bottom, band);
            if which == Tb::DeleteCompleted {
                tick(p, Pos2::new(c.x, c.y + 4.0), 9.0, 2.0, Color32::from_rgb(0x2e, 0x9d, 0x52));
            } else {
                for dx in [-2.5, 2.5] {
                    poly(p, &[Pos2::new(c.x + dx, y0 + 4.0), Pos2::new(c.x + dx, c.y + 8.0)], 1.3, top, bottom, band);
                }
            }
        }
        Tb::Options => {
            p.circle_stroke(c, 7.0, Stroke::new(w, ink(c.y)));
            p.circle_stroke(c, 2.6, Stroke::new(w - 0.2, ink(c.y)));
            for i in 0..8 {
                let a = i as f32 * std::f32::consts::TAU / 8.0 + 0.39;
                let p0 = Pos2::new(c.x + 6.5 * a.cos(), c.y + 6.5 * a.sin());
                let p1 = Pos2::new(c.x + 11.0 * a.cos(), c.y + 11.0 * a.sin());
                poly(p, &[p0, p1], 3.6, top, bottom, band);
            }
        }
        Tb::Scheduler => {
            p.circle_stroke(c, 10.5, Stroke::new(w, ink(c.y - 8.0)));
            poly(p, &[Pos2::new(c.x, c.y - 5.5), Pos2::new(c.x, c.y + 0.5)], w, top, bottom, band);
            poly(p, &[Pos2::new(c.x, c.y + 0.5), Pos2::new(c.x + 4.5, c.y + 3.0)], w, top, bottom, band);
            tick(p, Pos2::new(c.x + 7.0, c.y + 10.0), 8.0, 2.0, Color32::from_rgb(0x2e, 0x9d, 0x52));
        }
        Tb::StartQueue => {
            let back = Rect::from_min_max(Pos2::new(c.x - 9.0, c.y - 11.0), Pos2::new(c.x + 6.0, c.y + 2.0));
            p.rect_stroke(back, CornerRadius::same(2), Stroke::new(1.8, ink(c.y - 10.0)), StrokeKind::Middle);
            let front = Rect::from_min_max(Pos2::new(c.x - 4.0, c.y - 4.0), Pos2::new(c.x + 11.0, c.y + 11.0));
            p.rect_stroke(front, CornerRadius::same(2), Stroke::new(w, ink(c.y + 6.0)), StrokeKind::Middle);
            poly(p, &[Pos2::new(c.x + 3.5, c.y - 1.0), Pos2::new(c.x + 3.5, c.y + 6.0)], w, top, bottom, band);
            poly(
                p,
                &[
                    Pos2::new(c.x + 0.5, c.y + 3.0),
                    Pos2::new(c.x + 3.5, c.y + 6.5),
                    Pos2::new(c.x + 6.5, c.y + 3.0),
                ],
                w,
                top,
                bottom,
                band,
            );
        }
        Tb::StopQueue => {
            let back = Rect::from_min_max(Pos2::new(c.x - 9.0, c.y - 11.0), Pos2::new(c.x + 6.0, c.y + 2.0));
            p.rect_stroke(back, CornerRadius::same(2), Stroke::new(1.8, ink(c.y - 10.0)), StrokeKind::Middle);
            let front = Rect::from_min_max(Pos2::new(c.x - 4.0, c.y - 4.0), Pos2::new(c.x + 11.0, c.y + 11.0));
            p.rect_stroke(front, CornerRadius::same(2), Stroke::new(w, ink(c.y + 6.0)), StrokeKind::Middle);
            p.rect_filled(
                Rect::from_center_size(Pos2::new(c.x + 3.5, c.y + 3.5), Vec2::splat(6.0)),
                CornerRadius::same(1),
                ink(c.y + 4.0),
            );
        }
    }
}

/// A drop-down arrow (the split buttons' other half).
pub fn split_arrow(p: &Painter, rect: Rect, color: Color32) {
    triangle(p, rect.center(), 7.0, 4.5, color);
}

/// The column headers' funnel.
pub fn funnel(p: &Painter, rect: Rect, color: Color32) {
    let (w, h) = (9.0, 9.0);
    let x = rect.right() - w - 5.0;
    let y = rect.center().y - h * 0.5;
    let pts = vec![
        Pos2::new(x, y),
        Pos2::new(x + w, y),
        Pos2::new(x + w * 0.62, y + h * 0.42),
        Pos2::new(x + w * 0.62, y + h * 0.92),
        Pos2::new(x + w * 0.38, y + h),
        Pos2::new(x + w * 0.38, y + h * 0.42),
    ];
    p.add(Shape::convex_polygon(pts, color, Stroke::NONE));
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
    let page = Rect::from_min_size(Pos2::new(at.x, at.y), Vec2::new(13.0, 16.0));
    p.rect_filled(page, CornerRadius::same(1), Color32::from_rgb(0xff, 0xff, 0xff));
    p.rect_stroke(page, CornerRadius::same(1), Stroke::new(1.0, Color32::from_rgb(0x8a, 0x8a, 0x8a)), StrokeKind::Middle);
    // folded corner
    p.add(Shape::convex_polygon(
        vec![
            Pos2::new(page.right() - 4.0, page.top()),
            Pos2::new(page.right(), page.top() + 4.0),
            Pos2::new(page.right() - 4.0, page.top() + 4.0),
        ],
        Color32::from_rgb(0xd8, 0xd8, 0xd8),
        Stroke::NONE,
    ));
    // the extension's tag
    let band = Rect::from_min_size(Pos2::new(page.left() - 1.0, page.bottom() - 6.0), Vec2::new(11.0, 6.0));
    p.rect_filled(band, CornerRadius::same(1), color);
    let short: String = tag.chars().take(3).collect();
    p.text(
        band.center(),
        Align2::CENTER_CENTER,
        short,
        FontId::proportional(4.6),
        Color32::from_rgb(0xff, 0xff, 0xff),
    );
}

/// The tree's 16 px icons.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TreeIcon {
    Folder,
    FolderIn,
    FolderDone,
    FolderQueue,
    Cat(CatIcon),
}

fn folder(p: &Painter, at: Pos2, badge: Option<Color32>) {
    let body = Rect::from_min_size(Pos2::new(at.x, at.y + 3.0), Vec2::new(16.0, 12.0));
    let tab = Rect::from_min_size(Pos2::new(at.x, at.y + 1.0), Vec2::new(7.0, 4.0));
    p.rect_filled(tab, CornerRadius::same(1), Color32::from_rgb(0xf3, 0xc2, 0x53));
    p.rect_filled(body, CornerRadius::same(1), Color32::from_rgb(0xf7, 0xcf, 0x5e));
    p.rect_stroke(body, CornerRadius::same(1), Stroke::new(1.0, Color32::from_rgb(0xd2, 0x9e, 0x2c)), StrokeKind::Middle);
    p.line_segment(
        [Pos2::new(body.left() + 1.0, body.top() + 3.0), Pos2::new(body.right() - 1.0, body.top() + 3.0)],
        Stroke::new(1.0, Color32::from_rgb(0xff, 0xe9, 0xa8)),
    );
    if let Some(c) = badge {
        let b = Rect::from_min_size(Pos2::new(at.x + 8.0, at.y + 6.0), Vec2::splat(8.0));
        p.circle_filled(b.center(), 4.0, c);
        p.circle_stroke(b.center(), 4.0, Stroke::new(1.0, Color32::from_rgb(0xff, 0xff, 0xff)));
    }
}

pub fn tree(p: &Painter, at: Pos2, which: TreeIcon) {
    match which {
        TreeIcon::Folder => folder(p, at, None),
        TreeIcon::FolderIn => folder(p, at, Some(Color32::from_rgb(0x2e, 0x9d, 0x52))),
        TreeIcon::FolderDone => folder(p, at, Some(Color32::from_rgb(0x1f, 0x7a, 0x3b))),
        TreeIcon::FolderQueue => folder(p, at, Some(Color32::from_rgb(0x2f, 0x6f, 0xd0))),
        TreeIcon::Cat(k) => category(p, at, k),
    }
}

/// A's built-in categories, as small system-style icons.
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

fn category(p: &Painter, at: Pos2, which: CatIcon) {
    let r = Rect::from_min_size(at, Vec2::splat(16.0));
    let page = Rect::from_min_size(Pos2::new(at.x + 2.0, at.y + 1.0), Vec2::new(12.0, 14.0));
    let border = Color32::from_rgb(0x8a, 0x8a, 0x8a);
    match which {
        CatIcon::Archive => {
            // archive
            p.rect_filled(page, CornerRadius::same(1), Color32::from_rgb(0xff, 0xff, 0xff));
            p.rect_stroke(page, CornerRadius::same(1), Stroke::new(1.0, border), StrokeKind::Middle);
            let band = Rect::from_min_size(Pos2::new(page.left(), page.top() + 3.0), Vec2::new(page.width(), 3.0));
            p.rect_filled(band, CornerRadius::ZERO, Color32::from_rgb(0x9a, 0xa4, 0xb0));
            for k in 0..4 {
                let y = page.top() + 7.5 + k as f32 * 1.6;
                p.line_segment(
                    [Pos2::new(page.center().x - 1.5, y), Pos2::new(page.center().x + 1.5, y)],
                    Stroke::new(1.0, Color32::from_rgb(0x6d, 0x6d, 0x6d)),
                );
            }
        }
        CatIcon::Doc => {
            // document
            p.rect_filled(page, CornerRadius::same(1), Color32::from_rgb(0xff, 0xff, 0xff));
            p.rect_stroke(page, CornerRadius::same(1), Stroke::new(1.0, border), StrokeKind::Middle);
            for k in 0..3 {
                let y = page.top() + 4.0 + k as f32 * 3.0;
                p.line_segment(
                    [Pos2::new(page.left() + 2.0, y), Pos2::new(page.right() - 2.0, y)],
                    Stroke::new(1.0, Color32::from_rgb(0xa8, 0xb4, 0xc0)),
                );
            }
        }
        CatIcon::Disc => {
            // disc
            p.circle_filled(r.center(), 7.0, Color32::from_rgb(0xd0, 0xd0, 0xd8));
            p.circle_stroke(r.center(), 7.0, Stroke::new(1.0, Color32::from_rgb(0x7a, 0x7a, 0x86)));
            p.circle_stroke(r.center(), 3.6, Stroke::new(1.0, Color32::from_rgb(0x9a, 0x9a, 0xa6)));
            p.circle_filled(r.center(), 1.4, Color32::from_rgb(0x60, 0x60, 0x6a));
        }
        CatIcon::Window => {
            // program window
            p.rect_filled(page, CornerRadius::same(1), Color32::from_rgb(0xf4, 0xf7, 0xfb));
            p.rect_stroke(page, CornerRadius::same(1), Stroke::new(1.0, Color32::from_rgb(0x5a, 0x7a, 0xa8)), StrokeKind::Middle);
            let bar = Rect::from_min_size(page.min, Vec2::new(page.width(), 4.0));
            p.rect_filled(bar, CornerRadius::ZERO, Color32::from_rgb(0x3f, 0x7a, 0xc8));
            p.circle_filled(Pos2::new(bar.right() - 2.0, bar.center().y), 1.0, Color32::from_rgb(0xff, 0xff, 0xff));
        }
        CatIcon::Film => {
            // film
            p.rect_filled(page, CornerRadius::same(1), Color32::from_rgb(0x2a, 0x2a, 0x34));
            p.rect_stroke(page, CornerRadius::same(1), Stroke::new(1.0, Color32::from_rgb(0x1a, 0x1a, 0x22)), StrokeKind::Middle);
            for k in 0..3 {
                let y = page.top() + 3.0 + k as f32 * 4.0;
                p.rect_filled(
                    Rect::from_min_size(Pos2::new(page.left() + 3.0, y), Vec2::new(6.0, 2.0)),
                    CornerRadius::ZERO,
                    Color32::from_rgb(0x6f, 0xc0, 0x6a),
                );
                p.rect_filled(
                    Rect::from_min_size(Pos2::new(page.left() + 1.0, y), Vec2::new(1.4, 2.0)),
                    CornerRadius::ZERO,
                    Color32::from_rgb(0xe8, 0xe8, 0xe8),
                );
            }
        }
        CatIcon::Photo => {
            // a photo: a page with a little landscape
            p.rect_filled(page, CornerRadius::same(1), Color32::from_rgb(0xff, 0xff, 0xff));
            p.rect_stroke(page, CornerRadius::same(1), Stroke::new(1.0, border), StrokeKind::Middle);
            let sky = Rect::from_min_max(
                Pos2::new(page.left() + 2.0, page.top() + 2.0),
                Pos2::new(page.right() - 2.0, page.bottom() - 3.0),
            );
            p.rect_filled(sky, CornerRadius::ZERO, Color32::from_rgb(0x9d, 0xc8, 0xf0));
            p.circle_filled(Pos2::new(sky.right() - 3.0, sky.top() + 2.5), 1.2, Color32::from_rgb(0xf7, 0xd0, 0x5e));
            p.add(Shape::convex_polygon(
                vec![
                    Pos2::new(sky.left(), sky.bottom()),
                    Pos2::new(sky.left() + 4.0, sky.bottom() - 4.0),
                    Pos2::new(sky.left() + 8.0, sky.bottom()),
                ],
                Color32::from_rgb(0x4f, 0x9e, 0x52),
                Stroke::NONE,
            ));
        }
        CatIcon::Magnet => {
            // a magnet
            let c = r.center();
            arc(p, Pos2::new(c.x, c.y + 1.0), 5.0, std::f32::consts::PI, std::f32::consts::TAU, 3.0,
                Color32::from_rgb(0x9d, 0x8b, 0xf2), Color32::from_rgb(0x5b, 0x45, 0xb8), (r.top(), r.bottom()));
            for dx in [-5.0, 5.0] {
                p.line_segment(
                    [Pos2::new(c.x + dx, c.y + 1.0), Pos2::new(c.x + dx, c.y + 6.0)],
                    Stroke::new(3.0, Color32::from_rgb(0x6f, 0x59, 0xc8)),
                );
            }
        }
    }
}

/// The tree's +/- expander box.
pub fn expander(p: &Painter, rect: Rect, open: bool, pal: &Palette) {
    p.rect_filled(rect, CornerRadius::ZERO, Color32::from_rgb(0xff, 0xff, 0xff));
    p.rect_stroke(rect, CornerRadius::ZERO, Stroke::new(1.0, Color32::from_rgb(0x8a, 0x8a, 0x8a)), StrokeKind::Middle);
    let c = rect.center();
    p.line_segment(
        [Pos2::new(c.x - 2.0, c.y), Pos2::new(c.x + 2.0, c.y)],
        Stroke::new(1.0, pal.text),
    );
    if !open {
        p.line_segment(
            [Pos2::new(c.x, c.y - 2.0), Pos2::new(c.x, c.y + 2.0)],
            Stroke::new(1.0, pal.text),
        );
    }
}

/// A close cross (the categories panel's, the caption's).
pub fn cross(p: &Painter, c: Pos2, s: f32, w: f32, color: Color32) {
    p.line_segment([Pos2::new(c.x - s, c.y - s), Pos2::new(c.x + s, c.y + s)], Stroke::new(w, color));
    p.line_segment([Pos2::new(c.x - s, c.y + s), Pos2::new(c.x + s, c.y - s)], Stroke::new(w, color));
}
