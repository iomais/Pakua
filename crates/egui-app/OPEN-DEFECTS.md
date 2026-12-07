# Open defects and what is still unwired

Kept here so the list survives between runs. No release is built from this
file; a release only happens when the user says so.

## Coded, waiting for the user's check on Windows

- Window resize by the border and the four corners, with the resize cursors
  (cannot be tested on a virtual display with no window manager).
- Title-bar drag on the main window and on every child window.
- Add Torrent icon: B's magnet (horseshoe tilted 45 degrees, squared poles).
- Scheduler check boxes: "Start download on Pakua Download startup" and "Wake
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

## Options pages: three built, eight waiting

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

All twelve of B's Options pages are now drawn.
(Connection has no screenshot from him yet, so it waits.)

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
- The eleven Options tabs: General, File types, Save to, Connection,
  Proxy/Socks, Regional, Archives, then Sounds, Sites Logins, Accounts,
  Remote. For every control: wired to a real A setting, painted disabled with
  a one-line reason, or absent because B does not have it.
  The tab strip itself works (a click switches the page, verified on screen);
  every one of those pages still shows a one-line note. BLOCKED on a
  reference: I have no layout for those pages, and the repository has no
  per-page screenshots. Either the user sends shots of B's Options tabs, or he
  accepts that each page is laid out in B's own style from A's real settings.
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

- Icons: he sent https://fonts.google.com/icons with no words - the toolbar
  and dialog glyphs should be Material Symbols / Material Icons instead of the
  hand-drawn shapes. Layout, colours and spacing stay exactly as they are; only
  the glyphs change. Plan: take the Material Symbols font (Apache 2.0), subset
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
