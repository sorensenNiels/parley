# Phase 43 — A start screen for many connections

> Finished phase of Parley SQL. Open work: [../ROADMAP.md](../ROADMAP.md); index of requirements: [../REQUIREMENTS.md](../REQUIREMENTS.md).

## Story

**Status:** Done (2026-12-18), checked by the owner: R-SQL-105.

Parley SQL's part of Phase 43, built with Parley 5250's (D64): its saved connections on the start screen Parley 5250
and Parley SSH share. The phase's story and Parley 5250's requirements: [../../phases/phase-43-a-start-screen-for-many-sessions.md](../../phases/phase-43-a-start-screen-for-many-sessions.md).

## Requirements

| ID | Requirement |
|---|---|
| R-SQL-105 | **A start screen for many connections** (2026-11-22, asked by the owner; D64; as R-UI-40..42 for Parley 5250's sessions). Parley SQL's start screen lists the saved connections as Parley 5250's lists its sessions: a star marks a favourite, kept with the connection, and "Favourites" lists them first, only while there are any; no recent connections (D67, 2026-12-18); the search (from four saved connections on) with the keyboard, Up, Down, Enter and Escape; "All connections" open while nothing is listed above it, else folding, kept as left. Quick connect beside the list (under it when the window is narrow; *changed 2026-12-19 (the owner), it was above it*): Host, a TLS switch (on at first) and Connect, a connection not saved, named by its host, its user asked at sign-on. No groups. |

## Verification

- **R-SQL-105** (Phase 43 built 2026-11-22, Linux under WSL, tests only; D64): Parley SQL's start screen on
  Parley's shared one (`app/start.rs`); `SqlConnection::favourite` and
  `all_connections_open` (recent connections removed 2026-12-18, D67). **Automated** (`make test`): kittest tests for
  the star, Favourites (none listed without one) and All
  connections open with nothing above it, then folding and kept; no Recent; quick connect refusing a port; no
  groups. **Open:** seen in the running app, and the owner's check.

- **Checked in the running app** by the owner, who marked it done (2026-12-18; the operating system was not named).
