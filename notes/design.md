# Spindle's design system

The numbers live in `src/theme.rs`; this page says when to use which and why.
Two rules sit under all of it:

- **Things that do the same job look the same** (Don Norman, The Design of
  Everyday Things). Looks are what tells a person what a thing does, so two
  looks for one job, or one look for two jobs, is a bug.
- **Nobody should have to work it out** (Steve Krug, Don't Make Me Think). If a
  label, an edge or a gap leaves a question open, change it until it doesn't.

`python3 scripts/design-check.py` lists every gap, corner and padding in
`src/ui` that is off the scales below. It only reports; Spotifast's own lines
keep their numbers unless they are visibly wrong, since every changed line can
conflict at the next merge.

## Spacing: steps of four

`theme::space`: XS 4, S 8, M 12, L 16, XL 24. Beyond that 32, 40, 48.

| Gap | Between |
| --- | --- |
| 4 | lines that read as one: a title and its subtitle |
| 8 | parts of one thing: two buttons, an icon and its label |
| 12 | a cover and its text, a field's edge and its words |
| 16 | a card's edge and its content |
| 24 | the window's edge and its content; a dialog's edge; two sections |

egui adds `item_spacing` (8, 8) after every widget. `add_space(8.0)` between two
widgets is therefore a gap of 16 on screen, and `add_space(4.0)` one of 12. The
space down used to be 6, which put every usual gap between two steps.

Near means related. The gap inside a group is always smaller than the gap
around it: 4 inside a title block, 8 to its buttons, 24 to the next section.

## One left line

`theme::KEYLINE` (24): content starts 24 points from the window's edge in the
sidebar, the player bar and the strips under it, and 24 inside the page's own
pane. `PANE_INSET` (16) is what a pane keeps to put its content there. Side
panels take `theme::side_panel_frame`.

- A row's fill may start 8 before the line, so the cover sits on the line.
- A card grid takes 12 of the page's margin (`over_the_margin`), so covers sit
  under the page's title and the fill under the pointer runs into the margin.
- The row at the head of every pane shares the top bar's middle
  (`theme::head_center`).

## Corners: what holds is rounder than what it holds

| Radius | For |
| --- | --- |
| 4 `RADIUS_SMALL` | covers |
| 6 `RADIUS_ROW` | rows, tiles |
| 8 `RADIUS` | cards, menus, fields, toasts |
| 12 `RADIUS_LARGE` | panes, dialogs |
| 16 `RADIUS_SHEET` | a sheet over the whole window (sign in, Soloist) |
| pill | buttons, chips, segmented controls, every search field |

## Edges: one meaning each

- `palette.rule()`: a quiet hairline. It separates (rows in a card) or bounds
  something to read (a card). It never means "press me".
- `palette.outline`: an edge on something to use: a button, a chip, a field.
- The accent as an edge: this one is on (the playing device).

All edges are 1 point. A divider sits midway between the rows it separates.

## Pieces to reuse

- `card_frame`: a card on a page or in a panel, padding 16. Its fill is mixed
  from the theme's own colours; no fixed greys, or it breaks on album themes.
- `input_frame`: a box to type in. Searches are pills, everything else is this.
- `segmented` with `segment_button`: pick one of a few. Always this, never loose
  pills: a loose pill is a filter or an action.
- `soft_button`: a chip that filters, or a small action.
- `pill_button(.., true)`: the one thing the screen is for. One per dialog or
  card, at the right, with an outlined `pill_button(.., false)` before it for
  the other choice. No bare grey text as a button.
- `panel_title`: the title of a side panel.
- `side_panel_frame`: a side panel's pane.

## Controls sit where their effect is

- A slider's label is centred under that slider, never set from its left edge.
- A control for one thing is beside it and shares its middle: Change cover
  beside the cover, Reconnect beside its message.
- What waits for something else is muted but readable.

## Not settled: type and icons

Counted on 2026-12-28, and Nick's to decide: 21 text sizes from 9 to 30, half
point steps among them, and icons at 13 to 22. The people icon stands for
listening activity, Jam, collaborators, "added by" and followed artists, and
lyrics uses both microphones while the plain one is also the podcasts'.
