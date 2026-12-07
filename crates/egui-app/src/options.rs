//! Options: B's configuration dialog, "Default download settings" page.
//!
//! The tab strip carries B's two rows of pages; the Downloads page's controls
//! (the header, the check boxes, the note, the etched separators, the combo,
//! the User-Agent row and the virus-checking row) are laid out as B lays them
//! out. Only this page is drawn; the other tabs are painted, not built.

use crate::app::{galley, text_at};
use crate::theme::{Metrics, Palette};
use egui::{Color32, CornerRadius, Painter, Pos2, Rect, Stroke, StrokeKind, Vec2};

const W: f32 = 523.0;
const H: f32 = 584.0;
pub const CAPTION_H: f32 = 28.0;

/// B's tab rows, in B's order.
pub const TABS: [&str; 12] = [
    "Proxy / Socks",
    "Sites Logins",
    "Accounts",
    "Sounds",
    "Regional",
    "Archives",
    "General",
    "File types",
    "Save to",
    "Downloads",
    "Connection",
    "Remote",
];

/// The one page that is built: B's "Downloads" page.
pub const DOWNLOADS: usize = 9;

/// What the dialog keeps while it is open: the page, the boxes, the combo.
#[derive(Clone)]
pub struct State {
    pub page: usize,
    pub checks: [bool; 8],
    pub ua_auto: bool,
    pub ua: String,
    pub dup: usize,
    /// the duplicate-link list is open, and the entry the keys are on
    pub dup_open: bool,
    pub dup_hot: usize,
}

impl Default for State {
    fn default() -> Self {
        State {
            page: DOWNLOADS,
            checks: [true, false, true, true, true, true, true, false],
            ua_auto: true,
            ua: DEFAULT_UA.to_string(),
            dup: 0,
            dup_open: false,
            dup_hot: 0,
        }
    }
}

/// The User-Agent A uses when the box says Automatic.
pub const DEFAULT_UA: &str =
    "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/141.0 Safari/537.36";

/// B's duplicate-link choices, in B's order.
pub const DUPS: [&str; 4] = [
    "Show a dialog and ask what to do.",
    "Automatically rename the new file",
    "Overwrite the existing file",
    "Do not download the file",
];

/// Program A settings that belong on each tab, for the pages this build does
/// not draw. Empty means A has nothing that maps there.
fn page_note(i: usize) -> &'static str {
    match i {
        0 => "no proxy setting in Program A",
        1 => "no saved site logins in Program A",
        2 => "no accounts in Program A",
        3 => "no sounds in Program A",
        4 => "no regional settings in Program A",
        5 => "no archive settings in Program A",
        6 => "clipboard monitor, browser port, progress window",
        7 => "no file type settings in Program A",
        8 => "download folder, category folders",
        9 => "show complete dialog, user agent",
        10 => "connections per download, downloads at once, speed limit, retries",
        _ => "no remote settings in Program A",
    }
}

/// One check box row on the page.
struct Check {
    label: &'static str,
    on: bool,
    enabled: bool,
    indent: f32,
}

const CHECKS: [Check; 8] = [
    Check { label: "Show start download dialog", on: true, enabled: true, indent: 0.0 },
    Check { label: "Do not start downloading, only add files to the queue", on: false, enabled: false, indent: 20.0 },
    Check { label: "Show download complete dialog", on: true, enabled: true, indent: 0.0 },
    Check { label: "Don't show pop-ups while a full-screen app or presentation is running", on: true, enabled: true, indent: 0.0 },
    Check { label: "Start downloading immediately while displaying \"Download File Info\" dialog", on: true, enabled: true, indent: 0.0 },
    Check { label: "Show queue selection panel on pressing \"Download Later\" button", on: true, enabled: true, indent: 0.0 },
    Check { label: "Show queue selection panel on closing batch download dialogs", on: true, enabled: true, indent: 0.0 },
    Check { label: "Ignore file modification time changes when resuming a download", on: false, enabled: true, indent: 0.0 },
];

pub fn size() -> Vec2 {
    Vec2::new(W, H)
}

/// Paints the dialog into `r` (caption included).
pub fn paint(
    ctx: &egui::Context,
    p: &Painter,
    r: Rect,
    pal: &Palette,
    met: &Metrics,
    st: &State,
) -> Vec<(Rect, Act)> {
    let o = Pos2::new(r.left(), r.top() + CAPTION_H);
    let at = |x: f32, y: f32| Pos2::new(o.x + x, o.y + y);
    let mut hits = Vec::new();

    // caption
    p.rect_filled(Rect::from_min_size(r.min, Vec2::new(r.width(), CAPTION_H)), CornerRadius::ZERO, pal.caption);
    let icon = Rect::from_min_size(Pos2::new(r.left() + 6.0, r.top() + 6.0), Vec2::splat(15.0));
    p.rect_filled(icon, CornerRadius::same(3), pal.accent);
    p.line_segment(
        [Pos2::new(icon.center().x, icon.top() + 4.0), Pos2::new(icon.center().x, icon.bottom() - 6.0)],
        Stroke::new(1.5, Color32::WHITE),
    );
    text_at(ctx, p, Pos2::new(r.left() + 28.0, r.top() + 7.0), "Pakua Download Configuration", met.font_ui, pal.caption_text, false);
    crate::icons::cross(p, Pos2::new(r.right() - 16.0, r.top() + 14.0), 4.0, 1.0, pal.caption_text);

    // the two tab rows
    p.rect_filled(Rect::from_min_max(Pos2::new(r.left(), o.y), r.max), CornerRadius::ZERO, pal.window);
    let mut row_y = o.y + 6.0;
    let mut x = o.x + 40.0;
    for (i, name) in TABS.iter().enumerate() {
        let active = i == st.page;
        if i == 6 {
            row_y += 24.0;
            x = o.x + 40.0;
        }
        let g = galley(ctx, name, met.font_ui, false);
        let w = g.size().x + 20.0;
        let tab = Rect::from_min_size(Pos2::new(x, row_y), Vec2::new(w, 24.0));
        if active {
            // the open page's tab joins the page's white body
            p.rect_filled(Rect::from_min_max(tab.min, Pos2::new(tab.right(), tab.bottom() + 2.0)), CornerRadius::ZERO, Color32::WHITE);
            p.rect_stroke(tab, CornerRadius::ZERO, Stroke::new(1.0, Color32::from_rgb(0xd0, 0xd0, 0xd0)), StrokeKind::Inside);
            p.galley(Pos2::new(tab.center().x - g.size().x * 0.5, tab.center().y - g.size().y * 0.5), g, pal.text);
        } else {
            p.rect_filled(tab, CornerRadius::ZERO, pal.subtle_hot);
            p.rect_stroke(tab, CornerRadius::ZERO, Stroke::new(1.0, Color32::from_rgb(0xe0, 0xe0, 0xe0)), StrokeKind::Inside);
            p.galley(Pos2::new(tab.center().x - g.size().x * 0.5, tab.center().y - g.size().y * 0.5), g, pal.text);
        }
        hits.push((tab, Act::Tab(i)));
        x += w + 1.0;
    }

    // the page: a white body with a rounded frame
    let page = Rect::from_min_max(Pos2::new(o.x + 34.0, row_y + 24.0), Pos2::new(r.right() - 34.0, r.bottom() - 38.0));
    p.rect_filled(page, CornerRadius::same(6), Color32::WHITE);
    p.rect_stroke(page, CornerRadius::same(6), Stroke::new(1.0, Color32::from_rgb(0xd6, 0xd6, 0xd6)), StrokeKind::Inside);

    if st.page != DOWNLOADS {
        // the tab switches, and says plainly what is behind it: a page this
        // build does not draw yet, and the Program A settings that belong on it
        text_at(ctx, p, Pos2::new(page.left() + 22.0, page.top() + 22.0), TABS[st.page], met.font_ui_bold, pal.text, true);
        text_at(
            ctx,
            p,
            Pos2::new(page.left() + 22.0, page.top() + 52.0),
            "This page is not built in the port yet.",
            met.font_ui,
            pal.text,
            false,
        );
        text_at(
            ctx,
            p,
            Pos2::new(page.left() + 22.0, page.top() + 74.0),
            "Program A settings for it:",
            met.font_ui,
            pal.muted,
            false,
        );
        text_at(ctx, p, Pos2::new(page.left() + 22.0, page.top() + 94.0), page_note(st.page), met.font_ui, pal.text, false);
        let ok = Rect::from_min_size(Pos2::new(r.right() - 34.0 - 50.0 - 8.0 - 50.0, r.bottom() - 32.0), Vec2::new(50.0, 22.0));
        button(ctx, p, ok, "OK", true, pal, met);
        hits.push((ok, Act::Ok));
        let help = Rect::from_min_size(Pos2::new(r.right() - 34.0 - 50.0, r.bottom() - 32.0), Vec2::new(50.0, 22.0));
        button(ctx, p, help, "Help", false, pal, met);
        hits.push((help, Act::Help));
        return hits;
    }

    // the page's header: a round glyph and the page's title
    let c = Pos2::new(page.left() + 34.0, page.top() + 34.0);
    p.circle_stroke(c, 13.0, Stroke::new(2.0, pal.accent));
    p.line_segment([Pos2::new(c.x, c.y - 6.0), Pos2::new(c.x, c.y + 5.0)], Stroke::new(2.0, pal.accent));
    p.add(egui::Shape::convex_polygon(
        vec![
            Pos2::new(c.x - 4.5, c.y + 1.0),
            Pos2::new(c.x + 4.5, c.y + 1.0),
            Pos2::new(c.x, c.y + 7.0),
        ],
        pal.accent,
        Stroke::NONE,
    ));
    text_at(ctx, p, Pos2::new(page.left() + 56.0, page.top() + 26.0), "Default download settings", met.font_ui_bold, pal.text, true);

    // Customize … [Edit…]
    let customize = "Customize \"Download progress\" dialog";
    let cg = galley(ctx, customize, met.font_ui, false);
    text_at(ctx, p, Pos2::new(page.right() - 60.0 - cg.size().x, page.top() + 46.0), customize, met.font_ui, pal.text, false);
    let edit1 = Rect::from_min_size(Pos2::new(page.right() - 56.0, page.top() + 40.0), Vec2::new(50.0, 21.0));
    button(ctx, p, edit1, "Edit…", false, pal, met);
    hits.push((edit1, Act::EditProgress));

    // the check boxes, with B's note and separators in their places
    let mut y = page.top() + 74.0;
    for (i, chk) in CHECKS.iter().enumerate() {
        let bx = page.left() + 22.0 + chk.indent;
        let boxr = Rect::from_min_size(Pos2::new(bx, y + 1.0), Vec2::splat(13.0));
        let on = st.checks.get(i).copied().unwrap_or(chk.on);
        checkbox(p, boxr, on, chk.enabled, pal);
        let color = if chk.enabled { pal.text } else { pal.text_disabled };
        text_at(ctx, p, Pos2::new(bx + 20.0, y), chk.label, met.font_ui, color, false);
        hits.push((Rect::from_min_size(Pos2::new(bx, y - 2.0), Vec2::new(page.width() - 40.0, 18.0)), Act::Check(i)));
        y += 22.0;
        if i == 3 {
            text_at(ctx, p, Pos2::new(page.left() + 42.0, y), "Note: These settings don't relate to queue processing", met.font_ui, pal.muted, false);
            y += 20.0;
            etch(p, page.left() + 22.0, page.right() - 22.0, y);
            y += 12.0;
        }
    }
    etch(p, page.left() + 22.0, page.right() - 22.0, y + 2.0);
    y += 14.0;

    // duplicate link handling
    text_at(ctx, p, Pos2::new(page.left() + 22.0, y), "If a duplicate download link is added:", met.font_ui, pal.text, false);
    y += 18.0;
    let combo = Rect::from_min_size(Pos2::new(page.left() + 22.0, y), Vec2::new(page.width() - 44.0, 21.0));
    field_like(p, combo, pal);
    text_at(ctx, p, Pos2::new(combo.left() + 6.0, combo.center().y - 7.0), DUPS[st.dup.min(DUPS.len() - 1)], met.font_ui, pal.text, false);
    crate::icons::split_arrow(p, Rect::from_min_size(Pos2::new(combo.right() - 18.0, combo.center().y - 6.0), Vec2::new(12.0, 12.0)), pal.toolbar_arrow);
    hits.push((combo, Act::DuplicateCombo));
    if st.dup_open {
        // the list opens under the box, or over it when there is no room; the
        // entry that is set is highlighted, and a click anywhere else closes
        // the list without changing it
        let eh = 20.0;
        let h = eh * DUPS.len() as f32 + 2.0;
        let top = if combo.bottom() + h <= page.bottom() { combo.bottom() } else { combo.top() - h };
        let list = Rect::from_min_size(Pos2::new(combo.left(), top), Vec2::new(combo.width(), h));
        p.rect_filled(list, CornerRadius::ZERO, pal.menu);
        p.rect_stroke(list, CornerRadius::ZERO, Stroke::new(1.0, pal.menu_border), StrokeKind::Inside);
        for (i, name) in DUPS.iter().enumerate() {
            let row = Rect::from_min_size(Pos2::new(list.left() + 1.0, list.top() + 1.0 + eh * i as f32), Vec2::new(list.width() - 2.0, eh));
            if i == st.dup {
                p.rect_filled(row, CornerRadius::ZERO, pal.menu_hot);
            }
            text_at(ctx, p, Pos2::new(row.left() + 6.0, row.center().y - 7.0), name, met.font_ui, pal.text, false);
            hits.push((row, Act::DupPick(i)));
        }
        // under everything: a press on the page closes the list
        hits.insert(0, (page, Act::DupClose));
    }
    y += 30.0;

    // User-Agent for manually added downloads
    text_at(ctx, p, Pos2::new(page.left() + 22.0, y), "User-Agent for manually added downloads:", met.font_ui, pal.text, false);
    let ua_check = Rect::from_min_size(Pos2::new(page.right() - 36.0, y + 1.0), Vec2::splat(13.0));
    checkbox(p, ua_check, st.ua_auto, true, pal);
    let auto = galley(ctx, "Automatic", met.font_ui, false);
    p.galley(Pos2::new(ua_check.left() - 6.0 - auto.size().x, y), auto, pal.text);
    hits.push((ua_check, Act::UserAgent));
    y += 18.0;
    let ua = Rect::from_min_size(Pos2::new(page.left() + 22.0, y), Vec2::new(page.width() - 44.0, 22.0));
    p.rect_filled(ua, CornerRadius::same(3), pal.field_disabled);
    p.rect_stroke(ua, CornerRadius::same(3), Stroke::new(1.0, pal.field_disabled_border), StrokeKind::Inside);
    p.with_clip_rect(ua.shrink(4.0)).galley(
        Pos2::new(ua.left() + 6.0, ua.center().y - 7.0),
        galley(ctx, &st.ua, met.font_ui, false),
        pal.text_disabled,
    );
    y += 30.0;

    // virus checking
    text_at(ctx, p, Pos2::new(page.left() + 22.0, y), "Virus checking settings", met.font_ui, pal.text, false);
    let edit2 = Rect::from_min_size(Pos2::new(page.right() - 56.0, y - 2.0), Vec2::new(50.0, 21.0));
    button(ctx, p, edit2, "Edit…", false, pal, met);
    hits.push((edit2, Act::EditVirus));

    // OK / Help
    let ok = Rect::from_min_size(Pos2::new(r.right() - 34.0 - 50.0 - 8.0 - 50.0, r.bottom() - 32.0), Vec2::new(50.0, 22.0));
    button(ctx, p, ok, "OK", true, pal, met);
    hits.push((ok, Act::Ok));
    let help = Rect::from_min_size(Pos2::new(r.right() - 34.0 - 50.0, r.bottom() - 32.0), Vec2::new(50.0, 22.0));
    button(ctx, p, help, "Help", false, pal, met);
    hits.push((help, Act::Help));

    hits
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Act {
    Tab(usize),
    Check(usize),
    EditProgress,
    EditVirus,
    DuplicateCombo,
    DupPick(usize),
    DupClose,
    UserAgent,
    Ok,
    Help,
}

fn checkbox(p: &Painter, r: Rect, on: bool, enabled: bool, pal: &Palette) {
    let (fill, edge) = if !enabled {
        (pal.field_disabled, pal.field_disabled_border)
    } else if on {
        (pal.accent, pal.accent)
    } else {
        (pal.field, pal.check_border)
    };
    p.rect_filled(r, CornerRadius::same(2), fill);
    p.rect_stroke(r, CornerRadius::same(2), Stroke::new(1.0, edge), StrokeKind::Inside);
    if on && enabled {
        let c = r.center();
        let pts = vec![Pos2::new(c.x - 3.0, c.y), Pos2::new(c.x - 1.0, c.y + 2.5), Pos2::new(c.x + 3.5, c.y - 2.5)];
        for w in pts.windows(2) {
            p.line_segment([w[0], w[1]], Stroke::new(1.7, pal.selection_text));
        }
    }
}

fn field_like(p: &Painter, r: Rect, pal: &Palette) {
    p.rect_filled(r, CornerRadius::same(3), pal.field);
    p.rect_stroke(r, CornerRadius::same(3), Stroke::new(1.0, pal.field_border), StrokeKind::Inside);
    p.line_segment(
        [Pos2::new(r.left() + 1.0, r.bottom() - 1.0), Pos2::new(r.right() - 1.0, r.bottom() - 1.0)],
        Stroke::new(1.0, Color32::from_rgb(0x86, 0x86, 0x86)),
    );
}

fn button(ctx: &egui::Context, p: &Painter, r: Rect, label: &str, default: bool, pal: &Palette, met: &Metrics) {
    p.rect_filled(r, CornerRadius::same(3), pal.button);
    p.rect_stroke(
        r,
        CornerRadius::same(3),
        Stroke::new(1.0, if default { pal.accent } else { pal.button_border }),
        StrokeKind::Inside,
    );
    let g = galley(ctx, label, met.font_ui, false);
    p.galley(Pos2::new(r.center().x - g.size().x * 0.5, r.center().y - g.size().y * 0.5), g, pal.button_text);
}

/// A group box's etched separator: a shadow line and a highlight under it.
fn etch(p: &Painter, x0: f32, x1: f32, y: f32) {
    p.line_segment([Pos2::new(x0, y), Pos2::new(x1, y)], Stroke::new(1.0, Color32::from_rgb(0xa0, 0xa0, 0xa0)));
    p.line_segment([Pos2::new(x0, y + 1.0), Pos2::new(x1, y + 1.0)], Stroke::new(1.0, Color32::WHITE));
}
