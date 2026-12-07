# Open defects and what is still unwired

Kept here so the list survives between runs. No release is built from this
file; a release only happens when the user says so.

## Coded, waiting for the user's check on Windows

- Window resize by the border and the four corners, with the resize cursors
  (cannot be tested on a virtual display with no window manager).
- Title-bar drag on the main window and on every child window.
- Add Torrent icon: B's magnet (horseshoe tilted 45 degrees, squared poles).
- Scheduler check boxes: they keep state and each row toggles. Coded, the
  click test has not been re-run since the handler was added.
- List selection: click picks one, Ctrl adds/removes, press-and-drag sweeps a
  range and drops rows on the way back, Ctrl+A takes all. Coded, the on-screen
  check is still owed (the first colour probe was wrong).
- Duplicate address: the Add URL OK asks "already in the download list, add it
  again under a new name?", and a duplicate that is wanted gets "name (1).ext".
- After Add URL OK the main window is shown and focused again.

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
- The Scheduler's power-off combo: a real dropdown like the duplicate one.
- The User-Agent Edit button, if B has one on that row.
- The browser add-in: the folder is
  `%APPDATA%\Pakua\Pakua\data\extension` (no `com` level), written on
  the first normal launch. "Add to browser" (v0.1.3 and later) writes it,
  copies the path and opens the extensions page.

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
