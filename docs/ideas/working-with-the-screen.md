# Ideas: Working with the screen

> One theme of [../IDEAS.md](../IDEAS.md), where the next free number is.

| ID | Idea |
|---|---|
| IDEA-21 | *(Picked 2026-11-21 for Phase 42: → R-UI-37..39, D60, D61.)* Screen history: keep the last screens of the session (as D7 keeps saved screens) and let the user page back through them read-only, search them, and copy from them; export a screen as text or HTML. |
| IDEA-76 | **Window follows the font** (the owner, 2026-12-18: resizing the window and the font together could be easier). Today the font follows the window (the largest that fits, `terminal::Grid::fit`), so the user never chooses a size, the text jumps in half-point steps while dragging, and empty bands are left on two sides. A setting "Screen size": *Fit to window* (as today) or *Fixed font size*, where the user picks the size and the window is sized to fit the screen exactly, header and status bar included. |
| IDEA-77 | **Zoom keys**: Ctrl+`+`, Ctrl+`-` and Ctrl+`0` (and Ctrl+mouse wheel over the screen) make the 5250 font one step larger or smaller, or go back to fitting the window; the window grows or shrinks with it while it fits on the display (IDEA-76), and the status bar shows the size for a moment ("16 pt · 24×80"). Remappable, in the shortcut sheet. |
| IDEA-78 | **Snap the window to the screen**: when a drag of the window's edge ends, the window takes the size where the 5250 screen fills it at the font that was chosen, with no empty bands; View ▸ Fit window to screen does the same at any time. Off while maximised or full screen. |
| IDEA-79 | **Size presets** in View ▸ Window size: Small, Medium, Large and Fill the display (12, 14, 18 pt and the largest that fits), each sizing the window to the screen as IDEA-78 does; the one in use ticked. |
| IDEA-80 | **Full screen** (F11, View ▸ Full screen): the 5250 screen alone on the display, the largest font that fits, with no header or tab bar and a thin status bar; moving the pointer to the top edge shows the header, and Esc is left for the host (F11 again leaves). |
| IDEA-81 | **Keep the font size for 27×132**: when the host switches to 27×132 (and back), grow the window to keep the font size the user had, as far as the display allows, rather than shrinking the text; a setting, since some prefer the window to stay put. |
| IDEA-82 | **Each saved session remembers its window**: the size and place of its window, or its font size (IDEA-76), kept with the session, so a session opened in its own window (R-UI-34) or a group (R-UI-32) comes back the way it was left; one not saved uses the last size. |
| IDEA-83 | **Fill the space when the shape differs**: a setting to stretch the cells a little (letter and line spacing, at most about 15%) so a window that is a bit too wide or tall for the screen's shape is filled, not banded; beyond that the screen is centred as today. |
