# Parley features

> Features that are implemented **and verified**, by requirement ID. The requirements they were built to are in
> [REQUIREMENTS.md](REQUIREMENTS.md); open work and new requirements are in [ROADMAP.md](ROADMAP.md).
> Look an ID up with `grep -n` rather than reading the whole file.
> SQL (the SQL window, Parley SQL) has its own: [sql/FEATURES.md](sql/FEATURES.md).
>
> Add an entry only when the requirement is fully met, has automated tests where practical, and has
> been checked in the running app on at least one OS. Note which OSes were checked. Then move the
> requirement's row from the roadmap, and this entry, to its phase's file in [phases/](phases/), with a row in
> [REQUIREMENTS.md](REQUIREMENTS.md).

**Verified on:** Windows, macOS, Linux (desktop) and Linux under WSL2/WSLg, by the owner in the running app (2026-11-12);
Claude's checks ran on Linux/WSL2 against PUB400.COM (IBM i 7.5) and the owner's IBM i (sign-on screen only).

## In progress

- **R-UI-45..48** (Phase 45 built 2026-12-18, Linux under WSL; D68): the text size chosen or following the window,
  larger and smaller, the window taking the screen's size, and a View menu
  (`parley-ui-egui`'s `text_size.rs`; `terminal::Grid` measures the largest size that fits). **Automated** (`make
  test`): `text_size.rs` (a step is one whole point from the size shown and stops at 8 and 36; *Chosen* starts from
  the size shown, rounded; the window keeps its bars and loses the bands; a resize counts once the size stays for
  half a second, Parley's own resize and a maximised window do not), `terminal.rs` (kittest: a chosen size is drawn,
  or the largest that fits; a space the size of the screen draws it at the same size again, 24×80 and 27×132; Ctrl and
  the wheel ask a step a notch, none without Ctrl or with the setting off), `keymap.rs` (Ctrl+Shift+↑/↓ and Ctrl+0,
  Field+ and Field− keep Ctrl+Plus/Minus; Cmd+Plus/Minus/0 on a Mac), `lib.rs` (kittest: the keys step a point and the
  status bar says "Text N pt · 24 × 80" and "Text follows the window"; a larger text without room is refused and said;
  the View menu's four items, disabled on the start screen and changing the size with a session, no size buttons in the header; the
  Terminal page's Screen size group; View ▸ Fit window to screen leaves no bands; a second fit asked before the
  first is done asks for the same size). *Fixed 2026-12-18, found by the owner on WSLg:* Fit window did nothing,
  because Wayland gives egui no `inner_rect`; the window's size is now egui's whole area, measured in the same frame
  as the screen. **Seen** (Linux under WSL, Wayland, PUB400, Fit window called by a debug hook since removed): the
  window went from 1088×707 to 700×539, the screen filling it. **Open:** the owner's check in the running app: dragging the
  window's edge (the window snapping to the screen, a chosen size following the drag), the keys, Ctrl+wheel and the View
  menu, in 24×80 and 27×132, maximised and not, on Windows, macOS and Linux (a window manager may
  refuse a size: Wayland's).
- **R-UI-49** (built 2026-12-19, Linux under WSL): favourite session groups (`SessionGroup::favourite`,
  `connect::Entry::FavouriteGroup`). **Automated** (`make test`): `groups.rs` (the star is saved, an older group reads
  without one), `connect.rs` (a group's row chooses the same under Favourites and Groups), `start.rs` (kittest: the star
  lists the group before the favourite sessions and still under Groups, and takes it away again). **Open:** the owner's
  check in the running app.

## Verified

How each finished requirement was verified is in its phase file:

- [Phase 0 — Development environment](phases/phase-00-development-environment.md)
- [Phase 1 — Connect and show a screen](phases/phase-01-connect-and-show-a-screen.md)
- [Phase 2 — Saved sessions and auto sign-on](phases/phase-02-saved-sessions-and-auto-sign-on.md)
- [Phase 3 — Keyboard maps and macros](phases/phase-03-keyboard-maps-and-macros.md)
- [Phase 4 — A modern look](phases/phase-04-a-modern-look.md)
- [Phase 20 — Everyday screen work](phases/phase-20-everyday-screen-work.md)
- [Phase 21 — Protocol gaps](phases/phase-21-protocol-gaps.md)
- [Phase 24 — More settings](phases/phase-24-more-settings.md)
- [Phase 22 — GUI elements](phases/phase-22-gui-elements.md)
- [Phase 40 — More sessions at once](phases/phase-40-more-sessions-at-once.md)
- [Phase 42 — Screen history](phases/phase-42-screen-history.md)
- [Phase 43 — A start screen for many sessions](phases/phase-43-a-start-screen-for-many-sessions.md)
- [Between phases](phases/between-phases.md)
