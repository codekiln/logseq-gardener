## ADDED Requirements

### Requirement: Zoom into a block and out again in the live view

The live view SHALL zoom as Logseq 0.10.15 does ([`editor.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/editor.cljs#L1188-L1220), bound as `:editor/zoom-in` and `:editor/zoom-out` in [`config.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/modules/shortcut/config.cljs#L349-L354)):

- A zoom SHALL show only the zoomed block and its children, below a breadcrumb of the page and the block's parents. The zoomed block SHALL show its children even when it writes `collapsed:: true`. The zoom SHALL change nothing in the page's text.
- In the block editor, `Mod+.` on macOS and `Alt+Right` elsewhere SHALL zoom into the edited block, and the editor SHALL stay open with the caret where it was.
- In the block editor, `Mod+,` on macOS and `Alt+Left` elsewhere SHALL zoom out to the zoomed block's parent block, or to the whole page from a top-level block, and the editor SHALL open on the block that was zoomed with the caret at the end of its text. With no zoom, the key SHALL do nothing.
- With no block edited, the keys SHALL do what the browser does.
- A click on a bullet, a breadcrumb link, and the browser's Back and Forward SHALL zoom the same way, through the view's `#live-zoom/` address. A page opened at the site's `#zoom/` address SHALL open zoomed, and a bullet click's `#zoom/` address SHALL become `#live-zoom/`. Each key SHALL add one history entry.
- When Neovim changes the page, the view SHALL stay zoomed into the same block, show the change, and write the block's new position to the address without adding a history entry. When the zoomed block is removed, the view SHALL show the whole page.
- `Mod+Shift+A` SHALL select only the blocks inside the zoom, and `Up` and `Down` in the block editor SHALL NOT open a block outside it. When an edit opens the editor on a block outside the zoom, the view SHALL zoom out to the nearest block that holds it.
- A zoom into a block with an `id::` SHALL name the block by its id in the address; the others SHALL be named by their path of positions.
- Leaving a zoom SHALL fold again each block the zoom opened that the page folds.

The command palette SHALL NOT list the zoom keys, as Logseq's palette leaves out its `block-editing-only` keys.

Zooming decides no page `lsg` knows, so the page cases of Logseq parity don't apply.

#### Scenario: Zoom into the edited block

- **WHEN** the person edits `b`, a child of `a` with a child `c`, and presses `Mod+.`
- **THEN** only `b` and `c` show, below a breadcrumb that names the page and `a`, the editor stays open on `b`, and the address ends in `#live-zoom/1.1`

#### Scenario: The zoom follows its block through a redraw

- **WHEN** the view is zoomed into `b` and Neovim adds a block above `a` and then changes the text of `c`
- **THEN** the view still shows only `b` and `c`, with the changed text, and the address ends in `#live-zoom/2.1`

#### Scenario: Zoom out to the parent and then the page

- **WHEN** the view is zoomed into `b`, the person edits `c`, and presses `Mod+,`
- **THEN** the view zooms into `a`, the editor opens on `b` with the caret at the end, and a second `Mod+,` shows the whole page

#### Scenario: A bullet click zooms and Back unzooms

- **WHEN** the person clicks the bullet of `b` and then goes Back
- **THEN** the view zooms into `b` and then shows the whole page again

#### Scenario: A block with an id keeps its zoom through a move

- **WHEN** the person clicks the bullet of `f`, which has an `id::`, edits it, and presses the key that moves it up
- **THEN** the address names `f`'s id, and the view stays zoomed into `f` in its new place
