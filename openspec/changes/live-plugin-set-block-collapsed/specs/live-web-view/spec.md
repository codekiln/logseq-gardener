## MODIFIED Requirements

### Requirement: Write the fold set in the browser to the buffer

When the live view runs and the person clicks the arrow of a block of the page's own outline, the browser SHALL fold or unfold the block at once and SHALL post the block's first line, the page version it shows and the new fold, `collapsed: true` or `false`, to `POST /_lsg/live/fold` with the view's token. `lsg lsp` SHALL answer the request as it answers a text edit from the browser: `closed` when no editor has the page open, `stale` when the browser names an older version, and otherwise SHALL send the editor that made the version a `workspace/applyEdit` that changes only the block's own lines, settled by that editor's next change as `landed`, `stale`, `refused` or `timeout`. For `collapsed: true` the edit SHALL add the line `collapsed:: true` after the block's last property line, or replace the block's `collapsed::` line with it, and SHALL leave a block without children open, as Logseq's `collapse-block!` folds only a block `collapsable?` accepts ([`editor.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/editor.cljs#L3395-L3504)). For `collapsed: false` the edit SHALL remove the block's `collapsed::` line. When the block already has the fold asked for, the view SHALL answer `landed` without an edit. The browser SHALL show why a fold did not land beside the block, as for a text edit, except for `closed`, which keeps the fold in the browser only. Folds the view opens by itself around Neovim's cursor SHALL not be written.

This decides no page that `lsg` knows: it changes a block property on a page the view already shows. Logseq 0.10.15 writes `collapsed:: true` when the arrow collapses a block and removes it when the arrow expands one ([`editor.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/editor.cljs#L3482-L3508)).

#### Scenario: Folding a block

- **WHEN** the buffer of `pages/Fruit.md` holds `- first\n\t- child\n` at version 1 and the browser posts a fold of line 1 at version 1 with `collapsed: true`
- **THEN** the editor receives an edit that makes the text `- first\n  collapsed:: true\n\t- child\n`, and after its change the browser hears `landed`

#### Scenario: Folding a block with properties

- **WHEN** the block on line 1 reads `- first\n  id:: 1234\n` and the browser folds it
- **THEN** the block's own lines become `- first\n  id:: 1234\n  collapsed:: true\n`

#### Scenario: Unfolding a block

- **WHEN** the block on line 1 reads `- first\n  collapsed:: true\n` and the browser posts `collapsed: false`
- **THEN** the block's own lines become `- first\n`

#### Scenario: The fold the file already holds

- **WHEN** the block on line 1 already has `collapsed:: true` and the browser posts `collapsed: true`
- **THEN** the browser hears `landed` and the editor receives no edit

#### Scenario: A block without children

- **WHEN** the block on line 1 reads `- first\n` and has no children, and a fold request posts `collapsed: true`
- **THEN** the browser hears `landed` and the editor receives no edit

#### Scenario: An older version

- **WHEN** the browser posts a fold for version 1 after the editor sent version 2
- **THEN** the browser hears `stale` and the editor receives no edit

#### Scenario: A page no editor has open

- **WHEN** the person clicks an arrow on a page whose live view answers `closed`
- **THEN** the block folds in the browser only and the browser shows no message

#### Scenario: A fold the view opens for the cursor

- **WHEN** Neovim's cursor moves into a block whose parent has `collapsed:: true`
- **THEN** the view opens the parent in the browser and posts no fold
