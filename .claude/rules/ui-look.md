---
paths:
  - "crates/parley-ui-egui/**"
  - "crates/parley-sql-ui/**"
  - "crates/parley-ssh-ui/**"
---

# UI look

Parley looks like Tortuga (`~/Projects/tortuga`, decision D12): `theme.rs` and `dialog.rs` are ports of Tortuga's
`theme.rs` and `components/modals.rs`, and the fonts in `assets/fonts/` are Tortuga's. Before restyling anything,
check how Tortuga does it; a change to the shared look goes into both repositories.
- **Use the `theme` building blocks** where one exists, not raw egui styling: `primary_button` for the one main
  action (Connect, Save, Enter), `danger_button` for Delete, `icon_button`/`ghost_button` for small secondary
  actions, `switch`/`switch_row` for on/off options (not checkboxes), `segmented` for a choice of two to four,
  `section_label` for small upper-case group headings, `hint`/`warning`/`error` for secondary text, `card` for a
  bordered block, `sized_edit` for text fields in a `Grid`, `button_row` for right-aligned buttons.
- **Text:** Inter for the UI, `theme::semibold(..)` for emphasis and headings (egui's `.strong()` only changes the
  colour), JetBrains Mono for monospace. Don't set font sizes inline except as Tortuga does (section labels, badges).
- **Colours** come from `theme::palette(ui)` (light and dark variants); never hard-code a `Color32` in a component.
  The one exception is the 5250 screen's colour schemes (`terminal::Palette`, R-UI-23). Check new UI in light and dark.
- **Dialogs** go through `dialog::dialog` (frame, title, 🗙 close button) and end with Cancel plus a filled confirm
  button on the right (`dialog::actions` or `theme::button_row`). A dialog fixes its width; content that may not
  fit goes in `dialog::fitting_scroll_area`. Settings pages use the settings dialog's `group`/`row` layout.
- **Layout traps** (each cost a bug here): in a `Modal`, nothing may size itself from the dialog's own height or
  width (a vertical `separator()`, a `Frame` in a `Grid` cell, a plain `ScrollArea::max_height`): the dialog then
  grows every frame and clicks miss. Give such content a fixed size, as the settings dialog does. Every dialog has a
  kittest test that its buttons stay in place over a few frames.
- **Glyphs:** egui panics on a character its fonts lack. Use only symbols listed in
  `bundled_fonts_have_every_symbol_the_ui_uses` (`lib.rs`) and add a new one there first.
- **Icons** (D17) come from `icons` and are drawn in their own font family (`icons::icon`, `icons::button`,
  `icons::label`, `theme::icon_badge`), never pasted into text: Inter has other glyphs at the same codepoints. Name an
  icon button for screen readers with `icons::add_named`.
