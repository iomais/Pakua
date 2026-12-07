//! The skin: one place for every colour and size the painters use.
//!
//! The values are Program B's "Classic" theme (IDM's classic layout: light
//! surfaces, #0078D4 accent, thin grey grid lines, pastel headers), read from
//! B's published palette table and confirmed against its published screenshot
//! of the main window. Nothing is hardcoded in the painting code: a painter
//! asks the palette for a role by name, so a second skin (or A's own theme
//! list) can be dropped in by adding another `Palette`.

use egui::{Color32, CornerRadius};

const fn rgb(r: u8, g: u8, b: u8) -> Color32 {
    Color32::from_rgb(r, g, b)
}
const fn grey(v: u8) -> Color32 {
    rgb(v, v, v)
}

/// One variant's colours, by role. Light (the classic look) is what the
/// prototype paints; the dark column is kept beside it so a dark skin is a
/// data change, not a code change.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Palette {
    // window and text
    pub window: Color32,
    pub text: Color32,
    pub text_disabled: Color32,
    pub muted: Color32,
    pub link: Color32,
    pub error: Color32,
    pub accent: Color32,
    // selection
    pub selection: Color32,
    pub selection_text: Color32,
    pub selection_inactive: Color32,
    // boxes, lines
    pub group_line: Color32,
    pub subtle_hot: Color32,
    pub subtle_pressed: Color32,
    // text boxes, check boxes and buttons
    pub field: Color32,
    pub field_border: Color32,
    pub field_disabled: Color32,
    pub field_disabled_border: Color32,
    pub check_border: Color32,
    pub button: Color32,
    pub button_hot: Color32,
    pub button_pressed: Color32,
    pub button_border: Color32,
    pub button_text: Color32,
    // lists and tables
    pub list: Color32,
    pub list_frame: Color32,
    pub list_grid: Color32,
    pub header: Color32,
    pub header_line: Color32,
    pub header_sep: Color32,
    pub row_pressed: Color32,
    pub chip_web: Color32,
    pub chip_torrent: Color32,
    pub chip_text: Color32,
    // menu bar and menus
    pub menubar: Color32,
    pub menubar_line: Color32,
    pub menubar_hot: Color32,
    pub menubar_open: Color32,
    pub menu: Color32,
    pub menu_hot: Color32,
    pub menu_border: Color32,
    pub menu_sep: Color32,
    pub menu_text: Color32,
    pub menu_text_disabled: Color32,
    // toolbar
    pub toolbar_line: Color32,
    pub toolbar_line_light: Color32,
    pub toolbar_hot: Color32,
    pub toolbar_pressed: Color32,
    pub toolbar_arrow: Color32,
    // categories tree
    pub tree: Color32,
    pub tree_lines: Color32,
    pub tree_frame: Color32,
    // status bar
    pub status_value: Color32,
    // title bar we draw
    pub caption: Color32,
    pub caption_text: Color32,
    pub caption_hot: Color32,
    pub caption_close: Color32,
    pub caption_close_text: Color32,
    /// Hover of the minimize button (green) and of maximize/restore (orange).
    /// Both carry a white glyph, as the close button does.
    pub caption_min: Color32,
    pub caption_max: Color32,
}

impl Palette {
    /// B's classic look, light variant.
    pub const CLASSIC: Palette = Palette {
        window: grey(0xf0),
        text: grey(0x00),
        text_disabled: grey(0x8a),
        muted: grey(0x6d),
        link: rgb(0x00, 0x66, 0xcc),
        error: rgb(0xc4, 0x2b, 0x1c),
        accent: rgb(0x00, 0x78, 0xd4),
        selection: rgb(0x00, 0x78, 0xd4),
        selection_text: grey(0xff),
        selection_inactive: grey(0xd9),
        group_line: grey(0xdc),
        subtle_hot: grey(0xf3),
        subtle_pressed: grey(0xe8),
        field: grey(0xff),
        field_border: grey(0xe5),
        field_disabled: grey(0xf9),
        field_disabled_border: grey(0xe9),
        check_border: grey(0x62),
        button: grey(0xfd),
        button_hot: grey(0xf6),
        button_pressed: grey(0xf5),
        button_border: grey(0xd0),
        button_text: grey(0x00),
        list: grey(0xff),
        list_frame: rgb(0x82, 0x87, 0x90),
        list_grid: grey(0xf0),
        header: grey(0xff),
        header_line: grey(0xe5),
        header_sep: grey(0xe5),
        row_pressed: grey(0xe8),
        chip_web: rgb(0x2e, 0x9d, 0x52),
        chip_torrent: rgb(0x7e, 0x4f, 0xd0),
        chip_text: grey(0xff),
        menubar: grey(0xff),
        menubar_line: grey(0xf0),
        menubar_hot: grey(0xf5),
        menubar_open: grey(0xf9),
        menu: grey(0xf9),
        menu_hot: grey(0xf0),
        menu_border: grey(0xe5),
        menu_sep: grey(0xd7),
        menu_text: grey(0x00),
        menu_text_disabled: grey(0x9f),
        toolbar_line: grey(0xa0),
        toolbar_line_light: grey(0xff),
        toolbar_hot: rgb(0xe5, 0xf3, 0xff),
        toolbar_pressed: rgb(0xcc, 0xe8, 0xff),
        toolbar_arrow: grey(0x28),
        tree: grey(0xff),
        tree_lines: grey(0x6d),
        tree_frame: grey(0xdc),
        status_value: rgb(0x00, 0x00, 0xff),
        caption: grey(0xf3),
        caption_text: rgb(0x1a, 0x1a, 0x1a),
        caption_hot: rgb(0xe8, 0xe8, 0xe8),
        caption_close: rgb(0xc4, 0x2b, 0x1c),
        caption_close_text: grey(0xff),
        caption_min: rgb(0x1f, 0x9d, 0x55),
        caption_max: rgb(0xe0, 0x8a, 0x00),
    };
}

/// The sizes a control painter owns, in points.
#[derive(Clone, Copy, Debug)]
pub struct Metrics {
    pub control_radius: CornerRadius,
    pub font_ui: f32,
    pub font_ui_bold: f32,
    pub font_small: f32,
    pub list_row: f32,
    pub list_header: f32,
    pub tree_row: f32,
    pub caption_h: f32,
    pub menubar_h: f32,
    pub toolbar_h: f32,
    pub statusbar_h: f32,
}

impl Metrics {
    /// B's classic sizes (list_row 17, list_header 24, ui font 12).
    pub const CLASSIC: Metrics = Metrics {
        control_radius: CornerRadius::same(3),
        font_ui: 12.0,
        font_ui_bold: 12.5,
        font_small: 11.0,
        list_row: 17.0,
        list_header: 24.0,
        tree_row: 16.0,
        caption_h: 30.0,
        menubar_h: 18.0,
        toolbar_h: 61.0,
        statusbar_h: 30.0,
    };
}
