# Phase 42 — Screen history

> Finished phase of Parley 5250. Open work: [../ROADMAP.md](../ROADMAP.md); index of requirements: [../REQUIREMENTS.md](../REQUIREMENTS.md).

## Story

**Status:** Done (2026-12-18), checked by the owner: R-UI-37..39.

From IDEA-21 (the owner, 2026-11-21, D60; planned with D61): page back through the screens a session has shown,
read-only, to find, copy or save what was on one, for instance a job's message gone after the next Enter, or a list
the program has since moved past. R-UI-37..39.

Built in this order, each step tested and seen in the running app before the next:
1. **Screens kept** (R-UI-37): `parley-core` keeps a copy of the screen when the keyboard unlocks, with non-display
   fields blanked, in a history of its own (`session/history`), tested with records as the rest of the engine.
2. **The history view** (R-UI-38): the screen widget draws a kept screen read-only in place of the live one, under the
   history's bar, with the keys, find, selection and copy; the drawing is split from the live session's input so both
   use it.
3. **Saving a screen and the setting** (R-UI-39): text and HTML, the launcher's file window, and how many are kept.

Checked by the owner against PUB400's sign-on screen (no account: the password field shows the history's blanking)
and their own system.

## Requirements

| ID | Requirement |
|---|---|
| R-UI-37 | **Screens kept** (2026-11-21, IDEA-21, D60, D61). Each time the host has written and unlocks the keyboard, the session keeps a copy of the screen: its text, attributes, extended attributes and GUI windows, the cursor's place and when it came; the same screen as the last one kept is not kept again. Non-display fields and other non-display text are blanked in the copy, so a password never reaches the history. The newest screens are kept, as many as the setting says (R-UI-39, 50 by default), in memory only: the history lasts while the session's tab is open, across a reconnect, and is gone when the tab closes. |
| R-UI-38 | **The history view** (2026-11-21, D60, D61). Ctrl+Page Up (remappable, in the shortcut sheet and the Edit menu as Screen history, beside Find) shows the screen before the live one in its place, read-only, under a bar: "Screen 12 of 50 · 10:42:13", ‹ and ›, and Back to live. Ctrl+Page Up goes further back and Ctrl+Page Down forward; past the newest, and with Esc or Back to live, the live screen returns with the cursor where it was. While the history is open no key reaches the host and the status bar says History; the host's new screens are kept without moving the view, and the bar says how many came. Find (Ctrl+F, R-UI-20's bar) searches the screen shown, a selection and Ctrl+C or Ctrl+T copy from it, and hotspots are not offered. With no screen kept yet, Ctrl+Page Up says so in the status bar. |
| R-UI-39 | **Saving a screen, and how many are kept** (2026-11-21, D60, D61). The history's bar has Save…: the screen shown, as text (its rows, trailing blanks cut, UTF-8) or as HTML (one file of its own: the screen in the session's colour scheme and font family, each attribute's colour, underline, reverse and column separators as drawn, the session's name and when the screen came in its title), through the launcher's file window. Settings ▸ Terminal ▸ Screens kept: 10 to 500, 50 by default; lowering it drops the oldest at once. |

## Verification

- **R-UI-37** (step 1 of Phase 42 built 2026-11-21, Linux under WSL; D61): screens kept in the engine
  (`parley-core`'s `session/history.rs`). **Automated** (`make test`): the same screen twice is kept once, the oldest
  go past the limit, and the limit stays within 10 to 500; text after a non-display attribute is blanked in the copy
  and looks the same; on a whole session (`tests/session.rs`) the sign-on screen is kept with the cursor's place, a
  write that leaves the keyboard locked keeps nothing and its unlock keeps the screen with "æøå"; a typed password
  is in the live screen but in no kept screen; the history and its limit go over to the session that replaces it.
  The setting (R-UI-39) is given to the session in front each frame.

- **R-UI-38** (step 2 of Phase 42 built 2026-11-21, Linux under WSL; D61): the history view. Screen history is in the
  Edit menu beside Find (Parley has no View menu). **Automated** (`make test`): `parley-ui-egui`'s
  `terminal/history.rs` (the view opens on the screen before the live one and stays on it as new screens come, the
  oldest is as far back as it goes and past the newest is live, a shown screen dropped from the history becomes the
  oldest, the bar's text and its buttons, kittest), `terminal.rs` (kittest: Ctrl+Page Up shows the screen before,
  typed keys and Enter send nothing, a new screen with "æøå" is counted without moving the view, Copy takes the shown
  screen, Ctrl+Page Down goes forward and Esc goes back to live without sending Attention; with no screen kept the
  status bar says so for a while; Find counts on the shown screen; the history goes on after a reconnect to the same
  session only). **To check in the running app**: the bar and the status bar in light and dark, a selection and
  Ctrl+T on a kept screen, a reconnect (R-NET-10) keeping the history, and PUB400's sign-on screen with its password
  field blank in the history.

- **R-UI-39** (step 3 of Phase 42 built 2026-11-21, Linux under WSL; D61): the history bar's Save… and Settings ▸
  Terminal ▸ Screens kept. **Automated** (`make test`): `parley-ui-egui`'s `terminal/save.rs` (text has every row with
  its trailing blanks cut, "æøå" kept; HTML is one file with the title escaped, the font, reverse image as a
  background in the scheme's colours, a column-separator field marked, a line per row, no script; `.html`/`.htm`
  ask for HTML, anything else for text), `terminal/history.rs` (kittest: the bar's Save…), `lib.rs` (kittest: the
  Terminal page shows Screens kept at 50; settings saved before it read as 50), `parley-app`'s `helpers.rs` (the
  file is written as HTML or text as its name ends, a missing folder is an error). **To check in the running app**:
  the file window on Linux, Windows and macOS, both files opened (the HTML in a browser, in a dark and a light
  scheme), the status bar saying where the file went, and lowering Screens kept dropping the oldest at once.

- **Checked in the running app** by the owner, who marked it done (2026-12-18; the operating system was not named).
