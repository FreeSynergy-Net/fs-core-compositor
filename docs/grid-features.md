# Grid component: feature list and engine matrix

Written 30.12.2026 with AI help (Claude Sonnet 5.5). The grid is ONE component for every table and list of every program: the features below belong to the component, never to one program. Values live in `fs-core-component` (block `grid`, `grid.rs`, contract `blocks.toml`) and in `fs-object-grid-layout` (the stored layout); the state and the logic are the compositor's; the drawing and the input routing are the engine's.

How to read it. **Status** says what exists in the code today: *built* (value or rule is in a landed head), *local* (committed locally, not landed), *planned* (named, no code). **Engine columns** say what each engine does; I checked the VALUES in the code; the engine columns are what the engine owners reported, and a cell marked "not checked" was not verified by me. A terminal has no pixels: a pixel feature maps to keys and cell steps, or is "not possible".

## 1. Features

| # | Feature | Status | blinc | bevy | blitz | ratatui (terminal) |
|---|---|---|---|---|---|---|
| 1 | Rows come from an object kind (the records of a source) | built (`Grid::rows`, form `rows@^1`) | yes | not checked | not checked | yes (a row = a line) |
| 2 | Columns come from the object's fields (the kind's field list) | planned (values exist: `GridColumn::id`, `label`) | planned | planned | planned | planned |
| 3 | Show/hide a column from a menu on the head (right click; the "add column" list = hidden fields) | built values (`GridLayout::hide/show/apply`); menu local at the compositor | planned | planned | planned | key opens the same menu (`Menu` key or `Shift+F10`, APG) |
| 4 | Sort on a head press: first press ascending, second descending, a mark (glyph, never colour alone), rank when more than one column is sorted | built (`sortable`, `order`, `rank`, `Grid::sorted`) | built (per the blinc engine owner) | not checked | not checked | key `Enter` on the head, mark as a letter (`^` `v`) |
| 5 | Column width by dragging the border between two heads | values built (`ColumnWidth::Fixed`, `fixed_clamped`); drag local at the compositor | local | planned | planned | cell steps: `+` / `-` on the focused head, 1 cell per press |
| 6 | Best fit: a double press on the border sizes the column to its widest cell | values local (`GridColumn::best_fit`) | planned | planned | planned | one key `=` on the focused head |
| 7 | Minimum and maximum width of a column (default 40 px to 2000 px; per column optional) | local (`min_width`, `max_width`, contract `min-width`, `max-width`; `ColumnWidth::fixed_clamped`) | planned | planned | planned | in cells (1 to the screen width) |
| 8 | Reorder columns by dragging a head | values built (`grid_layout::move_to`); drag local at the compositor | local | planned | planned | `Alt+Left` / `Alt+Right` moves the focused head |
| 9 | Cell padding (8 px each side, so neighbouring texts never touch) | built (contract `cell-padding`, default 8px) | per the blinc engine owner | planned | planned | 1 space each side |
| 10 | Text cut with an ellipsis at the cell border, by measured width | planned (a drawing matter) | planned | planned | planned | cut by cell count with `…` |
| 11 | One clip rectangle for text, background and selection of a cell | planned (drawing) | planned | planned | planned | not needed (cells are the clip) |
| 12 | Horizontal and vertical scroll (offsets, bars) | local values (`Grid::scroll_x`, `scroll_y`; `count`, `offset` for a page of a long list) | planned | planned | planned | `PageUp/PageDown`, `Left/Right` scroll by columns; a position line (`3-5/12`) instead of a bar |
| 13 | The selection follows the record through a sort (selection is a key of the record, never a row index) | built (`GridRow::key`, `selected`, `current`) | built | not checked | not checked | yes |
| 14 | A draggable pane divider with minimum widths, a grip, hover and cursor | local states (`split` parts `divider`, states `hover`, `dragging`); drag at the compositor | planned | planned | planned | `Ctrl+Left/Right` moves the divider by one cell step; no cursor shape |
| 15 | Hover and cursor feedback (the resize border and the divider show it, the cursor changes) | local states (`edge`: `hover`, `resizing`) | planned | planned | planned | not possible (no pointer shape); the focused border is drawn inverted |
| 16 | The layout (hidden, order, width) is saved per person | built values (`fs-object-grid-layout`: `GridKey`, `GridLayout::to_text/parse`; record `grid-layout-setting` of the module settings) | host writes it (`GridLayoutChanged`) | same | same | same (the text is the same) |
| 17 | The empty state names its reason (nothing there, filtered, not allowed, failed) | built (blocks `empty-state`, `partial-notice`; parts `empty`, `failed`) | built | not checked | not checked | yes |
| 18 | Keyboard use (see section 2) | proposed | proposed | proposed | proposed | the primary way |
| 19 | Head variants `sortable`, `headless` (no head row), `cells-hold` (a cell holds elements of its own) | built (`Grid::headless`, `cells_hold`, variants of the block) | built | not checked | not checked | yes |
| 20 | A row mark and a picture by name (`mark`, `glyph`, checked 1 to 32 characters) | built (`GridRow::mark`, `glyph_name`) | built | not checked | not checked | glyph as one character or a short word |
| 21 | A position line `3-5/12` for a page of a longer list | built (`count`, `offset`) | built | not checked | not checked | yes |
| 22 | Column room: auto, fixed pixels or a share of the room left over | built (`ColumnWidth::Auto/Fixed/Share`) | built | not checked | not checked | cells instead of pixels (share works the same) |
| 23 | Reset the layout to the program's own (`delete` of the record, asked first) | built (word `delete`, ask `settings.ask.reset-grid-layout`) | host | host | host | host |

## 2. Keyboard (proposal for feature 18, from the ARIA grid pattern)

1. `Up` / `Down` move the current row, `Home` / `End` the first and last row, `PageUp` / `PageDown` one page; the current row is a key of a record.
2. `Left` / `Right` move between cells when the cells hold elements (variant `cells-hold`), otherwise scroll sideways by one column.
3. `Space` selects (toggles) the current row, `Enter` activates it (the command of the slot `activate`).
4. On a head: `Enter` sorts by that column (first ascending, then descending, a third press clears it); `Shift+Enter` adds it as a further sort key (rank).
5. `Menu` key or `Shift+F10` opens the menu of the head (hide the column, add a hidden one, best fit, reset the layout).
6. Resize and reorder by keys: `Alt+Left` / `Alt+Right` moves the focused head, `+` / `-` widen and narrow it by one step (a terminal: one cell; a window: 8 px; `Shift` = 8 steps), `=` is best fit.
7. `Ctrl+Left` / `Ctrl+Right` moves a pane divider by one step when the focus is on it.
8. Every action reaches the same compositor outcome as the pointer (`GridLayoutChanged`, sort, selection), so a layout made by keys is the layout made by the mouse.

## 3. What a terminal cannot do

1. A pointer cursor shape and hover-by-pixel (features 14, 15): the focused element is drawn inverted instead.
2. Drag in pixels (features 5, 8, 14): replaced by the key steps above; with a mouse-capable terminal the same drag may be offered in cell units.
3. A scroll bar in pixels (feature 12): replaced by the position line and the page keys.

## 4. Where the work is (so no feature is built twice)

1. Values and contract: `fs-core-compositor-component` (the crate of this repository) and `fs-object-grid-layout`.
2. State and logic (layout actions, sort order, selection outcomes): the compositor component (its owner).
3. Drawing, input routing and the cell clip: each engine (blinc: its engine owner; the others: their owners).
4. The saved layout: the module settings, record `grid-layout-setting`, written by the host from `InputOutcome::GridLayoutChanged { key, text }`.

## 5. The grid contract: what it holds today, what is missing, and the freeze (user principle: "a grid is a grid")

Rule (wording proposed in review, amended by the user): a released block contract (the entry of `blocks.toml`: slots, parts, states, accepts) is FROZEN as a versioned whole when the features marked *to freeze* are done.
1. Additions only. A new optional slot with a default, or a new state that is off by default, is normal. A new PART is very rare: only with its written reason in the review row.
2. Never remove, rename, retype or change optional to required. A real need of that kind becomes a NEW block (`grid` stays as it is).
3. An engine ignores a slot it does not know.
4. Checks: a golden row per block in the tests of the component crate (for the grid: `tests/grid_contract.rs`, a superset check, so an addition passes and a removal fails), a contract-diff gate in the release tool (card), and an review row on every head that touches `blocks.toml`.
5. The freeze is written as the block contract version of `blocks.toml`; the grid is frozen first, at its next release.

### 5.1 What the contract holds today (frozen when done)

1. Block `grid` (contract `blocks.toml`): `mark = drawn`, `forms = rows@^1.0.0`, `reports = choice`, `naming = aria`, widget `Grid`.
2. Slots it accepts: `columns` (grouping, required), `rows` (records, required), `activate` (command), `menu` (command, up to 8).
3. Parts: `root`, `head`, `sort`, `row`, `row-head`, `cell`, `mark`, `glyph`, `edge`, `empty`, `failed`, `position`.
4. States: `selected`, `hover`, `focus`, `current`, `open`, `busy`, `resizing`. Variants: `sortable`, `cells-hold`, `headless`.
5. Settable properties and defaults: `cell-padding` 8px, `min-width` 40px, `max-width` 2000px.
6. Values of a column: `id`, `label`, `sortable`, `order` (`ascending` or `descending`), `rank`, `width` (auto, fixed pixels, share), `min_width`, `max_width`, `best_fit`.
7. Values of a row: `key`, `cells`, `mark`, `glyph`, `selected`, `current`. Values of the grid: `columns`, `rows`, `count`, `offset`, `headless`, `cells_hold`, `scroll_x`, `scroll_y`.
8. The stored layout of a person (`fs-object-grid-layout`): `GridKey` (`kind/frontend/grid`), `GridLayout` (per column: hidden, order, `width=<px>` or `share=<n>`), its text form, the clamp `fixed_clamped` (40 to 2000 px).
9. The record in the module settings: kind `grid-layout-setting` (fields program, frontend, grid, key, layout), reset by `delete`.

### 5.2 What is still missing before the freeze (each becomes an additive slot or value)

1. DONE: the slot `head-menu` (command, repeat 8, optional) for the menu of a HEAD; `menu` stays the menu of a row.
1a. DONE (user wish 30.12.): the head menu shows the field names as check entries, a divider, then the sort directions: the slot `head-menu-entries` and `grid_head_menu::head_menu`; the words come from text objects the caller resolves. The drag values `drag-column`, `drag-x`, `drop-index` are optional slots (absent = no drag).
2. DONE: the outcomes of reorder and best fit: `grid_layout::move_by` (steps, for keys and a drop), `grid_layout::best_fit` (the drawer's measured width, kept inside the column bounds); the state `reordering` marks the head being moved. Both leave through the existing `GridLayoutChanged`.
3. DONE: columns chosen from the object's fields (feature 2): the optional slot `fields` (grouping) and `GridField::columns_for` (any kind of table); the slot lists the kind's field names a person may add. DONE here: the values and the slot. The compositor step (reading the slot and offering the fields in the head menu) is a card of the compositor owner.
4. DONE: the ellipsis and the one clip rectangle (features 10, 11): the state `clipped` (off by default) on the part `cell`; no new part (the parts `clip` and `cell-text` are not needed). The engines draw it (their owners).
5. Scroll bars (feature 12): the offsets exist as values; the parts `scroll-x` and `scroll-y` only with the written reason of rule 1 (a part is very rare); their states are off by default.
6. A secondary button in the engine gesture (right click) and the key map of section 2: an engine contract, not a block field, but it must be written down next to this list.
7. The hover and drag states of the divider are in the `split` block; the grip of the divider is drawn by the part `divider` unless a part `grip` is accepted with its reason (rule 1).
8. A version number of the block contract and the sentence of the freeze in `blocks.toml`.

### 5.3 What is NOT in the grid (so it never reshapes it)

1. Row grouping and tree rows (a `tree` block), tiles (`tile-grid`), and inline editing of a cell (a `form-field` inside a `cells-hold` cell).
2. Cell content kinds (picture, flag, number): the cell holds words; richer cells use `cells-hold`.
3. Column filters and search: a filter is a source of the page, never a part of the grid.
