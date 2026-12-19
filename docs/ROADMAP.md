# Parley roadmap

> The plan, and the spec for everything that is not done yet. Finished phases, with the text of their
> requirements and how each was verified, are in [phases/](phases/); [REQUIREMENTS.md](REQUIREMENTS.md) is the index of finished IDs.
> Look things up with `grep -n` (an ID such as `"R-NET-1 "`, `"| D3 "` or a heading) rather than reading the whole file.

**Status of this document:** first written 2026-11-12; cleaned up for the final push on 2026-11-21 (D62). Open:
the owner's checks of Phase 22 and Phase 42, then the ideas still open ([IDEAS.md](IDEAS.md)). What is decided not
to be built now is in [PARKED.md](PARKED.md).

## 1. Vision

Parley 5250 (called Parley until 2026-11-16, D40) is a fast, modern TN5250 terminal emulator for IBM i, written in Rust. It is a desktop app for Windows, Linux and
macOS from one code base, starts instantly, and feels at home for people who use green screens all day, with a
modern take on what surrounds the screen: sessions, keyboard mapping, copy and paste, and scripting.

**Parley SQL**, the SQL window for IBM i (Parley's SQL add-on and the program `parley-sql`), has a plan of its own:
[sql/ROADMAP.md](sql/ROADMAP.md). The two share this repository, the principles below and one sequence of IDs
(see §8).

**Parley SSH**, an SSH client in the same look that does what PuTTY does and then more (D41), has its plan in
[ssh/ROADMAP.md](ssh/ROADMAP.md).

## 2. Product principles

| ID | Principle |
|---|---|
| R-P-1 | **Keyboard first.** Every 5250 function key and action is reachable from the keyboard, with mappings people know from existing emulators. |
| R-P-2 | **Correct before clever.** The 5250 data stream is implemented to IBM's specification and tested against recorded host traffic. |
| R-P-3 | **Secure by default.** TLS (port 992) is the default for new sessions; Parley never stores a password and never signs on by itself (R-NET-7, D16). |
| R-P-4 | **One engine.** All protocol logic lives in `parley-core`, with no UI or platform code, so it can be tested on its own. *Exception (D20, 2026-11-13): the SQL add-on runs its database work in a Java helper with IBM's JTOpen; Parley's side of it, the helper's protocol, is in `parley-core`.* *Changed by D36 (2026-11-15): Parley SQL's engine is `parley-sql-core`, beside `parley-core`, held to the same rule.* |
| R-P-5 | **Two programs, apart in the code** (2026-11-15, asked by the owner; D36). Parley (the terminal) and Parley SQL are separate crates: `parley-core` and `parley-ui-egui` are Parley's and never depend on `parley-sql-core` or `parley-sql-ui`; Parley SQL builds on Parley's engine only to connect and for code pages, and on its UI only for the shared look (theme, dialogs, icons, the settings frame). Each program keeps its own settings type in its own storage. `cargo deny` (`make verify`) fails a build that breaks this. |

## 3. Status

| Phase | State |
|---|---|
| [Phase 0: development environment](phases/phase-00-development-environment.md) | Done (2026-11-12). |
| [Phase 1: connect and show a screen](phases/phase-01-connect-and-show-a-screen.md) | Done (2026-11-12). |
| [Phase 2: saved sessions and auto sign-on](phases/phase-02-saved-sessions-and-auto-sign-on.md) | Done (2026-11-12); auto sign-on removed again in Phase 3 (D16). |
| [Phase 3: keyboard maps and macros](phases/phase-03-keyboard-maps-and-macros.md) | Done (2026-11-12; R-KEY-5..7 on 2026-11-15). |
| [Phase 4: a modern look](phases/phase-04-a-modern-look.md) | Done (2026-11-15). |
| Phases 5–19, 23, 25: SQL | [sql/ROADMAP.md](sql/ROADMAP.md). |
| [Phase 20: everyday screen work](phases/phase-20-everyday-screen-work.md) | Done (2026-11-15). |
| [Phase 21: protocol gaps](phases/phase-21-protocol-gaps.md) | Done (2026-11-16). |
| [Phase 24: more settings](phases/phase-24-more-settings.md) | Done (2026-11-16). |
| [Phase 40: more sessions at once](phases/phase-40-more-sessions-at-once.md) | Done (2026-11-17). |
| Phases 26–39, 41: SSH | [ssh/ROADMAP.md](ssh/ROADMAP.md). |
| [Phase 22: GUI elements (beta)](phases/phase-22-gui-elements.md) | Done (2026-12-18); stays a beta switch (D60). |
| [Phase 42: screen history](phases/phase-42-screen-history.md) | Done (2026-12-18). |
| [Phase 43: a start screen for many sessions](phases/phase-43-a-start-screen-for-many-sessions.md) | Done (2026-12-18); Parley SQL's R-SQL-105 in [sql/phases/](sql/phases/phase-43-a-start-screen-for-many-connections.md). |
| Phase 45: the text size, made easy | Built 2026-12-18 (D68): R-UI-45..48; the owner's checks in the running app are open ([FEATURES.md](FEATURES.md)). |
| Phase 44: snippets, easier to make and use | Planned 2026-11-25, Parley SQL only: R-SQL-106..127 ([sql/ROADMAP.md](sql/ROADMAP.md)). |

## 4. Phases

Finished phases are in [phases/](phases/), one file each.

### Phase 45 — the text size, made easy

From IDEA-76..78 (the owner, 2026-12-18: resizing the window and the text together could be easier; D68). Today the
5250 text always follows the window: the user never chooses its size, it jumps while the window's edge is dragged,
and the space the screen does not need is left as empty bands. The user may now choose the size, with keys, the mouse
wheel or a View menu, and the window can take the screen's size so no bands are left; each of
these behaviours is a setting, so a user who likes today's way keeps it. R-UI-45..48.

Built in this order, each step tested before the next:
1. **The size chosen or following the window** (R-UI-45): `terminal::Grid` draws at a chosen size, or the largest
   that fits as today; the setting and Settings ▸ Terminal ▸ Screen size.
2. **The window takes the screen's size** (R-UI-47): after a resize ends, on Fit window to screen, and after a size
   change.
3. **Zoom** (R-UI-46): the functions and keys, Ctrl+mouse wheel, the status bar's note.
4. **The View menu** (R-UI-48).

Checked by the owner in the running app on their own sessions: dragging the window's edge, the keys, the wheel and
the View menu, in 24×80 and 27×132, maximised and not.

### Later (unordered, to be planned)

The ideas still open: Insert mode and trailing blanks (IDEA-8), printer sessions (IDEA-18), a command bar (IDEA-27);
see [IDEAS.md](IDEAS.md). Decided not now: [PARKED.md](PARKED.md).

## 5. Requirements

Open requirements, in the order they are planned. The done ones are in [REQUIREMENTS.md](REQUIREMENTS.md); new
ones come from [IDEAS.md](IDEAS.md). Areas: `NET` connection and telnet, `DS` the 5250 data stream,
`EBC` character sets, `KEY` keyboard, `UI` user interface, `ADD` add-ons, `NF` non-functional. The `SQL` area, and
the SQL window's add-on switches, probes and assistant, are in [sql/ROADMAP.md](sql/ROADMAP.md).

| ID | Requirement | Phase |
|---|---|---|
| R-UI-45 | **The text size: chosen, or following the window** (2026-12-18, IDEA-76, D68; *changes R-UI-1's "scales with the window": now one of two ways*). Settings ▸ Terminal gets a group "Screen size", and its "Text size" is *Follows the window* (the default, as today: the largest size that fits the space, in half-point steps) or *Chosen*, with a size of 8 to 36 points in whole points (14 at first; choosing *Chosen* starts from the size shown, rounded). At a chosen size the screen is drawn at that size; when the space is too small for it, at the largest that fits, so the screen is never cut; when it is larger, centred as today. One size for every session; the hint "The font's size follows the window" goes. | 45 |
| R-UI-46 | **Larger and smaller text** (2026-12-18, IDEA-77, D68). Three bindable functions (R-KEY-2), listed under Parley 5250 in Settings ▸ Keyboard and the shortcut sheet: `text-larger` (Ctrl+Shift+↑ in the Default map), `text-smaller` (Ctrl+Shift+↓) and `text-follows-window` (Ctrl+0); on macOS, Cmd+Plus (or Cmd+=), Cmd+Minus and Cmd+0 do the same and cannot be rebound (as Cmd+C copies). Larger and smaller go one point from the size shown and make the text size *Chosen* (R-UI-45), kept as the setting; at 8 or 36, or when the window cannot grow for a larger size (R-UI-47, or its setting off and the space full), nothing changes and the status bar says why. Text follows the window sets *Follows the window*. Holding Ctrl (Cmd on macOS) while turning the mouse wheel over the screen does larger and smaller, one step a notch; a setting "Ctrl+mouse wheel changes the text size" (Settings ▸ Terminal ▸ Screen size, on by default) turns that off. After each, the status bar says the size and the screen's size for two seconds ("Text 16 pt · 24 × 80", or "Text follows the window · 15.5 pt"). Not while a dialog is open; the keys reach no host. | 45 |
| R-UI-47 | **The window takes the screen's size** (2026-12-18, IDEA-78, D68). A setting "Window fits the screen" (Settings ▸ Terminal ▸ Screen size, on by default): when the user stops resizing the window (no change for half a second), the window takes the size at which the screen fills the space left by the header, tab bar, bars and status bar, with no bands: following the window, at the size that space gives; at a chosen size, the chosen size becomes the largest that fits the new window, so dragging an edge chooses the size. After a size change (R-UI-46) and when the setting is turned on, the window takes the screen's size the same way, up to the display's size (a larger text is then refused, R-UI-46). View ▸ Fit window to screen (a bindable function `fit-window`, no key in the Default map) does it once, also with the setting off. Never while the window is maximised or full screen, nor on the start screen; a window manager that refuses the size is left as it is. | 45 |
| R-UI-48 | **A View menu** (2026-12-18, D68; *changes R-UI-15's menus and R-UI-27's "No View menu": File, Edit, View, Tools; the shortcut sheet still opens only with its key*). A View menu after Edit: Larger text, Smaller text, Text follows the window (ticked while it does) and Fit window to screen, each with its icon and key (R-UI-15), disabled on the start screen. *No size buttons in the header (the owner, 2026-12-18): the View menu is the place for them.* | 45 |
| R-UI-49 | **Favourite session groups** (2026-12-19, asked by the owner; extends R-UI-40 to R-UI-31's groups). A star on each row under "Groups" on the start screen marks the group as a favourite or not, kept with the group (a group saved before this has none). The favourite groups are listed first under "Favourites", before the favourite sessions, each in its own list's order, and also under "Groups". Under Favourites a group's line starts with "Group ·" before its sessions; Start and Edit… do as under Groups. A favourite group alone shows Favourites, so "All sessions" folds under it (R-UI-42). The search still finds sessions only. Parley 5250 only. | Between phases |

## 6. Ideas

Ideas that might become requirements later are in [IDEAS.md](IDEAS.md) (`IDEA-n`, with their own next free ID).

## 7. Decisions

The decisions, with the question, the choice and the alternatives, are in [DECISIONS.md](DECISIONS.md).

## 8. How to change this roadmap

- New work gets a requirement in §5 with the next free ID of its area; IDs are never reused or renumbered.
- While a requirement is built, how it is checked goes under "In progress" in [FEATURES.md](FEATURES.md).
- A requirement that is implemented, tested and checked in the running app moves, with its full row and how it
  was verified, to its phase's file in [phases/](phases/) (`phases/between-phases.md` if no phase names it), and
  gets an index row (ID, title, phase) in [REQUIREMENTS.md](REQUIREMENTS.md).
- When a phase is finished, its story (its §4 section and §3 state) moves to a new file
  `phases/phase-NN-<slug>.md`, and its §3 row links to it.
- A choice that future work must respect becomes a decision in [DECISIONS.md](DECISIONS.md).
- An idea is not a plan: it goes in [IDEAS.md](IDEAS.md) (by theme in [ideas/](ideas/)) until it is picked, then becomes requirements here.
- What is decided not to be built now, an idea or a requirement, moves with its text to [PARKED.md](PARKED.md) (D62).
- **One sequence of IDs for all roadmaps.** Parley SQL keeps its own `R-SQL` counter and Parley SSH its `R-SSH`; every other area, decisions
  (`D`), phases and ideas (`IDEA`, in [IDEAS.md](IDEAS.md)) take their next number here, whichever roadmap uses it,
  so a number never means two things.

Next free IDs (removed rows keep their numbers): `R-P-6` · `R-NET-12` · `R-DS-13` · `R-EBC-3` · `R-KEY-13` · `R-UI-50` · `R-ADD-4` · `R-NF-6` · `D69` · `Phase 46` (`R-SQL`: [sql/ROADMAP.md](sql/ROADMAP.md); `R-SSH`: [ssh/ROADMAP.md](ssh/ROADMAP.md); ideas: last line of IDEAS.md).
