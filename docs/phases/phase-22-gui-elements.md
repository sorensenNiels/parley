# Phase 22 — GUI elements

> Finished phase of Parley 5250. Open work: [../ROADMAP.md](../ROADMAP.md); index of requirements: [../REQUIREMENTS.md](../REQUIREMENTS.md).

## Story

**Status:** Done (2026-12-18), checked by the owner: R-DS-10..12. The GUI stays behind its beta switch (D60).

From IDEA-5 (the owner, 2026-11-15): IBM i's GUI-like 5250 (enhanced user interface level 1) draws pop-up windows,
menus, radio buttons, check boxes, push buttons and scroll bars. A display that claims it gets all of them, so
Parley claims it only behind a session switch, off by default, while it is built in steps (D38): windows (R-DS-10),
selection fields and the mouse (R-DS-11), scroll bars, Write Data and mouse buttons (R-DS-12). Each step is checked on DKSOFT00 with a trace and a
macro the owner runs.

**History.** Paused on 2026-11-15, when the owner's IBM i never sent a GUI structured field whatever the query reply
claimed (see R-DS-10's entry in [FEATURES.md](FEATURES.md)); resumed on 2026-11-20 (D57), with R-DS-11 and R-DS-12
built from the manual and tested with records built by hand from it. Once R-DS-10..12 are checked in the running app
the phase is done and the GUI stays a beta switch; nothing more unless a user asks (D60, [PARKED.md](PARKED.md)).

## Requirements

| ID | Requirement |
|---|---|
| R-DS-10 | **GUI windows, behind a switch** (2026-11-15, from IDEA-5; D38, D57; SC30-3533-04 §15.6.13.1–4). A session setting "GUI elements (beta)", off by default; when on, the query reply claims what tn5250j's enhanced mode claims: GUI-like characters, enhanced user interface level 1 and Write Error Code to Window (device capability byte 4 bits 5–7) and level 3 (byte 5 bit 4), in a 64-byte reply (with level 1 alone, DKSOFT00 sent no windows); the pointer device (byte 4 bit 4) waits for R-DS-11. Write to Display Structured Field (WDSF) then carries out Create Window (X'51': a window of the given depth and width at the current address, with its border and optional title as the border and title minor structures say, drawn as a framed panel over the screen; the cursor kept inside when its flag says so; up to 128 windows, one of the same place and size replacing the other), Unrestricted Window Cursor Movement (X'52'), Remove GUI Window (X'59') and Remove All GUI Constructs (X'5F'); Clear Unit, Clear Unit Alternate and Restore Screen remove them too. Text written inside a window shows in it. Off, nothing changes. |
| R-DS-11 | **GUI selection fields and the mouse** (2026-11-15, from IDEA-5; D38; *details 2026-11-20, D57: from IBM i's own bytes in IBM's TRC5250 traces and the names Wireshark and other emulators took from the manual, which was not at hand*; SC30-3533-04 §15.6.13.5–6). With the switch on, the query reply also claims a pointer device (byte 4 bit 4). Define Selection Field (X'50') defines an input field at the current address: a menu bar, radio buttons (single choice), check boxes (multiple choice), single and multiple choice lists and pull-downs, and push buttons, with their choices' text, state (bits B'10' selected and B'11' not available, as IBM i's menu bar bytes show), mnemonic and AID, and the colours of the presentation minor structure; only the minor structures meant for a GUI display count, and a field meant only for a display without a mouse is skipped. Choices are written into the screen, `columns` to a row (a menu bar in one row, a new one where a choice says), each as its state's attribute, an indicator (`/` selected, `_` not) or a push button's blanks, the text and a normal attribute; Parley draws radio buttons, check boxes, push-button boxes and mnemonic underlines over them. On a choice the cursor keys go to the next choice (or send the choice's Roll AID when it asks), Space or `/` selects (a check box toggles), a mnemonic selects its choice, Enter on a menu bar or push button selects it, and a click selects; a choice's own AID, or Enter for an auto-enter field, then goes to the host. The read commands send the field with the others in address order: one choice as its number plus X'1F' in two bytes (X'0000' for none), several as X'F1' or X'00' a choice. Selected choices go back when the keyboard unlocks if the field asks. Remove GUI Selection Field (X'58') blanks it; clearing the format table, Remove All GUI Constructs and removing the window it is in forget it. |
| R-DS-12 | **GUI scroll bars, Write Data and mouse buttons** (2026-11-15, from IDEA-5; D38; *details 2026-11-20, D57, as R-DS-11*; SC30-3533-04 §15.6.13.7–10). With the switch on, the query reply also claims enhanced user interface level 2 (byte 5 bit 0). Define Scroll Bar Field (X'53'): a vertical or horizontal bar of the given size at the current address, with the rows to scroll through and the slider's position, drawn with arrows; a click on an arrow moves it one row, beside the slider a page, and dragging the slider anywhere; then Roll Down (back) or Roll Up (on) goes to the host, and the read commands send the new position in four bytes at the bar's address (what IBM i expects back was in no source at hand). Remove GUI Scroll Bar Field (X'5B'). Write Data (X'54') puts its data into the entry field at the current address. Programmable Mouse Buttons (X'55'): each definition's event (left, right or middle pressed, released or double-clicked, with Shift or not), or two events, sends its AID, moving the cursor to the mouse first if it says; the click then does nothing else. |

## Verification

- **R-DS-10** (2026-11-15): GUI windows behind the session switch "GUI elements (beta)" (D38). **Automated** (`make
  test`): a window is written as the 5494 writes it (border attribute and characters, centred title `Æble`, cleared
  inside) and kept; removing it puts back what it covered and frees the cursor; Remove All and Clear Unit take every
  window away; one that does not fit is refused, one at the same place and size replaces the other; a long title is
  cut and a right footer sits right; on a whole session WDSF Create Window draws it only with the switch on, keeps
  the cursor inside, Remove GUI Window takes it away, and the query reply's byte 4 is X'0E' only with the switch on;
  the UI's frame covers the border characters but not the title; the session dialog saves the switch.
  **First try on DKSOFT00** (the owner, switch on, tour macro, `PARLEY_TRACE`): the host asked the query but sent
  no WDSF at all with byte 4 = X'0E' in a 58-byte reply. The reply now claims what tn5250j's enhanced mode claims
  (byte 4 X'07', byte 5 X'08' level 3, 64 bytes); two more tries, the second on a device created fresh by that
  reply (PARLYGUI, 3477 FC), and the host still sent no WDSF. **Not seen live**: Phase 22 is paused until IBM i's
  rules for the enhanced interface are known (ROADMAP §4). The switch was then taken out of the session dialog
  and is no longer stored (D38); window frames come from R-UI-26 instead. *Resumed 2026-11-20 (D57)*: the switch is
  back and stored; to be checked in the running app with `scripts/gui-demo-host.py` once it sends a window.

- **R-DS-11, R-DS-12** (built 2026-11-20, Linux under WSL; D57): GUI selection fields and the mouse; scroll bars,
  Write Data and programmable mouse buttons, behind the session switch "GUI elements (beta)", which is back in the
  session dialog and stored. **Automated** (`make test`): `parley-core`'s `screen/selection.rs` (radio buttons, check
  boxes and a menu bar laid out and written, selecting and its reply bytes, a field or scroll bar that does not fit,
  removing and clearing, a slider kept inside), `session/mouse.rs` (the event codes), `tests/gui.rs` with IBM i's own
  bytes where published (a host's radio buttons chosen with Down and Space and sent as X'0021'; IBM i's menu bar
  clicked and a mnemonic, sent as X'0023' and X'0021'; IBM i's push buttons by mnemonic as X'0022', Enter, and the
  Roll Right AID; Remove GUI Selection Field; a field only for displays without a mouse skipped; a choice not
  available; a field cut short; a scroll bar moved and sent with Roll Up, one past the bottom, removed; Write Data
  with æøå; one- and two-event mouse buttons; nothing without the switch), `tests/session.rs` (the query reply's
  pointer device and level 2; the switch stored), `parley-ui-egui`'s `terminal.rs` (kittest: a click on a radio
  button; a scroll bar's arrow; its slider dragged to the end without selecting), `terminal/gui.rs` (arrows, pages
  and drags), `lib.rs` (the session dialog's switch). **Seen** (`--screenshot`, Linux under WSL, a fake host sending a
  menu bar, radio buttons, check boxes, a list with a scroll bar and push buttons: `scripts/gui-demo-host.py`).
  **To check in the running app**: choosing with keys, mnemonics and clicks, the scroll bar's arrows and slider, and
  what the fake host prints that Parley sent. Not seen from a real IBM i (D57).

- **Checked in the running app** by the owner, who marked it done (2026-12-18; the operating system was not named).
