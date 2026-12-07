# Open defects and what is still unwired

## The mark

The program's mark is the design he picked (a clean re-creation of an iStock
design, so it is a placeholder, not our artwork and not claimed as ours). It
lives in two files, `assets/logo-tile.png` (white rounded tile, 1024 square)
and `assets/logo-mark.png` (the same mark on transparency). Swapping the design
means replacing those two files and `icon.ico`; nothing else names it.

Used in: the title-bar mark of every window, the window icon (taskbar and
Alt-Tab), `icon.ico` for the installer, the shortcuts and the Add/Remove
Programs entry. The About box is a native Windows message dialog, which cannot
carry an image: it shows the mark only if it becomes a drawn window.

## The name: Pakua

The GitHub repo is now `iomais/Pakua` (renamed by the user); old
`pakua-egui-port` URLs redirect.

The program is called Pakua (he approved it). Renamed everywhere a person sees
it: the caption and the main window title, every dialog title ("Pakua
Configuration", "Pakua - Options", "Pakua - Scheduler"), the menu item "About
Pakua", the page text that names the program, the installer (install dir
`Program Files\Pakua`, shortcuts, Add/Remove Programs entry, `PakuaSetup.exe`),
the app exe (`pakua.exe`), the release name and its assets.

Nothing of the old name is left in the program. In v0.1.10 the crates became
`pakua` and `pakua-host`, the data folder became `%APPDATA%\Pakua\Pakua\data`
(with a one-time copy of an existing list and settings from the old folder,
which is left on disk), the diag log became `pakua-diag.log`, the browser helper
became `pakua-host.exe` under the native-host name `com.pakua.download`, the
bridge headers became `X-Pakua-*`, and the add-in in `extension/` was renamed
throughout.

The only old names still in the tree are deliberate: the installer's cleanup of
an older install's shortcuts and registry entries, and the migration path that
reads the old data folder once.


## Defects he reported on v0.1.12, and where each one stands

- The title still read 0.1.11 after a v0.1.12 download. The caption paints the
  crate's own version, and `crates/egui-app/Cargo.toml` still said 0.1.11: the
  tag never set it. The build now writes the tag's number into the manifest
  before compiling (vX.Y.Z tags only), so a release cannot introduce itself as
  the one before it. Fixed on main; the v0.1.12 files on the release page were
  built before the fix, so they still say 0.1.11.
- "The button does not work" in the progress window. All three buttons under
  the thin bar (`<< Hide details`, `Pause`, `Cancel`) were painted and nothing
  else: `progress::Hits` carried no button rectangles, so no click ever reached
  them. They are real now: hide/show the details (the window shrinks to 546x262
  and the button reads `Details >>`), pause and resume through the engine's own
  pause/start, and cancel through the engine's delete, which closes the window.
- The progress window's title-bar buttons gave no hover feedback, so they read
  as dead next to the main window's. The caption painting is shared, but the
  hover state came from the main window's hit list, which a child window never
  fills. Each child window now asks for its own hovered button
  (`app::caption_hot`): minimize and maximize highlight, close turns red. The
  Add URL, Options and Scheduler dialogs' close cross gets the same red hover.
- Minimizing the progress window made it disappear for good. Its caption is
  the same caption the main window uses, so the minimize button called the
  notification-area code: it hid the progress window itself and left the
  program's icon in the notification area, and the icon's double click restores
  the main window, not a child viewport. A dialog's or the progress window's
  minimize now goes to the taskbar (`Minimized(true)` on that window), and the
  notification area stays the main window's alone. Verified on the virtual
  display for the layout; the tray/taskbar behaviour itself needs a Windows run.

## Connections, and the numbers the progress window shows

He said the download runs on one connection while the table lists rows. The
table was the liar: per-connection "Downloaded" was the total divided by the
count plus a jitter per row, and every row printed the same status, so it looked
like N busy connections at any speed. It now prints the engine's own segments:
the bytes each segment has, whether it is running, and each segment's span in
the bar. With no segment detail in the list, the number columns show a dash.

The caption carries the live count ("37% name.iso - 6 conn"), taken from the
segments that are running.

Options > Connection's "Max. connections number" was a stub whose click opened a
box saying the build could not change it, so there was no way to raise the count
from the program at all. The arrows now set it, it is written through A's own
save path, and the add path passes the number to the engine instead of an empty
request.

At start the log gets one line: the saved connection count and every per-host
limit the engine remembers after a server refused connections. That line is how
a one-connection download is told apart from a slow server.

## A video link from the add-in

Clicking a download in the browser add-in used to enqueue the link and start it
at once, with no window. A video page (the add-in sends the page it came from, or
a separate sound stream) now opens the Add URL window in front with the address
filled in and nothing pressed: the quality choice and the start are his. An
ordinary file link still starts at once, as before.

## Defects he reported on v0.1.11, and where each one stands

Fixed in the tree, each one checked on a rendered window unless it says otherwise:

- The progress window's three tabs did not switch. They do now: a click on
  "Download status", "Speed Limiter" or "Options on completion" changes the
  page, and each page shows its own live value (checked by clicking each tab
  and reading the frame back).
- The progress window's connections table had a scroll bar that was only
  painted. It is real now: the thumb is as long as the visible part of the
  table, it can be dragged, and the wheel over the table moves it (checked by
  dragging the thumb: rows 1-6 became rows 7-12 and the thumb reached the
  bottom).
- The Server row printed "this computer  •  about 1 ms (near)". It now prints
  the host the file is actually served from, with a country badge taken from
  that host's own domain ending when the domain names a country (checked:
  `speed.hetzner.de` shows DE and the host name). A domain with a generic
  ending (`.com`, `.net`, `.io` and the like) names no country, so that row
  shows a globe and claims nothing. A true flag from the server's address
  would need an address-to-country lookup at run time, which this build does
  not do.
- "Add to browser…" did not copy the path. The path is written to the
  clipboard before the dialog appears.
- Options, Save to: the folder box was read-only and Browse only showed a
  message. The box takes typing, Browse opens the system folder picker, and the
  value is written into A's own setting.
- Add URL has a Save to row, and the folder is created if it does not exist.
- Minimize to the notification area leaves the program's own icon in the
  notification area and a double click brings the window back. This one is
  Windows-only and has never been run on Windows: it is compiled for that
  target but not exercised. Its right-click menu (Open Pakua / Exit) is in the
  same position. Nothing else in the list is.
- The Add URL dialog's OK sometimes did not start a download. Not reproduced
  here; it needs his `pakua-diag.log` from a run where it happened.

Still open:
- The Android tree is renamed (package `com.pakua.download`) but never built:
  no Android SDK or Gradle here, and CI does not build it.

## Defects he reported on v0.1.9, and where each one stands

Fixed and shipped in v0.1.11:
- The title bar printed Program A's engine version ("Pakua 1.0.14"), which read
  as a Pakua release. It now prints the Pakua release version the exe was built
  from (v0.1.11 shows "Pakua 0.1.11"), so the number he sees is the number on
  the release page.
- The column header ("Description") painted past the list's right border onto
  the window edge. Header text and its separators are now clipped to the list
  frame; the rest of that column is reachable by the bottom scroll bar.
- Dialogs opened wherever the window manager drops a new top-level window (top
  left of the desktop). Scheduler, Options, Add URL and the progress window now
  open centred on the main window.

Verified working in the same build:
- The bottom horizontal scroll bar did nothing in v0.1.9 because the drag code
  was not in that build. It is in v0.1.10/v0.1.11: pressing on the bar and
  dragging scrolls the columns (checked by pixel diff: the list area changes,
  `hscroll` follows the pointer).

Still open:
- The progress window's three tabs ("Download status", "Speed Limiter",
  "Options on completion") are drawn, and only the first is live. Clicking the
  other two does nothing yet.
- Minimize does not hide to the notification area, and a tray icon with
  double-click to restore does not exist yet.
- "Add URL → OK sometimes does not start" still needs his `pakua-diag.log`.
- The duplicate-link combo is still UI only (A's `Settings::duplicate_action`
  is not wired).
- The Server column shows a placeholder ("this computer • about 1 ms") instead
  of the real host and its country flag.
- `screens/*.png` are older than the current look.

## He asked for these on v0.1.11 (not started)

- **Save to must accept a folder that does not exist.** He typed a path whose
  folder was missing and the program refused it. The engine already creates the
  folder chain when a download starts (`create_dir_all` on `save_dir`), so the
  refusal is ours: the Save to page shows A's folder read-only and its Browse
  button is still an `Act::Info` stub. Needs: an editable path field, no
  existence check, and the chain created at start.
- **A save path inside the Add URL box.** Done on main: the box is now
  560x150 with a "Save to" row (path field + Browse…), empty meaning "the
  folder set in Options", and the value goes into that one `NewDownload`
  through `add_named_to`, so the engine creates the folder chain at start.
  Verified: the dialog renders at the new size, centred on the main window,
  with the row in place. NOT verified here: typing into the field and the
  Browse dialog, because the test display has no window manager (keyboard
  focus cannot be given). The field uses the same overlay pattern as the
  address box, which does work.

## The list he gave on v0.1.11 (state on main, 2026-12-07 late)

Done on main, verified in a live run:
1. The progress window's three tabs switch. Speed Limiter and Options on
   completion show the live value that belongs to them; the speed-limit control
   is not settable there yet (the engine exposes no setter through the port).
5. "Add to browser…" writes the folder path straight to the Windows clipboard
   before the message box opens, and the box shows the path if that fails.
8. The list's horizontal bar follows a drag with a quarter of the easing it had
   (one repaint per frame while dragging).

Also on main: Add URL's own Save to row (per-download folder, created at start
if missing), dialogs centred and clamped inside the main window, and the
settings bridge now carries the download folder both ways so the Save to page
can really write it.

Still open:
2. The progress window's own scroll bar (the segment table's) does not move.
3. Minimize to the notification area, double-click a tray icon to restore.
4. The Server column shows a placeholder instead of the real host and country.
6. Options "Save to" is read-only and its Browse only shows a message. The
   bridge for it exists now (EngineSettings::download_dir, applied through
   A's own save path); what is missing is the editable field and the picker.
7. "Add URL → OK sometimes does not start" still needs his `pakua-diag.log`.

## Building: Actions stopped starting (2026-12-07 late)

v0.1.12 (commit 2611495) is tagged and pushed, but GitHub created no workflow
run for it, and the two earlier v0.1.12 tag pushes both ended in
`startup_failure` with no jobs. v0.1.11 built from the same workflow minutes
earlier and nothing in `.github/` changed, so it is the repository's Actions
settings or the account's Actions minutes, not the YAML. The push token cannot
read either (403 on `actions/permissions` and on the billing endpoint). A
manual `workflow_dispatch` run of `windows-build` settles which.

Kept here so the list survives between runs. No release is built from this
file; a release only happens when the user says so.

## Coded, waiting for the user's check on Windows

- Window resize by the border and the four corners, with the resize cursors
  (cannot be tested on a virtual display with no window manager).
- Title-bar drag on the main window and on every child window.
- Add Torrent icon: B's magnet (horseshoe tilted 45 degrees, squared poles).
- Scheduler check boxes: "Start download on Pakua startup" and "Wake
  the computer to run this queue" toggle on screen (pixel diff on the box
  itself). Verified on a virtual display.
- List selection, all verified on screen with pixel diffs: click picks one,
  Ctrl+click adds and removes, Ctrl+A takes all seven, press-and-drag sweeps
  rows 0..3 and keeps them after the release.
- Options check boxes toggle on screen (first tab, first box).
- Scheduler radios: One-time / Periodic now switch the mode (the dot moves,
  the other label greys, and switching back restores the window pixel for
  pixel). Verified on screen.
- Scheduler time spinners: the up and down arrows on the start and stop
  fields move the time by a minute (11:00 PM -> 11:01 PM, 7:30 AM -> 7:31 AM),
  and the default render is unchanged. Verified on screen.
- Scheduler date combo: the "Once at" box opens a fourteen-day list starting
  today, the set day is highlighted, a pick writes it into the box and closes
  the list, and a press anywhere else only closes it. Verified on screen. The
  date is live now, so any older Scheduler shot shows a stale date.
- Scheduler power combo: opens a four-entry list (Shut down, Restart, Log off,
  Sleep - my choice of wording, needs his confirmation), a pick writes it into
  the box, and any other press only closes the list. Verified on screen.
- Scheduler "…" file button and the field beside it: coded to A's own file
  picker (rfd) on Windows, and the chosen path is painted in the field. The
  dialog itself cannot be opened off Windows, so this one is coded, not
  verified: clicking it on a virtual display leaves the window unchanged.
- Duplicate address: the Add URL OK asks "already in the download list, add it
  again under a new name?", and a duplicate that is wanted gets "name (1).ext".
- After Add URL OK the main window is shown and focused again.

## Found and fixed this pass (2026-12-07, on a virtual display)

- A click changed the state after the frame was painted, and nothing asked for
  another frame, so a selected row stayed white until the idle tick (up to
  900 ms) or the next mouse move. Fixed: any input now asks for one more
  frame. This was the reason the earlier on-screen checks kept reading a stale
  frame.
- A drag sweep was thrown away by the click its own release produces: the
  release selected only the row it ended on. Fixed and verified (rows 0..3
  stay selected after the button comes up).
- The sweep took its anchor from the previous click instead of the row the
  button went down on. Fixed.
- Ctrl+A did nothing when Ctrl was released inside the same frame; the check
  read the current modifier state instead of the key event's own. Fixed, and
  it now works with a plain `ctrl+a` tap.
- Ctrl+click replaced the selection instead of adding: the sweep on the press
  wiped it, and a fast click's release carried no modifier state. Fixed and
  verified both ways (add and remove).

## Options pages: all twelve built

Built to B's screenshots, in B's page frame (round glyph left, bold title
right-aligned, rule under it): General "Browser/System Integration", Downloads
"Default download settings", Save to "Categories, file types, folders",
Regional "Dates and times" (its radios, three combos and the example line) and
Archives "Archives and Link grabber" (its four check boxes and the destination
combo). Check boxes, every combo and every page's OK/Help answer.

Sounds "Sound settings" is built too: the Event / Sound file table with its
four event rows, and B's greyed Browse… / Play.

Accounts "Debrid service accounts" is built: the Service / Account / State table,
Add… plus the three greyed buttons, the orange experimental note, both check
boxes and B's help paragraphs.

Sites Logins is built: the Site/path - User - Passw... table, New with the
greyed Edit/Remove, the "Cookies for video sites" group with its Off / From
browser radios, the browser combo (Chrome, as in B), the Profile field and the
grey note.

Proxy / Socks is built: the two-line top box, the four radios with the
greyed Address / manual proxy fields, the protocol boxes and the greyed
Advanced / Socks... button, the network adapter combo, and the PASV box.

File types is built: the scrolling extension list with its Default button, the
no-auto sites list with its Default button, the Edit list... button and the
size field.

Connection is built: the max-connections row with its spinner, the exceptions
table with New / Delete / Edit, the Download limits box and the DNS combo with
its greyed Settings... button.

Remote control is built: the top box, Listen on and Port, the Status group,
the Paired devices table and the greyed Pair a device... / Remove buttons.

All twelve of B's Options pages are now drawn. The Connection tab was the
"Connections and Limits" screenshot (d2b8fe61), which he confirmed.

Where A has nothing behind a control, the page says so instead of pretending:
New/Edit category, Browse for the download folder, the Keys…/Edit… rows and
Test browser integration answer with a line naming what is missing.

## Open, not done

- Add URL -> OK sometimes does not start a download. Not reproduced yet; the
  first thing to look at is state left by a Stop or by a selection.
- Every toolbar button must act on the selection with a correct enabled state:
  Start, Stop, Delete and Stop All are wired; Delete Completed and the queue
  buttons still need the same treatment checked one by one.
- The duplicate-link combo in Options is still UI state only. Program A has a
  real setting behind it (`Settings::duplicate_action`, 0..3 in B's order), so
  it must be read on open and written on OK.
- The Options pages are drawn, but most controls are still page state only.
  Done: every page's own controls toggle, combos open and pick, and where A has
  no setting the control answers with a line saying so. Left: wire the pages
  that do have a real A setting behind them (Save to's folder and category
  paths, Regional's formats, the connection numbers, the proxy fields).
- The Scheduler's power-off combo: a real dropdown like the duplicate one.
- The User-Agent Edit button, if B has one on that row.
- The browser add-in: the folder is
  `%APPDATA%\Pakua\Pakua\data\extension` (no `com` level), written on
  the first normal launch. "Add to browser" (v0.1.3 and later) writes it,
  copies the path and opens the extensions page.

- Scheduler: no dead controls left. The retries field is a real text box now
  (typed into, the check box on its row still toggles from the label), verified
  on screen. The radios, the check boxes
  (including Daily and the seven day boxes), the queue list, New/Delete, both
  tabs and the five bottom buttons all take clicks now.
- `screens/01-main.png` is stale: Stop All is now enabled (black label) because
  it is wired to A's manager, and the old shot has it disabled (grey). Refresh
  the shots from the current build at the end of the pass.

- Icons: DONE in v0.1.7. Every glyph in the program (toolbar, tree and category
  icons, file-type tags, funnels, expanders, close crosses, the Options page
  heads) now draws from Google's Material Symbols Outlined font, carried inside
  the program as a 13 KB subset (Apache-2.0, see assets/README.md). Layout,
  colours and spacing are unchanged; only the glyphs changed. Old plan, kept for
  the record: take the Material Symbols font (Apache 2.0), subset
  it to the icons actually used, embed it in the crate, and draw each toolbar
  and dialog icon from its codepoint in the same 36px box and the same two
  tones. Report which icons were swapped and which have no Material
  equivalent.
  Scope, from his follow-up: EVERY glyph in the program comes from that font -
  toolbar, menus, dialog buttons and crosses, the queue and Scheduler buttons,
  the tree's category icons, the status chips, the progress window. Nothing
  hand-drawn or bespoke stays.

## Pending branding (not started, not confirmed)

- Name: the parent picked "Pakua" (Swahili for download) with an icon of a P
  holding a download arrow. The user has NOT confirmed it. Nothing is renamed
  until he does: a rename moves the exe, the installer, the window titles, the
  GitHub repo and the extension folder path. If it is confirmed it comes as its
  own task, and one decision comes with it: whether %APPDATA% moves to
  Pakua\... or stays Pakua\Pakua so the existing install, its settings
  and the loaded browser add-in keep working.
