//! The progress window: B's layout (tabs, the status fields, the two bars,
//! the connections table), with IDM's multi-row gradient segment bar.
//!
//! The segment bar's 13 rows are the classic values: for every column of the
//! bar, the part already here is drawn in the "done" gradient, the part not
//! here yet in the pale "missing" gradient, and each connection's start is a
//! red tick.

use crate::app::{galley, text_at};
use crate::model::{self, DownloadRecord, Store};
use crate::theme::{Metrics, Palette};
use egui::{Align2, Color32, CornerRadius, Painter, Pos2, Rect, Stroke, StrokeKind, Vec2};

const W: f32 = 546.0;
const H: f32 = 442.0;
/// With the details hidden: down to the buttons, and a little air under them.
const COLLAPSED_H: f32 = 262.0;
pub const CAPTION_H: f32 = 30.0;

/// B's classic segment bar, row by row, top to bottom: (missing, done, start).
const SEG_ROWS: [(u32, u32, u32); 13] = [
    (0xfafafc, 0xbfc6f3, 0xf67566),
    (0xf7f8fa, 0xa4aae7, 0xf46a5e),
    (0xf5f6fa, 0x898edd, 0xf25e56),
    (0xf2f4f9, 0x7176d3, 0xef514c),
    (0xecf0f6, 0x686bcf, 0xea4240),
    (0xdbe0ee, 0x1a3cb7, 0xbb0205),
    (0xdce1f0, 0x0f43b8, 0xbe0205),
    (0xdee3f1, 0x1155bf, 0xc60b09),
    (0xdfe4f1, 0x1267c7, 0xd21913),
    (0xe1e5f1, 0x117acd, 0xde281b),
    (0xe2e7f3, 0x128ed6, 0xeb3724),
    (0xe4e8f4, 0x1aafe3, 0xf1462c),
    (0xe6e9f5, 0x2dd3f1, 0xf64f30),
];

/// "53 min 17 sec", "1 h 02 min": the progress window's own short form.
fn eta_short(rec: &DownloadRecord, speed: Option<f64>) -> String {
    let (Some(total), Some(speed)) = (rec.total_size, speed) else {
        return String::new();
    };
    if speed <= 0.0 || !rec.status.is_running() {
        return String::new();
    }
    let secs = (total.saturating_sub(rec.downloaded) as f64 / speed).max(0.0).round() as u64;
    let (h, m, s) = (secs / 3600, (secs % 3600) / 60, secs % 60);
    if h > 0 {
        format!("{h} h {m:02} min")
    } else {
        format!("{m} min {s:02} sec")
    }
}

/// Where a download's bytes come from: the host of the address the file was
/// finally served from, and the two-letter country its own domain ends in, if
/// it ends in one. A generic ending (`.com`, `.net`, `.io`) names no country,
/// so nothing is claimed there.
fn server_of(rec: &DownloadRecord) -> (String, Option<&'static str>) {
    const GENERIC: [&str; 16] = [
        "com", "net", "org", "edu", "gov", "int", "mil", "info", "biz", "io", "co", "me", "tv", "ai",
        "app", "dev",
    ];
    let url = rec.final_url.as_deref().unwrap_or(&rec.url);
    let rest = url.split("://").nth(1).unwrap_or(url);
    let authority = rest.split(['/', '?', '#']).next().unwrap_or(rest);
    let authority = authority.rsplit('@').next().unwrap_or(authority);
    let host = authority.split(':').next().unwrap_or(authority);
    let host = host.trim_end_matches('.').to_ascii_lowercase();
    if host.is_empty() || host.parse::<std::net::IpAddr>().is_ok() {
        return (host, None);
    }
    let country = match host.rsplit('.').next() {
        Some(tld) if tld.len() == 2 && tld.bytes().all(|b| b.is_ascii_alphabetic()) && !GENERIC.contains(&tld) => {
            let upper: String = tld.to_ascii_uppercase();
            match upper.as_str() {
                "EG" => Some("EG"),
                "SA" => Some("SA"),
                "AE" => Some("AE"),
                "DE" => Some("DE"),
                "FR" => Some("FR"),
                "GB" | "UK" => Some("GB"),
                "US" => Some("US"),
                "NL" => Some("NL"),
                "TR" => Some("TR"),
                "IN" => Some("IN"),
                "JP" => Some("JP"),
                "CN" => Some("CN"),
                "RU" => Some("RU"),
                "BR" => Some("BR"),
                "CA" => Some("CA"),
                "AU" => Some("AU"),
                "ES" => Some("ES"),
                "IT" => Some("IT"),
                "PL" => Some("PL"),
                "SE" => Some("SE"),
                _ => None,
            }
        }
        _ => None,
    };
    (host, country)
}

fn hex(v: u32) -> Color32 {
    Color32::from_rgb((v >> 16) as u8, (v >> 8) as u8, v as u8)
}

/// The window's size, caption included. Hiding the details takes the segment
/// bar and the connections table off, and the window with them.
pub fn size(details: bool) -> Vec2 {
    Vec2::new(W, if details { H } else { COLLAPSED_H })
}

/// What the progress window's painting hands back to the click and drag code:
/// the tab rectangles, the connections table, and the scroll bar's geometry.
pub struct Hits {
    pub tabs: Vec<(Rect, usize)>,
    pub table: Rect,
    pub track: Rect,
    pub thumb_h: f32,
    pub max_scroll: f32,
    /// The buttons under the thin bar: 0 hide/show the details, 1 pause or
    /// resume, 2 cancel. They are returned so the click code can act on them.
    pub buttons: Vec<(Rect, usize)>,
}

/// Paints the whole progress window into `r` (caption first). `conn_scroll` is
/// the connections table's position, 0 at the top, 1 at the bottom.
pub fn paint(
    ctx: &egui::Context,
    p: &Painter,
    r: Rect,
    rec: &DownloadRecord,
    store: &Store,
    pal: &Palette,
    met: &Metrics,
    cur_tab: usize,
    conn_scroll: f32,
    details: bool,
) -> Hits {
    let pct = rec.progress().unwrap_or(0.0) * 100.0;
    let conns = rec.connections.max(1);
    // the live count is the engine's own: how many segments are running right
    // now. With no segments reported, the engine's active count stands alone.
    let live = if rec.segments.is_empty() {
        rec.connections
    } else {
        rec.segments.iter().filter(|s| s.3).count() as u32
    };
    let cap = Rect::from_min_size(r.min, Vec2::new(r.width(), CAPTION_H));
    let hot = crate::app::caption_hot(ctx, cap);
    let title = format!("{}% {} - {} conn", pct as u32, rec.file_name, live);
    crate::app::paint_caption(ctx, p, cap, &title, pal, met, hot);

    let top = r.top() + CAPTION_H;
    p.rect_filled(Rect::from_min_max(Pos2::new(r.left(), top), r.max), CornerRadius::ZERO, pal.window);

    // ---- the tabs ----
    let tab_y = top + 12.0;
    let mut x = r.left() + 24.0;
    let mut tabs: Vec<(Rect, usize)> = Vec::new();
    for (i, name) in ["Download status", "Speed Limiter", "Options on completion"].iter().enumerate() {
        let g = galley(ctx, name, met.font_ui, false);
        let w = g.size().x + 18.0;
        let tab = Rect::from_min_size(Pos2::new(x, tab_y), Vec2::new(w, 20.0));
        let active = i == cur_tab;
        tabs.push((tab, i));
        p.rect_filled(tab, CornerRadius::ZERO, if active { Color32::WHITE } else { pal.subtle_hot });
        p.rect_stroke(tab, CornerRadius::ZERO, Stroke::new(1.0, Color32::from_rgb(0xdc, 0xdc, 0xdc)), StrokeKind::Inside);
        p.galley(Pos2::new(tab.center().x - g.size().x * 0.5, tab.center().y - g.size().y * 0.5), g, pal.text);
        x += w + 2.0;
    }
    let tab_line = tab_y + 20.0;
    p.line_segment(
        [Pos2::new(r.left() + 24.0, tab_line), Pos2::new(r.right() - 24.0, tab_line)],
        Stroke::new(1.0, Color32::from_rgb(0xdc, 0xdc, 0xdc)),
    );

    if cur_tab != 0 {
        // The other two tabs: their own page, showing the live value that
        // belongs to it, so switching tabs is never a dead click.
        let body = Rect::from_min_max(
            Pos2::new(r.left() + 14.0, tab_line + 10.0),
            Pos2::new(r.right() - 14.0, r.bottom() - 14.0),
        );
        p.rect_filled(body, CornerRadius::ZERO, pal.window);
        let speed = store.speed(rec.id);
        let tx = body.left() + 10.0;
        let mut y = body.top() + 6.0;
        let put = |ctx: &egui::Context, p: &Painter, yy: f32, text: &str, color: Color32| {
            crate::app::text_at(ctx, p, Pos2::new(tx, yy), text, met.font_ui, color, false);
        };
        if cur_tab == 1 {
            put(ctx, p, y, "Speed Limiter", pal.text);
            y += 23.0;
            let rate = speed.map(model::fmt_speed).unwrap_or_else(|| "\u{2014}".into());
            put(ctx, p, y, &format!("Transfer rate now: {rate}"), pal.text);
            y += 19.0;
            put(ctx, p, y, "Limit for this download: none set", pal.text);
            y += 19.0;
            put(ctx, p, y, "The limit for every download is set in Options, Connection.", pal.text_disabled);
        } else {
            put(ctx, p, y, "Options on completion", pal.text);
            y += 23.0;
            put(ctx, p, y, &format!("Status: {}", rec.status.label()), pal.status_value);
            y += 19.0;
            put(ctx, p, y, &format!("Saved as: {}", rec.file_name), pal.text);
            y += 19.0;
            put(ctx, p, y, &format!("Folder: {}", rec.save_dir.display()), pal.text);
            y += 19.0;
            let line = if !rec.status.is_running() {
                "Finished. The complete-download dialog is set in Options, Downloads."
            } else {
                "Still running, so nothing on this page applies yet."
            };
            put(ctx, p, y, line, pal.text_disabled);
        }
        return Hits {
            tabs,
            table: Rect::NOTHING,
            track: Rect::NOTHING,
            thumb_h: 0.0,
            max_scroll: 0.0,
            buttons: Vec::new(),
        };
    }

    // ---- the fields ----
    let mut y = tab_line + 10.0;
    let label_x = r.left() + 24.0;
    let value_x = r.left() + 120.0;
    let mut row = |label: &str, value: &str, color: Color32| {
        text_at(ctx, p, Pos2::new(label_x, y), label, met.font_ui, pal.text, false);
        text_at(ctx, p, Pos2::new(value_x, y), value, met.font_ui, color, false);
        y += 17.0;
    };
    let url = rec.final_url.clone().unwrap_or_else(|| rec.url.clone());
    row("URL", &url, pal.link);
    row("Status", if rec.status.is_running() { "Receiving data..." } else { rec.status.label() }, pal.status_value);
    row("File size", &rec.total_size.map(model::fmt_size).unwrap_or_else(|| "unknown".into()), pal.text);
    let pct_text = format!("{} ( {:.2} % )", model::fmt_size(rec.downloaded), pct);
    row("Downloaded", &pct_text, pal.text);
    let speed = store.speed(rec.id);
    row("Transfer rate", &speed.map(model::fmt_speed).unwrap_or_else(|| "—".into()), pal.text);
    row("Time left", &eta_short(rec, speed), pal.text);
    row("Resume capability", if rec.total_size.is_some() { "Yes" } else { "No" }, pal.text);
    // the server line: the host the bytes come from, with the country that
    // host's own domain names when it names one
    text_at(ctx, p, Pos2::new(label_x, y), "Server", met.font_ui, pal.text, false);
    let (host, country) = server_of(rec);
    let badge = Rect::from_min_size(Pos2::new(value_x, y - 1.0), Vec2::new(16.0, 12.0));
    if let Some(code) = country {
        p.rect_filled(badge, CornerRadius::same(2), Color32::from_rgb(0x2f, 0x6f, 0xd0));
        let g = galley(ctx, code, met.font_small, false);
        p.galley(
            Pos2::new(badge.center().x - g.size().x * 0.5, badge.center().y - g.size().y * 0.5),
            g,
            Color32::WHITE,
        );
    } else {
        crate::icons::msym::draw(p, badge.shrink(1.0), "language", Color32::from_rgb(0x6b, 0x72, 0x80));
    }
    let shown = if host.is_empty() { "this computer".to_string() } else { host };
    text_at(ctx, p, Pos2::new(badge.right() + 6.0, y), &shown, met.font_ui, pal.text, false);

    // ---- the thin progress bar ----
    let bar = Rect::from_min_max(Pos2::new(r.left() + 24.0, top + 182.0), Pos2::new(r.right() - 24.0, top + 192.0));
    p.rect_filled(bar, CornerRadius::same(1), Color32::from_rgb(0xe6, 0xe6, 0xe6));
    p.rect_stroke(bar, CornerRadius::same(1), Stroke::new(1.0, Color32::from_rgb(0xc8, 0xc8, 0xc8)), StrokeKind::Inside);
    let fill_w = (bar.width() * rec.progress().unwrap_or(0.0)).max(2.0);
    p.rect_filled(
        Rect::from_min_size(bar.min + Vec2::new(1.0, 1.0), Vec2::new(fill_w, bar.height() - 2.0)),
        CornerRadius::same(1),
        Color32::from_rgb(0x0f, 0x7b, 0x0f),
    );

    // ---- the buttons ----
    let mut button = |x: f32, w: f32, label: &str, default: bool| -> Rect {
        let b = Rect::from_min_size(Pos2::new(x, top + 198.0), Vec2::new(w, 24.0));
        p.rect_filled(b, CornerRadius::same(3), pal.window);
        p.rect_stroke(
            b,
            CornerRadius::same(3),
            Stroke::new(1.0, if default { pal.accent } else { Color32::from_rgb(0xd0, 0xd0, 0xd0) }),
            StrokeKind::Inside,
        );
        let g = galley(ctx, label, met.font_ui, false);
        p.galley(Pos2::new(b.center().x - g.size().x * 0.5, b.center().y - g.size().y * 0.5), g, pal.text);
        b
    };
    let mut buttons: Vec<(Rect, usize)> = Vec::new();
    let hide = if details { "<< Hide details" } else { "Details >>" };
    buttons.push((button(r.left() + 24.0, 118.0, hide, false), 0));
    let pause = if rec.status.is_running() { "Pause" } else { "Resume" };
    buttons.push((button(r.right() - 226.0, 84.0, pause, false), 1));
    buttons.push((button(r.right() - 132.0, 104.0, "Cancel", false), 2));

    if !details {
        return Hits {
            tabs,
            table: Rect::NOTHING,
            track: Rect::NOTHING,
            thumb_h: 0.0,
            max_scroll: 0.0,
            buttons,
        };
    }

    // ---- the segment bar ----
    text_at(
        ctx,
        p,
        Pos2::new(r.left() + 24.0, top + 230.0),
        "Start positions and download progress by connections",
        met.font_ui,
        pal.text,
        false,
    );
    let seg = Rect::from_min_max(Pos2::new(r.left() + 20.0, top + 246.0), Pos2::new(r.right() - 20.0, top + 274.0));
    p.rect_filled(seg, CornerRadius::ZERO, Color32::WHITE);
    p.rect_stroke(seg, CornerRadius::ZERO, Stroke::new(1.0, Color32::from_rgb(0x65, 0x6b, 0x7b)), StrokeKind::Inside);
    let inner = seg.shrink(1.0);
    let seg_rows = SEG_ROWS.len();
    let rh = inner.height() / seg_rows as f32;
    let done = rec.progress().unwrap_or(0.0);
    let total_size = rec.total_size.unwrap_or(0).max(1) as f64;
    // where a byte sits across the bar, 0 at the left edge
    let at = |b: u64| inner.left() + inner.width() * (b as f64 / total_size) as f32;
    for (i, (missing, have, start)) in SEG_ROWS.iter().enumerate() {
        let y0 = inner.top() + i as f32 * rh;
        let rr = Rect::from_min_size(Pos2::new(inner.left(), y0), Vec2::new(inner.width(), rh.ceil()));
        p.rect_filled(rr, CornerRadius::ZERO, hex(*missing));
        if rec.segments.is_empty() {
            // no segment detail: the one honest thing to draw is the whole
            // download's progress
            let w = inner.width() * done;
            if w > 0.5 {
                p.rect_filled(
                    Rect::from_min_size(Pos2::new(inner.left(), y0), Vec2::new(w, rh.ceil())),
                    CornerRadius::ZERO,
                    hex(*have),
                );
            }
        } else {
            // the part of each segment that is really here
            for (s0, pos, _end, _active) in &rec.segments {
                let (x0, x1) = (at(*s0), at(*pos));
                if x1 - x0 > 0.5 {
                    p.rect_filled(
                        Rect::from_min_size(Pos2::new(x0, y0), Vec2::new(x1 - x0, rh.ceil())),
                        CornerRadius::ZERO,
                        hex(*have),
                    );
                }
            }
        }
        // each connection's start position
        if rec.segments.is_empty() {
            for c in 1..conns {
                let x = inner.left() + inner.width() * c as f32 / conns as f32;
                p.line_segment([Pos2::new(x, y0), Pos2::new(x, y0 + rh.ceil())], Stroke::new(1.0, hex(*start)));
            }
        } else {
            for (s0, _, _, _) in rec.segments.iter().skip(1) {
                let x = at(*s0);
                p.line_segment([Pos2::new(x, y0), Pos2::new(x, y0 + rh.ceil())], Stroke::new(1.0, hex(*start)));
            }
        }
    }

    // ---- the connections table ----
    let table = Rect::from_min_max(Pos2::new(r.left() + 20.0, top + 280.0), Pos2::new(r.right() - 20.0, r.bottom() - 10.0));
    p.rect_filled(table, CornerRadius::ZERO, Color32::WHITE);
    p.rect_stroke(table, CornerRadius::ZERO, Stroke::new(1.0, pal.list_frame), StrokeKind::Inside);
    let head = Rect::from_min_size(table.min + Vec2::new(1.0, 1.0), Vec2::new(table.width() - 2.0, 18.0));
    p.rect_filled(head, CornerRadius::ZERO, pal.header);
    p.line_segment(
        [Pos2::new(head.left(), head.bottom()), Pos2::new(head.right(), head.bottom())],
        Stroke::new(1.0, pal.header_line),
    );
    let cols = [("N.", 26.0), ("Downloaded", 96.0), ("Info", 0.0)];
    let mut cx = head.left();
    for (i, (title, w)) in cols.iter().enumerate() {
        let cw = if i == cols.len() - 1 { head.right() - cx } else { *w };
        text_at(ctx, p, Pos2::new(cx + 6.0, head.center().y - 7.0), title, met.font_small, pal.text, false);
        p.line_segment(
            [Pos2::new(cx + cw, head.top() + 3.0), Pos2::new(cx + cw, head.bottom() - 3.0)],
            Stroke::new(1.0, pal.header_sep),
        );
        cx += cw;
    }
    let body_top = head.bottom() + 1.0;
    let body_bottom = table.bottom() - 1.0;
    let sb = Rect::from_min_max(
        Pos2::new(table.right() - 13.0, body_top),
        Pos2::new(table.right() - 1.0, body_bottom),
    );
    let row_h = 17.0;
    let visible = (body_bottom - body_top).max(1.0);
    // One row per segment the engine really runs, with the bytes that segment
    // has. With no segment detail, one row per live connection and a dash in
    // the number columns: nothing invented, ever.
    const DASH: &str = "\u{2014}";
    let rows: Vec<[String; 3]> = if rec.segments.is_empty() {
        (0..conns).map(|c| [format!("{}", c + 1), DASH.to_string(), DASH.to_string()]).collect()
    } else {
        rec.segments
            .iter()
            .enumerate()
            .map(|(i, (s0, pos, _end, active))| {
                let here = pos.saturating_sub(*s0);
                let info = if *active { "Receiving data...".to_string() } else { rec.status.label().to_string() };
                [format!("{}", i + 1), model::fmt_size(here), info]
            })
            .collect()
    };
    let total = rows.len() as f32 * row_h;
    let max_scroll = (total - visible).max(0.0);
    let scroll_px = conn_scroll.clamp(0.0, 1.0) * max_scroll;
    let rows_clip = Rect::from_min_max(Pos2::new(table.left() + 1.0, body_top), Pos2::new(sb.left() - 1.0, body_bottom));
    let body_painter = p.with_clip_rect(rows_clip);
    for (c, values) in rows.iter().enumerate() {
        let y = body_top - scroll_px + c as f32 * row_h;
        if y + row_h < body_top || y > body_bottom {
            continue;
        }
        let mut x = table.left() + 1.0;
        for (i, v) in values.iter().enumerate() {
            let cw = if i == cols.len() - 1 { table.right() - 1.0 - x } else { cols[i].1 };
            let cell = Rect::from_min_size(Pos2::new(x, y), Vec2::new(cw, row_h));
            body_painter.with_clip_rect(cell).galley(
                Pos2::new(cell.left() + 6.0, cell.center().y - 7.0),
                galley(ctx, v, met.font_ui, false),
                pal.text,
            );
            if i < cols.len() - 1 {
                body_painter.line_segment(
                    [Pos2::new(cell.right(), cell.top()), Pos2::new(cell.right(), cell.bottom())],
                    Stroke::new(1.0, pal.list_grid),
                );
            }
            x += cw;
        }
        body_painter.line_segment(
            [Pos2::new(table.left() + 1.0, y + row_h), Pos2::new(sb.left() - 1.0, y + row_h)],
            Stroke::new(1.0, pal.list_grid),
        );
    }
    // its scroll bar: the thumb is as long as the part of the table you can see,
    // and it sits where the table is scrolled to
    p.rect_filled(sb, CornerRadius::ZERO, Color32::from_rgb(0xf0, 0xf0, 0xf0));
    p.line_segment(
        [Pos2::new(sb.left(), sb.top()), Pos2::new(sb.left(), sb.bottom())],
        Stroke::new(1.0, Color32::from_rgb(0xdc, 0xdc, 0xdc)),
    );
    let thumb_h = if max_scroll > 0.0 {
        (visible / total * sb.height()).clamp(18.0, sb.height())
    } else {
        sb.height()
    };
    let thumb_y = sb.top() + (sb.height() - thumb_h) * conn_scroll.clamp(0.0, 1.0);
    let thumb = Rect::from_min_size(Pos2::new(sb.left() + 4.0, thumb_y), Vec2::new(5.0, thumb_h));
    p.rect_filled(
        thumb,
        CornerRadius::same(2),
        if max_scroll > 0.0 {
            Color32::from_rgb(0x8a, 0x8a, 0x8a)
        } else {
            Color32::from_rgb(0xc4, 0xc4, 0xc4)
        },
    );
    let _ = Align2::LEFT_TOP;
    Hits { tabs, table, track: sb, thumb_h, max_scroll, buttons }
}
