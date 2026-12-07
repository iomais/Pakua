# Pakua

Program B's look (Mister Download Manager's IDM-classic theme), drawn with egui/eframe,
over Program A's download model (Program A is the original `Pakua Download`). This is a
**standalone prototype**: it does not modify A, and it does not copy any of B's source.

The program is called **Pakua** (Swahili for "download"). Nothing of the old name is left: the crates are `pakua` and `pakua-host`, the data
folder is `%APPDATA%\Pakua\Pakua\data` (an existing list is copied across once, at
startup), the diag log is `pakua-diag.log`, the browser helper is `pakua-host.exe` with
the native-host name `com.pakua.download`, and the add-in under `extension/` is renamed
too. The old data folder is left on disk untouched.

Every screenshot in `screens/` is real rendered output of this program, captured from the
egui frame buffer, not a mockup.


## Where this crate lives (important)

The manifest now has `swiftget-engine = { path = "../engine", optional = true }`, so the
crate must sit at `crates/egui-app` inside A's workspace. A standalone copy of this folder
will not resolve that path and will not build. To build:

```sh
cp -r pakua <A>/crates/egui-app          # and add "crates/egui-app" to A's members
cd <A>/crates/egui-app
cargo build                                  # the painted prototype, no engine (works on Linux too)
cargo build --features engine                # the same UI on A's real Manager (Windows)
```

The `engine` feature is what links A's engine: the list becomes `Manager::snapshot()`, Add
URL calls `Manager::add` + `start`, and Resume / Stop / Delete / Delete Completed call A's
own `start`, `pause`, `remove` and `remove_completed`. Without it the list comes from the
mirrored model in `model.rs` and every screen still renders.

### The child-window input rule (a bug that cost a Windows test round)

`ctx.show_viewport_immediate` runs the child's UI inside a closure. A child viewport's input
(pointer, keys, close request) is only valid *inside* that closure. Reading `ctx.input(...)`
after it returns reads the parent window's pointer, so a dialog paints correctly and no
click in it ever lands. Every dialog in this crate now does its hit-testing, its caption X,
its Escape and its close request inside its own closure, and the Add URL box carries a real
`TextEdit` focused on open.

## Build and run

```sh
cargo run                                  # the window (needs a display)
cargo run -- --data-dir ~/.local/share/pakuadownload   # read A's real downloads.json
cargo run -- --shot out.png                # headless: render one frame to a PNG and exit
cargo run -- --shot out.png --menu 3       # same, with the View menu open
cargo run -- --window progress --shot p.png  # the progress window (546x442)
cargo run -- --window addurl --shot a.png    # the Add URL dialog (560x118)
cargo run -- --window options --shot o.png   # Options (523x584)
cargo run -- --window scheduler --shot s.png # Scheduler (651x530)
cargo run -- --where                       # say which list it would read
```

Headless rendering on a box with no display (what produced `screens/`):

```sh
xvfb-run -a -s "-screen 0 1400x900x24" \
  env LIBGL_ALWAYS_SOFTWARE=1 ./target/debug/pakua-egui --shot screens/main.png
```

`--shot` asks egui for a screenshot of the painted frame (`Context::request_screenshot`),
so the PNG is the app's own pixels at exactly 930x500, DPI 1.0.

## What is wired to A, and what is stubbed

| Area | State |
| --- | --- |
| Title bar, menu bar, toolbar, Categories tree, list + funnelled headers, status bar | Painted from one palette (`theme.rs`); live hover, press, selection, sort-by-header, category filter, View menu toggles, File > Exit |
| Download list data | **A's real data.** `model.rs` mirrors the fields of `swiftget_engine::model::DownloadRecord` with A's names and serde shape, and reads A's `downloads.json` (a JSON array, written by `swiftget_engine::store::save_downloads`) from `--data-dir`, else A's own default data dir, else the sample file. Verified against a real `downloads.json` |
| Categories | A's built-in categories (`config::default_categories()`: Compressed, Documents, Music, Programs, Video, Images) plus any custom category a record carries |
| Size, percentage, status word | Computed from A's fields with A's semantics (`Status::label()`, `downloaded / total_size`) |
| Transfer rate, Time left | **Stubbed.** A computes these in the running `Manager` (live per-download speed). This prototype has no manager: the sample list carries a speed for the running row, and a real list leaves both columns empty, which is what A shows when nothing runs |
| Toolbar and menu commands | **Wired to A's command surface.** `commands.rs` names A's own Slint callbacks (`on_add_url` -> `add_url`, `on_open_settings` -> `open_settings`, `on_open_scheduler` -> `open_scheduler`, `on_cancel_download`, `on_delete_completed`, ...) with a flag for which ones need A's engine. Every toolbar button and menu item dispatches through one `dispatch()`, and the status bar shows the callback name and whether this slice can answer it ("handled here" / "needs A's engine"). Add URL, Options and Scheduler open for real; the rest need the engine link |
| Horizontal scroll bar | Drawn to B's geometry; dragging it is not wired |
| Progress window | **In, as its own window.** `--window progress` renders it headless; in the app a double-click on a row opens it as a real second OS window (Esc closes it). Tabs, the status fields, the thin progress bar, the three buttons, the segment bar and the connections table are painted; the tabs and buttons are not wired to A's commands yet |
| Add URL | **In.** `--window addurl` renders it headless; in the app the Add URL toolbar button and Tasks > Add URL… open it as its own window. B's client size (560x93) and control rectangles are copied exactly: Address box with the history arrow, OK (default), Cancel, the Use authorization group with its box and the disabled Login/Password fields, and B's "Invalid address" message. Text entry, OK and the address history are **not** wired yet |
| Options | **In.** `--window options` renders it headless; in the app the Options toolbar button opens it as its own window. The 13 page tabs across two rows, the page frame with its scrollbar, the check boxes and radio rows, the duplicate-link and User-Agent controls, the disabled UA field and the OK / Help buttons are painted to B's geometry. Changing a setting is **not** wired yet |
| Scheduler | **In.** `--window scheduler` renders it headless; the Scheduler toolbar button opens it as its own window. The queue list with its clock and New queue / Delete, the page title and its two tabs, both radios, the start/stop times with their spin boxes, the day grid, the retries field, the "open this file" row and the three power actions are painted. Queue switching, editing and Apply are **not** wired yet |
| The rest of A's dialogs | **Not yet** (batch, grabber, properties, Add URL with file info) |
| RTL / Arabic | **Not handled.** egui has no bidi or shaping, so A's Arabic UI needs mirrored layout and shaped text; nothing here does that yet |

### Building for Windows from a Linux box

`cargo build --target x86_64-pc-windows-msvc` compiles every crate of this prototype on
Linux (rustup target + `linker = "rust-lld"`), and `cargo check -p engcheck --target
x86_64-pc-windows-msvc` (a throwaway crate in a copy of A, depending on `swiftget-engine`)
**checks the whole engine for Windows cleanly**: on Windows `native-tls` uses SChannel, so
`openssl-sys` is never built. The only step that fails here is the final link, which wants
the Windows SDK import libraries (`opengl32.lib`, `kernel32.lib`, ...); a linker such as
`xwin` can supply them. Nothing about the engine blocks a Windows build.


### How the Windows .exe in /downloads was built (from this Linux box)

```sh
rustup target add x86_64-pc-windows-msvc
# .cargo/config.toml: [target.x86_64-pc-windows-msvc] linker = "rust-lld"

# import libraries the link needs, fetched as NuGet packages (not the whole SDK):
#   microsoft.windows.sdk.cpp.x64      -> c/um/x64/*.Lib  (kernel32, user32, opengl32, ...)
#   microsoft.windows.sdk.cpp          -> headers only
#   xwin's CRT payload                 -> crt/lib/x86_64/{msvcrt,libcmt,vcruntime}.lib
# the .Lib files are capitalised, so lowercase symlinks are made in that directory.

LIB="/tmp/xwinsdk/crt/lib/x86_64;/tmp/sdkx64/c/um/x64;/tmp/sdkx64/c/ucrt/x64" \
RUSTFLAGS="-C target-feature=+crt-static" \
cargo build --release --target x86_64-pc-windows-msvc
```

Result: a 7 MB GUI-subsystem x86-64 exe that needs no Visual C++ redistributable (it imports
only kernel32, user32, shell32, gdi32, opengl32, ole32, dwmapi, uxtheme and the api-ms-win
CRT stubs, all present on Windows 10/11). It was linked, not run: a Windows binary cannot be
executed on this box, so the first launch is on his machine.

### Why A's engine crate is not linked on Linux

`swiftget-engine` pulls `reqwest` with `native-tls`, which needs OpenSSL's development
headers. On this Linux build box they are absent, so a crate that depends on the engine
fails while building `openssl-sys`:

```
Could not find directory of OpenSSL installation ...
$HOST = x86_64-unknown-linux-gnu
$TARGET = x86_64-unknown-linux-gnu
openssl-sys = 0.9.117
```

(Reproduced by adding `swiftget-engine = { path = "../engine" }` to a crate inside a copy
of A's workspace.) On Windows the engine builds with SChannel, so the swap is one line:
replace `model::DownloadRecord` with `swiftget_engine::model::DownloadRecord` and read the
list through `Manager`. The mirrored struct exists exactly so that swap is mechanical.

## Files

| File | Lines | What it holds |
| --- | --- | --- |
| `src/theme.rs` | 187 | `Palette` (every colour role, B's classic values) and `Metrics` (row heights, font sizes, radii). No colour or size is written anywhere else |
| `src/model.rs` | 316 | The adapter over A's model: records, statuses, kinds, the list loader, the live-speed stub, the column formatters |
| `src/icons.rs` | 530 | Every glyph as vectors: toolbar outline icons with two-colour gradients, the tree's 16 px system-style icons, file-type tags, header funnels, source chips, expander, cross |
| `src/app.rs` | 1120 | The window: layout, painting and hit-testing for the six bands, the menu popups, sorting/filtering, the headless screenshot path |
| `src/progress.rs` | 256 | The progress window: tabs, status fields, bars, the 13-row gradient segment bar (B's classic row values), the connections table |
| `src/addurl.rs` | 239 | The Add URL dialog: B's layout, fields and buttons, plus its click targets |
| `src/options.rs` | 252 | Options: the tab rows, the page frame, the Downloads page's controls |
| `src/sched.rs` | 312 | Scheduler: the queue list, the schedule page, the day grid, the power actions, the bottom buttons |
| `src/commands.rs` | 117 | A's command surface: the callback names from `crates/app/src/main.rs`, and which of them need the engine |
| `src/main.rs` | 82 | Argument parsing and the eframe entry point |
| `data/downloads.json` | 9 | A sample list **in A's exact on-disk format** (7 records), so the sample path exercises the same parser as a real file |
| **total Rust** | **3411** | |

No file of Program A is modified or included: the engine stays untouched, and nothing from
Program B (GPLv3) is copied. Colours and geometry were read from B's published palette
table and its published 930x500 screenshot of the main window.

## What still differs from B

- **Icons.** B ships its own icon set; these are hand-drawn approximations. The cross,
  magnet, hand, gear and clock are recognisable and in the same two-colour style, but the
  curves differ if you put them side by side.
- **Font.** Liberation Sans stands in for Segoe UI (no Segoe on Linux). Widths land within
  a pixel or two, but the shapes of the letters differ.
- **Geometry at other sizes.** The toolbar button centres and column widths are copied from
  B's 930x500 window, so they match there. At other window sizes the list re-flows with the
  same fixed column widths (as B does), but the toolbar does not re-space.
- **One theme, not nine.** B ships nine themes plus user theme files. Here the roles are
  separated in `theme.rs` but only the classic light palette exists; A's 13 themes would be
  added as more `Palette` values.
- **Interaction depth.** No tooltips, no keyboard navigation beyond the drawn access-key
  underlines, no column drag-resize, no right-click menus, no drag-and-drop.

## What a full port would still need

1. **A's commands.** A drives its UI from one command enum. Wiring the toolbar, menus and
   list to it is mechanical once the enum is reachable from an egui event handler.
2. **The dialogs.** `dialogs.slint` (165 KB) and `app.slint` (153 KB) hold A's dialogs: Add
   URL with file info, Options (the big one, many pages), Scheduler, batch, grabber,
   properties, the progress window with its segment bar. Add URL, Options' Downloads page,
   the Scheduler page and the progress window are painted here; their other pages and all
   their behaviour still need an egui equivalent. This is the bulk of the work.
3. **RTL and Arabic.** Mirrored layout plus shaped text; egui needs a shaping pass
   (rustybuzz) or a different text stack for A's Arabic UI to read correctly.
4. **Themes.** A's 13 themes as palettes, and the theme picker.
5. **The engine link.** Swap the mirrored model for `swiftget_engine`'s types and feed live
   speed, ETA and connection counts from `Manager`.

Rough scale: this main-window slice was one pass; the dialogs are where the weeks go
(an estimate of 8-12 focused days for parity across A's dialog set, plus 2-3 for RTL and
themes).
