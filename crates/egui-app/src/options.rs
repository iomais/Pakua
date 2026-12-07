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

/// The one page that was built first: B's "Downloads" page.
pub const DOWNLOADS: usize = 9;
pub const GENERAL: usize = 6;
pub const SAVE_TO: usize = 8;
pub const PROXY: usize = 0;
pub const FILETYPES: usize = 7;
pub const SITES: usize = 1;
pub const CONNECTION: usize = 10;
pub const REMOTE: usize = 11;
pub const ACCOUNTS: usize = 2;
pub const SOUNDS: usize = 3;
pub const REGIONAL: usize = 4;
pub const ARCHIVES: usize = 5;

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
    /// General: its seven check boxes and the browser list
    pub gen: [bool; 7],
    pub browsers: [bool; 6],
    /// Save to: the category, the two folders and the two check boxes
    pub category: usize,
    pub dir: String,
    pub temp_dir: String,
    pub save_checks: [bool; 2],
    /// Regional: the system's own formats, or the three choices
    pub reg_system: bool,
    pub reg: [usize; 3],
    /// Archives: its four check boxes and its one combo
    pub arch: [bool; 4],
    /// Sounds: the four event rows
    pub sounds: [bool; 4],
    /// Accounts: its two check boxes
    pub acct: [bool; 2],
    /// Sites Logins: the cookies radio (0 off, 1 from browser) and the browser
    pub sites_cookie: usize,
    pub sites_browser: usize,
    /// Proxy / Socks: the top box, the four radios, the three protocol boxes,
    /// the adapter combo and the PASV box
    pub proxy_top: bool,
    pub proxy_radio: usize,
    pub proxy_proto: [bool; 3],
    pub adapter: usize,
    pub pasv: bool,
    /// Connection: the "allow more than 32" box, the limits box and its warning
    pub conn_allow: bool,
    pub conn_limits: bool,
    pub conn_warn: bool,
    pub dns: usize,
    /// Remote control: the top box and the listen-on combo
    pub remote_on: bool,
    pub remote_listen: usize,
    pub arch_combo: usize,
    /// which combo on the page has its list open, if any
    pub combo_open: Option<usize>,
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
            gen: [true, true, false, true, true, true, true],
            browsers: [true, true, true, true, false, false],
            category: 0,
            dir: String::new(),
            temp_dir: String::new(),
            save_checks: [true, false],
            reg_system: true,
            reg: [0, 0, 0],
            arch: [false, false, true, true],
            sounds: [false, false, false, false],
            acct: [true, false],
            sites_cookie: 0,
            sites_browser: 3,
            proxy_top: true,
            proxy_radio: 0,
            proxy_proto: [false, false, false],
            adapter: 0,
            pasv: true,
            conn_allow: false,
            conn_limits: false,
            conn_warn: true,
            dns: 0,
            remote_on: false,
            remote_listen: 0,
            arch_combo: 0,
            combo_open: None,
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

/// B's Regional choices, in B's order.
pub const DATE_ORDERS: [&str; 3] = ["Month, day, year", "Day, month, year", "Year, month, day"];
pub const CLOCKS: [&str; 2] = ["12-hour (9:41 PM)", "24-hour (21:41)"];
pub const WEEK_START: [&str; 7] = ["Sunday", "Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday"];
/// B's "What an archive holds goes" choices.
pub const ARCHIVE_DEST: [&str; 3] = [
    "Into a folder named after it, when it holds several things",
    "Into the folder the download was saved in",
    "Into a folder of my choosing",
];

/// The browsers B lists, in B's order.
pub const BROWSERS: [&str; 6] = ["Apple Safari", "Brave Browser", "Floorp", "Google Chrome", "Microsoft Edge", "Mozilla Firefox"];

/// B's DNS choices, in B's order.
pub const DNS: [&str; 3] = ["The system's DNS", "A DNS of my choosing", "No DNS (IP addresses only)"];

/// B's Remote control choices, in B's order.
pub const LISTEN: [&str; 3] = ["Every local network address", "This computer only (127.0.0.1)", "One address I type in"];

/// B's network adapter choices, in B's order.
pub const ADAPTERS: [&str; 3] = ["Any (the system chooses)", "The adapter Windows prefers", "The adapter the download started on"];

/// The extension list B shows on its File types page.
pub const FILE_TYPES: &str = "00* 3DM 3DS 3GP 3MF 7Z AAB AAC AC3 ACE ADFDESIGN APHOTO AI AIF AIFF APE APK APKM APKS APPIMAGE APPX APPBUNDLE ARJ ARROW ARW ASF AU AVI AVRO AZW AZW3 BAK BAM BIN BLEND BZ BZ2 C4D CAB CAF CBR CBZ CCD CHD CKPT CPIO CR2 CR3 CRAM CSO DAE DB DAE DEB DIB DIC DIF DJV DJVU DNG DOC DOCX DOT DOTX DPR DSN DTD DTS DV DVR-MS DWG DXF EAR EML EPS EPUB EXE F4V FLA FLAC FLV FNT FON FONTS G3 GED GHO GIF GZ GZIP HDF HLP HTM HTML ICO IMG IMG ISO ISZ IT JAR JAVA JNLP JP2 JPE JPEG JPG JS JSE KAR KEXE KEY KEYCHAIN KML KMZ LIT LUA M3U M3U8 M4A M4B M4P M4R M4V MDB MID MIDI MKV MM MMF MOBI MOV MP2 MP3 MP4 MPA MPC MPE MPEG MPG MPG4 MPP MSI MSSTYLES MUI MUM NFO NSV NSA NWA OGG OGV OPUS OTG PAGES PDB PDF PFI PGN PHP PICT PK PASS PM PPS PPT PPTX PS PSB PSD PSPIMAGE QT QTL R01 RAR RAW RM RMVB RPM RSS RTF SAV SDF SDI SIT SITX SKIN SLDASM SLDPRT SND SPC SWF SYM TAR TAZ TGA TGZ THEME TIF TIFF TTC TTF TXT URL UUE VB VBD VBS VCD VHD VOB VSD VSS VST WAV WAX WBMP WDP WEBM WIM WMA WMF WMV WMZ WPC WPL WPS WS WF XBAP XIP XLS XLSX XPI XSN XZ Z Z01 ZIP ZIPX ZOO";
pub const NO_AUTO_SITES: &str = "*.update.microsoft.com download.windowsupdate.com\n*.download.windowsupdate.com siteseal.thawte.com ecom.cimetz.com\n*.voice2page.com";

/// B's General page rows, in B's order: (label, on, enabled).
pub const GEN_CHECKS: [(&str, bool, bool); 7] = [
    ("Launch Pakua Download on startup", true, true),
    ("Offer to download links copied to the clipboard", true, true),
    ("Extend the availability of Manifest 2 Chrome extensions", false, false),
    ("Use advanced browser integration", true, true),
    ("Confirm before deleting downloads", true, true),
    ("Minimize to the notification area", true, true),
    ("Keep running when closing the window", true, true),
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

/// B's categories, in B's order (A's built-in set, plus the ones A adds).
pub const CATEGORIES: [&str; 6] = ["Compressed", "Documents", "Music", "Programs", "Video", "Images"];

/// The page's head: a round glyph on the left, the title right-aligned in
/// bold, and the rule under it that every B page carries.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Glyph {
    Globe,
    Folder,
    Calendar,
    Box,
    Speaker,
    Key,
    Shield,
    Doc,
    Net,
    Phone,
}

fn head(ctx: &egui::Context, p: &Painter, page: &Rect, pal: &Palette, met: &Metrics, title: &str, glyph: Glyph) -> f32 {
    let c = Pos2::new(page.left() + 34.0, page.top() + 32.0);
    match glyph {
        Glyph::Calendar => {
            let r = Rect::from_center_size(c, Vec2::new(22.0, 20.0));
            p.rect_stroke(r, CornerRadius::same(2), Stroke::new(1.6, pal.accent), StrokeKind::Inside);
            p.line_segment([Pos2::new(r.left(), r.top() + 6.0), Pos2::new(r.right(), r.top() + 6.0)], Stroke::new(1.4, pal.accent));
            p.line_segment([Pos2::new(r.left() + 5.0, r.top() - 2.0), Pos2::new(r.left() + 5.0, r.top() + 3.0)], Stroke::new(1.6, pal.accent));
            p.line_segment([Pos2::new(r.right() - 5.0, r.top() - 2.0), Pos2::new(r.right() - 5.0, r.top() + 3.0)], Stroke::new(1.6, pal.accent));
            p.line_segment([Pos2::new(r.left() + 5.0, r.top() + 12.0), Pos2::new(r.left() + 9.0, r.top() + 12.0)], Stroke::new(1.4, pal.accent));
            p.line_segment([Pos2::new(r.left() + 12.0, r.top() + 12.0), Pos2::new(r.right() - 5.0, r.top() + 12.0)], Stroke::new(1.4, pal.accent));
        }
        Glyph::Box => {
            let r = Rect::from_center_size(c, Vec2::new(20.0, 20.0));
            p.rect_stroke(r, CornerRadius::same(2), Stroke::new(1.6, pal.accent), StrokeKind::Inside);
            p.line_segment([Pos2::new(r.left(), r.top() + 7.0), Pos2::new(r.right(), r.top() + 7.0)], Stroke::new(1.4, pal.accent));
            p.line_segment([Pos2::new(r.center().x, r.top() + 7.0), Pos2::new(r.center().x, r.bottom())], Stroke::new(1.4, pal.accent));
        }
        Glyph::Key => {
            let ring = Pos2::new(c.x - 5.0, c.y - 5.0);
            p.circle_stroke(ring, 5.0, Stroke::new(1.8, pal.accent));
            p.line_segment([Pos2::new(ring.x + 4.0, ring.y + 4.0), Pos2::new(c.x + 10.0, c.y + 10.0)], Stroke::new(1.8, pal.accent));
            p.line_segment([Pos2::new(c.x + 6.0, c.y + 6.0), Pos2::new(c.x + 9.0, c.y + 3.0)], Stroke::new(1.6, pal.accent));
        }
        Glyph::Speaker => {
            let r = Rect::from_center_size(c, Vec2::new(20.0, 18.0));
            p.add(egui::Shape::convex_polygon(
                vec![Pos2::new(r.left(), r.center().y - 4.0), Pos2::new(r.left() + 6.0, r.center().y - 4.0), Pos2::new(r.left() + 12.0, r.top()), Pos2::new(r.left() + 12.0, r.bottom()), Pos2::new(r.left() + 6.0, r.center().y + 4.0), Pos2::new(r.left(), r.center().y + 4.0)],
                pal.accent,
                Stroke::NONE,
            ));
            for (k, rad) in [6.0f32, 10.0].iter().enumerate() {
                let cx = r.left() + 12.0 + k as f32 * 2.0;
                let mut prev: Option<Pos2> = None;
                for a in 0..=12 {
                    let t = -0.9 + a as f32 / 12.0 * 1.8;
                    let pt = Pos2::new(cx + rad * t.cos() * 0.6, r.center().y + rad * t.sin());
                    if let Some(q) = prev {
                        p.line_segment([q, pt], Stroke::new(1.3, pal.accent));
                    }
                    prev = Some(pt);
                }
            }
        }
        Glyph::Shield => {
            let pts = vec![
                Pos2::new(c.x, c.y - 11.0),
                Pos2::new(c.x + 10.0, c.y - 7.0),
                Pos2::new(c.x + 10.0, c.y + 2.0),
                Pos2::new(c.x, c.y + 11.0),
                Pos2::new(c.x - 10.0, c.y + 2.0),
                Pos2::new(c.x - 10.0, c.y - 7.0),
            ];
            p.add(egui::Shape::convex_polygon(pts, pal.accent, Stroke::NONE));
        }
        Glyph::Doc => {
            let r = Rect::from_center_size(Pos2::new(c.x - 2.0, c.y), Vec2::new(18.0, 22.0));
            p.rect_stroke(r, CornerRadius::same(2), Stroke::new(1.6, pal.accent), StrokeKind::Inside);
            p.line_segment([Pos2::new(r.right() - 6.0, r.top()), Pos2::new(r.right(), r.top() + 6.0)], Stroke::new(1.6, pal.accent));
            p.line_segment([Pos2::new(r.right() - 6.0, r.top()), Pos2::new(r.right() - 6.0, r.top() + 6.0)], Stroke::new(1.6, pal.accent));
            p.line_segment([Pos2::new(r.right() - 6.0, r.top() + 6.0), Pos2::new(r.right(), r.top() + 6.0)], Stroke::new(1.6, pal.accent));
            p.line_segment([Pos2::new(r.center().x, r.center().y - 3.0), Pos2::new(r.center().x, r.center().y + 6.0)], Stroke::new(1.6, pal.accent));
            p.line_segment([Pos2::new(r.center().x - 4.0, r.center().y + 2.0), Pos2::new(r.center().x + 4.0, r.center().y + 2.0)], Stroke::new(1.6, pal.accent));
        }
        Glyph::Net => {
            // three boxes joined by lines, the shape B puts on its Connection page
            let boxes = [
                Rect::from_center_size(Pos2::new(c.x, c.y - 8.0), Vec2::new(9.0, 7.0)),
                Rect::from_center_size(Pos2::new(c.x - 8.0, c.y + 7.0), Vec2::new(9.0, 7.0)),
                Rect::from_center_size(Pos2::new(c.x + 8.0, c.y + 7.0), Vec2::new(9.0, 7.0)),
            ];
            for b in boxes {
                p.rect_stroke(b, CornerRadius::same(1), Stroke::new(1.4, pal.accent), StrokeKind::Inside);
            }
            p.line_segment([Pos2::new(c.x, c.y - 4.5), Pos2::new(c.x, c.y + 3.5)], Stroke::new(1.3, pal.accent));
            p.line_segment([Pos2::new(c.x - 8.0, c.y + 3.5), Pos2::new(c.x + 8.0, c.y + 3.5)], Stroke::new(1.3, pal.accent));
            p.line_segment([Pos2::new(c.x - 8.0, c.y + 3.5), Pos2::new(c.x - 8.0, c.y + 3.5)], Stroke::new(1.3, pal.accent));
        }
        Glyph::Phone => {
            let r = Rect::from_center_size(c, Vec2::new(13.0, 21.0));
            p.rect_stroke(r, CornerRadius::same(2), Stroke::new(1.6, pal.accent), StrokeKind::Inside);
            p.line_segment([Pos2::new(r.center().x - 2.0, r.bottom() - 2.5), Pos2::new(r.center().x + 2.0, r.bottom() - 2.5)], Stroke::new(1.4, pal.accent));
        }
        Glyph::Globe | Glyph::Folder => {}
    }
    let globe = glyph == Glyph::Globe;
    if globe {
        p.circle_stroke(c, 11.0, Stroke::new(1.6, pal.accent));
        p.line_segment([Pos2::new(c.x - 11.0, c.y), Pos2::new(c.x + 11.0, c.y)], Stroke::new(1.4, pal.accent));
        let mut prev: Option<Pos2> = None;
        for k in 0..=24 {
            let t = k as f32 / 24.0 * std::f32::consts::TAU;
            let pt = Pos2::new(c.x + 5.2 * t.sin(), c.y - 11.0 * t.cos());
            if let Some(q) = prev {
                p.line_segment([q, pt], Stroke::new(1.2, pal.accent));
            }
            prev = Some(pt);
        }
    } else if glyph == Glyph::Folder {
        // a folder
        let body = Rect::from_min_size(Pos2::new(c.x - 11.0, c.y - 6.0), Vec2::new(22.0, 15.0));
        p.rect_filled(Rect::from_min_size(Pos2::new(c.x - 11.0, c.y - 9.0), Vec2::new(9.0, 4.0)), CornerRadius::same(1), pal.accent);
        p.rect_filled(body, CornerRadius::same(1), pal.accent);
        p.line_segment([Pos2::new(body.left() + 2.0, body.top() + 5.0), Pos2::new(body.right() - 2.0, body.top() + 5.0)], Stroke::new(1.2, Color32::WHITE));
    }
    let g = galley(ctx, title, met.font_ui_bold, true);
    p.galley(Pos2::new(page.right() - 22.0 - g.size().x, page.top() + 22.0), g, pal.text);
    let ry = page.top() + 46.0;
    p.line_segment([Pos2::new(page.left() + 22.0, ry), Pos2::new(page.right() - 22.0, ry)], Stroke::new(1.0, Color32::from_rgb(0xd0, 0xd0, 0xd0)));
    ry + 10.0
}

/// A greyed button: painted, but it takes no click.
fn button_off(ctx: &egui::Context, p: &Painter, r: Rect, label: &str, pal: &Palette, met: &Metrics) {
    p.rect_filled(r, CornerRadius::same(3), pal.button);
    p.rect_stroke(r, CornerRadius::same(3), Stroke::new(1.0, Color32::from_rgb(0xc8, 0xc8, 0xc8)), StrokeKind::Inside);
    let g = galley(ctx, label, met.font_ui, false);
    p.galley(Pos2::new(r.center().x - g.size().x * 0.5, r.center().y - g.size().y * 0.5), g, pal.text_disabled);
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

    if st.page == GENERAL {
        return page_general(ctx, p, &page, pal, met, st, hits);
    }
    if st.page == SAVE_TO {
        return page_save_to(ctx, p, &page, pal, met, st, hits);
    }
    if st.page == CONNECTION {
        return page_connection(ctx, p, &page, pal, met, st, hits);
    }
    if st.page == REMOTE {
        return page_remote(ctx, p, &page, pal, met, st, hits);
    }
    if st.page == PROXY {
        return page_proxy(ctx, p, &page, pal, met, st, hits);
    }
    if st.page == FILETYPES {
        return page_filetypes(ctx, p, &page, pal, met, st, hits);
    }
    if st.page == SITES {
        return page_sites(ctx, p, &page, pal, met, st, hits);
    }
    if st.page == ACCOUNTS {
        return page_accounts(ctx, p, &page, pal, met, st, hits);
    }
    if st.page == SOUNDS {
        return page_sounds(ctx, p, &page, pal, met, st, hits);
    }
    if st.page == REGIONAL {
        return page_regional(ctx, p, &page, pal, met, st, hits);
    }
    if st.page == ARCHIVES {
        return page_archives(ctx, p, &page, pal, met, st, hits);
    }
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

    // the page's head, the same one every B page wears: a glyph on the left,
    // the title right-aligned in bold, the rule under it
    let c = Pos2::new(page.left() + 34.0, page.top() + 32.0);
    p.circle_stroke(c, 12.0, Stroke::new(1.8, pal.accent));
    p.line_segment([Pos2::new(c.x, c.y - 6.0), Pos2::new(c.x, c.y + 4.0)], Stroke::new(1.8, pal.accent));
    p.add(egui::Shape::convex_polygon(
        vec![
            Pos2::new(c.x - 4.5, c.y + 0.5),
            Pos2::new(c.x + 4.5, c.y + 0.5),
            Pos2::new(c.x, c.y + 6.5),
        ],
        pal.accent,
        Stroke::NONE,
    ));
    let tg = galley(ctx, "Default download settings", met.font_ui_bold, true);
    p.galley(Pos2::new(page.right() - 22.0 - tg.size().x, page.top() + 22.0), tg, pal.text);
    p.line_segment(
        [Pos2::new(page.left() + 22.0, page.top() + 46.0), Pos2::new(page.right() - 22.0, page.top() + 46.0)],
        Stroke::new(1.0, Color32::from_rgb(0xd0, 0xd0, 0xd0)),
    );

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
    /// a check box on the General page, by its row
    GenCheck(usize),
    /// a browser in the General page's list
    BrowserCheck(usize),
    /// a check box on the Save to page
    SaveCheck(usize),
    /// the Save to page's category combo, its list, and a press that closes it
    CategoryCombo,
    CategoryPick(usize),
    CategoryClose,
    /// a button that answers with what it would do
    Info(&'static str),
    /// a radio on the Regional page, by its row
    RegRadio(usize),
    /// a check box on the Archives page, by its row
    ArchCheck(usize),
    /// a check box on the Sounds page, by its event
    SoundCheck(usize),
    /// a check box on the Accounts page, by its row
    AcctCheck(usize),
    /// a radio on the Sites Logins page: 0 off, 1 from browser
    SitesRadio(usize),
    /// Connection: the "allow more than 32" box, the limits box, its warning
    ConnAllow,
    ConnLimits,
    ConnWarn,
    /// Remote control: its top box
    RemoteOn,
    /// Proxy / Socks: the top box, a radio, a protocol box, the PASV box
    ProxyTop,
    ProxyRadio(usize),
    ProxyProto(usize),
    ProxyPasv,
    /// a combo by its id, the entry picked, and a press that closes the list
    ComboOpen(usize),
    ComboPick(usize, usize),
    ComboClose,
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

/// B's General page: "Browser/System Integration".
fn page_general(
    ctx: &egui::Context,
    p: &Painter,
    page: &Rect,
    pal: &Palette,
    met: &Metrics,
    st: &State,
    mut hits: Vec<(Rect, Act)>,
) -> Vec<(Rect, Act)> {
    let mut y = head(ctx, p, page, pal, met, "Browser/System Integration", Glyph::Globe);
    let bx = page.left() + 22.0;
    let row_w = page.width() - 44.0;
    for (i, (label, _on, enabled)) in GEN_CHECKS.iter().enumerate() {
        let boxr = Rect::from_min_size(Pos2::new(bx, y + 1.0), Vec2::splat(13.0));
        let on = st.gen.get(i).copied().unwrap_or(*_on);
        checkbox(p, boxr, on, *enabled, pal);
        text_at(ctx, p, Pos2::new(bx + 20.0, y), label, met.font_ui, if *enabled { pal.text } else { pal.text_disabled }, false);
        hits.push((Rect::from_min_size(Pos2::new(bx, y - 2.0), Vec2::new(row_w, 18.0)), Act::GenCheck(i)));
        y += 19.0;
    }

    // "Capture downloads from the following browsers:" and its list
    y += 12.0;
    let grp = Rect::from_min_max(Pos2::new(bx, y), Pos2::new(page.right() - 22.0, y + 106.0));
    p.rect_stroke(grp, CornerRadius::ZERO, Stroke::new(1.0, Color32::from_rgb(0xd0, 0xd0, 0xd0)), StrokeKind::Inside);
    let gl = galley(ctx, "Capture downloads from the following browsers:", met.font_ui, false);
    p.rect_filled(Rect::from_min_size(Pos2::new(grp.left() + 6.0, grp.top() - 7.0), Vec2::new(gl.size().x + 4.0, 13.0)), CornerRadius::ZERO, Color32::WHITE);
    text_at(ctx, p, Pos2::new(grp.left() + 8.0, grp.top() - 8.0), "Capture downloads from the following browsers:", met.font_ui, pal.text, false);
    let list = Rect::from_min_max(Pos2::new(grp.left() + 8.0, grp.top() + 8.0), Pos2::new(grp.right() - 8.0, grp.bottom() - 8.0));
    p.rect_filled(list, CornerRadius::ZERO, Color32::WHITE);
    p.rect_stroke(list, CornerRadius::ZERO, Stroke::new(1.0, Color32::from_rgb(0xc8, 0xc8, 0xc8)), StrokeKind::Inside);
    let mut ly = list.top() + 2.0;
    for (i, name) in BROWSERS.iter().enumerate() {
        let boxr = Rect::from_min_size(Pos2::new(list.left() + 4.0, ly + 1.0), Vec2::splat(12.0));
        checkbox(p, boxr, st.browsers.get(i).copied().unwrap_or(true), true, pal);
        text_at(ctx, p, Pos2::new(list.left() + 22.0, ly), name, met.font_ui, pal.text, false);
        hits.push((Rect::from_min_size(Pos2::new(list.left() + 2.0, ly - 1.0), Vec2::new(list.width() - 4.0, 15.0)), Act::BrowserCheck(i)));
        ly += 15.0;
    }

    y = grp.bottom() + 8.0;
    let test = Rect::from_min_size(Pos2::new(bx, y), Vec2::new(150.0, 21.0));
    button(ctx, p, test, "Test browser integration…", false, pal, met);
    hits.push((test, Act::Info("Test browser integration: opens a page that reports whether the add-in answers.")));
    let add = Rect::from_min_size(Pos2::new(page.right() - 22.0 - 100.0, y), Vec2::new(100.0, 21.0));
    button_off(ctx, p, add, "Add browser…", pal, met);

    y += 30.0;
    let rows: [(&str, &str, bool); 3] = [
        ("Customize keys to prevent or force downloading", "Keys…", true),
        ("Customize Pakua menu items in the browser context menu", "Edit…", false),
        ("Customize Pakua Download panels in browsers", "Edit…", true),
    ];
    for (label, btn, live) in rows.iter() {
        text_at(ctx, p, Pos2::new(bx, y), label, met.font_ui, if *live { pal.text } else { pal.text_disabled }, false);
        let b = Rect::from_min_size(Pos2::new(page.right() - 22.0 - 60.0, y - 2.0), Vec2::new(60.0, 21.0));
        if *live {
            button(ctx, p, b, btn, false, pal, met);
            hits.push((b, Act::Info("This row is not wired to a setting in Program A yet.")));
        } else {
            button_off(ctx, p, b, btn, pal, met);
        }
        y += 26.0;
    }

    bottom_buttons(ctx, p, page, pal, met, &mut hits);
    hits
}

/// B's Save to page: "Categories, file types, folders".
fn page_save_to(
    ctx: &egui::Context,
    p: &Painter,
    page: &Rect,
    pal: &Palette,
    met: &Metrics,
    st: &State,
    mut hits: Vec<(Rect, Act)>,
) -> Vec<(Rect, Act)> {
    let mut y = head(ctx, p, page, pal, met, "Categories, file types, folders", Glyph::Folder);
    let bx = page.left() + 22.0;
    let inner = page.right() - 22.0;
    let cat = CATEGORIES[st.category.min(CATEGORIES.len() - 1)];

    // the Save To… group
    let grp = Rect::from_min_max(Pos2::new(bx, y), Pos2::new(inner, y + 168.0));
    p.rect_stroke(grp, CornerRadius::ZERO, Stroke::new(1.0, Color32::from_rgb(0xd0, 0xd0, 0xd0)), StrokeKind::Inside);
    let gl = galley(ctx, "Save To…", met.font_ui, false);
    p.rect_filled(Rect::from_min_size(Pos2::new(grp.left() + 6.0, grp.top() - 7.0), Vec2::new(gl.size().x + 4.0, 13.0)), CornerRadius::ZERO, Color32::WHITE);
    text_at(ctx, p, Pos2::new(grp.left() + 8.0, grp.top() - 8.0), "Save To…", met.font_ui, pal.text, false);

    let mut gy = grp.top() + 10.0;
    let new_b = Rect::from_min_size(Pos2::new(grp.right() - 12.0 - 60.0, gy), Vec2::new(60.0, 21.0));
    let edit_b = Rect::from_min_size(Pos2::new(grp.right() - 12.0 - 60.0, gy + 24.0), Vec2::new(60.0, 21.0));
    text_at(ctx, p, Pos2::new(grp.left() + 10.0, gy + 3.0), "Category", met.font_ui, pal.text, false);
    let combo = Rect::from_min_size(Pos2::new(grp.left() + 10.0, gy + 18.0), Vec2::new(180.0, 21.0));
    field_like(p, combo, pal);
    text_at(ctx, p, Pos2::new(combo.left() + 6.0, combo.center().y - 7.0), cat, met.font_ui, pal.text, false);
    crate::icons::split_arrow(p, Rect::from_min_size(Pos2::new(combo.right() - 18.0, combo.center().y - 6.0), Vec2::new(12.0, 12.0)), pal.toolbar_arrow);
    hits.push((combo, Act::CategoryCombo));
    if st.combo_open == Some(0) {
        let eh = 18.0;
        let h = eh * CATEGORIES.len() as f32 + 2.0;
        let top = if combo.bottom() + h <= page.bottom() - 40.0 { combo.bottom() } else { combo.top() - h };
        let list = Rect::from_min_size(Pos2::new(combo.left(), top), Vec2::new(combo.width(), h));
        p.rect_filled(list, CornerRadius::ZERO, pal.menu);
        p.rect_stroke(list, CornerRadius::ZERO, Stroke::new(1.0, pal.menu_border), StrokeKind::Inside);
        for (i, name) in CATEGORIES.iter().enumerate() {
            let row = Rect::from_min_size(Pos2::new(list.left() + 1.0, list.top() + 1.0 + eh * i as f32), Vec2::new(list.width() - 2.0, eh));
            if i == st.category {
                p.rect_filled(row, CornerRadius::ZERO, pal.menu_hot);
            }
            text_at(ctx, p, Pos2::new(row.left() + 6.0, row.center().y - 7.0), name, met.font_ui, pal.text, false);
            hits.push((row, Act::CategoryPick(i)));
        }
        hits.insert(0, (*page, Act::CategoryClose));
    }
    button(ctx, p, new_b, "New", false, pal, met);
    hits.push((new_b, Act::Info("New category: Program A's categories are fixed; this needs a category store first.")));
    button(ctx, p, edit_b, "Edit…", false, pal, met);
    hits.push((edit_b, Act::Info("Edit category: not wired to a setting in Program A yet.")));

    gy += 46.0;
    text_at(ctx, p, Pos2::new(grp.left() + 10.0, gy), &format!("Automatically put in \"{cat}\" category the following file types:"), met.font_ui, pal.text, false);
    gy += 18.0;
    let types = Rect::from_min_size(Pos2::new(grp.left() + 10.0, gy), Vec2::new(grp.width() - 20.0, 21.0));
    field_like(p, types, pal);
    text_at(ctx, p, Pos2::new(types.left() + 6.0, types.center().y - 7.0), "The file types that are not listed in any other category", met.font_ui, pal.text_disabled, false);
    gy += 30.0;
    text_at(ctx, p, Pos2::new(grp.left() + 10.0, gy), &format!("Default download directory for \"{cat}\" category"), met.font_ui, pal.text, false);
    gy += 18.0;
    let browse = Rect::from_min_size(Pos2::new(grp.right() - 12.0 - 70.0, gy), Vec2::new(70.0, 21.0));
    let dir = Rect::from_min_size(Pos2::new(grp.left() + 10.0, gy), Vec2::new(grp.width() - 20.0 - 78.0, 21.0));
    field_like(p, dir, pal);
    let dir_text = if st.dir.is_empty() { default_dir_text() } else { st.dir.clone() };
    text_at(ctx, p, Pos2::new(dir.left() + 6.0, dir.center().y - 7.0), &dir_text, met.font_ui, pal.text, false);
    hits.push((dir, Act::Info("The download folder is Program A's own; Browse needs A's folder picker.")));
    button(ctx, p, browse, "Browse", false, pal, met);
    hits.push((browse, Act::Info("Browse for the download folder: not wired to Program A yet.")));
    gy += 26.0;
    let c1 = Rect::from_min_size(Pos2::new(grp.left() + 10.0, gy + 1.0), Vec2::splat(13.0));
    checkbox(p, c1, st.save_checks[0], true, pal);
    text_at(ctx, p, Pos2::new(c1.right() + 8.0, gy), &format!("Change folder for \"{cat}\" category on last selected"), met.font_ui, pal.text, false);
    hits.push((Rect::from_min_size(Pos2::new(c1.left(), gy - 2.0), Vec2::new(grp.width() - 20.0, 18.0)), Act::SaveCheck(0)));

    y = grp.bottom() + 10.0;
    let c2 = Rect::from_min_size(Pos2::new(bx, y + 1.0), Vec2::splat(13.0));
    checkbox(p, c2, st.save_checks[1], true, pal);
    text_at(ctx, p, Pos2::new(c2.right() + 8.0, y), "Set file creation date as provided by the server", met.font_ui, pal.text, false);
    hits.push((Rect::from_min_size(Pos2::new(bx, y - 2.0), Vec2::new(page.width() - 44.0, 18.0)), Act::SaveCheck(1)));

    y += 26.0;
    text_at(ctx, p, Pos2::new(bx, y), "Temporary directory", met.font_ui, pal.text, false);
    y += 18.0;
    let tb = Rect::from_min_size(Pos2::new(inner - 70.0, y), Vec2::new(70.0, 21.0));
    let temp = Rect::from_min_size(Pos2::new(bx, y), Vec2::new(page.width() - 44.0 - 78.0, 21.0));
    field_like(p, temp, pal);
    let temp_text = if st.temp_dir.is_empty() { "Not used: file parts are written next to the file".to_string() } else { st.temp_dir.clone() };
    text_at(ctx, p, Pos2::new(temp.left() + 6.0, temp.center().y - 7.0), &temp_text, met.font_ui, pal.text_disabled, false);
    button_off(ctx, p, tb, "Browse", pal, met);
    y += 28.0;
    let note = "Pakua Download writes every connection straight into the final file (a sparse part file next to it), so no temporary directory and no assembling step are needed.";
    for (k, line) in wrap(ctx, note, met, page.width() - 44.0).iter().enumerate() {
        text_at(ctx, p, Pos2::new(bx, y + k as f32 * 15.0), line, met.font_ui, pal.muted, false);
    }

    bottom_buttons(ctx, p, page, pal, met, &mut hits);
    hits
}

/// OK and Help, at the bottom right of the page, as every B page has them.
fn bottom_buttons(ctx: &egui::Context, p: &Painter, page: &Rect, pal: &Palette, met: &Metrics, hits: &mut Vec<(Rect, Act)>) {
    let y = page.bottom() - 32.0;
    let help = Rect::from_min_size(Pos2::new(page.right() - 22.0 - 50.0, y), Vec2::new(50.0, 22.0));
    let ok = Rect::from_min_size(Pos2::new(help.left() - 8.0 - 50.0, y), Vec2::new(50.0, 22.0));
    button(ctx, p, ok, "OK", true, pal, met);
    hits.push((ok, Act::Ok));
    button(ctx, p, help, "Help", false, pal, met);
    hits.push((help, Act::Help));
}

/// The folder A uses when it has no other answer: the user's Downloads folder.
fn default_dir_text() -> String {
    if let Some(home) = std::env::var_os("USERPROFILE").or_else(|| std::env::var_os("HOME")) {
        return format!("{}{}Downloads\\", std::path::PathBuf::from(home).display(), std::path::MAIN_SEPARATOR);
    }
    String::from("Downloads")
}

/// Splits a sentence into the lines that fit `max_w`.
fn wrap(ctx: &egui::Context, text: &str, met: &Metrics, max_w: f32) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let mut line = String::new();
    for word in text.split(' ') {
        let trial = if line.is_empty() { word.to_string() } else { format!("{line} {word}") };
        if galley(ctx, &trial, met.font_ui, false).size().x <= max_w || line.is_empty() {
            line = trial;
        } else {
            out.push(line.clone());
            line = word.to_string();
        }
    }
    if !line.is_empty() {
        out.push(line);
    }
    out
}

/// A combo box that opens a list: the field, and the list when `open` is this
/// combo's id. The pick and the close come back as actions.
#[allow(clippy::too_many_arguments)]
fn dropdown(
    ctx: &egui::Context,
    p: &Painter,
    pal: &Palette,
    met: &Metrics,
    hits: &mut Vec<(Rect, Act)>,
    page: &Rect,
    rect: Rect,
    items: &[&str],
    sel: usize,
    id: usize,
    open: Option<usize>,
    enabled: bool,
) {
    field_like(p, rect, pal);
    let label = items.get(sel).copied().unwrap_or("");
    text_at(ctx, p, Pos2::new(rect.left() + 6.0, rect.center().y - 7.0), label, met.font_ui, if enabled { pal.text } else { pal.text_disabled }, false);
    crate::icons::split_arrow(p, Rect::from_min_size(Pos2::new(rect.right() - 18.0, rect.center().y - 6.0), Vec2::new(12.0, 12.0)), pal.toolbar_arrow);
    hits.push((rect, Act::ComboOpen(id)));
    if open == Some(id) {
        let eh = 18.0;
        let h = eh * items.len() as f32 + 2.0;
        let top = if rect.bottom() + h <= page.bottom() - 8.0 { rect.bottom() } else { (rect.top() - h).max(page.top() + 4.0) };
        let list = Rect::from_min_size(Pos2::new(rect.left(), top), Vec2::new(rect.width(), h));
        p.rect_filled(list, CornerRadius::ZERO, pal.menu);
        p.rect_stroke(list, CornerRadius::ZERO, Stroke::new(1.0, pal.menu_border), StrokeKind::Inside);
        for (i, name) in items.iter().enumerate() {
            let row = Rect::from_min_size(Pos2::new(list.left() + 1.0, list.top() + 1.0 + eh * i as f32), Vec2::new(list.width() - 2.0, eh));
            if i == sel {
                p.rect_filled(row, CornerRadius::ZERO, pal.menu_hot);
            }
            text_at(ctx, p, Pos2::new(row.left() + 6.0, row.center().y - 7.0), name, met.font_ui, pal.text, false);
            hits.push((row, Act::ComboPick(id, i)));
        }
        hits.insert(0, (*page, Act::ComboClose));
    }
}

/// The example line Regional writes from the three choices.
fn regional_example(order: usize, clock: usize) -> String {
    let date = match order {
        1 => "07/12/2026",
        2 => "2026-12-07",
        _ => "12/07/2026",
    };
    let time = if clock == 1 { "20:13:38" } else { "8:13:38 PM" };
    format!("{date} {time}")
}

/// B's Regional page: "Dates and times".
fn page_regional(
    ctx: &egui::Context,
    p: &Painter,
    page: &Rect,
    pal: &Palette,
    met: &Metrics,
    st: &State,
    mut hits: Vec<(Rect, Act)>,
) -> Vec<(Rect, Act)> {
    let y = head(ctx, p, page, pal, met, "Dates and times", Glyph::Calendar);
    let bx = page.left() + 22.0;
    let inner = page.right() - 22.0;
    let grp = Rect::from_min_max(Pos2::new(bx, y), Pos2::new(inner, y + 196.0));
    p.rect_stroke(grp, CornerRadius::ZERO, Stroke::new(1.0, Color32::from_rgb(0xd0, 0xd0, 0xd0)), StrokeKind::Inside);
    let gl = galley(ctx, "Write dates and times", met.font_ui, false);
    p.rect_filled(Rect::from_min_size(Pos2::new(grp.left() + 6.0, grp.top() - 7.0), Vec2::new(gl.size().x + 4.0, 13.0)), CornerRadius::ZERO, Color32::WHITE);
    text_at(ctx, p, Pos2::new(grp.left() + 8.0, grp.top() - 8.0), "Write dates and times", met.font_ui, pal.text, false);

    let mut ry = grp.top() + 10.0;
    for (i, label) in ["As the system's region writes them", "My own way:"].iter().enumerate() {
        let on = (i == 0) == st.reg_system;
        crate::sched::radio(p, Rect::from_min_size(Pos2::new(grp.left() + 10.0, ry + 1.0), Vec2::splat(13.0)), on, true, pal);
        text_at(ctx, p, Pos2::new(grp.left() + 30.0, ry), label, met.font_ui, pal.text, false);
        hits.push((Rect::from_min_size(Pos2::new(grp.left() + 8.0, ry - 2.0), Vec2::new(grp.width() - 16.0, 18.0)), Act::RegRadio(i)));
        ry += 22.0;
    }

    ry += 6.0;
    let rows: [(&str, usize, usize); 3] = [("Date order:", 1, DATE_ORDERS.len()), ("Clock:", 2, CLOCKS.len()), ("First day of the week:", 3, WEEK_START.len())];
    for (label, id, _n) in rows.iter() {
        let lg = galley(ctx, label, met.font_ui, false);
        text_at(ctx, p, Pos2::new(grp.right() - 20.0 - 190.0 - lg.size().x, ry + 3.0), label, met.font_ui, pal.text, false);
        let rect = Rect::from_min_size(Pos2::new(grp.right() - 20.0 - 190.0, ry), Vec2::new(190.0, 21.0));
        let items: &[&str] = match id {
            1 => &DATE_ORDERS,
            2 => &CLOCKS,
            _ => &WEEK_START,
        };
        let sel = st.reg[id - 1];
        dropdown(ctx, p, pal, met, &mut hits, page, rect, items, sel, *id, st.combo_open, true);
        ry += 24.0;
    }

    ry += 10.0;
    let ex = regional_example(st.reg[0], st.reg[1]);
    let label = "Example:";
    let lg = galley(ctx, label, met.font_ui_bold, true);
    text_at(ctx, p, Pos2::new(grp.left() + 30.0, ry), label, met.font_ui_bold, pal.text, true);
    text_at(ctx, p, Pos2::new(grp.left() + 30.0 + lg.size().x + 10.0, ry), &ex, met.font_ui, pal.text, false);
    ry += 22.0;
    text_at(ctx, p, Pos2::new(grp.left() + 10.0, ry), "Used by the list of downloads and the Scheduler.", met.font_ui, pal.muted, false);

    bottom_buttons(ctx, p, page, pal, met, &mut hits);
    hits
}

/// B's Archives page: "Archives and Link grabber".
fn page_archives(
    ctx: &egui::Context,
    p: &Painter,
    page: &Rect,
    pal: &Palette,
    met: &Metrics,
    st: &State,
    mut hits: Vec<(Rect, Act)>,
) -> Vec<(Rect, Act)> {
    let y = head(ctx, p, page, pal, met, "Archives and Link grabber", Glyph::Box);
    let bx = page.left() + 22.0;
    let inner = page.right() - 22.0;

    let grp = Rect::from_min_max(Pos2::new(bx, y), Pos2::new(inner, y + 168.0));
    p.rect_stroke(grp, CornerRadius::ZERO, Stroke::new(1.0, Color32::from_rgb(0xd0, 0xd0, 0xd0)), StrokeKind::Inside);
    let gl = galley(ctx, "Archives", met.font_ui, false);
    p.rect_filled(Rect::from_min_size(Pos2::new(grp.left() + 6.0, grp.top() - 7.0), Vec2::new(gl.size().x + 4.0, 13.0)), CornerRadius::ZERO, Color32::WHITE);
    text_at(ctx, p, Pos2::new(grp.left() + 8.0, grp.top() - 8.0), "Archives", met.font_ui, pal.text, false);

    let labels = [
        "Extract archives when their download completes",
        "Then move the archives to the Recycle Bin",
    ];
    let mut ry = grp.top() + 10.0;
    for (i, label) in labels.iter().enumerate() {
        let boxr = Rect::from_min_size(Pos2::new(grp.left() + 10.0, ry + 1.0), Vec2::splat(13.0));
        checkbox(p, boxr, st.arch[i], true, pal);
        text_at(ctx, p, Pos2::new(boxr.right() + 8.0, ry), label, met.font_ui, pal.text, false);
        hits.push((Rect::from_min_size(Pos2::new(grp.left() + 8.0, ry - 2.0), Vec2::new(grp.width() - 16.0, 18.0)), Act::ArchCheck(i)));
        ry += 24.0;
    }
    ry += 4.0;
    text_at(ctx, p, Pos2::new(grp.left() + 10.0, ry), "What an archive holds goes:", met.font_ui, pal.text, false);
    ry += 18.0;
    let combo = Rect::from_min_size(Pos2::new(grp.left() + 10.0, ry), Vec2::new(grp.width() - 20.0, 21.0));
    dropdown(ctx, p, pal, met, &mut hits, page, combo, &ARCHIVE_DEST, st.arch_combo, 4, st.combo_open, true);
    ry += 30.0;
    for line in [
        "ZIP, 7Z, RAR, TAR, GZ and XZ; a split archive (.part1.rar, .7z.001) once",
        "every volume is in. A file there already is kept: the new one is numbered.",
    ] {
        text_at(ctx, p, Pos2::new(grp.left() + 10.0, ry), line, met.font_ui, pal.muted, false);
        ry += 16.0;
    }

    let g2 = Rect::from_min_max(Pos2::new(bx, grp.bottom() + 12.0), Pos2::new(inner, grp.bottom() + 12.0 + 96.0));
    p.rect_stroke(g2, CornerRadius::ZERO, Stroke::new(1.0, Color32::from_rgb(0xd0, 0xd0, 0xd0)), StrokeKind::Inside);
    let gl2 = galley(ctx, "Link grabber", met.font_ui, false);
    p.rect_filled(Rect::from_min_size(Pos2::new(g2.left() + 6.0, g2.top() - 7.0), Vec2::new(gl2.size().x + 4.0, 13.0)), CornerRadius::ZERO, Color32::WHITE);
    text_at(ctx, p, Pos2::new(g2.left() + 8.0, g2.top() - 8.0), "Link grabber", met.font_ui, pal.text, false);
    let mut ly = g2.top() + 10.0;
    for (i, label) in ["Look links up when they arrive (name, size, online)", "Hide web pages"].iter().enumerate() {
        let boxr = Rect::from_min_size(Pos2::new(g2.left() + 10.0, ly + 1.0), Vec2::splat(13.0));
        checkbox(p, boxr, st.arch[2 + i], true, pal);
        text_at(ctx, p, Pos2::new(boxr.right() + 8.0, ly), label, met.font_ui, pal.text, false);
        hits.push((Rect::from_min_size(Pos2::new(g2.left() + 8.0, ly - 2.0), Vec2::new(g2.width() - 16.0, 18.0)), Act::ArchCheck(2 + i)));
        ly += 22.0;
    }
    ly += 4.0;
    text_at(ctx, p, Pos2::new(g2.left() + 10.0, ly), "Tasks - Link grabber, or the browser's \"Download all links\": a split", met.font_ui, pal.muted, false);
    text_at(ctx, p, Pos2::new(g2.left() + 10.0, ly + 15.0), "archive's volumes are one package, the other links of a page another.", met.font_ui, pal.muted, false);

    bottom_buttons(ctx, p, page, pal, met, &mut hits);
    hits
}

/// B's Sounds page: "Sound settings".
fn page_sounds(
    ctx: &egui::Context,
    p: &Painter,
    page: &Rect,
    pal: &Palette,
    met: &Metrics,
    st: &State,
    mut hits: Vec<(Rect, Act)>,
) -> Vec<(Rect, Act)> {
    let y = head(ctx, p, page, pal, met, "Sound settings", Glyph::Speaker);
    let bx = page.left() + 22.0;
    let inner = page.right() - 22.0;
    let grp = Rect::from_min_max(Pos2::new(bx, y), Pos2::new(inner, y + 350.0));
    p.rect_stroke(grp, CornerRadius::ZERO, Stroke::new(1.0, Color32::from_rgb(0xd0, 0xd0, 0xd0)), StrokeKind::Inside);
    let title = "Select sounds for Pakua Download events";
    let gl = galley(ctx, title, met.font_ui, false);
    p.rect_filled(Rect::from_min_size(Pos2::new(grp.left() + 6.0, grp.top() - 7.0), Vec2::new(gl.size().x + 4.0, 13.0)), CornerRadius::ZERO, Color32::WHITE);
    text_at(ctx, p, Pos2::new(grp.left() + 8.0, grp.top() - 8.0), title, met.font_ui, pal.text, false);

    // the table: a header row and four event rows
    let table = Rect::from_min_max(Pos2::new(grp.left() + 8.0, grp.top() + 10.0), Pos2::new(grp.right() - 8.0, grp.top() + 300.0));
    p.rect_filled(table, CornerRadius::ZERO, Color32::WHITE);
    p.rect_stroke(table, CornerRadius::ZERO, Stroke::new(1.0, Color32::from_rgb(0xa0, 0xa0, 0xa0)), StrokeKind::Inside);
    let split = table.left() + 200.0;
    let head_h = 18.0;
    p.line_segment([Pos2::new(table.left(), table.top() + head_h), Pos2::new(table.right(), table.top() + head_h)], Stroke::new(1.0, Color32::from_rgb(0xc0, 0xc0, 0xc0)));
    p.line_segment([Pos2::new(split, table.top()), Pos2::new(split, table.bottom())], Stroke::new(1.0, Color32::from_rgb(0xc0, 0xc0, 0xc0)));
    text_at(ctx, p, Pos2::new(table.left() + 6.0, table.top() + 3.0), "Event", met.font_ui, pal.text, false);
    text_at(ctx, p, Pos2::new(split + 6.0, table.top() + 3.0), "Sound file", met.font_ui, pal.text, false);

    let events = ["Download complete", "Download failed", "Queue processing started", "Queue processing stopped/finished"];
    let mut ry = table.top() + head_h + 4.0;
    for (i, label) in events.iter().enumerate() {
        let boxr = Rect::from_min_size(Pos2::new(table.left() + 4.0, ry + 1.0), Vec2::splat(12.0));
        checkbox(p, boxr, st.sounds[i], true, pal);
        text_at(ctx, p, Pos2::new(boxr.right() + 8.0, ry), label, met.font_ui, pal.text, false);
        hits.push((Rect::from_min_size(Pos2::new(table.left() + 1.0, ry - 2.0), Vec2::new(table.width() - 2.0, 17.0)), Act::SoundCheck(i)));
        p.line_segment([Pos2::new(table.left(), ry + 17.0), Pos2::new(table.right(), ry + 17.0)], Stroke::new(1.0, Color32::from_rgb(0xe4, 0xe4, 0xe4)));
        ry += 18.0;
    }

    let browse = Rect::from_min_size(Pos2::new(grp.left() + 90.0, table.bottom() + 14.0), Vec2::new(84.0, 21.0));
    let play = Rect::from_min_size(Pos2::new(split + 14.0, table.bottom() + 14.0), Vec2::new(84.0, 21.0));
    button_off(ctx, p, browse, "Browse…", pal, met);
    button_off(ctx, p, play, "Play", pal, met);

    bottom_buttons(ctx, p, page, pal, met, &mut hits);
    hits
}

/// B's Accounts page: "Debrid service accounts".
fn page_accounts(
    ctx: &egui::Context,
    p: &Painter,
    page: &Rect,
    pal: &Palette,
    met: &Metrics,
    st: &State,
    mut hits: Vec<(Rect, Act)>,
) -> Vec<(Rect, Act)> {
    let y = head(ctx, p, page, pal, met, "Debrid service accounts", Glyph::Key);
    let bx = page.left() + 22.0;
    let inner = page.right() - 22.0;

    // the table: Service / Account / State, with no rows
    let table = Rect::from_min_max(Pos2::new(bx, y), Pos2::new(inner, y + 130.0));
    p.rect_filled(table, CornerRadius::ZERO, Color32::WHITE);
    p.rect_stroke(table, CornerRadius::ZERO, Stroke::new(1.0, Color32::from_rgb(0xa0, 0xa0, 0xa0)), StrokeKind::Inside);
    let head_h = 18.0;
    p.line_segment([Pos2::new(table.left(), table.top() + head_h), Pos2::new(table.right(), table.top() + head_h)], Stroke::new(1.0, Color32::from_rgb(0xc0, 0xc0, 0xc0)));
    for (fx, label) in [(0.0, "Service"), (0.32, "Account"), (0.6, "State")] {
        let x = table.left() + table.width() * fx;
        if fx > 0.0 {
            p.line_segment([Pos2::new(x, table.top()), Pos2::new(x, table.bottom())], Stroke::new(1.0, Color32::from_rgb(0xc0, 0xc0, 0xc0)));
        }
        text_at(ctx, p, Pos2::new(x + 6.0, table.top() + 3.0), label, met.font_ui, pal.text, false);
    }

    // the four buttons under it
    let mut bx2 = bx;
    let add = Rect::from_min_size(Pos2::new(bx2, table.bottom() + 6.0), Vec2::new(62.0, 21.0));
    button(ctx, p, add, "Add…", false, pal, met);
    hits.push((add, Act::Info("Debrid accounts: Program A has no account store, so there is nothing to add yet.")));
    bx2 += 62.0 + 8.0;
    for label in ["Remove", "Up", "Down"] {
        let b = Rect::from_min_size(Pos2::new(bx2, table.bottom() + 6.0), Vec2::new(72.0, 21.0));
        button_off(ctx, p, b, label, pal, met);
        bx2 += 72.0 + 8.0;
    }

    // the orange note
    let mut ny = table.bottom() + 34.0;
    for line in ["Experimental: built from the services' public API documentation, not yet", "confirmed with real accounts."] {
        text_at(ctx, p, Pos2::new(bx, ny), line, met.font_ui, Color32::from_rgb(0xc0, 0x6a, 0x1e), false);
        ny += 15.0;
    }

    ny += 6.0;
    for (i, label) in [
        "Download supported file-host links through these accounts",
        "Send torrents and magnet links to the first account instead of to peers",
    ]
    .iter()
    .enumerate()
    {
        let boxr = Rect::from_min_size(Pos2::new(bx, ny + 1.0), Vec2::splat(13.0));
        checkbox(p, boxr, st.acct[i], true, pal);
        text_at(ctx, p, Pos2::new(boxr.right() + 8.0, ny), label, met.font_ui, pal.text, false);
        hits.push((Rect::from_min_size(Pos2::new(bx, ny - 2.0), Vec2::new(page.width() - 44.0, 18.0)), Act::AcctCheck(i)));
        ny += 22.0;
    }

    ny += 6.0;
    let para = [
        "A debrid service downloads a file host's link with your own paid account and gives",
        "Pakua Download a direct link. Use only your own account: sharing an account or its links",
        "breaks the services' terms and can get it suspended. Downloads the browser already",
        "started stay as they are.",
    ];
    for line in para {
        text_at(ctx, p, Pos2::new(bx, ny), line, met.font_ui, pal.text, false);
        ny += 15.0;
    }
    ny += 4.0;
    text_at(ctx, p, Pos2::new(bx, ny), "Sign-ins and passwords are kept in Windows Credential Manager.", met.font_ui, pal.text, false);

    bottom_buttons(ctx, p, page, pal, met, &mut hits);
    hits
}

/// B's Sites Logins page: "User names and passwords for servers/sites".
fn page_sites(
    ctx: &egui::Context,
    p: &Painter,
    page: &Rect,
    pal: &Palette,
    met: &Metrics,
    st: &State,
    mut hits: Vec<(Rect, Act)>,
) -> Vec<(Rect, Act)> {
    let y = head(ctx, p, page, pal, met, "User names and passwords for servers/sites", Glyph::Key);
    let bx = page.left() + 22.0;
    let inner = page.right() - 22.0;

    // Site/path - User - Passw…
    let table = Rect::from_min_max(Pos2::new(bx, y), Pos2::new(inner, y + 128.0));
    p.rect_filled(table, CornerRadius::ZERO, Color32::WHITE);
    p.rect_stroke(table, CornerRadius::ZERO, Stroke::new(1.0, Color32::from_rgb(0xa0, 0xa0, 0xa0)), StrokeKind::Inside);
    let head_h = 18.0;
    p.line_segment([Pos2::new(table.left(), table.top() + head_h), Pos2::new(table.right(), table.top() + head_h)], Stroke::new(1.0, Color32::from_rgb(0xc0, 0xc0, 0xc0)));
    for (fx, label) in [(0.0, "Site/path"), (0.58, "User"), (0.78, "Passw…")] {
        let x = table.left() + table.width() * fx;
        if fx > 0.0 {
            p.line_segment([Pos2::new(x, table.top()), Pos2::new(x, table.bottom())], Stroke::new(1.0, Color32::from_rgb(0xc0, 0xc0, 0xc0)));
        }
        text_at(ctx, p, Pos2::new(x + 6.0, table.top() + 3.0), label, met.font_ui, pal.text, false);
    }

    let mut bx2 = bx;
    let new_b = Rect::from_min_size(Pos2::new(bx2, table.bottom() + 6.0), Vec2::new(62.0, 21.0));
    button(ctx, p, new_b, "New", false, pal, met);
    hits.push((new_b, Act::Info("Site logins: Program A has no saved logins, so there is nothing to add yet.")));
    bx2 += 62.0 + 8.0;
    for label in ["Edit", "Remove"] {
        let b = Rect::from_min_size(Pos2::new(bx2, table.bottom() + 6.0), Vec2::new(72.0, 21.0));
        button_off(ctx, p, b, label, pal, met);
        bx2 += 72.0 + 8.0;
    }

    // "Cookies for video sites"
    let gy = table.bottom() + 42.0;
    let grp = Rect::from_min_max(Pos2::new(bx, gy), Pos2::new(inner, gy + 112.0));
    p.rect_stroke(grp, CornerRadius::ZERO, Stroke::new(1.0, Color32::from_rgb(0xd0, 0xd0, 0xd0)), StrokeKind::Inside);
    let title = "Cookies for video sites";
    let gl = galley(ctx, title, met.font_ui, false);
    p.rect_filled(Rect::from_min_size(Pos2::new(grp.left() + 6.0, grp.top() - 7.0), Vec2::new(gl.size().x + 4.0, 13.0)), CornerRadius::ZERO, Color32::WHITE);
    text_at(ctx, p, Pos2::new(grp.left() + 8.0, grp.top() - 8.0), title, met.font_ui, pal.text, false);

    let mut ry = grp.top() + 8.0;
    for (i, label) in ["Off", "From browser:"].iter().enumerate() {
        crate::sched::radio(p, Rect::from_min_size(Pos2::new(grp.left() + 8.0, ry + 1.0), Vec2::splat(13.0)), st.sites_cookie == i, true, pal);
        text_at(ctx, p, Pos2::new(grp.left() + 28.0, ry), label, met.font_ui, pal.text, false);
        hits.push((Rect::from_min_size(Pos2::new(grp.left() + 6.0, ry - 2.0), Vec2::new(grp.width() - 12.0, 18.0)), Act::SitesRadio(i)));
        if i == 1 {
            let combo = Rect::from_min_size(Pos2::new(grp.left() + 120.0, ry - 1.0), Vec2::new(160.0, 21.0));
            dropdown(ctx, p, pal, met, &mut hits, page, combo, &BROWSERS, st.sites_browser, 5, st.combo_open, st.sites_cookie == 1);
        }
        ry += 22.0;
    }
    ry += 2.0;
    let lg = galley(ctx, "Profile (optional):", met.font_ui, false);
    text_at(ctx, p, Pos2::new(grp.left() + 120.0, ry + 3.0), "Profile (optional):", met.font_ui, if st.sites_cookie == 1 { pal.text } else { pal.text_disabled }, false);
    let field_r = Rect::from_min_size(Pos2::new(grp.left() + 120.0 + lg.size().x + 8.0, ry), Vec2::new(grp.right() - 30.0 - (grp.left() + 120.0 + lg.size().x + 8.0), 21.0));
    field_like(p, field_r, pal);
    let dots = Rect::from_min_size(Pos2::new(grp.right() - 24.0, ry), Vec2::new(20.0, 21.0));
    button_off(ctx, p, dots, "…", pal, met);
    ry += 26.0;
    text_at(ctx, p, Pos2::new(grp.left() + 8.0, ry), "Read on this computer only, and sent only to the video's site.", met.font_ui, pal.muted, false);

    bottom_buttons(ctx, p, page, pal, met, &mut hits);
    hits
}

/// One etched separator across the page.
fn sep(p: &Painter, page: &Rect, y: f32) {
    p.line_segment([Pos2::new(page.left() + 22.0, y), Pos2::new(page.right() - 22.0, y)], Stroke::new(1.0, Color32::from_rgb(0xd0, 0xd0, 0xd0)));
}

/// B's Proxy / Socks page: "Proxy / socks configuration".
fn page_proxy(
    ctx: &egui::Context,
    p: &Painter,
    page: &Rect,
    pal: &Palette,
    met: &Metrics,
    st: &State,
    mut hits: Vec<(Rect, Act)>,
) -> Vec<(Rect, Act)> {
    let y0 = head(ctx, p, page, pal, met, "Proxy / socks configuration", Glyph::Shield);
    let bx = page.left() + 22.0;
    let inner = page.right() - 22.0;

    let gs = Rect::from_min_size(Pos2::new(inner - 84.0, y0 - 6.0), Vec2::new(84.0, 21.0));
    button(ctx, p, gs, "Get System", false, pal, met);
    hits.push((gs, Act::Info("Get System: reads the proxy Windows is set to and fills the page in. Program A keeps its proxy in its own settings, so nothing was read yet.")));

    let mut cy = y0 + 24.0;
    // the top box, over two lines
    let top_label = "Use proxy/socks from a browser's request if there are download errors / for the downloads intercepted from the browser";
    let lines = wrap(ctx, top_label, met, inner - bx - 22.0);
    let boxr = Rect::from_min_size(Pos2::new(bx, cy + 1.0), Vec2::splat(13.0));
    checkbox(p, boxr, st.proxy_top, true, pal);
    let mut ly = cy;
    for line in &lines {
        text_at(ctx, p, Pos2::new(bx + 22.0, ly), line, met.font_ui, pal.text, false);
        ly += 15.0;
    }
    hits.push((Rect::from_min_size(Pos2::new(bx, cy - 2.0), Vec2::new(inner - bx, ly - cy + 2.0)), Act::ProxyTop));
    cy = ly + 8.0;
    sep(p, page, cy);
    cy += 8.0;

    // the four radios
    let rows = ["No proxy/socks", "Use system settings", "Use automatic configuration script", "Manual proxy/socks configuration"];
    for (i, label) in rows.iter().enumerate() {
        crate::sched::radio(p, Rect::from_min_size(Pos2::new(bx, cy + 1.0), Vec2::splat(13.0)), st.proxy_radio == i, true, pal);
        text_at(ctx, p, Pos2::new(bx + 22.0, cy), label, met.font_ui, pal.text, false);
        hits.push((Rect::from_min_size(Pos2::new(bx, cy - 2.0), Vec2::new(inner - bx, 18.0)), Act::ProxyRadio(i)));
        cy += 22.0;
        if i == 2 {
            let on = st.proxy_radio == 2;
            let addr = Rect::from_min_size(Pos2::new(bx + 22.0, cy), Vec2::new(inner - (bx + 22.0), 21.0));
            text_at(ctx, p, Pos2::new(addr.left() + 4.0, addr.center().y - 7.0), "Address", met.font_ui, if on { pal.text } else { pal.text_disabled }, false);
            let f = Rect::from_min_max(Pos2::new(addr.left() + 70.0, addr.top()), addr.max);
            field_like(p, f, pal);
            cy += 27.0;
        }
        if i == 3 {
            // the four manual fields
            let on = st.proxy_radio == 3;
            let labels = ["Proxy server address", "Port", "UserName", "Password"];
            let widths = [140.0, 44.0, 86.0, 86.0];
            let mut fx = bx + 22.0;
            for (k, label) in labels.iter().enumerate() {
                let w = widths[k];
                text_at(ctx, p, Pos2::new(fx, cy), label, met.font_ui, if on { pal.text } else { pal.text_disabled }, false);
                let f = Rect::from_min_size(Pos2::new(fx, cy + 16.0), Vec2::new(w, 21.0));
                field_like(p, f, pal);
                fx += w + 8.0;
            }
            cy += 44.0;
            text_at(ctx, p, Pos2::new(bx + 22.0, cy), "Use this proxy for the following protocols:", met.font_ui, if on { pal.text } else { pal.text_disabled }, false);
            cy += 20.0;
            let mut px = bx + 22.0;
            for (k, label) in ["http", "https", "ftp"].iter().enumerate() {
                let boxr = Rect::from_min_size(Pos2::new(px, cy + 1.0), Vec2::splat(13.0));
                checkbox(p, boxr, st.proxy_proto[k], on, pal);
                text_at(ctx, p, Pos2::new(boxr.right() + 6.0, cy), label, met.font_ui, if on { pal.text } else { pal.text_disabled }, false);
                if on {
                    hits.push((Rect::from_min_size(Pos2::new(px - 2.0, cy - 2.0), Vec2::new(58.0, 18.0)), Act::ProxyProto(k)));
                }
                px += 62.0;
            }
            let adv = Rect::from_min_size(Pos2::new(inner - 110.0, cy - 2.0), Vec2::new(110.0, 21.0));
            button_off(ctx, p, adv, "Advanced / Socks…", pal, met);
            cy += 26.0;
        }
    }
    cy += 2.0;
    sep(p, page, cy);
    cy += 10.0;

    // the network adapter
    text_at(ctx, p, Pos2::new(bx, cy + 4.0), "Network adapter:", met.font_ui, pal.text, false);
    let combo = Rect::from_min_size(Pos2::new(bx + 96.0, cy), Vec2::new(200.0, 21.0));
    dropdown(ctx, p, pal, met, &mut hits, page, combo, &ADAPTERS, st.adapter, 6, st.combo_open, true);
    cy += 30.0;
    text_at(ctx, p, Pos2::new(bx, cy), "Each connection takes the system's route.", met.font_ui, pal.text, false);
    cy += 18.0;
    sep(p, page, cy);
    cy += 10.0;

    let boxr = Rect::from_min_size(Pos2::new(bx, cy + 1.0), Vec2::splat(13.0));
    checkbox(p, boxr, st.pasv, true, pal);
    text_at(ctx, p, Pos2::new(bx + 22.0, cy), "Use FTP in PASV mode", met.font_ui, pal.text, false);
    hits.push((Rect::from_min_size(Pos2::new(bx, cy - 2.0), Vec2::new(inner - bx, 18.0)), Act::ProxyPasv));

    bottom_buttons(ctx, p, page, pal, met, &mut hits);
    hits
}

/// A list box: white, ruled, with a scrollbar down its right edge.
fn list_box(ctx: &egui::Context, p: &Painter, r: Rect, met: &Metrics, pal: &Palette, lines: &[String], scroll: bool) {
    p.rect_filled(r, CornerRadius::ZERO, Color32::WHITE);
    p.rect_stroke(r, CornerRadius::ZERO, Stroke::new(1.0, Color32::from_rgb(0xa0, 0xa0, 0xa0)), StrokeKind::Inside);
    let mut y = r.top() + 4.0;
    for line in lines {
        if y + 13.0 > r.bottom() - 2.0 {
            break;
        }
        text_at(ctx, p, Pos2::new(r.left() + 6.0, y), line, met.font_ui, pal.text, false);
        y += 14.0;
    }
    if scroll {
        let track = Rect::from_min_max(Pos2::new(r.right() - 14.0, r.top() + 2.0), Pos2::new(r.right() - 2.0, r.bottom() - 2.0));
        p.rect_filled(track, CornerRadius::same(1), Color32::from_rgb(0xf0, 0xf0, 0xf0));
        let thumb = Rect::from_min_size(track.min, Vec2::new(track.width(), track.height() * 0.55));
        p.rect_filled(thumb, CornerRadius::same(1), Color32::from_rgb(0xcd, 0xcd, 0xcd));
        crate::icons::split_arrow(p, Rect::from_min_size(Pos2::new(track.left(), track.top()), Vec2::new(10.0, 10.0)), pal.toolbar_arrow);
    }
}

/// B's File types page: "Downloaded file types".
fn page_filetypes(
    ctx: &egui::Context,
    p: &Painter,
    page: &Rect,
    pal: &Palette,
    met: &Metrics,
    st: &State,
    mut hits: Vec<(Rect, Act)>,
) -> Vec<(Rect, Act)> {
    let _ = st;
    let mut y = head(ctx, p, page, pal, met, "Downloaded file types", Glyph::Doc);
    let bx = page.left() + 22.0;
    let inner = page.right() - 22.0;

    text_at(ctx, p, Pos2::new(bx, y), "Automatically start downloading the following file types:", met.font_ui, pal.text, false);
    y += 18.0;
    let types = list_box_lines(ctx, met, FILE_TYPES, inner - bx - 22.0);
    let boxr = Rect::from_min_max(Pos2::new(bx, y), Pos2::new(inner, y + 92.0));
    list_box(ctx, p, boxr, met, pal, &types, true);
    y = boxr.bottom() + 6.0;
    let d1 = Rect::from_min_size(Pos2::new(inner - 74.0, y), Vec2::new(74.0, 21.0));
    button(ctx, p, d1, "Default", false, pal, met);
    hits.push((d1, Act::Info("File types: puts back the list of types Program A starts on its own, which is the list shown.")));
    y = d1.bottom() + 14.0;

    text_at(ctx, p, Pos2::new(bx, y), "Don't start downloading automatically from the following sites:", met.font_ui, pal.text, false);
    y += 18.0;
    let sites: Vec<String> = NO_AUTO_SITES.split('\n').map(|s| s.to_string()).collect();
    let sbox = Rect::from_min_max(Pos2::new(bx, y), Pos2::new(inner, y + 52.0));
    list_box(ctx, p, sbox, met, pal, &sites, true);
    y = sbox.bottom() + 6.0;
    let d2 = Rect::from_min_size(Pos2::new(inner - 74.0, y), Vec2::new(74.0, 21.0));
    button(ctx, p, d2, "Default", false, pal, met);
    hits.push((d2, Act::Info("Sites: puts back the sites Program A will not start on its own, which are the three shown.")));
    y = d2.bottom() + 6.0;
    text_at(ctx, p, Pos2::new(bx, y), "(separate names by spaces)", met.font_ui, pal.text, false);
    y += 22.0;

    text_at(ctx, p, Pos2::new(bx, y), "Don't start downloading automatically from the following addresses:", met.font_ui, pal.text, false);
    y += 18.0;
    let e1 = Rect::from_min_size(Pos2::new(bx, y), Vec2::new(96.0, 21.0));
    button(ctx, p, e1, "Edit list …", false, pal, met);
    hits.push((e1, Act::Info("Addresses: Program A has no address list to edit yet.")));
    y = e1.bottom() + 16.0;

    let label = "Don't take files smaller than (KB, 0 = any size):";
    text_at(ctx, p, Pos2::new(bx, y + 3.0), label, met.font_ui, pal.text, false);
    let lw = galley(ctx, label, met.font_ui, false).size().x;
    let f = Rect::from_min_size(Pos2::new(bx + lw + 10.0, y), Vec2::new(64.0, 21.0));
    field_like(p, f, pal);
    text_at(ctx, p, Pos2::new(f.left() + 6.0, f.center().y - 7.0), "0", met.font_ui, pal.text, false);

    bottom_buttons(ctx, p, page, pal, met, &mut hits);
    hits
}

/// The extension list, broken into the lines that fit the box.
fn list_box_lines(ctx: &egui::Context, met: &Metrics, text: &str, max_w: f32) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let mut line = String::new();
    for word in text.split(' ') {
        let trial = if line.is_empty() { word.to_string() } else { format!("{line} {word}") };
        if galley(ctx, &trial, met.font_ui, false).size().x <= max_w || line.is_empty() {
            line = trial;
        } else {
            out.push(line.clone());
            line = word.to_string();
        }
    }
    if !line.is_empty() {
        out.push(line);
    }
    out
}

/// A small spinner field: the number and the two arrows down its right edge.
fn spinner(ctx: &egui::Context, p: &Painter, r: Rect, value: &str, enabled: bool, pal: &Palette, met: &Metrics) {
    field_like(p, r, pal);
    text_at(ctx, p, Pos2::new(r.left() + 6.0, r.center().y - 7.0), value, met.font_ui, if enabled { pal.text } else { pal.text_disabled }, false);
    let ax = r.right() - 12.0;
    let c = if enabled { pal.text } else { pal.text_disabled };
    p.line_segment([Pos2::new(ax - 3.0, r.center().y - 3.0), Pos2::new(ax + 1.0, r.center().y - 7.0)], Stroke::new(1.2, c));
    p.line_segment([Pos2::new(ax + 1.0, r.center().y - 7.0), Pos2::new(ax + 5.0, r.center().y - 3.0)], Stroke::new(1.2, c));
    p.line_segment([Pos2::new(ax - 3.0, r.center().y + 3.0), Pos2::new(ax + 1.0, r.center().y + 7.0)], Stroke::new(1.2, c));
    p.line_segment([Pos2::new(ax + 1.0, r.center().y + 7.0), Pos2::new(ax + 5.0, r.center().y + 3.0)], Stroke::new(1.2, c));
}

/// B's Connection page: "Connections and Limits".
fn page_connection(
    ctx: &egui::Context,
    p: &Painter,
    page: &Rect,
    pal: &Palette,
    met: &Metrics,
    st: &State,
    mut hits: Vec<(Rect, Act)>,
) -> Vec<(Rect, Act)> {
    let y0 = head(ctx, p, page, pal, met, "Connections and Limits", Glyph::Net);
    let bx = page.left() + 22.0;
    let inner = page.right() - 22.0;
    let mut y = y0 + 4.0;

    text_at(ctx, p, Pos2::new(bx, y), "Max. connections number", met.font_ui, pal.text, false);
    y += 20.0;
    let label = "Default max. conn. number";
    text_at(ctx, p, Pos2::new(bx + 46.0, y + 3.0), label, met.font_ui, pal.text, false);
    let lw = galley(ctx, label, met.font_ui, false).size().x;
    let spin = Rect::from_min_size(Pos2::new(bx + 46.0 + lw + 8.0, y), Vec2::new(64.0, 21.0));
    spinner(ctx, p, spin, "8", true, pal, met);
    hits.push((spin, Act::Info("Max. connections: Program A opens 8 connections for each download. This build does not change it yet.")));
    y += 28.0;
    let boxr = Rect::from_min_size(Pos2::new(bx + 22.0, y + 1.0), Vec2::splat(13.0));
    checkbox(p, boxr, st.conn_allow, true, pal);
    text_at(ctx, p, Pos2::new(boxr.right() + 8.0, y), "Allow more than 32 connections", met.font_ui, pal.text, false);
    hits.push((Rect::from_min_size(Pos2::new(bx + 20.0, y - 2.0), Vec2::new(inner - bx - 20.0, 18.0)), Act::ConnAllow));
    y += 26.0;
    sep(p, page, y);
    y += 6.0;

    text_at(ctx, p, Pos2::new(bx, y), "Exceptions:", met.font_ui, pal.text, false);
    y += 18.0;
    let table = Rect::from_min_max(Pos2::new(bx, y), Pos2::new(inner - 100.0, y + 78.0));
    p.rect_filled(table, CornerRadius::ZERO, Color32::WHITE);
    p.rect_stroke(table, CornerRadius::ZERO, Stroke::new(1.0, Color32::from_rgb(0xa0, 0xa0, 0xa0)), StrokeKind::Inside);
    let head_h = 18.0;
    p.line_segment([Pos2::new(table.left(), table.top() + head_h), Pos2::new(table.right(), table.top() + head_h)], Stroke::new(1.0, Color32::from_rgb(0xc0, 0xc0, 0xc0)));
    let split = table.left() + table.width() * 0.62;
    p.line_segment([Pos2::new(split, table.top()), Pos2::new(split, table.bottom())], Stroke::new(1.0, Color32::from_rgb(0xc0, 0xc0, 0xc0)));
    text_at(ctx, p, Pos2::new(table.left() + 6.0, table.top() + 3.0), "Server", met.font_ui, pal.text, false);
    text_at(ctx, p, Pos2::new(split + 6.0, table.top() + 3.0), "Number", met.font_ui, pal.text, false);
    let mut by = table.top() + 6.0;
    for label in ["New", "Delete", "Edit"] {
        let b = Rect::from_min_size(Pos2::new(inner - 76.0, by), Vec2::new(76.0, 21.0));
        if label == "New" {
            button(ctx, p, b, label, false, pal, met);
            hits.push((b, Act::Info("Exceptions: Program A has no per-server connection list yet.")));
        } else {
            button_off(ctx, p, b, label, pal, met);
        }
        by += 25.0;
    }
    y = table.bottom() + 10.0;
    sep(p, page, y);
    y += 8.0;

    let boxr = Rect::from_min_size(Pos2::new(bx, y + 1.0), Vec2::splat(13.0));
    checkbox(p, boxr, st.conn_limits, true, pal);
    text_at(ctx, p, Pos2::new(boxr.right() + 8.0, y), "Download limits", met.font_ui, pal.text, false);
    hits.push((Rect::from_min_size(Pos2::new(bx, y - 2.0), Vec2::new(inner - bx, 18.0)), Act::ConnLimits));
    y += 24.0;
    let on = st.conn_limits;
    let l1 = "Download no more than";
    let l1w = galley(ctx, l1, met.font_ui, false).size().x;
    text_at(ctx, p, Pos2::new(bx + 46.0, y + 3.0), l1, met.font_ui, if on { pal.text } else { pal.text_disabled }, false);
    let f1 = Rect::from_min_size(Pos2::new(bx + 46.0 + l1w + 8.0, y), Vec2::new(52.0, 21.0));
    field_like(p, f1, pal);
    text_at(ctx, p, Pos2::new(f1.left() + 6.0, f1.center().y - 7.0), "200", met.font_ui, if on { pal.text } else { pal.text_disabled }, false);
    text_at(ctx, p, Pos2::new(f1.right() + 6.0, f1.center().y - 7.0), "MBytes", met.font_ui, if on { pal.text } else { pal.text_disabled }, false);
    y += 24.0;
    let l2 = "every";
    text_at(ctx, p, Pos2::new(bx + 46.0 + l1w - 20.0, y + 3.0), l2, met.font_ui, if on { pal.text } else { pal.text_disabled }, false);
    let l2w = galley(ctx, l2, met.font_ui, false).size().x;
    let f2 = Rect::from_min_size(Pos2::new(bx + 46.0 + l1w - 20.0 + l2w + 8.0, y), Vec2::new(44.0, 21.0));
    field_like(p, f2, pal);
    text_at(ctx, p, Pos2::new(f2.left() + 6.0, f2.center().y - 7.0), "5", met.font_ui, if on { pal.text } else { pal.text_disabled }, false);
    text_at(ctx, p, Pos2::new(f2.right() + 6.0, f2.center().y - 7.0), "hours", met.font_ui, if on { pal.text } else { pal.text_disabled }, false);
    y += 26.0;
    let boxr = Rect::from_min_size(Pos2::new(bx + 46.0, y + 1.0), Vec2::splat(13.0));
    checkbox(p, boxr, st.conn_warn, on, pal);
    text_at(ctx, p, Pos2::new(boxr.right() + 8.0, y), "Show warning before stopping downloads", met.font_ui, if on { pal.text } else { pal.text_disabled }, false);
    if on {
        hits.push((Rect::from_min_size(Pos2::new(bx + 44.0, y - 2.0), Vec2::new(inner - bx - 44.0, 18.0)), Act::ConnWarn));
    }
    y += 30.0;

    text_at(ctx, p, Pos2::new(bx, y + 4.0), "DNS:", met.font_ui, pal.text, false);
    let combo = Rect::from_min_size(Pos2::new(bx + 40.0, y), Vec2::new(190.0, 21.0));
    dropdown(ctx, p, pal, met, &mut hits, page, combo, &DNS, st.dns, 7, st.combo_open, true);
    let set = Rect::from_min_size(Pos2::new(combo.right() + 10.0, y), Vec2::new(80.0, 21.0));
    button_off(ctx, p, set, "Settings…", pal, met);

    bottom_buttons(ctx, p, page, pal, met, &mut hits);
    hits
}

/// B's Remote control page.
fn page_remote(
    ctx: &egui::Context,
    p: &Painter,
    page: &Rect,
    pal: &Palette,
    met: &Metrics,
    st: &State,
    mut hits: Vec<(Rect, Act)>,
) -> Vec<(Rect, Act)> {
    let y0 = head(ctx, p, page, pal, met, "Remote control", Glyph::Phone);
    let bx = page.left() + 22.0;
    let inner = page.right() - 22.0;
    let mut y = y0 + 2.0;

    let boxr = Rect::from_min_size(Pos2::new(bx, y + 1.0), Vec2::splat(13.0));
    checkbox(p, boxr, st.remote_on, true, pal);
    text_at(ctx, p, Pos2::new(boxr.right() + 8.0, y), "Let phones and computers on the local network control Pakua Download", met.font_ui, pal.text, false);
    hits.push((Rect::from_min_size(Pos2::new(bx, y - 2.0), Vec2::new(inner - bx, 18.0)), Act::RemoteOn));
    y += 26.0;

    let on = st.remote_on;
    text_at(ctx, p, Pos2::new(bx, y + 4.0), "Listen on:", met.font_ui, if on { pal.text } else { pal.text_disabled }, false);
    let combo = Rect::from_min_size(Pos2::new(bx + 80.0, y), Vec2::new(190.0, 21.0));
    dropdown(ctx, p, pal, met, &mut hits, page, combo, &LISTEN, st.remote_listen, 8, st.combo_open, on);
    y += 28.0;
    text_at(ctx, p, Pos2::new(bx, y + 4.0), "Port:", met.font_ui, if on { pal.text } else { pal.text_disabled }, false);
    let spin = Rect::from_min_size(Pos2::new(bx + 80.0, y), Vec2::new(76.0, 21.0));
    spinner(ctx, p, spin, "8463", on, pal, met);
    y += 30.0;

    let grp = Rect::from_min_max(Pos2::new(bx, y), Pos2::new(inner, y + 92.0));
    p.rect_stroke(grp, CornerRadius::ZERO, Stroke::new(1.0, Color32::from_rgb(0xd0, 0xd0, 0xd0)), StrokeKind::Inside);
    let title = "Status";
    let gl = galley(ctx, title, met.font_ui, false);
    p.rect_filled(Rect::from_min_size(Pos2::new(grp.left() + 6.0, grp.top() - 7.0), Vec2::new(gl.size().x + 4.0, 13.0)), CornerRadius::ZERO, Color32::WHITE);
    text_at(ctx, p, Pos2::new(grp.left() + 8.0, grp.top() - 8.0), title, met.font_ui, pal.text, false);
    text_at(ctx, p, Pos2::new(grp.left() + 8.0, grp.top() + 8.0), "Off: nothing on the network can reach Pakua Download.", met.font_ui, pal.text, false);
    y = grp.bottom() + 12.0;

    text_at(ctx, p, Pos2::new(bx, y), "Paired devices:", met.font_ui, pal.text, false);
    y += 18.0;
    let table = Rect::from_min_max(Pos2::new(bx, y), Pos2::new(inner, y + 84.0));
    p.rect_filled(table, CornerRadius::ZERO, Color32::WHITE);
    p.rect_stroke(table, CornerRadius::ZERO, Stroke::new(1.0, Color32::from_rgb(0xa0, 0xa0, 0xa0)), StrokeKind::Inside);
    let head_h = 18.0;
    p.line_segment([Pos2::new(table.left(), table.top() + head_h), Pos2::new(table.right(), table.top() + head_h)], Stroke::new(1.0, Color32::from_rgb(0xc0, 0xc0, 0xc0)));
    for (fx, label) in [(0.0, "Device"), (0.32, "Paired"), (0.6, "Last seen")] {
        let x = table.left() + table.width() * fx;
        if fx > 0.0 {
            p.line_segment([Pos2::new(x, table.top()), Pos2::new(x, table.bottom())], Stroke::new(1.0, Color32::from_rgb(0xc0, 0xc0, 0xc0)));
        }
        text_at(ctx, p, Pos2::new(x + 6.0, table.top() + 3.0), label, met.font_ui, pal.text, false);
    }
    let track = Rect::from_min_max(Pos2::new(table.right() - 14.0, table.top() + 2.0), Pos2::new(table.right() - 2.0, table.bottom() - 2.0));
    p.rect_filled(track, CornerRadius::same(1), Color32::from_rgb(0xf0, 0xf0, 0xf0));
    y = table.bottom() + 8.0;

    let pair = Rect::from_min_size(Pos2::new(bx, y), Vec2::new(96.0, 21.0));
    button_off(ctx, p, pair, "Pair a device…", pal, met);
    let rem = Rect::from_min_size(Pos2::new(pair.right() + 8.0, y), Vec2::new(74.0, 21.0));
    button_off(ctx, p, rem, "Remove", pal, met);
    y += 28.0;
    for line in wrap(
        ctx,
        "Only paired devices see or change anything. The first time, the phone's browser warns about Pakua Download's own certificate: its fingerprint is the one above.",
        met,
        inner - bx,
    ) {
        text_at(ctx, p, Pos2::new(bx, y), &line, met.font_ui, pal.text, false);
        y += 15.0;
    }

    bottom_buttons(ctx, p, page, pal, met, &mut hits);
    hits
}
