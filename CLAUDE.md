# Parley 5250

A TN5250 terminal emulator for IBM i, written in Rust. Shown as "Parley 5250" since 2026-11-16 (D40); crates, the
`parley` command, folders, the app id and the keychain service keep the name Parley, and so do the releases.
Targets: Windows, Linux and macOS desktop only (roadmap D5).

**Scope rule:** `docs/ROADMAP.md` is the plan for Parley 5250 (the terminal; "Parley" in the docs), `docs/sql/ROADMAP.md` for Parley SQL (the SQL
window: Parley's SQL add-on and `parley-sql`), `docs/ssh/ROADMAP.md` for Parley SSH (`parley-ssh`, D41). Build what the user asks for; when choosing what comes next,
follow the roadmap's order. If a request is unclear, or would change a decision recorded in the roadmap, ask before building.

## Planning documents

| File | Holds | Rule |
|---|---|---|
| `docs/ROADMAP.md` | Vision, principles, phase status, unfinished phases, open requirements (`R-NET-1`), next free IDs. | The plan and the spec for what is not done. Implement requirements as written. |
| `docs/phases/` | One file per finished phase (`phase-NN-<slug>.md`, plus `between-phases.md`): its story, the full text of its requirements, how each was verified. | A verified requirement's row and its verification move here; a finished phase's §4 story too. |
| `docs/REQUIREMENTS.md` | Index of finished requirements: ID, title, link to the phase file. | One row per ID, added when the row moves to its phase file. |
| `docs/FEATURES.md` | Checks of requirements still in progress; links to the phase files. | Verification goes into the phase file only when the requirement is fully met, tested, and checked in the running app; record which OS. |
| `docs/DECISIONS.md` | Decisions (`D1`). | Record new decisions here. |
| `docs/PARKED.md` | What is decided not to be built now, for all three programs (D62): waiting for a user, not now, dropped; with each item's text. | Not a plan. An item comes back only when a user needs it, with the same ID. |
| `docs/IDEAS.md`, `docs/ideas/` | Ideas (`IDEA-n`) that may become requirements, one file per theme; next free ID on `IDEAS.md`'s last line. | Not a plan: new ideas go here. When one is picked, write requirements in the roadmap and mark the idea. |
| `docs/sql/` | The same layout for SQL: every `R-SQL`, the SQL probes (R-NET-8/9), the assistant switch (R-ADD-3), decisions D19–D35, D39, D52 and D66 in `sql/DECISIONS.md`. | Same rules. One sequence of numbers for both: `R-SQL` is counted on the SQL roadmap's last line; every other area, `D`, phases and `IDEA` on `docs/ROADMAP.md`'s and `docs/IDEAS.md`'s last lines, whichever product uses it. |
| `docs/ssh/` | The same layout for Parley SSH: every `R-SSH` (counted on its roadmap's last line), D41–D51, D58, D59 and D63 in `ssh/DECISIONS.md`, its ideas. | Same rules and the same shared sequence for `D`, phases and `IDEA`. |
| `docs/PRD.md`, `docs/ARCHITECTURE.md` | The product summary and the design with diagrams (`docs/images/`), for readers new to Parley. | Summaries that link IDs, not specs: update them when a phase ends or the design changes; never copy requirement text into them. |

## Working efficiently

Context is the budget; spend it on code that changes.
- Don't read the planning docs or `README.md` whole: look an ID up with `grep -rn "R-UI-14 " docs/` (or `"| D3 "`,
  a heading), then read that range. Next free IDs are the roadmap's last line (`R-SQL`: `docs/sql/ROADMAP.md`'s; `R-SSH`: `docs/ssh/ROADMAP.md`'s; ideas: the last line of `docs/IDEAS.md`).
- Source files over ~500 lines: `grep -n` the symbol, then read with offset/limit. Don't re-read a file after editing it.
- While working, run the narrowest check (`cargo test -p <crate> <filter>`); run `/verify` once at the end. Send long
  command output to a file under `target/` and grep it instead of printing it.
- `/audit-context` re-checks these files and settings for token cost and stale references.

IDs are never reused or renumbered. Reference requirement IDs in commit messages and tests.
When building something that has no requirement yet, add one to the roadmap (next free ID in its area).

## Layout

Each crate has a `CLAUDE.md` with its module map, which loads when working in that crate.

| Path | Purpose |
|---|---|
| `crates/parley-core` | Parley's UI-agnostic TN5250 engine. No UI deps, ever. Sans-I/O protocol (D4). Parley keeps no password and never signs on by itself (D16). |
| `crates/parley-sql-core` | Parley SQL's UI-agnostic engine (D20, D36), on `parley-core` only to connect, for code pages and `Password`. |
| `crates/parley-ui-egui` | Parley's UI (egui 0.38) and the look Parley SQL and Parley SSH share; never uses Parley SQL's crates (R-P-5, D36). No platform code. |
| `crates/parley-sql-ui` | Parley SQL's UI (D26, D36), on `parley-ui-egui`'s look and `parley-sql-core`. |
| `crates/parley-ssh-core` | Parley SSH's UI-agnostic engine (D41, D42, D43), on no other Parley crate. |
| `crates/parley-ssh-ui` | Parley SSH's UI (D41, D47), on `parley-ui-egui`'s look and `parley-ssh-core`. |
| `crates/parley-app` | Thin eframe launchers `parley`, `parley-sql` (D26) and `parley-ssh` (D41); the only crate that uses every program's crates. |
| `helpers/sql` | The SQL helper (D20): Java, run by the SQL add-on over JSON lines on stdin/stdout, with IBM's JTOpen (`jt400.jar`, fetched pinned by `scripts/fetch-jt400.sh`, never in git). `NOTICE.txt` and `JTOpen-LICENSE.html` ship with it. Built by `make helper` (`scripts/build-helper.sh`), which needs a JDK 11+. |
| `scripts/` | One-time dev setup per OS; `gen-ebcdic.py` regenerates the code page tables; `release.sh` (`make release-patch/minor/major`); `package-split.sh` (one `.deb` or Mac app per program, D56); `build-rsync.sh` and `fetch-rsync-windows.py` (rsync for Parley SSH's Mac app and Windows installer, pinned, R-SSH-66); `render-icons.py`; `gui-demo-host.py` a fake host with GUI selection fields and scroll bars (Phase 22, D57). |
| `deny.toml` | Dependency licence/advisory policy (`cargo deny check`). |

## Commands

Use the Makefile (`make help` lists everything). The main ones:

```sh
make verify      # fmt-check + lint + test + deny + helper: run before calling work done (= CI; needs a JDK)
make helper      # build and check the SQL helper (Java) into target/helpers
make test        # all tests; make test-core for the engines, make test-ui for the UIs, make test-sql for Parley SQL's
make coverage    # line coverage of all tests (cargo-llvm-cov) into target/coverage
make lint        # clippy -D warnings
make run         # desktop app (cargo run); sets GALLIUM_DRIVER=d3d12 under WSL
make run-sql     # Parley SQL, the SQL window on its own (CONNECTION=name signs on at once)
make run-ssh     # Parley SSH; make test-ssh for its tests
make probe HOST=pub400.com KEYS=help,reset   # a real host without the UI: prints each screen (ARGS="--macro FILE" plays a macro)
make package     # installers for this OS (docs/RELEASING.md); make release-patch|minor|major releases
```

Checking against a real IBM i: PUB400.COM is a free public one (sign-on screen without an account). Never sign on
or send credentials to it from Claude's side. Claude may probe the owner's test system only as NODEJT400, password from
`PARLEY_PASSWORD_FILE`, read-only, library NODEJT400 (D22); the host is `$PARLEY_TEST_HOST` (both set in the git-ignored
`.claude/settings.local.json`). `make probe HOST=$PARLEY_TEST_HOST ARGS="--macro FILE"` signs on with a macro whose `password` step reads the file. `PARLEY_TRACE=file` records what a host sends (inbound only).
To see the app, `cargo run -p parley-app -- HOST --screenshot target/app.ppm` saves the window after 6 s.

## Conventions

- Edition 2024, stable toolchain pinned by `rust-toolchain.toml`. Lints are workspace-wide
  (`clippy::pedantic` on, `unsafe_code` denied) — fix warnings; if a lint must be silenced use
  `#[expect(lint, reason = "...")]`. There is no `unsafe` code.
- Errors: a `thiserror` enum in the `error` module of `parley-core` (Parley SQL's in `parley-sql-core`); the UI converts
  to display strings at the edge. No `unwrap()` outside tests.
- Protocol code is tested with byte-exact fixtures: recorded host traffic or hand-built records in tests, never a
  live IBM i in `cargo test`. Cite the spec section (RFC 1205/2877, IBM 5250 Functions Reference) next to the code.
- Tests: unit tests next to the code; whole-session tests in `crates/parley-core/tests`.

## Code quality

Clippy enforces most mechanical rules. These cover what it can't check.

**KISS**
- Write the simplest code that meets the requirement. Add a trait, generic, macro or builder only when a
  second real use exists today (test fakes count). Don't add one for a phase that is still on the roadmap.
- Keep non-test code in a module under ~1000 lines; split into submodules when it grows past that.
  If a block inside a function needs a heading comment, it is a function: give it a name.

**DRY: search before you write**
- Before writing a helper, grep for an existing one. A rule that has to agree everywhere (e.g. "is this field
  input-capable?") lives in one function in `parley-core`.
- The second time you copy a block of more than ~10 lines, extract it into a function.

**State and types**
- Use enums, not `bool` pairs or magic numbers, for states, commands, orders and AID codes. In `match` on this
  workspace's own enums, list the variants rather than `_ =>` when a new variant would need a decision.

**Errors and panics**
- `expect("…")` only for real invariants, with a message that states the invariant. Never on host data.
- Data from the host is untrusted: never index a buffer at an offset taken from the data stream without a bounds
  check (`.get(i)`, not `[i]`); a malformed record is an error, not a panic.
- Don't discard a `Result` (`let _ =`, `.ok();`) unless failure is harmless, and say why in a comment.
- `parley-core` and `parley-ui-egui` never print: return the error. Only the binaries print, with a `parley:` prefix.

**Secrets**
- A type that holds passwords gets a hand-written `Debug` that hides them. Passwords never go into errors or logs,
  and trace output of host traffic must blank sign-on fields.

**Tests**
- Every bug fix comes with a test that fails without the fix. Name tests as sentences about behaviour
  and put the requirement ID in a comment or the test name.
- Test edge cases: empty and truncated records, buffer addresses at and past the screen edge, non-ASCII text (`"æøå"`).

## UI look

Parley looks like Tortuga (D12). The rules for UI code are in `.claude/rules/ui-look.md`, which loads when working in the UI crates.

## Project skills

- `/verify` — full local quality gate; run before saying work is done.
- `/audit-context` — recurring audit of these files, skills and settings for token cost and stale references.
