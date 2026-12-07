//! "Enter new address to download": B's Add URL box, at B's client size
//! (560 x 93), with the same control rectangles.
//!
//! The values are A's: the address goes into `NewDownload::url`, the tick and
//! the two boxes into `NewDownload::headers.auth` (A's "Use authorization").

use crate::app::{galley, text_at};
use crate::theme::{Metrics, Palette};
use egui::{Color32, CornerRadius, Painter, Pos2, Rect, Stroke, StrokeKind, Vec2};

const W: f32 = 560.0;
const H: f32 = 150.0;
pub const CAPTION_H: f32 = 25.0;

/// What the box holds (A's fields, as text until OK builds a `NewDownload`).
#[derive(Clone, Debug, Default)]
pub struct AddUrl {
    pub url: String,
    pub auth: bool,
    pub login: String,
    pub password: String,
    /// The folder this one download goes to. Empty means the folder set in
    /// Options; it does not have to exist yet, the program creates it when the
    /// download starts.
    pub save_to: String,
    pub error: Option<String>,
}

pub fn size() -> Vec2 {
    Vec2::new(W, H)
}

/// The dialog's rectangles, in client coordinates (B's layout, verbatim).
struct L {
    address_label: Pos2,
    address: Rect,
    group: Rect,
    check: Rect,
    login_label: Pos2,
    login: Rect,
    password_label: Pos2,
    password: Rect,
    save_label: Pos2,
    save: Rect,
    browse: Rect,
    ok: Rect,
    cancel: Rect,
}

fn layout() -> L {
    let r = |x: f32, y: f32, w: f32, h: f32| Rect::from_min_size(Pos2::new(x, y), Vec2::new(w, h));
    L {
        address_label: Pos2::new(12.0, 25.0),
        address: r(68.0, 11.0, 396.0, 21.0),
        group: r(11.0, 45.0, 453.0, 40.0),
        check: r(20.0, 39.0, 13.0, 13.0),
        login_label: Pos2::new(84.0, 69.0),
        login: r(116.0, 55.0, 117.0, 23.0),
        password_label: Pos2::new(289.0, 69.0),
        password: r(342.0, 55.0, 113.0, 23.0),
        save_label: Pos2::new(12.0, 108.0),
        save: r(68.0, 94.0, 396.0, 21.0),
        browse: r(470.0, 94.0, 84.0, 21.0),
        ok: r(475.0, 12.0, 79.0, 19.0),
        cancel: r(475.0, 40.0, 79.0, 21.0),
    }
}

/// Paints the dialog into `r` (caption included) and returns the clickable
/// parts, in window coordinates.
pub fn paint(
    ctx: &egui::Context,
    p: &Painter,
    r: Rect,
    st: &AddUrl,
    pal: &Palette,
    met: &Metrics,
) -> Vec<(Rect, Act)> {
    let l = layout();
    let o = Pos2::new(r.left(), r.top() + CAPTION_H);
    let at = |q: Pos2| Pos2::new(o.x + q.x, o.y + q.y);
    let rc = |q: Rect| Rect::from_min_size(at(q.min), q.size());

    // caption
    p.rect_filled(Rect::from_min_size(r.min, Vec2::new(r.width(), CAPTION_H)), CornerRadius::ZERO, pal.caption);
    let icon = Rect::from_min_size(Pos2::new(r.left() + 7.0, r.top() + 5.0), Vec2::splat(18.0));
    crate::icons::logo(ctx, p, icon, true);
    text_at(ctx, p, Pos2::new(r.left() + 26.0, r.top() + 6.0), "Enter new address to download", met.font_ui, pal.caption_text, false);
    // the close cross answers the pointer the way the main window's does
    let close = Rect::from_min_size(Pos2::new(r.right() - 30.0, r.top()), Vec2::new(30.0, CAPTION_H));
    let over = ctx.input(|i| i.pointer.hover_pos()).is_some_and(|q| close.contains(q));
    if over {
        p.rect_filled(close, egui::CornerRadius::ZERO, pal.caption_close);
    }
    let ink = if over { pal.caption_close_text } else { pal.caption_text };
    crate::icons::cross(p, Pos2::new(r.right() - 16.0, r.top() + 12.0), 4.0, 1.0, ink);

    // the window's body
    p.rect_filled(Rect::from_min_max(Pos2::new(r.left(), o.y), r.max), CornerRadius::ZERO, pal.window);

    // Address
    text_at(ctx, p, at(Pos2::new(l.address_label.x, l.address_label.y - 11.0)), "Address", met.font_ui, pal.text, false);
    // the frame only: the live text widget sits on top of this box and draws
    // the value itself, so painting it here too would draw it twice
    field(ctx, p, rc(l.address), "", false, pal, met, false);
    // the arrow at the box's end: the last 20 addresses
    let arrow = Pos2::new(rc(l.address).right() - 10.0, rc(l.address).center().y);
    crate::icons::msym::draw(p, Rect::from_center_size(arrow, Vec2::new(16.0, 14.0)), "arrow_drop_down", pal.toolbar_arrow);

    // OK and Cancel
    button(ctx, p, rc(l.ok), "OK", true, pal, met);
    button(ctx, p, rc(l.cancel), "Cancel", false, pal, met);

    // Use authorization
    let group = rc(l.group);
    p.rect_stroke(group, CornerRadius::ZERO, Stroke::new(1.0, pal.group_line), StrokeKind::Inside);
    let check = rc(l.check);
    p.rect_filled(check, CornerRadius::same(2), if st.auth { pal.accent } else { pal.field });
    p.rect_stroke(
        check,
        CornerRadius::same(2),
        Stroke::new(1.0, if st.auth { pal.accent } else { pal.check_border }),
        StrokeKind::Inside,
    );
    if st.auth {
        let c = check.center();
        let pts = vec![
            Pos2::new(c.x - 3.0, c.y),
            Pos2::new(c.x - 1.0, c.y + 2.5),
            Pos2::new(c.x + 3.5, c.y - 2.5),
        ];
        for w in pts.windows(2) {
            p.line_segment([w[0], w[1]], Stroke::new(1.6, pal.selection_text));
        }
    }
    // the label sits on the frame's line, with the window's colour behind it
    let label = galley(ctx, "Use authorization", met.font_ui, false);
    let lp = Pos2::new(check.right() + 6.0, group.top() - label.size().y * 0.5);
    p.rect_filled(
        Rect::from_min_size(lp - Vec2::new(1.0, 0.0), Vec2::new(label.size().x + 2.0, label.size().y)),
        CornerRadius::ZERO,
        pal.window,
    );
    p.galley(lp, label, pal.text);

    let dim = !st.auth;
    let label_color = if dim { pal.text_disabled } else { pal.text };
    text_at(ctx, p, at(Pos2::new(l.login_label.x, l.login_label.y - 11.0)), "Login", met.font_ui, label_color, false);
    field(ctx, p, rc(l.login), &st.login, dim, pal, met, false);
    text_at(
        ctx,
        p,
        at(Pos2::new(l.password_label.x, l.password_label.y - 11.0)),
        "Password",
        met.font_ui,
        label_color,
        false,
    );
    field(ctx, p, rc(l.password), &st.password, dim, pal, met, false);

    // Save to: the folder for this one download. The box is painted here and
    // the live text widget sits on top of it, as with the address.
    text_at(ctx, p, at(Pos2::new(l.save_label.x, l.save_label.y - 11.0)), "Save to", met.font_ui, pal.text, false);
    field(ctx, p, rc(l.save), "", false, pal, met, false);
    if st.save_to.trim().is_empty() {
        text_at(
            ctx,
            p,
            at(Pos2::new(l.save.left() + 6.0, l.save.top() + 3.0)),
            "the folder set in Options",
            met.font_ui,
            pal.text_disabled,
            false,
        );
    }
    button(ctx, p, rc(l.browse), "Browse\u{2026}", false, pal, met);

    if let Some(err) = &st.error {
        text_at(ctx, p, at(Pos2::new(140.0, 38.0)), err, met.font_ui, pal.error, false);
    }

    vec![
        (rc(l.ok), Act::Ok),
        (rc(l.cancel), Act::Cancel),
        (check, Act::Auth),
        (rc(l.address), Act::Address),
        (rc(l.login), Act::Login),
        (rc(l.password), Act::Password),
        (rc(l.save), Act::SaveTo),
        (rc(l.browse), Act::Browse),
    ]
}

/// What a click in the dialog means.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Act {
    Ok,
    Cancel,
    Auth,
    Address,
    Login,
    Password,
    SaveTo,
    Browse,
}

fn field(
    ctx: &egui::Context,
    p: &Painter,
    r: Rect,
    text: &str,
    disabled: bool,
    pal: &Palette,
    met: &Metrics,
    focused: bool,
) {
    let (fill, border) = if disabled {
        (pal.field_disabled, pal.field_disabled_border)
    } else {
        (pal.field, pal.field_border)
    };
    p.rect_filled(r, CornerRadius::same(3), fill);
    p.rect_stroke(r, CornerRadius::same(3), Stroke::new(1.0, border), StrokeKind::Inside);
    // Windows 11's focused box: the accent line along its bottom
    p.line_segment(
        [Pos2::new(r.left() + 1.0, r.bottom() - 1.0), Pos2::new(r.right() - 1.0, r.bottom() - 1.0)],
        Stroke::new(
            1.0,
            if disabled {
                border
            } else if focused {
                pal.accent
            } else {
                Color32::from_rgb(0x86, 0x86, 0x86)
            },
        ),
    );
    let color = if disabled { pal.text_disabled } else { pal.text };
    let g = galley(ctx, text, met.font_ui, false);
    p.with_clip_rect(r.shrink(4.0)).galley(Pos2::new(r.left() + 6.0, r.center().y - g.size().y * 0.5), g.clone(), color);
    if focused && !disabled {
        let cx = (r.left() + 6.0 + g.size().x + 1.0).min(r.right() - 4.0);
        p.line_segment([Pos2::new(cx, r.top() + 4.0), Pos2::new(cx, r.bottom() - 4.0)], Stroke::new(1.0, pal.text));
    }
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

