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
| Phase 44: snippets, easier to make and use | Planned 2026-11-25, Parley SQL only: R-SQL-106..127 ([sql/ROADMAP.md](sql/ROADMAP.md)). |

## 4. Phases

Finished phases are in [phases/](phases/), one file each.

### Later (unordered, to be planned)

The ideas still open: Insert mode and trailing blanks (IDEA-8), printer sessions (IDEA-18), a command bar (IDEA-27);
see [IDEAS.md](IDEAS.md). Decided not now: [PARKED.md](PARKED.md).

## 5. Requirements

Open requirements, in the order they are planned. The done ones are in [REQUIREMENTS.md](REQUIREMENTS.md); new
ones come from [IDEAS.md](IDEAS.md). Areas: `NET` connection and telnet, `DS` the 5250 data stream,
`EBC` character sets, `KEY` keyboard, `UI` user interface, `ADD` add-ons, `NF` non-functional. The `SQL` area, and
the SQL window's add-on switches, probes and assistant, are in [sql/ROADMAP.md](sql/ROADMAP.md).

None open.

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

Next free IDs (removed rows keep their numbers): `R-P-6` · `R-NET-12` · `R-DS-13` · `R-EBC-3` · `R-KEY-13` · `R-UI-45` · `R-ADD-4` · `R-NF-6` · `D68` · `Phase 45` (`R-SQL`: [sql/ROADMAP.md](sql/ROADMAP.md); `R-SSH`: [ssh/ROADMAP.md](ssh/ROADMAP.md); ideas: last line of IDEAS.md).
