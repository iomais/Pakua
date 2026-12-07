//! Scheduler: B's queue scheduling window (651 x 530).
//!
//! The queue list on the left, the "Main download queue" page with its
//! Schedule / Files in the queue tabs, and the schedule's controls: the two
//! radios, the start time, the daily days, the stop time, the retries, the
//! "open this file" row, the three power actions and the bottom buttons.

use crate::app::{galley, text_at};
use crate::theme::{Metrics, Palette};
use egui::{Color32, CornerRadius, Painter, Pos2, Rect, Stroke, StrokeKind, Vec2};

const W: f32 = 651.0;
const H: f32 = 530.0;
pub const CAPTION_H: f32 = 28.0;

/// What the window keeps while it is open: the chosen queue and the open tab.
#[derive(Clone)]
pub struct State {
    pub sel: usize,
    pub tab: usize,
    /// the schedule's mode: 0 one-time downloading, 1 periodic synchronization
    pub mode: usize,
    /// start and stop time, in minutes after midnight
    pub start_min: u32,
    pub stop_min: u32,
    /// the "Once at" date: how many days after today, and whether its list is open
    pub date_day: usize,
    pub date_open: bool,
    /// the file "Open the following file when done" names
    pub open_file: String,
    /// "Number of retries for each file if downloading failed"
    pub retries: String,
    /// the power action, and whether its list is open
    pub shut: usize,
    pub shut_open: bool,
    /// the page's check boxes, in the order they are drawn
    pub checks: Vec<bool>,
}

impl Default for State {
    fn default() -> Self {
        State {
            sel: 0,
            tab: 0,
            mode: 0,
            start_min: 23 * 60,
            stop_min: 7 * 60 + 30,
            date_day: 0,
            date_open: false,
            open_file: String::new(),
            retries: String::from("10"),
            shut: 0,
            shut_open: false,
            checks: vec![false; 24],
        }
    }
}
const DAYS: [&str; 7] = ["Sunday", "Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday"];

pub fn size() -> Vec2 {
    Vec2::new(W, H)
}

pub fn paint(
    ctx: &egui::Context,
    p: &Painter,
    r: Rect,
    pal: &Palette,
    met: &Metrics,
    st: &State,
    queues: &[(u64, String, u32)],
) -> (Vec<(Rect, Act)>, Rect) {
    let o = Pos2::new(r.left(), r.top() + CAPTION_H);
    let at = |x: f32, y: f32| Pos2::new(o.x + x, o.y + y);
    let mut hits = Vec::new();

    // caption
    p.rect_filled(Rect::from_min_size(r.min, Vec2::new(r.width(), CAPTION_H)), CornerRadius::ZERO, pal.caption);
    let icon = Rect::from_min_size(Pos2::new(r.left() + 7.0, r.top() + 5.0), Vec2::splat(18.0));
    crate::icons::logo(ctx, p, icon, true);
    text_at(ctx, p, Pos2::new(r.left() + 28.0, r.top() + 7.0), "Scheduler", met.font_ui, pal.caption_text, false);
    // the close cross answers the pointer the way the main window's does
    let close = Rect::from_min_size(Pos2::new(r.right() - 30.0, r.top()), Vec2::new(30.0, CAPTION_H));
    let over = ctx.input(|i| i.pointer.hover_pos()).is_some_and(|q| close.contains(q));
    if over {
        p.rect_filled(close, egui::CornerRadius::ZERO, pal.caption_close);
    }
    let ink = if over { pal.caption_close_text } else { pal.caption_text };
    crate::icons::cross(p, Pos2::new(r.right() - 16.0, r.top() + 14.0), 4.0, 1.0, ink);

    p.rect_filled(Rect::from_min_max(Pos2::new(r.left(), o.y), r.max), CornerRadius::ZERO, pal.window);

    // ---- the queues list ----
    let panel = Rect::from_min_max(at(8.0, 8.0), at(185.0, 470.0));
    p.rect_filled(panel, CornerRadius::ZERO, Color32::WHITE);
    p.rect_stroke(panel, CornerRadius::ZERO, Stroke::new(1.0, Color32::from_rgb(0xc8, 0xc8, 0xc8)), StrokeKind::Inside);
    // the little clock over the panel
    let clock = Pos2::new(panel.left() + 22.0, panel.top() + 16.0);
    crate::icons::msym::draw(
        p,
        Rect::from_center_size(clock, Vec2::splat(24.0)),
        "schedule",
        Color32::from_rgb(0xc0, 0x8f, 0x8f),
    );
    let qtitle = galley(ctx, "Queues", met.font_ui, false);
    p.galley(Pos2::new(panel.center().x - qtitle.size().x * 0.5 + 10.0, panel.top() + 8.0), qtitle, pal.text);

    let mut y = panel.top() + 30.0;
    if queues.is_empty() {
        text_at(ctx, p, Pos2::new(panel.left() + 12.0, y), "No queues yet", met.font_ui, pal.muted, false);
    }
    for (i, (_id, name, _max)) in queues.iter().enumerate() {
        let row = Rect::from_min_size(Pos2::new(panel.left() + 1.0, y), Vec2::new(panel.width() - 2.0, 20.0));
        if i == st.sel {
            p.rect_filled(row, CornerRadius::ZERO, pal.selection_inactive);
        }
        // a small queue glyph
        let g0 = Pos2::new(row.left() + 10.0, row.center().y);
        p.rect_stroke(
            Rect::from_center_size(g0, Vec2::new(12.0, 9.0)),
            CornerRadius::same(1),
            Stroke::new(1.0, Color32::from_rgb(0x7a, 0x7a, 0x7a)),
            StrokeKind::Middle,
        );
        p.line_segment([Pos2::new(g0.x - 4.0, g0.y), Pos2::new(g0.x + 4.0, g0.y)], Stroke::new(1.0, Color32::from_rgb(0x7a, 0x7a, 0x7a)));
        text_at(ctx, p, Pos2::new(row.left() + 22.0, row.center().y - 7.0), name, met.font_ui, pal.text, false);
        hits.push((row, Act::Queue(i)));
        y += 20.0;
    }
    let new_q = Rect::from_min_size(at(22.0, 497.0), Vec2::new(76.0, 23.0));
    button(ctx, p, new_q, "New queue", false, pal, met);
    hits.push((new_q, Act::NewQueue));
    let del = Rect::from_min_size(at(110.0, 497.0), Vec2::new(62.0, 23.0));
    button(ctx, p, del, "Delete", false, pal, met);
    hits.push((del, Act::Delete));

    // ---- the page's title and tabs ----
    let title = queues.get(st.sel).map(|(_, n, _)| n.as_str()).unwrap_or("Main download queue");
    let tg = galley(ctx, title, met.font_ui, false);
    p.galley(Pos2::new((at(212.0, 30.0).x + at(620.0, 30.0).x) * 0.5 - tg.size().x * 0.5, o.y + 30.0), tg, pal.text);
    let mut x = o.x + 218.0;
    for (i, name) in ["Schedule", "Files in the queue"].iter().enumerate() {
        let g = galley(ctx, name, met.font_ui, false);
        let w = g.size().x + 18.0;
        let tab = Rect::from_min_size(Pos2::new(x, o.y + 50.0), Vec2::new(w, 22.0));
        if i == st.tab {
            p.rect_filled(Rect::from_min_max(tab.min, Pos2::new(tab.right(), tab.bottom() + 2.0)), CornerRadius::ZERO, Color32::WHITE);
            p.rect_stroke(tab, CornerRadius::ZERO, Stroke::new(1.0, Color32::from_rgb(0xd0, 0xd0, 0xd0)), StrokeKind::Inside);
        } else {
            p.rect_filled(tab, CornerRadius::ZERO, pal.subtle_hot);
            p.rect_stroke(tab, CornerRadius::ZERO, Stroke::new(1.0, Color32::from_rgb(0xe0, 0xe0, 0xe0)), StrokeKind::Inside);
        }
        p.galley(Pos2::new(tab.center().x - g.size().x * 0.5, tab.center().y - g.size().y * 0.5), g, pal.text);
        hits.push((tab, Act::Tab(i)));
        x += w + 1.0;
    }

    // ---- the page body ----
    let body = Rect::from_min_max(at(212.0, 72.0), at(620.0, 470.0));
    p.rect_filled(body, CornerRadius::ZERO, Color32::WHITE);
    p.rect_stroke(body, CornerRadius::ZERO, Stroke::new(1.0, Color32::from_rgb(0xd6, 0xd6, 0xd6)), StrokeKind::Inside);

    let lx = body.left() + 8.0;
    let mut shut_combo = Rect::NOTHING;
    let mut retries_box = Rect::NOTHING;
    let mut y = body.top() + 8.0;
    // the check boxes are numbered as they are drawn, which is the same order
    // every frame, so their state stays with them
    let mut ci = 0usize;
    // the two radios: they choose the mode, so both take a click and the dot
    // follows the choice
    let periodic = st.mode == 1;
    let r1 = Rect::from_min_size(Pos2::new(lx, y + 1.0), Vec2::splat(13.0));
    radio(p, r1, !periodic, true, pal);
    text_at(ctx, p, Pos2::new(lx + 20.0, y), "One-time downloading", met.font_ui, if periodic { pal.text_disabled } else { pal.text }, false);
    hits.push((Rect::from_min_max(Pos2::new(r1.left(), y - 2.0), Pos2::new(body.left() + 200.0, y + 16.0)), Act::Mode(0)));
    let r2 = Rect::from_min_size(Pos2::new(body.left() + 210.0, y + 1.0), Vec2::splat(13.0));
    radio(p, r2, periodic, true, pal);
    text_at(ctx, p, Pos2::new(body.left() + 230.0, y), "Periodic synchronization", met.font_ui, if periodic { pal.text } else { pal.text_disabled }, false);
    hits.push((Rect::from_min_max(Pos2::new(r2.left(), y - 2.0), Pos2::new(body.right() - 4.0, y + 16.0)), Act::Mode(1)));
    y += 21.0;
    etch(p, body.left() + 4.0, body.right() - 4.0, y);
    y += 6.0;

    // start download on startup
    tick(&mut hits, p, Rect::from_min_size(Pos2::new(lx, y + 1.0), Vec2::splat(13.0)), st, &mut ci, pal, body.right());
    text_at(ctx, p, Pos2::new(lx + 20.0, y), "Start download on Pakua startup", met.font_ui, pal.text, false);
    y += 21.0;

    // start at + time
    tick(&mut hits, p, Rect::from_min_size(Pos2::new(lx, y + 1.0), Vec2::splat(13.0)), st, &mut ci, pal, body.right());
    text_at(ctx, p, Pos2::new(lx + 20.0, y), "Start download at", met.font_ui, pal.text, false);
    let time = Rect::from_min_size(Pos2::new(body.left() + 150.0, y - 2.0), Vec2::new(92.0, 21.0));
    field(p, time, pal);
    text_at(ctx, p, Pos2::new(time.left() + 6.0, y), &clock_text(st.start_min), met.font_ui, pal.text_disabled, false);
    spinner(p, time, pal);
    hits.push((spin_up(time), Act::SpinStart(1)));
    hits.push((spin_down(time), Act::SpinStart(-1)));
    y += 22.0;

    // once at + date
    radio(p, Rect::from_min_size(Pos2::new(lx + 16.0, y + 1.0), Vec2::splat(13.0)), true, false, pal);
    text_at(ctx, p, Pos2::new(lx + 36.0, y), "Once at", met.font_ui, pal.text_disabled, false);
    let date = Rect::from_min_size(Pos2::new(body.left() + 96.0, y - 2.0), Vec2::new(206.0, 21.0));
    field(p, date, pal);
    text_at(ctx, p, Pos2::new(date.left() + 6.0, y), &date_label(st.date_day), met.font_ui, pal.text, false);
    crate::icons::split_arrow(p, Rect::from_min_size(Pos2::new(date.right() - 18.0, y + 1.0), Vec2::new(12.0, 12.0)), pal.toolbar_arrow);
    hits.push((date, Act::DateCombo));
    y += 22.0;

    // daily + the days
    tick(&mut hits, p, Rect::from_min_size(Pos2::new(lx + 16.0, y + 1.0), Vec2::splat(13.0)), st, &mut ci, pal, body.right());
    text_at(ctx, p, Pos2::new(lx + 36.0, y), "Daily", met.font_ui, pal.text, false);
    let dy = y - 6.0;
    for (i, day) in DAYS.iter().enumerate() {
        let col = i / 4;
        let rowi = i % 4;
        let bx = body.left() + 96.0 + col as f32 * 130.0;
        let by = dy + rowi as f32 * 15.0;
        tick(&mut hits, p, Rect::from_min_size(Pos2::new(bx, by + 1.0), Vec2::splat(12.0)), st, &mut ci, pal, body.right());
        text_at(ctx, p, Pos2::new(bx + 18.0, by), day, met.font_ui, pal.text, false);
    }
    y += 58.0;

    // wake the computer
    tick(&mut hits, p, Rect::from_min_size(Pos2::new(lx, y + 1.0), Vec2::splat(13.0)), st, &mut ci, pal, body.right());
    text_at(ctx, p, Pos2::new(lx + 20.0, y), "Wake the computer to run this queue", met.font_ui, pal.text, false);
    y += 22.0;
    etch(p, body.left() + 4.0, body.right() - 4.0, y);
    y += 6.0;

    // stop at + time
    tick(&mut hits, p, Rect::from_min_size(Pos2::new(lx, y + 1.0), Vec2::splat(13.0)), st, &mut ci, pal, body.right());
    text_at(ctx, p, Pos2::new(lx + 20.0, y), "Stop download at", met.font_ui, pal.text, false);
    let stime = Rect::from_min_size(Pos2::new(body.left() + 150.0, y - 2.0), Vec2::new(92.0, 21.0));
    field(p, stime, pal);
    text_at(ctx, p, Pos2::new(stime.left() + 6.0, y), &clock_text(st.stop_min), met.font_ui, pal.text_disabled, false);
    spinner(p, stime, pal);
    hits.push((spin_up(stime), Act::SpinStop(1)));
    hits.push((spin_down(stime), Act::SpinStop(-1)));
    y += 22.0;

    // retries
    tick(&mut hits, p, Rect::from_min_size(Pos2::new(lx, y + 1.0), Vec2::splat(13.0)), st, &mut ci, pal, body.right());
    text_at(ctx, p, Pos2::new(lx + 20.0, y), "Number of retries for each file if downloading failed :", met.font_ui, pal.text, false);
    let retry = Rect::from_min_size(Pos2::new(body.left() + 356.0, y - 2.0), Vec2::new(30.0, 20.0));
    field(p, retry, pal);
    retries_box = retry;
    text_at(ctx, p, Pos2::new(retry.left() + 6.0, y), &st.retries, met.font_ui, pal.text, false);
    y += 22.0;
    etch(p, body.left() + 4.0, body.right() - 4.0, y);
    y += 6.0;

    // open the following file
    tick(&mut hits, p, Rect::from_min_size(Pos2::new(lx, y + 1.0), Vec2::splat(13.0)), st, &mut ci, pal, body.right());
    text_at(ctx, p, Pos2::new(lx + 20.0, y), "Open the following file when done:", met.font_ui, pal.text, false);
    y += 18.0;
    let file = Rect::from_min_size(Pos2::new(body.left() + 18.0, y), Vec2::new(body.width() - 60.0, 20.0));
    field(p, file, pal);
    if !st.open_file.is_empty() {
        text_at(ctx, p, Pos2::new(file.left() + 4.0, file.center().y - 7.0), &st.open_file, met.font_ui, pal.text, false);
    }
    hits.push((file, Act::PickFile));
    let dots = Rect::from_min_size(Pos2::new(body.right() - 32.0, y), Vec2::new(24.0, 20.0));
    button(ctx, p, dots, "…", false, pal, met);
    hits.push((dots, Act::PickFile));
    y += 26.0;
    etch(p, body.left() + 4.0, body.right() - 4.0, y);
    y += 6.0;

    // the power actions
    for (i, label) in [
        "Hang up modem when done",
        "Exit Pakua when done",
        "Turn off computer when done",
    ]
    .iter()
    .enumerate()
    {
        tick(&mut hits, p, Rect::from_min_size(Pos2::new(lx, y + 1.0), Vec2::splat(13.0)), st, &mut ci, pal, body.right());
        text_at(ctx, p, Pos2::new(lx + 20.0, y), label, met.font_ui, pal.text, false);
        if i == 2 {
            let combo = Rect::from_min_size(Pos2::new(body.left() + 300.0, y - 2.0), Vec2::new(94.0, 21.0));
            shut_combo = combo;
            field(p, combo, pal);
            text_at(ctx, p, Pos2::new(combo.left() + 6.0, y), POWERS[st.shut.min(POWERS.len() - 1)], met.font_ui, pal.text_disabled, false);
            crate::icons::split_arrow(p, Rect::from_min_size(Pos2::new(combo.right() - 18.0, y + 1.0), Vec2::new(12.0, 12.0)), pal.toolbar_arrow);
            hits.push((combo, Act::ShutCombo));
        }
        y += 20.0;
    }
    tick(&mut hits, p, Rect::from_min_size(Pos2::new(lx + 22.0, y + 1.0), Vec2::splat(13.0)), st, &mut ci, pal, body.right());
    text_at(ctx, p, Pos2::new(lx + 42.0, y), "Force processes to terminate", met.font_ui, pal.text_disabled, false);

    if st.tab == 1 {
        // B's second page lists the queue's files; this build does not draw it
        p.rect_filled(body, CornerRadius::ZERO, Color32::WHITE);
        p.rect_stroke(body, CornerRadius::ZERO, Stroke::new(1.0, Color32::from_rgb(0xd6, 0xd6, 0xd6)), StrokeKind::Inside);
        text_at(ctx, p, Pos2::new(body.left() + 8.0, body.top() + 8.0), "Files in the queue", met.font_ui_bold, pal.text, true);
        text_at(ctx, p, Pos2::new(body.left() + 8.0, body.top() + 32.0), "This page is not built in the port yet.", met.font_ui, pal.text, false);
    }

    // ---- the bottom buttons ----
    let by = r.bottom() - 33.0;
    for (label, x, wide, act) in [
        ("Start now", 214.0, 76.0, Act::StartNow),
        ("Stop", 306.0, 44.0, Act::Stop),
        ("Help", 416.0, 62.0, Act::Help),
        ("Apply", 487.0, 54.0, Act::Apply),
        ("Close", 552.0, 54.0, Act::Close),
    ] {
        let b = Rect::from_min_size(Pos2::new(o.x + x, by), Vec2::new(wide, 23.0));
        button(ctx, p, b, label, act == Act::Close, pal, met);
        hits.push((b, act));
    }

    // the power-action list
    if st.shut_open {
        let eh = 18.0;
        let h = eh * POWERS.len() as f32 + 2.0;
        let top = if shut_combo.bottom() + h <= r.bottom() - 40.0 { shut_combo.bottom() } else { (shut_combo.top() - h).max(o.y + 4.0) };
        let list = Rect::from_min_size(Pos2::new(shut_combo.left(), top), Vec2::new(shut_combo.width(), h));
        p.rect_filled(list, CornerRadius::ZERO, pal.menu);
        p.rect_stroke(list, CornerRadius::ZERO, Stroke::new(1.0, pal.menu_border), StrokeKind::Inside);
        for (i, name) in POWERS.iter().enumerate() {
            let row = Rect::from_min_size(Pos2::new(list.left() + 1.0, list.top() + 1.0 + eh * i as f32), Vec2::new(list.width() - 2.0, eh));
            if i == st.shut {
                p.rect_filled(row, CornerRadius::ZERO, pal.menu_hot);
            }
            text_at(ctx, p, Pos2::new(row.left() + 6.0, row.center().y - 7.0), name, met.font_ui, pal.text, false);
            hits.push((row, Act::ShutPick(i)));
        }
        hits.insert(0, (r, Act::ShutClose));
    }

    // the date list is drawn last so it sits over the page, and its catch-all
    // is first in the hits so any other press only closes it
    if st.date_open {
        const N: usize = 14;
        let eh = 18.0;
        let h = eh * N as f32 + 2.0;
        let top = if date.bottom() + h <= r.bottom() - 40.0 { date.bottom() } else { (date.top() - h).max(o.y + 4.0) };
        let list = Rect::from_min_size(Pos2::new(date.left(), top), Vec2::new(date.width(), h));
        p.rect_filled(list, CornerRadius::ZERO, pal.menu);
        p.rect_stroke(list, CornerRadius::ZERO, Stroke::new(1.0, pal.menu_border), StrokeKind::Inside);
        for i in 0..N {
            let row = Rect::from_min_size(Pos2::new(list.left() + 1.0, list.top() + 1.0 + eh * i as f32), Vec2::new(list.width() - 2.0, eh));
            if i == st.date_day {
                p.rect_filled(row, CornerRadius::ZERO, pal.menu_hot);
            }
            text_at(ctx, p, Pos2::new(row.left() + 6.0, row.center().y - 7.0), &date_label(i), met.font_ui, pal.text, false);
            hits.push((row, Act::DatePick(i)));
        }
        hits.insert(0, (r, Act::DateClose));
    }

    (hits, retries_box)
}

/// The power actions the combo offers, the first being what the box shows.
pub const POWERS: [&str; 4] = ["Shut down", "Restart", "Log off", "Sleep"];

/// "Monday, December 7, 2026": the date `day` days from today, as B writes it.
fn date_label(day: usize) -> String {
    use chrono::Datelike;
    let d = chrono::Local::now().date_naive() + chrono::Days::new(day as u64);
    format!("{}, {} {}, {}", d.format("%A"), d.format("%B"), d.day(), d.year())
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Act {
    Queue(usize),
    /// a check box, by the order it is drawn in
    Toggle(usize),
    /// the schedule's mode, by its radio: 0 one-time, 1 periodic
    Mode(usize),
    /// a spinner arrow: the start time or the stop time, by so many minutes
    SpinStart(i32),
    SpinStop(i32),
    /// the "Once at" date box, its list, and a press anywhere else that closes it
    DateCombo,
    DatePick(usize),
    DateClose,
    /// the "…" button and the field beside it: choose the file to open when done
    PickFile,
    /// the power-action combo, its list, and a press anywhere else that closes it
    ShutCombo,
    ShutPick(usize),
    ShutClose,
    Tab(usize),
    NewQueue,
    Delete,
    StartNow,
    Stop,
    Help,
    Apply,
    Close,
}

/// One clickable check box: its state, and the row that toggles it.
fn tick(hits: &mut Vec<(Rect, Act)>, p: &Painter, boxr: Rect, st: &State, ci: &mut usize, pal: &Palette, right: f32) {
    let on = st.checks.get(*ci).copied().unwrap_or(false);
    check(p, boxr, on, true, pal);
    let row = Rect::from_min_max(Pos2::new(boxr.left(), boxr.top() - 2.0), Pos2::new(right, boxr.bottom() + 2.0));
    hits.push((row, Act::Toggle(*ci)));
    *ci += 1;
}

fn check(p: &Painter, r: Rect, on: bool, enabled: bool, pal: &Palette) {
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
            p.line_segment([w[0], w[1]], Stroke::new(1.6, pal.selection_text));
        }
    }
}

pub(crate) fn radio(p: &Painter, r: Rect, on: bool, enabled: bool, pal: &Palette) {
    let c = r.center();
    let r0 = r.width() * 0.5;
    p.circle_filled(c, r0, pal.field);
    p.circle_stroke(c, r0, Stroke::new(1.0, if enabled { pal.check_border } else { pal.field_disabled_border }));
    if on {
        p.circle_filled(c, r0 - 3.0, if enabled { pal.accent } else { pal.text_disabled });
    }
}

fn field(p: &Painter, r: Rect, pal: &Palette) {
    p.rect_filled(r, CornerRadius::same(3), pal.field);
    p.rect_stroke(r, CornerRadius::same(3), Stroke::new(1.0, pal.field_border), StrokeKind::Inside);
    p.line_segment(
        [Pos2::new(r.left() + 1.0, r.bottom() - 1.0), Pos2::new(r.right() - 1.0, r.bottom() - 1.0)],
        Stroke::new(1.0, Color32::from_rgb(0x86, 0x86, 0x86)),
    );
}

/// A spin box's up/down arrows at the box's end.
/// The clickable halves of a spinner's arrows.
fn spin_up(r: Rect) -> Rect {
    Rect::from_min_max(Pos2::new(r.right() - 18.0, r.top() + 1.0), Pos2::new(r.right() - 1.0, r.center().y))
}
fn spin_down(r: Rect) -> Rect {
    Rect::from_min_max(Pos2::new(r.right() - 18.0, r.center().y), Pos2::new(r.right() - 1.0, r.bottom() - 1.0))
}

/// "11:00:00 PM", "7:30:00 AM": the clock B's spinner fields show.
fn clock_text(mins: u32) -> String {
    let m = mins % (24 * 60);
    let (h24, mi) = (m / 60, m % 60);
    let (h12, half) = match h24 {
        0 => (12, "AM"),
        1..=11 => (h24, "AM"),
        12 => (12, "PM"),
        _ => (h24 - 12, "PM"),
    };
    format!("{h12}:{mi:02}:00 {half}")
}

fn spinner(p: &Painter, r: Rect, pal: &Palette) {
    let x = r.right() - 9.0;
    p.rect_filled(
        Rect::from_min_size(Pos2::new(r.right() - 18.0, r.top() + 1.0), Vec2::new(17.0, r.height() - 2.0)),
        CornerRadius::ZERO,
        Color32::from_rgb(0xf3, 0xf3, 0xf3),
    );
    let _ = x;
    crate::icons::msym::draw(
        p,
        Rect::from_center_size(Pos2::new(x, r.center().y - 4.0), Vec2::new(14.0, 10.0)),
        "arrow_drop_up",
        pal.toolbar_arrow,
    );
    crate::icons::msym::draw(
        p,
        Rect::from_center_size(Pos2::new(x, r.center().y + 4.0), Vec2::new(14.0, 10.0)),
        "arrow_drop_down",
        pal.toolbar_arrow,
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

fn etch(p: &Painter, x0: f32, x1: f32, y: f32) {
    p.line_segment([Pos2::new(x0, y), Pos2::new(x1, y)], Stroke::new(1.0, Color32::from_rgb(0xa0, 0xa0, 0xa0)));
    p.line_segment([Pos2::new(x0, y + 1.0), Pos2::new(x1, y + 1.0)], Stroke::new(1.0, Color32::WHITE));
}
