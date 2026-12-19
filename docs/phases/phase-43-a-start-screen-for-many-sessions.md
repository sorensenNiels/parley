# Phase 43 — A start screen for many sessions

> Finished phase of Parley 5250. Open work: [../ROADMAP.md](../ROADMAP.md); index of requirements: [../REQUIREMENTS.md](../REQUIREMENTS.md).

## Story

**Status:** Done (2026-12-18), checked by the owner: R-UI-40..42 here, and Parley SQL's R-SQL-105 in [../sql/phases/phase-43-a-start-screen-for-many-connections.md](../sql/phases/phase-43-a-start-screen-for-many-connections.md).

Asked by the owner (2026-11-22, D64): Parley 5250 and Parley SQL get the start screen Parley SSH got in its Phase 41
(R-SSH-63..65): favourites marked with a star and listed first (no recent connections since D67), a search at the top that
forgives a typo and is driven by the keyboard, "All sessions" folding, and quick connect beside the list. Parley 5250
keeps its session groups on it, in a section of their own. R-UI-40..42; Parley SQL's saved connections, R-SQL-105.

Built in this order, each step tested before the next:
1. **The shared parts** (D64): Parley SSH's list rows, folding headings and the search's score move into
   `parley-ui-egui`, which Parley SSH then uses; no change in how Parley SSH looks or behaves.
2. **Parley 5250's start screen** (R-UI-40..42) on them, in place of `connect`'s cards.
3. **Parley SQL's** (R-SQL-105) on the same screen.

Checked by the owner in the running apps with their own sessions and connections.

## Requirements

| ID | Requirement |
|---|---|
| R-UI-40 | **Favourite sessions** (2026-11-22, asked by the owner; D64; as R-SSH-63). A star on each saved session's row on the start screen marks it as a favourite or not, kept with the session; the favourites are listed first, under "Favourites", and also under "All sessions", which lists every saved session. |
| R-UI-41 | **Quick connect** (2026-11-22, asked by the owner; D64; as R-SSH-11's quick connect; its recent connections removed 2026-12-18, D67). Quick connect, a card on the start screen: Host (a name or address, `host:port` for another port), a TLS switch (on at first; port 992 with TLS, 23 without, unless the host names one) and Connect; the session is not saved, its tab and title named by its address, with the default settings. No recent connections are kept or listed (D67). |
| R-UI-42 | **A start screen for many sessions** (2026-11-22, asked by the owner; D64; as R-SSH-65). Why the last connection ended is said at the top. The search field (from four saved sessions on) is under it and has the keyboard when the start screen shows; it looks in names and addresses and forgives a typo; its matches are one list, the best fits first, then the favourites; Up and Down choose one, Enter connects it, Escape empties the search. Each saved session is one line: star, name, address, Edit…, Connect. Without a search, "All sessions" and "Groups" (R-UI-31: each group's name, its sessions, Edit… and Start, R-UI-32) show their count and fold under their heading; "All sessions" is open while nothing is listed above it; under favourites (listed only while there are any) it is folded until the user opens it and stays as left, also after a restart (the owner, 2026-11-22); "Groups" is open at first. Quick connect, New session… and Session groups… (the groups dialog) are beside the list when the window is wide enough, under it when not (*changed 2026-12-19 (the owner), it was above it*). |

## Verification

- **R-UI-40, R-UI-41, R-UI-42** (Phase 43 built 2026-11-22, Linux under WSL; D64): Parley's start screen on the
  shared one in `connect` (Parley SSH's list rows and folding headings moved to `connect/list`, its search score to
  `fuzzy`), Parley's side in `start.rs`; `Profile::favourite` and `all_sessions_open` (recent connections removed 2026-12-18, D67).
  **Automated** (`make test`): `connect`'s unit tests (the search over names and addresses, a typo forgiven, the
  favourites first on equal fits, `æøå`; what a click in each kind of row chooses; quick connect's `host:port`, IPv6
  and bad ports), `start`'s (TLS's or telnet's port, named by its address) and kittest tests (the star and
  Favourites; All sessions open with nothing above it, folded under a favourite, opened and kept; quick connect to a local port, unsaved and
  not listed, no Recent; the search with the keyboard, Down and Enter connecting the second match;
  Groups with Start and Session groups…). Seen once in a screenshot of the running app (Linux under WSL, dark, two
  saved sessions, before All sessions opened with nothing above it): quick connect beside the list. **Open:** the owner's check with their own sessions.

- **Checked in the running app** by the owner, who marked it done (2026-12-18; the operating system was not named).
