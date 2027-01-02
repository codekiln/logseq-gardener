# live-web-view Specification

## Purpose

Show the page Neovim is editing in a browser, drawn from the unsaved buffer as `lsg publish` draws it and redrawn after each change, and let a person change blocks' text and write an outline in the browser, with each change reaching the buffer. `lsg lsp` serves the view, so every editor that runs the language server can open it.
## Requirements
### Requirement: Start the live view from the language server

`lsg lsp` SHALL answer the `workspace/executeCommand` command `lsg.liveView`, whose one argument is the URI of a document, with `{ url }`, the address of that document's page in the live web view. The first call SHALL start the view: a server that listens on `127.0.0.1` on a port the operating system picks, and a thread that prepares the garden as `lsg preview` does. Later calls SHALL reuse the running view. The view SHALL stop when `lsg lsp` exits. The address SHALL open the page of the document; when the document is not a page the view publishes, the address SHALL answer with a page that says why, as `lsg preview` does. Preparing the garden and rendering pages SHALL run off the language server's main thread, so completion and every other request answer while the view works.

#### Scenario: First call starts the view

- **WHEN** Neovim sends `lsg.liveView` with the URI of `pages/Fruit.md` and no view runs
- **THEN** `lsg lsp` answers with an address on `127.0.0.1`, and a request to that address answers with the page of `pages/Fruit.md`

#### Scenario: A second call reuses the view

- **WHEN** Neovim sends `lsg.liveView` again with the URI of another page
- **THEN** the answer names the same host and port as the first

#### Scenario: Requests answer while the view prepares the garden

- **WHEN** the view is preparing the garden and Neovim asks for completion
- **THEN** the completion answer arrives without waiting for the preparation

### Requirement: Draw the page from the buffer

The live view SHALL serve the pages that `lsg preview` serves, at the same routes, with the same HTML, except that a page whose file is open in an editor SHALL be rendered from the text of the latest change any editor the server serves made to it, as `PreviewSite::render_text` renders it, and every page SHALL carry the live view's script instead of `lsg preview`'s reload script. Which pages exist follows the requirement `Serve a garden's pages as publishing renders them` in the live-page-preview specification, so the page cases of Logseq parity behave as they do there: the live view adds no page and hides none. Each block of a page's own outline SHALL carry `data-lsg-line`, the number of its first line in the text the page was drawn from, counted from 1.

#### Scenario: Unsaved text shows

- **WHEN** the buffer of `pages/Fruit.md` holds an unsaved block `- pear` and the browser requests the page's route
- **THEN** the page shows the block `pear`

#### Scenario: Blocks carry their line

- **WHEN** the buffer holds `- first\n\t- child\n- second\n  continued\n- third\n`
- **THEN** the blocks `first`, `child`, `second` and `third` carry `data-lsg-line` 1, 2, 3 and 5

#### Scenario: A page that is not open

- **WHEN** the browser follows a link to a page whose file no buffer holds
- **THEN** the page is the one `lsg preview` serves from the file on disk, with the live view's script

#### Scenario: One editor closes a page another holds

- **WHEN** two Neovims share the server and hold different unsaved text for `pages/Fruit.md`, and the one that changed it last closes it
- **THEN** the browser shows the other Neovim's text for the page

### Requirement: Send each change to the browser

After an editor sends `lsg lsp` a change to an open buffer, the live view SHALL render the buffer's page again and send each browser that shows that page an update over a server-sent event stream. The view SHALL number each page's versions itself: each change to the page from any editor that the server serves SHALL make the page's next version, and the view SHALL remember which editor and which buffer version made it. An update SHALL carry the page's version and SHALL replace only the deepest part of `<main>` that holds every difference from the previous update, such as one block, or splice blocks into or out of one block's children, and SHALL send the whole `<main>` only when the differences have no smaller common part. The browser SHALL apply the update in place, keep its scroll position, and run `lsg`'s page initializers on the elements it replaced. When changes arrive faster than the view renders, the view SHALL render only the newest text. The language server SHALL never wait on the view to answer a request or handle a change.

#### Scenario: A keystroke reaches the browser

- **WHEN** the browser shows `pages/Fruit.md` and the person types a letter in the block `second`
- **THEN** the browser shows the letter, and the update holds only the block `second`

#### Scenario: A new block

- **WHEN** the person adds a block between `first` and `second`
- **THEN** the browser shows the new block in its place and keeps the other blocks' elements

#### Scenario: Two browsers

- **WHEN** two browser tabs show the same page and the person types
- **THEN** both tabs show the change

#### Scenario: Two editors change one page

- **WHEN** the browser shows `pages/Fruit.md`, one Neovim sharing the server changes it, and then another Neovim changes it
- **THEN** the browser shows each change in turn, and each update carries a higher page version than the one before

### Requirement: Wait for a save when the garden must be prepared again

When `render_text` answers `PrepareAgain` for a change, the browser SHALL keep the last page it drew from the buffer for as long as the change waits, and SHALL show a notice that names the reason and says the change shows after the page is saved. After a file of the garden changes on disk, the view SHALL prepare the garden again, render each page that a browser shows from the text of the latest change any editor made to it, send each browser its page and remove the notice when the render succeeds. A browser SHALL never be offered a reload because the garden was prepared again.

#### Scenario: A link to a new page

- **WHEN** the person types `[[Plum]]`, no page is named `Plum`, and no other file writes `Plum`
- **THEN** the browser shows the block with the link to `Plum` at once, with no notice that the change waits for a save

#### Scenario: A change that waits for a save

- **WHEN** the person adds `alias:: Pomme` to the page's leading properties
- **THEN** the browser keeps the previous page and shows a notice that the change shows after a save

#### Scenario: The save shows the change

- **WHEN** the person then saves the page
- **THEN** the browser shows the page with the alias and the notice goes away

### Requirement: Edit a block from the browser

In the live view, clicking the text of a block of the page's own outline, away from a link, a checkbox or a button, SHALL open an editor that holds the block's own text: its first line without the bullet and its continuation lines, without its indentation and without its children. Escape, and leaving the editor by a click elsewhere, SHALL send the text and close the editor, as Logseq 0.10.15 saves a block when the person leaves it; the editor SHALL send nothing when the text did not change. Shift+Enter SHALL add a line. Enter, Tab and Shift+Tab SHALL change the outline, as the requirement `Write an outline from the block editor` says. The browser SHALL send the edit with the block's line and the page version the page was drawn from. While an edit the browser sent has not settled, opening another block's editor SHALL wait for it to settle and for the page version that holds it to be drawn. `lsg lsp` SHALL refuse an edit whose page version is older than the page's latest, or whose editor has since closed the page, as `stale`, without asking any editor. The browser's request for a block's text SHALL name the page version in the same way. Otherwise it SHALL send a `workspace/applyEdit` request to the editor that made the page's latest version, naming that editor's buffer version, that replaces the block's own lines and keeps the block's bullet and indentation. The edit SHALL leave the buffer unsaved.

`lsg lsp` SHALL report the edit's result to the browser from that editor's next change to the buffer, following the first line the edit replaced through that change: `landed` when the buffer holds the lines the edit wrote from that line on, `stale` when it does not, `refused` when the editor answers that it did not apply the edit, and `timeout` when no change arrives within 2 seconds. An edit that would leave the buffer as it is SHALL be reported `landed` without asking the editor. The editor's `applied: true` alone SHALL NOT report the edit as landed. The browser SHALL show a result other than `landed` beside the block.

#### Scenario: An edit lands

- **WHEN** the person clicks the block `second`, changes the text to `second, edited` and presses Escape
- **THEN** the Neovim buffer holds `- second, edited` with the block's continuation lines gone, unsaved, and the browser shows the new text

#### Scenario: A click elsewhere keeps the text

- **WHEN** the person changes the text of the block `second` and clicks the block `third`
- **THEN** the buffer holds the new text of `second`, and the editor opens on `third` once the page shows the change

#### Scenario: An edit from an older version

- **WHEN** the person types in Neovim after the browser drew the page, and then sends an edit from that drawing
- **THEN** the browser shows that the edit did not land because the page changed, and Neovim receives no request

#### Scenario: Neovim drops the edit

- **WHEN** Neovim answers `applied: true` but its next change does not hold the sent text at the block's line
- **THEN** the browser reports the edit as `stale`

#### Scenario: A child block keeps its place

- **WHEN** the person edits a block that has children
- **THEN** the children keep their lines and indentation in the buffer

#### Scenario: The edit goes to the editor that changed the page last

- **WHEN** two Neovims share the server, both have `pages/Fruit.md` open, the second one changed it last, and the person edits a block in the browser
- **THEN** only the second Neovim receives the `workspace/applyEdit` request, naming its own buffer version

#### Scenario: The editor behind the version closed the page

- **WHEN** the browser drew the page from a Neovim's change, that Neovim closed the page, and the person sends an edit from that drawing
- **THEN** the browser shows that the edit did not land because the page changed, and no editor receives a request

### Requirement: Accept requests only from the live view's own pages

The live view SHALL answer only requests whose `Host` header names its own address. It SHALL accept an edit only with the token that the view writes into its own pages, sent in a request header, so a page from another site cannot edit a buffer.

#### Scenario: An edit without the token

- **WHEN** a request posts an edit without the token
- **THEN** the view answers `403` and Neovim receives no request

#### Scenario: Another host name

- **WHEN** a request names a `Host` other than the view's address
- **THEN** the view answers `403`

### Requirement: Open the live view from Neovim

The Neovim plugin SHALL provide `:Lsg live`, which asks the buffer's `lsg lsp` for `lsg.liveView` with the buffer's URI and opens the answer with `vim.ui.open`, and the buffer-local key `<localleader>V`, named "Live view in browser" in which-key, set from the `keys.live` option, which `false` turns off. In a buffer outside a Logseq graph, or with no `lsg lsp` attached, `:Lsg live` SHALL say so and open nothing.

#### Scenario: The key opens the page

- **WHEN** the person presses `<localleader>V` in the buffer of `pages/Fruit.md`
- **THEN** the browser opens the live view of `pages/Fruit.md`

#### Scenario: No language server

- **WHEN** the person runs `:Lsg live` in a buffer with no `lsg lsp` attached
- **THEN** Neovim shows a message that the live view needs `lsg lsp`, and opens nothing

### Requirement: Load the garden's own site plugins

The live view SHALL load the site plugins that the top-level `:lsg/live-plugins` key in the garden's `logseq/config.edn` lists, in addition to the first-party plugins `:lsg/plugins` turns on, and SHALL give each the same host, files and page metadata that `lsg publish --plugin` gives it on a published site, plus the live view's host functions. The key's value SHALL be a vector of strings, each a manifest path relative to the garden's folder that uses `/`, contains no `..`, is not absolute, passes through no symlink and names a regular file. The live view SHALL refuse a listed manifest that has a `build` section. When the key or a listed manifest can't be used, the live view SHALL fail the preparation with a reason that names `logseq/config.edn` or the manifest, show it in each browser as it shows any preparation failure, and try again after `config.edn` or a page changes on disk. A garden without the key SHALL get only the first-party plugins. `lsg publish` and `lsg preview` SHALL ignore the key.

#### Scenario: A Clear button empties a block

- **WHEN** `config.edn` holds `:lsg/live-plugins ["plugins/scratch-clear/lsg-plugin.json"]`, that manifest names a module that adds a Clear button to each `Scratch:` block, and the person clicks Clear on the block `Scratch: buy pears` in the live view
- **THEN** the block in the Neovim buffer becomes `Scratch:`

#### Scenario: A path outside the garden

- **WHEN** `:lsg/live-plugins` lists `../plugins/x/lsg-plugin.json`
- **THEN** each browser shows that the garden can't be prepared, with a reason that names `:lsg/live-plugins` and the entry, and no plugin from the key loads

#### Scenario: A manifest with a build step

- **WHEN** a listed manifest has a `build` section
- **THEN** each browser shows a reason that names the manifest and says the live view runs no build step

#### Scenario: The fix shows after a save

- **WHEN** the person fixes the entry or the manifest it names and saves `config.edn`
- **THEN** the view prepares the garden again and each browser shows its page with the listed plugins loaded

#### Scenario: Publishing ignores the key

- **WHEN** a garden with `:lsg/live-plugins` is published with `lsg publish` and no `--plugin`
- **THEN** the site loads none of the listed plugins

### Requirement: Send a page's new plugin metadata with its update

When the page metadata a page's head gives its plugins differs from the metadata the browser last received for that page, the live view SHALL send the new page metadata in the same update as the change. The browser SHALL replace the page metadata before it tells plugins about the change, so the next `onPageAdopted` call of a plugin that listens only for adoption carries the new metadata, and SHALL load a plugin whose entry the new metadata adds. The first update for a page the view had not drawn SHALL carry the page metadata. An update whose page metadata did not change SHALL carry none.

#### Scenario: A chapter added while the person types

- **WHEN** the browser shows an episode page with `:podcast-episode` turned on and the person adds a chapter heading in Neovim
- **THEN** the update carries the page metadata with the new chapter, and the plugin's next `onPageAdopted` call lists it

#### Scenario: A keystroke that leaves the metadata alone

- **WHEN** the browser shows a page with `maturity:: budding` and the person types a letter in a block
- **THEN** the update carries no page metadata, and the plugin is called again with the stage `budding`

#### Scenario: A recording typed on an episode page

- **WHEN** the browser shows an episode page with no recording, with `:podcast-episode` turned on, and the person types a recording embed in Neovim
- **THEN** the host loads the `podcast-episode` plugin, which is called with the page's metadata, before a save

### Requirement: Follow the page Neovim shows

`lsg lsp` SHALL answer the `workspace/executeCommand` command `lsg.liveFollow`, whose one argument is the URI of a document, with `null`. When the live view runs, the editor that sent the command is the one that last sent `lsg.liveView`, and the document is a page the view publishes, the view SHALL send each browser that shows another page of the view an update that names the document's page route as `follow`. The browser SHALL then open that route, as a click on a link opens it, unless the person is editing a block in it. The command SHALL change nothing when the view does not run, when another editor sent `lsg.liveView` since, or when the document is not a page the view publishes, such as a file outside the garden; the browser stays where it is.

The Neovim plugin SHALL send `lsg.liveFollow` with the buffer's URI each time the person enters a buffer that `lsg lsp` is attached to, after this Neovim has opened the live view with `:Lsg live`, while the `setup()` option `live_follow` is on. `live_follow` SHALL be on by default. The plugin SHALL offer the switch as a `Snacks.toggle` with the id `lsg_live_follow`, named "Live View Follows Neovim", on the buffer-local key `<leader>uV`, set from the `keys.toggle_live_follow` option, which `false` turns off. Turning the switch on SHALL send the current buffer at once. A buffer with no `lsg lsp`, such as a terminal or the file explorer, SHALL send nothing.

This decides no page that `lsg` knows: the browser opens the route `lsg preview` gives the file, so the page cases of Logseq parity follow the requirement `Serve a garden's pages as publishing renders them` in the live-page-preview specification. Logseq 0.10.15 has no editor outside its own window; its main view always shows the page being edited, which following matches.

#### Scenario: Following a link in Neovim

- **WHEN** the browser shows the live view of `pages/Fruit.md` and the person follows a link to `pages/Pear.md` with `gd`
- **THEN** the browser shows the page of `pages/Pear.md` without `\V`

#### Scenario: The server sends the route

- **WHEN** a browser subscribes to the page of `pages/Fruit.md` and the editor that opened the view sends `lsg.liveFollow` with the URI of `pages/Pear.md`
- **THEN** the browser receives an update whose `follow` is the route of `pages/Pear.md`

#### Scenario: A buffer outside the garden

- **WHEN** the editor sends `lsg.liveFollow` with the URI of a file outside the garden
- **THEN** no browser receives a `follow` update

#### Scenario: The browser follows the Neovim that opened it

- **WHEN** two Neovims share the server, the first opened the view, and the second sends `lsg.liveFollow`
- **THEN** no browser receives a `follow` update

#### Scenario: The last Neovim to press `\V` leads

- **WHEN** the second Neovim then opens the view with `lsg.liveView` and sends `lsg.liveFollow` with the URI of `pages/Pear.md`
- **THEN** the browser receives an update whose `follow` is the route of `pages/Pear.md`

#### Scenario: Following turned off

- **WHEN** the person turns off `lsg_live_follow` with `<leader>uV` and switches to another page
- **THEN** Neovim sends no `lsg.liveFollow` and the browser stays on its page

#### Scenario: A terminal buffer

- **WHEN** the person switches from a page to a terminal buffer
- **THEN** Neovim sends no `lsg.liveFollow` and the browser stays on its page

### Requirement: Redraw query results as the person types

On a page that shows a query of its own, and on today's journal in a garden with default journal queries, the live view SHALL redraw the page after each change with the query results the new text gives, as Logseq 0.10.15 re-runs a query when the blocks it reads change ([`query_react.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/db/query_react.cljs#L92)). The view SHALL show no notice that the change waits for a save, unless the page shows another page's query box, as the `Queries` reason of `render_text` says.

#### Scenario: A task typed on today's journal

- **WHEN** the garden has a default journal query `(task TODO DOING)`, today's journal is open in Neovim and in the browser, and the person types `- DOING write the journal`
- **THEN** the browser shows the block and the default query's new count before the person saves

#### Scenario: A query on the page

- **WHEN** a page holds `{{query (task TODO)}}` and the person types a new `TODO` block on that page
- **THEN** the browser shows the query's results with the new block before the person saves

### Requirement: Keep the block under Neovim's cursor in view

`lsg lsp` SHALL answer the `workspace/executeCommand` command `lsg.liveCursor`, whose arguments are the URI of a document and a line of it counted from 1, with `null`. When the live view runs, the editor that sent the command is the one that last sent `lsg.liveView`, and the document is a page the view publishes, the view SHALL send each browser that shows the page an update whose `cursor` is the line, after any redraw of the page from the same batch of changes, and SHALL send the latest such line to a browser that opens the page later. The command SHALL change nothing when the view does not run, when another editor sent `lsg.liveView` since, or when the document is not a page the view publishes. With no arguments, from the leading editor, the view SHALL forget every line it remembered and send each browser of the view an update whose `cursor` is `null`; it SHALL do the same when another editor sends `lsg.liveView`.

On a `cursor` update with a line, the browser SHALL put the class `block-highlight` on the last block of the page's own outline whose `data-lsg-line` is at most the line, take it off every other block, open each collapsed block around it in the browser without changing the page's file, and scroll that block's first line to the middle of the window when the line is off screen. After each update that changes blocks, the browser SHALL mark the line again, and scroll only when the marked block is another block than the one it last scrolled to. On a `cursor` update of `null`, the browser SHALL take `block-highlight` off every block, mark no block after later updates until a `cursor` line arrives, and scroll to the block that line marks when it is off screen, even when it is the block it last scrolled to. While the person edits a block in the browser, a `cursor` update with a line SHALL change nothing on the page.

The Neovim plugin SHALL send `lsg.liveCursor` with the buffer's URI and the first line of the block under the cursor each time the cursor moves to another block, in normal or insert mode, under the same conditions that send `lsg.liveFollow`: after this Neovim has opened the live view and while `live_follow` is on. Entering a buffer SHALL send its cursor's block again. The `lsg_live_follow` switch on `<leader>uV` SHALL turn cursor following on and off with page following, and turning it off SHALL send `lsg.liveCursor` with no arguments.

This decides no page that `lsg` knows: the view marks a block on a page it already shows. Logseq 0.10.15 keeps the block being edited on screen, and marks a block it scrolls to with `block-highlight` ([`ui.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/ui.cljs#L94-L108)).

#### Scenario: The server sends the cursor's line

- **WHEN** a browser subscribes to the page of `pages/Fruit.md` and the editor that opened the view sends `lsg.liveCursor` with the URI of `pages/Fruit.md` and line 3
- **THEN** the browser receives an update whose `cursor` is 3

#### Scenario: A browser that opens the page later

- **WHEN** the editor sent `lsg.liveCursor` for `pages/Fruit.md` and line 3, and a browser then subscribes to that page
- **THEN** the browser receives an update whose `cursor` is 3

#### Scenario: Another page

- **WHEN** a browser shows the page of `pages/Fruit.md` and the editor sends `lsg.liveCursor` with the URI of `pages/Pear.md`
- **THEN** the browser receives no `cursor` update

#### Scenario: A Neovim that did not open the view

- **WHEN** two Neovims share the server, the first opened the view, and the second sends `lsg.liveCursor`
- **THEN** no browser receives a `cursor` update

#### Scenario: The browser marks the block that holds the line

- **WHEN** the browser shows blocks with `data-lsg-line` 1, 2 and 5 and receives `cursor` 4
- **THEN** the block with `data-lsg-line` 2 carries `block-highlight` and no other block does

#### Scenario: A block under a collapsed block

- **WHEN** the browser receives a `cursor` line inside a block whose parent is collapsed
- **THEN** the browser opens the parent, marks the block and scrolls to it, and the page's file keeps `collapsed:: true`

#### Scenario: Moving within one block

- **WHEN** the person moves the cursor from the first line of a block to its second line in Neovim
- **THEN** Neovim sends no `lsg.liveCursor`

#### Scenario: Moving to another block

- **WHEN** the person moves the cursor to the next block in Neovim
- **THEN** Neovim sends `lsg.liveCursor` with that block's first line

#### Scenario: Following turned off

- **WHEN** the person turns off `lsg_live_follow` with `<leader>uV` and moves the cursor to another block
- **THEN** Neovim sends `lsg.liveCursor` with no arguments once, and nothing for the move

#### Scenario: The mark goes when following is turned off

- **WHEN** two browsers show pages of the view, one with the block at line 3 of `pages/Fruit.md` marked, and the editor sends `lsg.liveCursor` with no arguments
- **THEN** each browser receives an update whose `cursor` is `null`
- **AND** no block of either page carries `block-highlight`

#### Scenario: The mark comes back when following is turned on

- **WHEN** the browser dropped its mark on the block at line 40 after a `cursor` of `null`, a change redraws the page, and the browser then receives `cursor` 40
- **THEN** the redraw marks no block
- **AND** the browser marks the block at line 40 and scrolls it to the middle of the window when it is off screen

#### Scenario: A page opened while following is off

- **WHEN** the view remembered line 3 of `pages/Fruit.md`, the editor sends `lsg.liveCursor` with no arguments, and a browser then subscribes to that page
- **THEN** the browser receives no `cursor` update

#### Scenario: A redraw of the cursor's block

- **WHEN** the person has scrolled the browser away from the marked block and a change in Neovim redraws that block
- **THEN** the browser marks the block again and does not scroll

### Requirement: Write an outline from the block editor

In the live view's block editor, Enter, Tab and Shift+Tab SHALL change the outline as Logseq 0.10.15's editor does ([`editor.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/editor.cljs#L536-L568), [`indent-outdent-blocks`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/modules/outliner/core.cljs#L802-L853)), each as one edit request that carries the editor's current text, so text typed before the key lands with it in one `workspace/applyEdit` and one undo step in Neovim:

- **Enter** SHALL split the block at the cursor: the block keeps the text before the cursor, and a new block holds the text after it with its leading whitespace removed. The new block SHALL be the block's first child when the block has children and no `collapsed:: true`, and SHALL otherwise follow the block and its children at the block's indentation. When the text before the cursor is blank and the text after it is not, an empty block SHALL go in above the block instead, and the block SHALL keep its text and properties. The block SHALL keep its `id::` and `collapsed::` lines, which Logseq's editor doesn't show, wherever the cursor was, and blank lines after the block SHALL stay after the new block. Enter inside a code fence SHALL add a line, as Shift+Enter does.
- **Tab** SHALL indent the block with its children under the block above it at the same level, as that block's last child, removing that block's `collapsed:: true` line, as the Neovim key does. A block with no block above it at its level SHALL keep its place.
- **Shift+Tab** SHALL outdent the block with its children when it has a parent: in place, so the blocks after it under the same parent become its children, or, with `:editor/logical-outdenting? true` in `logseq/config.edn`, after its parent's other children. A top-level block SHALL keep its place.

Each indentation step SHALL be a tab, as Logseq and the Neovim keys write it.

`lsg lsp` SHALL report the result as it reports a text edit, and a `landed` answer SHALL name the line of the block the editor opens on next and the page version that holds it: the new block, or the empty block above, after Enter; the moved block after Tab or Shift+Tab. Once the browser has drawn that version, it SHALL open the editor on that block, at the start of a new block and at the same place in the text of a moved one.

These keys change blocks within one page and decide no page `lsg` knows. A page reference typed into a new block makes a page as a reference typed in Neovim does, so the page cases of Logseq parity follow the requirement `Draw the page from the buffer`.

#### Scenario: Enter at the end of a block

- **WHEN** the person edits the block `third` of `- first\n\t- child\n- second\n  continued\n- third\n`, with the cursor at the end, and presses Enter
- **THEN** the buffer holds `- third\n-\n` at the end, unsaved, and the editor opens on the new empty block

#### Scenario: Enter in the middle of a block

- **WHEN** the person edits the block `second` with the cursor after `sec` and presses Enter
- **THEN** the buffer holds `- sec\n- ond\n  continued\n` in its place, and the editor opens at the start of `ond`

#### Scenario: Enter on a block with children

- **WHEN** the person edits the block `first`, which has the child `child`, with the cursor at the end, and presses Enter
- **THEN** the new block goes in as the first child of `first`, before `child`, with `child`'s indentation

#### Scenario: Enter at the start of a block

- **WHEN** the person edits a block `second\nid:: 1234` with the cursor at the start and presses Enter
- **THEN** an empty block goes in above it, the block keeps `id:: 1234`, and the editor opens on the empty block

#### Scenario: Enter keeps the block's id

- **WHEN** the person edits the block `a\nid:: 1234` with the cursor at the end of `a` and presses Enter
- **THEN** the buffer holds `- a\n  id:: 1234\n-\n`, so references to the block still find it

#### Scenario: Tab indents with the children

- **WHEN** the person edits the block `second` and presses Tab
- **THEN** the buffer holds `\t- second\n\t  continued\n` after `child`, and the editor stays on `second`

#### Scenario: Tab with nothing to indent under

- **WHEN** the person edits the block `first`, the first block of the page, and presses Tab
- **THEN** the buffer is unchanged, Neovim receives no request, and the editor stays on `first`

#### Scenario: Shift+Tab outdents in place

- **WHEN** the page holds `- a\n\t- b\n\t- c\n` and the person presses Shift+Tab on `b`
- **THEN** the buffer holds `- a\n- b\n\t- c\n`, so `c` becomes `b`'s child

#### Scenario: Logical outdenting

- **WHEN** `logseq/config.edn` holds `:editor/logical-outdenting? true`, the page holds `- a\n\t- b\n\t- c\n` and the person presses Shift+Tab on `b`
- **THEN** the buffer holds `- a\n\t- c\n- b\n`

#### Scenario: Text typed before Tab

- **WHEN** the person changes the text of `second` to `second!` and presses Tab
- **THEN** Neovim receives one `workspace/applyEdit` that both changes the text and indents the block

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

### Requirement: Fold and unfold blocks with Logseq's keys

In the live view of a page an editor has open, `Mod+Up` and `Mod+Down`, where Mod is Command on macOS and Control elsewhere, SHALL fold and unfold blocks of the page's own outline as Logseq 0.10.15's `collapse!` and `expand!` do ([`editor.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/editor.cljs#L3510-L3584)), and `t` followed by `o` within a second, outside every text field and without modifiers, SHALL act as Logseq's `toggle-open!`:

- In the block editor, `Mod+Up` SHALL send the editor's text with the action `collapse` when the block has children and its text holds no `collapsed:: true`, and `Mod+Down` SHALL send it with the action `expand` when its text holds a `collapsed::` line. `lsg lsp` SHALL give the block that text and then set its fold as the fold request does, in one edit, and the editor SHALL open again on the block at the same caret. Otherwise the key SHALL change nothing.
- The keys SHALL read a block that the view opened around Neovim's cursor, and whose file keeps `collapsed:: true`, as closed.
- With blocks selected, `Mod+Up` SHALL close each selected block that has children and is open, and `Mod+Down` SHALL open each selected block that is closed. The selection SHALL stay.
- With no block edited or selected, `Mod+Up` SHALL close every open block with children at the deepest level among the blocks a person can see, and `Mod+Down` SHALL open every closed block at the shallowest level that has one.
- `t o` SHALL open every closed block of the page when any is closed, and otherwise close every block that has children.

Each key press SHALL send one request, so Neovim records one undo step. The fold request SHALL take an optional `lines` list of the first lines of more blocks, and `lsg lsp` SHALL set the fold of the block on `line` and of each block on `lines` in one `workspace/applyEdit`, answering as for one block; a line that starts no block SHALL make the answer `stale`. The browser SHALL show why a fold did not land beside the first block, as for a click on an arrow.

The keys change block properties on a page the view already shows and decide no page that `lsg` knows, so the page cases of Logseq parity don't apply. Logseq binds the keys in [`config.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/modules/shortcut/config.cljs#L310-L314) and [`config.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/modules/shortcut/config.cljs#L533-L534).

#### Scenario: Close the edited block

- **WHEN** the person edits the block `- first` of `- first\n\t- child\n`, types ` one` at its end and presses `Mod+Up`
- **THEN** Neovim is asked for one edit, its buffer holds `- first one\n  collapsed:: true\n\t- child\n`, and the editor is open on the block

#### Scenario: A block without children

- **WHEN** the person presses `Mod+Up` in the editor of a block with no children
- **THEN** nothing is sent and the editor stays open

#### Scenario: Open a selected block

- **WHEN** the block `- first\n  collapsed:: true\n\t- child\n` is selected and the person presses `Mod+Down`
- **THEN** the buffer holds `- first\n\t- child\n` and the block stays selected

#### Scenario: Mod+Down opens only the block

- **WHEN** a selected closed block has a closed child and the person presses `Mod+Down`
- **THEN** the block opens and its child keeps `collapsed:: true`

#### Scenario: Close one level at a time

- **WHEN** the page holds `- a\n\t- b\n\t\t- c\n`, nothing is selected and the person presses `Mod+Up` twice
- **THEN** the first press closes `b` and the second closes `a`

#### Scenario: Toggle every block

- **WHEN** the page holds `- a\n\t- b\n\t\t- c\n- d\n\t- e\n` with no closed block and the person presses `t` then `o`
- **THEN** one edit gives `a`, `b` and `d` the line `collapsed:: true`, and pressing `t` then `o` again removes all three lines in one edit

#### Scenario: Fold several blocks in one request

- **WHEN** the buffer holds `- a\n\t- b\n- c\n\t- d\n` at version 1 and the browser posts a fold of line 1 with `lines: [3]` and `collapsed: true`
- **THEN** the editor receives one edit that makes the text `- a\n  collapsed:: true\n\t- b\n- c\n  collapsed:: true\n\t- d\n`

#### Scenario: A key in a text field

- **WHEN** the focus is in a text field other than the block editor, such as a plugin's input, and the person types `t` then `o`
- **THEN** no block folds

### Requirement: Open the clicked page in Neovim

When the person clicks a link in a page of the live view to another page the view serves, with the main mouse button and no modifier key, the browser SHALL tell the view the link's route with `POST /_lsg/live/visit`, which carries the view's token, and SHALL then load the page itself as any link loads, so the browser's Back button returns to the page before. A link to one of the view's own files under `/_lsg/`, a link to another site and a link with a `target` SHALL send nothing.

On a visit, when the route is a page the view publishes and following is on for the editor that last sent `lsg.liveView`, `lsg lsp` SHALL ask that editor to show the page's file with `window/showDocument`, taking the focus. A page whose file exists SHALL open that file. A page with no file, such as a namespace parent or a page only references name, SHALL open the file Logseq would create for its title, as `gd` opens it, and `lsg lsp` SHALL NOT write the file. The page's name is already a link in the garden, so a visit SHALL NOT ask for a URL-safe name, as `lsg.openPage` asks for a new name where `:lsg/url-safe-page-names` is on. The home page's route SHALL open the page `:default-home` names, when it names one. A visit SHALL ask nothing when the view does not run, when following is off, when the route is a list such as All pages or the graph, or when the editor did not announce `window.showDocument.support`.

Following SHALL be on when `lsg.liveView` starts leading, unless its optional second argument is an object whose `follow` is `false`. `lsg.liveFollow` SHALL turn following on, with a URI or with no arguments, which the plugin sends when its switch comes on in a buffer that is no page, and `lsg.liveCursor` with no arguments SHALL turn it off. The Neovim plugin SHALL send `live_follow` as `follow` with `lsg.liveView`, and `lsg.liveFollow` with no arguments when the `lsg_live_follow` switch comes on, so with `<leader>uV` off a click moves only the browser.

Once Neovim has the page open, the browser SHALL show the page drawn from its buffer, so the person can edit its blocks from the browser, as for any page open in an editor. The browser SHALL NOT follow Neovim back to the page it is leaving while it loads the clicked page.

This decides no page that `lsg` knows: the route is one the view already serves, and the file is the one `gd` opens for the page's title, so the page cases of Logseq parity follow the requirement `Serve a garden's pages as publishing renders them` in the live-page-preview specification and the definition capability. Logseq 0.10.15 has no editor outside its own window; a click on a link there opens the page for editing, which this matches.

#### Scenario: A click on a page with a file

- **WHEN** the editor that opened the view has following on and the browser posts a visit to the route of `pages/Pear.md`
- **THEN** `lsg lsp` sends that editor `window/showDocument` for `pages/Pear.md` with `takeFocus` true

#### Scenario: A click on a page without a file

- **WHEN** the browser posts a visit to the route of the namespace parent `Plants` of `pages/Plants___Fern.md`, which no file holds
- **THEN** `lsg lsp` sends `window/showDocument` for the file Logseq would create for `Plants`
- **AND** no file is written

#### Scenario: Following is off

- **WHEN** the editor opened the view with `follow` set to `false`, or turned following off with `lsg.liveCursor` with no arguments, and the browser posts a visit
- **THEN** `lsg lsp` sends no `window/showDocument`

#### Scenario: Another Neovim opened the view since

- **WHEN** two Neovims share the server, the second opened the view last, and the browser posts a visit
- **THEN** only the second Neovim receives `window/showDocument`

#### Scenario: A route that is no page

- **WHEN** the browser posts a visit to a route the view does not serve as a page, such as the graph
- **THEN** `lsg lsp` sends no `window/showDocument`

#### Scenario: Another site posts a visit

- **WHEN** a request to `/_lsg/live/visit` carries no token or the wrong one
- **THEN** the view answers 403 and Neovim opens nothing

#### Scenario: Editing the clicked page from the browser

- **WHEN** Neovim opens the clicked page in a buffer
- **THEN** the browser receives an update with the buffer's version and the page's source, and a click on a block opens the block editor

### Requirement: Check and uncheck a task from the browser

In the live view, the checkbox of a task in the page's own outline SHALL be enabled; a checkbox in an embedded block, a block reference or a query result SHALL stay disabled, and the published site SHALL keep every checkbox disabled. A click on an enabled checkbox SHALL NOT open the block editor. The browser SHALL send the click with the block's first line and the page version the page was drawn from, with the view's token. `lsg lsp` SHALL refuse a click whose page version is older than the page's latest, or whose editor has since closed the page, as `stale`, without asking any editor, and SHALL also answer `stale` when the garden index's text of the page differs from that editor's buffer. Otherwise it SHALL plan the click as `lsg.toggleTaskDone` plans it, with `GardenIndex::toggle_task_done` at the block's first line, and send the planned edits to that editor with `workspace/applyEdit`, naming its buffer version. The edit SHALL leave the buffer unsaved.

`lsg lsp` SHALL report the click's result as it reports a text edit's: `landed` when the editor's next change leaves the block at the followed line holding the planned text, `stale` when it does not, `refused` when the editor answers that it did not apply the edit or the planner refuses the block, and `timeout` when no change arrives within 2 seconds. While the answer is pending, the browser SHALL keep the box as the person clicked it and SHALL NOT accept another click on it. For a result other than `landed`, the browser SHALL put the box back as it was and show the result beside the block.

#### Scenario: Checking an open task

- **WHEN** the page holds `- TODO buy milk` and the person clicks its checkbox in the browser
- **THEN** the Neovim buffer holds `- DONE buy milk`, unsaved, and the browser shows the task checked

#### Scenario: Unchecking a done task

- **WHEN** the page holds `- DONE buy milk` in a garden whose workflow is `now` and the person clicks its checked box
- **THEN** the Neovim buffer holds `- LATER buy milk`, as `:Lsg done` would write it

#### Scenario: A running clock closes

- **WHEN** the garden tracks time, the page holds a `DOING` task with an open `CLOCK:` line, and the person clicks its checkbox
- **THEN** the buffer holds the task as `DONE` with the `CLOCK:` line closed, the same text `:Lsg done` writes

#### Scenario: A click from an older version

- **WHEN** the person types in Neovim after the browser drew the page, and then clicks a checkbox from that drawing
- **THEN** the browser puts the box back, shows that the click did not land because the page changed, and Neovim receives no request

#### Scenario: A click without the token

- **WHEN** a request posts a click without the view's token
- **THEN** the view answers `403` and Neovim receives no request

#### Scenario: A task in an embedded block

- **WHEN** the page embeds a block of another page that holds a `TODO` task
- **THEN** the embedded task's checkbox stays disabled

#### Scenario: The published site

- **WHEN** `lsg publish` writes a page with a `TODO` task
- **THEN** the task's checkbox is disabled

### Requirement: Join blocks from the block editor

In the live view's block editor, Backspace with the cursor at the start of the text and nothing selected, and Delete with the cursor at the end of the text, or before the `id::` and `collapsed::` lines that end it, and nothing selected, SHALL join two blocks as Logseq 0.10.15's editor does ([`keydown-backspace-handler`, `keydown-delete-handler`, `delete-block!` and `delete-concat`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/editor.cljs#L825-L869)), each as one edit request that carries the editor's current text, so text typed before the key lands with it in one `workspace/applyEdit` and one undo step in Neovim. Elsewhere in the text, or with Ctrl, Alt, Meta or Shift held, the keys SHALL delete characters as in any text box.

- **Backspace** SHALL remove the block and add its text, without its property lines, to the end of the previous block the page shows, the nearest block above it that no collapsed block hides. The block's children SHALL become the children of the block above it at the same level. When the block has children, Backspace SHALL change nothing unless the block above it at the same level exists and has no children, as Logseq refuses that join. On the page's first block, Backspace SHALL remove the block only when its text is blank apart from `id::` and `collapsed::` lines, it has no children and the page has another block, and SHALL then close the editor; otherwise it SHALL change nothing.
- **Delete** SHALL remove the next block and add its text to the end of the block: the block's first child when the block has children and no `collapsed:: true`, and otherwise the block after it at the same level, whose children become the block's children. Delete SHALL change nothing when there is no such block, when that first child has children, or when the block is collapsed and the block after it has children.

The joined text SHALL be the upper block's text, without its `id::` and `collapsed::` lines, followed directly by the lower block's text. When the lower block has an `id::`, which Logseq writes when something references the block and leaves afterwards, the joined block SHALL take the lower block's `id::` and its other properties, which replace the upper block's properties of the same name, as Logseq gives the joined block the removed block's identity; the upper block's `id::` and the references to it SHALL be lost, as in Logseq. Otherwise the joined block SHALL keep the upper block's `id::` and `collapsed::`; Backspace SHALL drop the lower block's property lines, and Delete SHALL keep them as text, as Logseq does. The joined block's property lines SHALL follow its first line, and blank lines after the lower block SHALL stay.

`lsg lsp` SHALL report the result as it reports a text edit. A `landed` answer SHALL name the line of the joined block, the page version that holds it and `caret`, the place of the join in the joined block's text, counted in UTF-16 code units as the browser counts. Once the browser has drawn that version, it SHALL open the editor on the joined block with the cursor at `caret`. When the key changes nothing, the editor SHALL stay on the block with the cursor where it was.

These keys change blocks within one page and decide no page `lsg` knows, so the page cases of Logseq parity don't apply.

#### Scenario: Backspace joins the block to the one above

- **WHEN** the page holds `- first\n- second\n` and the person presses Backspace at the start of `second`
- **THEN** the buffer holds `- firstsecond\n`, unsaved, and the editor opens on `firstsecond` with the cursor after `first`

#### Scenario: Backspace removes an empty block

- **WHEN** the page holds `- first\n-\n- third\n` and the person presses Backspace in the empty block
- **THEN** the buffer holds `- first\n- third\n`, and the editor opens at the end of `first`

#### Scenario: Backspace joins to the last visible child above

- **WHEN** the page holds `- a\n\t- a1\n- b\n` and the person presses Backspace at the start of `b`
- **THEN** the buffer holds `- a\n\t- a1b\n`

#### Scenario: Backspace skips a collapsed block's children

- **WHEN** the page holds `- a\n  collapsed:: true\n\t- a1\n- b\n` and the person presses Backspace at the start of `b`
- **THEN** the buffer holds `- ab\n  collapsed:: true\n\t- a1\n`

#### Scenario: The children move with the joined block

- **WHEN** the page holds `- a\n- b\n\t- b1\n` and the person presses Backspace at the start of `b`
- **THEN** the buffer holds `- ab\n\t- b1\n`

#### Scenario: Backspace refuses a join that would mix two sets of children

- **WHEN** the page holds `- a\n\t- a1\n- b\n\t- b1\n` and the person presses Backspace at the start of `b`
- **THEN** the buffer is unchanged, Neovim receives no request, and the editor stays on `b`

#### Scenario: Backspace on the page's first block

- **WHEN** the person presses Backspace at the start of the page's first block, which holds text
- **THEN** the buffer is unchanged and the editor stays on the block

#### Scenario: Delete joins the next block

- **WHEN** the page holds `- first\n- second\n` and the person presses Delete at the end of `first`
- **THEN** the buffer holds `- firstsecond\n`, and the editor stays on it with the cursor after `first`

#### Scenario: Delete joins the first child

- **WHEN** the page holds `- a\n\t- a1\n\t- a2\n` and the person presses Delete at the end of `a`
- **THEN** the buffer holds `- aa1\n\t- a2\n`

#### Scenario: Delete on the last block

- **WHEN** the person presses Delete at the end of the page's last block
- **THEN** the buffer is unchanged and the editor stays on the block

#### Scenario: A referenced block keeps its id

- **WHEN** the page holds `- a\n  id:: 1111\n- b\n  id:: 2222\n` and the person presses Backspace at the start of `b`
- **THEN** the buffer holds `- ab\n  id:: 2222\n`, so references to `b` find the joined block

#### Scenario: The upper block keeps its id

- **WHEN** the page holds `- a\n  id:: 1111\n- b\n` and the person presses Backspace at the start of `b`
- **THEN** the buffer holds `- ab\n  id:: 1111\n`

#### Scenario: Text typed before Backspace

- **WHEN** the person changes the text of `second` to `2nd`, moves the cursor to the start and presses Backspace
- **THEN** Neovim receives one `workspace/applyEdit`, and the buffer holds `- first2nd\n`

### Requirement: Move a block from the block editor

In the live view's block editor, `Mod+Shift+Up` and `Mod+Shift+Down` on macOS, and `Alt+Shift+Up` and `Alt+Shift+Down` on other systems, SHALL move the block with its children as Logseq 0.10.15's `move-blocks-up-down` does ([`config.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/modules/shortcut/config.cljs#L285-L289), [`core.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/modules/outliner/core.cljs#L760-L799)), and as Neovim's `Alt+k` and `Alt+j` do in a Logseq buffer. Each key SHALL send one edit request that carries the editor's current text, so text typed before the key lands with the move in one `workspace/applyEdit` and one undo step in Neovim.

- **Up** SHALL move the block above the block before it at the same level, with that block's children. A first child SHALL move to the end of its parent's previous sibling's children; a first child whose parent has no previous sibling, and a top-level first block, SHALL keep their place.
- **Down** SHALL move the block below the block after it at the same level, with that block's children. A last child SHALL move to the start of its parent's next sibling's children; a last child whose parent has no next sibling, and the last top-level block, SHALL keep their place.

The block SHALL keep its indentation, and the blank lines after a block SHALL stay where they are. A move that would leave the page as it is SHALL be reported `landed` without asking the editor. `lsg lsp` SHALL report the result as it reports Tab's, naming the moved block's new line and the page version that holds it, and the browser SHALL reopen the editor on the moved block, at the same place in its text, once it has drawn that version.

These keys move blocks within one page and decide no page `lsg` knows, so the page cases of Logseq parity don't apply.

#### Scenario: Move a block up past its sibling

- **WHEN** the page holds `- a\n- b\n\t- b1\n- c\n` and the person presses `Mod+Shift+Up` on macOS in the editor of `b`
- **THEN** the buffer holds `- b\n\t- b1\n- a\n- c\n`, unsaved, and the editor stays on `b`

#### Scenario: Move a block down past its sibling

- **WHEN** the page holds `- a\n- b\n\t- b1\n- c\n` and the person presses `Alt+Shift+Down` on Linux in the editor of `b`
- **THEN** the buffer holds `- a\n- c\n- b\n\t- b1\n`

#### Scenario: A first child moves into the previous parent

- **WHEN** the page holds `- a\n\t- a1\n- b\n\t- b1\n` and the person moves `b1` up
- **THEN** the buffer holds `- a\n\t- a1\n\t- b1\n- b\n`

#### Scenario: A last child moves into the next parent

- **WHEN** the page holds `- a\n\t- a1\n- b\n\t- b1\n` and the person moves `a1` down
- **THEN** the buffer holds `- a\n- b\n\t- a1\n\t- b1\n`

#### Scenario: The first block stays

- **WHEN** the person moves the first block of the page up
- **THEN** the buffer is unchanged, Neovim receives no request, and the editor stays on the block

#### Scenario: Text typed before the move

- **WHEN** the person changes the text of `b` to `b!` and moves it up
- **THEN** Neovim receives one `workspace/applyEdit` that both changes the text and moves the block

### Requirement: Move Neovim's cursor to the clicked block

When the person clicks a block's text in the live view, away from its links and controls, the browser SHALL post a visit to `/_lsg/live/visit` with the view's token, the page's route, the block's `data-lsg-line` as `line`, and the page version the browser shows as `version`, and SHALL still open the block's editor as before. A block without `data-lsg-line`, such as a block of an embed, and a page no editor has open, which carries no block lines, SHALL send no visit.

On a visit with a `line`, to a page that has a file, while following is on for the editor that last sent `lsg.liveView`, `lsg lsp` SHALL send that editor `window/showDocument` for the page's file with `takeFocus` true and an empty `selection` at the start of the block's text on that line: after the `- ` marker, or on the `-` of a line that holds only `-`, counted in the editor's position encoding. `lsg lsp` SHALL read the line from the text the visit's version was drawn from. When the page has a newer version than the one the visit names, when the leading editor's buffer of the page doesn't hold that text, or when the line is past the end of that text, `lsg lsp` SHALL send `window/showDocument` without a `selection`. Each case where a visit asks nothing, as the requirement `Open the clicked page in Neovim` lists them, SHALL also ask nothing here.

Before the browser posts the visit, it SHALL take the clicked block as the block it last scrolled to, so a `cursor` update for that block's line, which Neovim sends once its cursor moves there, marks the block without scrolling the page. When no such update arrives soon after the click, the browser SHALL forget the note. When the browser's editor closes, the browser SHALL mark the block under Neovim's cursor again.

This decides no page that `lsg` knows: the visit opens a page the view already serves, at the file the visit already picks. Logseq 0.10.15 has no editor outside its own window; a click on a block there puts the cursor in that block.

#### Scenario: A click on a block moves Neovim's cursor

- **WHEN** the editor that opened the view has following on and has `pages/Fruit.md` open at the version the browser shows, and the browser posts a visit to the page's route with `line` 3, whose text is `  - pear`
- **THEN** `lsg lsp` sends that editor `window/showDocument` for `pages/Fruit.md` with `takeFocus` true and a selection that starts and ends at line 2, character 4, counted from 0

#### Scenario: Another Neovim drew the page

- **WHEN** two Neovims have `pages/Fruit.md` open, the first opened the view, the second added the unsaved block `    - new` as line 2, and the browser posts a visit with `line` 2 and the version that change made
- **THEN** the first Neovim receives `window/showDocument` for the page with no selection
- **AND** once the first Neovim's buffer holds the same text, a visit with `line` 2 and the newest version selects line 1, character 6

#### Scenario: A click on a page that changed since it was drawn

- **WHEN** the browser posts a visit with a `version` older than the page's latest version
- **THEN** `lsg lsp` sends `window/showDocument` for the page with no selection

#### Scenario: Following is off

- **WHEN** the editor turned following off and the browser posts a visit with a `line`
- **THEN** `lsg lsp` sends no `window/showDocument`

#### Scenario: The browser posts the clicked block's line

- **WHEN** the person clicks the text of the block with `data-lsg-line` 5
- **THEN** the browser posts a visit with the page's route, `line` 5 and the version it shows, and opens the block's editor

#### Scenario: Neovim's answer doesn't scroll the page

- **WHEN** the person clicks the block with `data-lsg-line` 40, off the middle of the window, and the browser then receives `cursor` 40
- **THEN** the block carries `block-highlight` and the browser does not scroll

### Requirement: Complete page names, tags and properties in the block editor

The live view's block editor SHALL offer completion after `[[`, after `#` and in a property line, as Logseq 0.10.15 starts the page search on `[[`, the tag search on `#` ([`commands.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/commands.cljs#L651-L655)) and the property search on `::`, and shows the matches in a menu under the caret ([`editor.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/editor.cljs#L105-L176)).

After each change to the editor's text, when the text before the caret on its line holds `[[`, `#`, `::` or `/`, or starts with `<`, the browser SHALL post to `/_lsg/live/complete` with the view's token a body holding `source`, `line`, `version`, the editor's text as `content` and the caret as `caret`, counted in UTF-16 code units. `lsg lsp` SHALL put `content` in place of the block's own lines in the text of that version, written with the block's indent and bullet, and SHALL answer with the items `textDocument/completion` gives at the caret in that text, in the same order. Each item SHALL carry its `label`, its `detail` when it has one, and `from`, `to` and `text`: the part of the editor's text the item replaces, in UTF-16 code units, and the text that replaces it. `lsg lsp` SHALL answer with no items for a block reference after `((`, and with the items of `/` and `<` commands as the requirement "Run `/` and `<` commands from the block editor" says, and SHALL answer as `/_lsg/live/block` does for a page version that is not the latest or a page no editor has open.

Which pages the items name SHALL follow the completion requirements of the `language-server` capability, including pages with a file, pages that only links, tags or property values name, aliases, namespace parents without a file, journals, letter case, hidden pages, property pages and built-in pages, since the items are the language server's.

The browser SHALL show the items in a menu under the caret, with the first item selected. While the menu is open, `Up` and `Down` SHALL move the selection, `Enter` and a click on an item SHALL write the selected item into the editor and close the menu, and `Escape` SHALL close the menu and leave the editor open. These keys SHALL go to the menu before any other binding of the editor. The written item SHALL change only the editor's text; it reaches the buffer when the person leaves the block, as any typing does. A request with no items, and a newer request, SHALL close or replace the menu.

#### Scenario: Complete a page name after `[[`

- **WHEN** the garden has `pages/Pear.md`, the person types `[[Pe` at the end of a block's text in the editor
- **THEN** the menu lists `Pear` first, as Neovim's completion does at the same place
- **AND** `Enter` makes the editor's text end with `[[Pear]]`, with the caret after it, and the buffer is unchanged

#### Scenario: The request carries the unsaved text

- **WHEN** the browser posts `content` `see [[Pe` and `caret` 8 for a block whose buffer text is `- see`
- **THEN** `lsg lsp` answers with an item `Pear` whose `from` is 6, whose `to` is 8 and whose `text` is `Pear]]`

#### Scenario: Complete a tag

- **WHEN** the person types `#Pe` in the editor
- **THEN** the menu lists `Pear`, and `Enter` writes `#Pear`

#### Scenario: Complete a property value

- **WHEN** another page has `type:: fruit` and the person types `type:: fr` on a continuation line of a block
- **THEN** the menu lists `fruit`

#### Scenario: Escape closes only the menu

- **WHEN** the menu is open and the person presses `Escape`
- **THEN** the menu closes, the editor stays open with its text, and no edit goes to Neovim

#### Scenario: Up and Down go to the open menu

- **WHEN** the menu is open and the person presses `Down`
- **THEN** the second item is selected and the caret stays where it was

#### Scenario: A block reference opens no menu

- **WHEN** the browser posts `content` `((ab` for a block
- **THEN** `lsg lsp` answers with no items

#### Scenario: A stale version

- **WHEN** the browser posts a `version` older than the page's latest version
- **THEN** `lsg lsp` answers `409` with `result` `stale`

### Requirement: Undo and redo from the browser

In the live view, `Mod+Z` SHALL undo the last change to the page and `Mod+Shift+Z` or `Mod+Y` SHALL redo it, where `Mod` is Command on macOS and Control elsewhere, as Logseq 0.10.15 binds `:editor/undo` and `:editor/redo` ([`config.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/modules/shortcut/config.cljs#L334-L338)). The keys SHALL work in the block editor and outside it, and SHALL leave other text fields, such as a plugin's input, to the browser.

The browser SHALL send the page version it shows, and `lsg lsp` SHALL send an `lsg/undo` request, with the buffer's URI and `redo` set for a redo, to the editor that made that version, so the browser and Neovim share one history. The result SHALL settle as an edit does:

- `landed` with the page version that holds the change, when that editor's next change to the buffer arrives;
- `stale` when the browser names an older version, or `closed` when no editor has the page open, without asking an editor;
- `nothing` when the editor answers `applied: false`, because it has no change to undo or redo; the browser SHALL show nothing for it, as Logseq does;
- `unsupported` when the editor answers with an error or with anything but `applied`, as Neovim without lsg's plugin does; the browser SHALL say that undo in the live view needs lsg's Neovim plugin;
- `timeout` when no change arrives in time.

In the block editor, the browser SHALL first send the editor's text when it changed, as Logseq's `undo!` saves the block before it undoes ([`history.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/history.cljs#L40-L63)), and close the editor, and then undo or redo once that edit has landed. When the edit doesn't land, the browser SHALL report why beside the block and SHALL NOT undo, since an undo then would take back an older change. A redo after changed text therefore finds nothing to redo, as in Neovim after typing.

Undo and redo change one page's text and decide no page `lsg` knows, so the page cases of Logseq parity don't apply.

#### Scenario: Undo a block moved in the browser

- **WHEN** the person moves a block up with the outline keys and then presses `Mod+Z` outside the block editor
- **THEN** `lsg lsp` sends `lsg/undo` for the page's buffer to the editor that made the shown version, the editor's next change settles the request as `landed` with the new page version, and the browser draws the block back in its place

#### Scenario: Redo

- **WHEN** the person presses `Mod+Shift+Z` or `Mod+Y` after an undo
- **THEN** `lsg lsp` sends `lsg/undo` with `redo: true`

#### Scenario: Undo in the block editor saves the text first

- **WHEN** the person changes a block's text in the editor and presses `Mod+Z`
- **THEN** the browser sends the text as an edit, closes the editor, and once the edit lands sends the undo, which takes the text back

#### Scenario: A save that doesn't land

- **WHEN** the person changes a block's text in the editor and presses `Mod+Z`, and the text edit settles as `stale`
- **THEN** the browser reports `stale` beside the block and sends no undo

#### Scenario: Nothing to undo

- **WHEN** the editor answers the request with `applied: false`
- **THEN** the result is `nothing` and the browser shows no message

#### Scenario: An editor without the plugin

- **WHEN** the editor answers the request with an error
- **THEN** the result is `unsupported` and the browser says undo needs lsg's Neovim plugin

#### Scenario: An older version

- **WHEN** the browser names a page version older than the latest
- **THEN** the result is `stale` and no editor receives a request

### Requirement: Move to the block above or below from the block editor

In the live view's block editor, `Up` and `Down` with no modifier SHALL act as Logseq 0.10.15's `keydown-up-down-handler` does ([`editor.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/editor.cljs#L2558-L2605)):

- With text selected, `Up` SHALL put the caret at the selection's start and `Down` at its end.
- Otherwise, `Up` with the caret on the text's first visual row, and `Down` on its last, SHALL send the editor's text as leaving the block does and open the editor of the previous or next block of the page's own outline that the browser shows, skipping blocks inside a closed fold and blocks without a line in the page, such as the blocks of an embed. The new editor SHALL open once the page version that holds the edit is drawn, with the caret on the last line of the block above, or the first line of the block below, at the column the caret had in its own line, or at that line's end when the line is shorter. While Neovim's following switch is on, Neovim's cursor SHALL move to the new block, as a click on the block moves it. An edit that doesn't land SHALL show its result beside its block, and no editor SHALL open.
- With no such block, `Up` SHALL put the caret at the start of the text and `Down` at the end of the text Logseq's editor shows, before the `id::` and `collapsed::` lines.
- On any other row, the keys SHALL move the caret a row, as a textarea does.

While the block editor's completion menu is open, the keys move in the menu instead, as in Logseq. A row is a line as the browser draws it, so a long line that wraps has several rows. The last row is the last before the `id::` and `collapsed::` lines at the end of the block, which Logseq's editor hides, so `Down` on the block's own text leaves a block that has them. These keys move between blocks of one page and decide no page `lsg` knows, so the page cases of Logseq parity don't apply.

#### Scenario: Down on the last row opens the next block

- **WHEN** the page holds `- first\n- second\n` and the person edits `first`, types `, typed` at its end and presses `Down`
- **THEN** the Neovim buffer holds `- first, typed\n- second\n`, unsaved, the editor of `second` is open, and Neovim's cursor is on `second`

#### Scenario: Up keeps the column

- **WHEN** the page holds `- first line\n  more\n- second\n` and the person presses `Up` with the caret after `se` in `second`
- **THEN** the editor of the first block is open with the caret after `mo` on its last line, `more`

#### Scenario: A folded block is skipped

- **WHEN** the page holds `- a\n  collapsed:: true\n\t- a1\n- b\n` with `a` folded in the browser, and the person presses `Up` in the editor of `b`
- **THEN** the editor of `a` opens

#### Scenario: Down leaves a block with a collapsed:: line

- **WHEN** the editor of `a` holds `a\ncollapsed:: true` and the person presses `Down` with the caret on `a`
- **THEN** the editor of the next shown block opens

#### Scenario: Down into a child block

- **WHEN** the page holds `- b\n\t- b1\n` and the person changes `b` to `b, typed` and presses `Down`
- **THEN** the buffer holds `- b, typed\n\t- b1\n` and the editor of `b1` is open

#### Scenario: The first block has nowhere to go

- **WHEN** the person presses `Up` on the first row of the page's first block, with the caret after its third character
- **THEN** the editor stays open with the caret at the start of the text, and Neovim receives no request

#### Scenario: A row inside a wrapped line

- **WHEN** the first line of a block wraps onto a second row and the person presses `Up` with the caret on that second row
- **THEN** the caret moves to the first row and the editor stays on the block

#### Scenario: A selection collapses

- **WHEN** text is selected in the editor and the person presses `Down`
- **THEN** the caret is at the selection's end and the editor stays on the block

### Requirement: Run `/` and `<` commands from the block editor

The live view's block editor SHALL offer Logseq's `/` commands after a `/` and its block commands after a `<` that starts a line, as Logseq 0.10.15 opens its command menu on `/` and its block command menu on `<` ([`commands` and `block-commands` in `editor.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/editor.cljs#L34-L103)). The items SHALL be the commands `textDocument/completion` offers at the same place, in the same order, and each SHALL write what that command writes in Neovim, with the caret where it puts the cursor ([`commands.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/commands.cljs)).

For each command, `lsg lsp` SHALL apply the command's text and its edits to the page text that holds the editor's text in place of the block. When the result changes only the block's own lines, written with the block's indent and bullet, the item SHALL carry `content`, the block's new text, and `stops`, the caret stops in it in UTF-16 code units: the command's cursor, then, for a command with a second stop such as `/Link`, the second stop and the end of the command's text. Picking the item SHALL set the editor's text to `content` and put the caret at the first stop, and SHALL change only the editor's text. While stops remain, `Tab` SHALL move the caret to the next stop instead of indenting the block, and text typed before a later stop SHALL move that stop with it. A link or tag picked from the menu while stops remain SHALL move the later stops with the text it writes. The stops SHALL end at the last stop, when the person moves the caret with an arrow key, `Home`, `End` or a click, or when the editor closes.

When the result changes lines outside the block, such as a template's blocks or the property `/Number children` sets on each child, the item SHALL carry `buffer: true`. Picking it SHALL post to `/_lsg/live/edit` with `action` `command`, the editor's text as `content`, the caret as `caret` and the item's `label`. `lsg lsp` SHALL run the completion again at that caret, apply the command with that label, and send the result to Neovim as one edit, confirmed as an outline key's edit is, and the editor SHALL open again on the block that holds the command's cursor, at that cursor. When no command with that label is offered there, `lsg lsp` SHALL answer `stale`.

The commands decide no page that `lsg` knows, apart from `/Template`, whose templates the `language-server` capability lists, so the page cases of `.claude/rules/logseq-parity.md` don't apply.

#### Scenario: A task marker goes at the start of the block

- **WHEN** the editor holds `buy pears /TOD` with the caret at its end and the person picks `TODO`
- **THEN** the editor holds `TODO buy pears ` with the caret after it, and the buffer is unchanged

#### Scenario: A heading changes the first line

- **WHEN** the editor holds `Fruit /h2` and the person picks `h2`
- **THEN** the editor holds `## Fruit `

#### Scenario: A link takes its URL and then its label

- **WHEN** the editor holds `see /Link` and the person picks `Link`
- **THEN** the editor holds `see []()` with the caret between `(` and `)`
- **AND** after typing `https://x.org` and pressing `Tab`, the caret is between `[` and `]`
- **AND** after typing `X` and pressing `Tab`, the caret is after `)`, and the next `Tab` indents the block

#### Scenario: A block command writes its lines in the block

- **WHEN** the editor holds `<quo` and the person picks `Quote`
- **THEN** the editor holds Logseq's quote block, `#+BEGIN_QUOTE` and `#+END_QUOTE` around an empty line, with the caret on the empty line

#### Scenario: A template goes to the buffer

- **WHEN** the garden has a template with child blocks, the editor holds `/Template` in an empty block, and the person picks the template
- **THEN** the menu item carried `buffer: true`, one edit writes the template's blocks to the buffer, and the editor opens on the template's last block with the caret at its end

#### Scenario: A command that is no longer offered

- **WHEN** the browser posts `action` `command` with a `label` that no command at the caret has
- **THEN** `lsg lsp` answers with `result` `stale` and sends no edit

### Requirement: Reference a block with `((` in the block editor

The live view's block editor SHALL offer block references after `((`, as Logseq 0.10.15 starts the block search on `((` ([`commands.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/commands.cljs#L657-L658)), shows each matching block whole in the menu ([`block-search-auto-complete`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/editor.cljs#L178-L225)), and gives a chosen block an `id::` property when it has none (`block-on-chosen-handler` in [`handler/editor.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/editor.cljs)). Block references make no page, so the page cases of the Logseq parity rule don't apply.

The browser SHALL ask `/_lsg/live/complete` after a change when the text before the caret on its line holds `((`. `lsg lsp` SHALL answer with the block items `textDocument/completion` gives at the caret, in the same order, leaving out the block being edited and its parents. Each item SHALL carry `label`, `detail`, `documentation` with the block's whole text, and `from`, `to` and `text`, where `text` is the block's id followed by `))`. An item for a block without an `id::` SHALL also carry `write`, which names the block's file, the start of its bullet in the buffer text, its first line and the new id.

The menu SHALL show the selected item's `documentation` beside it. Choosing an item SHALL write its `text` into the editor only, and the browser SHALL keep its `write`. When the editor's text goes to `/_lsg/live/edit`, the browser SHALL send the kept writes as `ids`. `lsg lsp` SHALL keep only the writes whose `((id))` the sent text holds. A kept write on the page being edited SHALL go into the same buffer edit as the block's text. A kept write on another page SHALL be written as `lsg.writeBlockId` writes an `id::` line without a reference, to the open buffer when one has the file and otherwise to the file's text. A write whose block's first line changed, or whose block already has an id, SHALL be dropped without refusing the block's edit.

#### Scenario: The menu lists blocks after `((`

- **WHEN** another page has a block `- apple pie recipe` and the person types `((apple pie` in the editor
- **THEN** the menu lists `apple pie recipe`, and the panel beside it shows the block's whole text

#### Scenario: Reference a block that has an id

- **WHEN** the chosen block has `id:: 6578a1b2-0000-4000-8000-000000000001`
- **THEN** the editor's text ends with `((6578a1b2-0000-4000-8000-000000000001))`, and the item carries no `write`

#### Scenario: Reference a block on another page that has no id

- **WHEN** the person chooses a block on `pages/Pie.md` that has no `id::`, and leaves the block
- **THEN** the block's text in the buffer holds `((uuid))` with the item's new id
- **AND** the block on `Pie` gains `id:: uuid` under its first line

#### Scenario: Reference a block on the same page that has no id

- **WHEN** the person edits the second block of a page, chooses the page's third block, which has no id, and leaves the block
- **THEN** one buffer edit writes the reference into the second block and `id:: uuid` under the third block's first line, and the edit lands

#### Scenario: A deleted reference writes no id

- **WHEN** the person chooses a block without an id, deletes the reference, and leaves the block
- **THEN** no `id::` is written

#### Scenario: The block being edited is not offered

- **WHEN** the person types `((` followed by words from the block's own text
- **THEN** the menu does not list that block or its parents

### Requirement: Select blocks in the browser

The live view SHALL let a person select blocks of the page's own outline, as Logseq 0.10.15 does:

- Escape in the block editor SHALL send the text as the requirement `Edit a block from the browser` says, close the editor and, once the edit settles, select the block, as Logseq's `escape-editing` does ([`editor.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/editor.cljs#L3742-L3750)). The block SHALL be selected even when the edit does not land.
- In the block editor, Shift+Up with the caret on the text's first drawn row, and Shift+Down with the caret on its last drawn row, before the `id::` and `collapsed::` lines, SHALL do what Escape does, as Logseq's `shortcut-select-up-down` selects the block at the edge of its text ([`editor.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/editor.cljs#L3266-L3284)). Elsewhere in the text, the keys SHALL extend the text selection as the browser does.
- With blocks selected, Shift+Up and Shift+Down SHALL add the shown block above the first selected block or below the last one, skipping the blocks inside a collapsed block. When the selection last grew the other way and holds more than one block, the key SHALL instead drop the block added last, as Logseq's `select-block-up-down` does ([`editor.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/editor.cljs#L1249-L1285)).
- Shift+click on a block's text SHALL select every shown block from the block the selection started from to the clicked one, in page order, as Logseq's `highlight-selection-area!` does ([`editor.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/editor.cljs#L1234-L1247)). With the block editor open, the range SHALL start at the edited block, after its text is sent; with nothing selected or edited, the clicked block alone SHALL be selected. A Shift+click SHALL NOT open the editor or move Neovim's cursor.
- Enter SHALL open the last selected block in the editor with the caret at the end of its text, as Logseq's `open-selected-block!` does ([`editor.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/editor.cljs#L3286-L3305)).
- Escape, and a click that is not a Shift+click, SHALL clear the selection.

A selected block SHALL carry the class `selected` and the background `--ls-block-highlight-color`, as in Logseq. The keys SHALL act only while the focus is outside every text field. When a change from Neovim redraws the page, each selected block that is still on the page SHALL stay selected, and a block the change removed SHALL leave the selection.

Selecting blocks decides no page that `lsg` knows, so the page cases of Logseq parity don't apply.

#### Scenario: Escape selects the edited block

- **WHEN** the person edits the block `second` and presses Escape
- **THEN** the buffer holds the block's new text, the editor is closed and `second` carries the class `selected`

#### Scenario: Shift+Down grows the selection

- **WHEN** the page holds `- a\n- b\n\t- b1\n- c\n`, `a` is selected, and the person presses Shift+Down twice
- **THEN** `a`, `b` and `b1` are selected

#### Scenario: A collapsed block's children are skipped

- **WHEN** `b` is collapsed with its child `b1` hidden, `b` is selected, and the person presses Shift+Down
- **THEN** `b` and `c` are selected

#### Scenario: The other direction shrinks the selection

- **WHEN** the person selected `a`, pressed Shift+Down twice, and then presses Shift+Up
- **THEN** `a` and `b` are selected

#### Scenario: Shift+Up in the middle of the text selects text

- **WHEN** the block editor holds two lines and the caret is on the second, and the person presses Shift+Up
- **THEN** the editor stays open and nothing is selected

#### Scenario: Shift+click selects a range

- **WHEN** `a` is selected and the person Shift+clicks `c`
- **THEN** `a`, `b`, `b1` and `c` are selected, and no editor opens

#### Scenario: Enter edits the last selected block

- **WHEN** `a` and `b` are selected and the person presses Enter
- **THEN** the editor opens on `b` with the caret at the end of its text

#### Scenario: Escape clears the selection

- **WHEN** blocks are selected and the person presses Escape or clicks another block
- **THEN** no block is selected

#### Scenario: The selection follows its block across a change from Neovim

- **WHEN** `c` is selected and the person adds a block above `a` in Neovim
- **THEN** `c` is still selected once the page is redrawn

### Requirement: Delete the selected blocks

With blocks selected in the live view, Backspace or Delete SHALL remove every selected block with its children, as Logseq 0.10.15's `delete-selection` does ([`config.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/modules/shortcut/config.cljs#L307-L308), [`editor.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/editor.cljs#L1079-L1099)), and clear the selection.

The browser SHALL send one request to `/_lsg/live/edit` with `action` `remove`, the first selected block's line as `line`, the other selected blocks' lines as `lines`, and the page version it shows. `lsg lsp` SHALL remove the block on `line` and each block on `lines`, each with its children, from the text of that version, and send the result to the editor as one `workspace/applyEdit`, so Neovim records one undo step. A line in `lines` that starts no block SHALL make the edit `stale`, as `line` does. The edit SHALL be named, sent and settled as the plugin host's removal is, and SHALL leave the buffer unsaved. A `remove` without `lines` SHALL remove only the block on `line`, as before.

Once the browser draws the version that holds the removal, it SHALL open the editor on the shown block above the first removed one, with the caret at the end of its text, as Logseq's `delete-blocks!` does ([`editor.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/editor.cljs#L871-L886)). When no block is above, the browser SHALL open no editor. When the edit doesn't land, the browser SHALL report why beside the first selected block and keep the selection.

Deleting blocks changes one page's text and decides no page `lsg` knows, so the page cases of Logseq parity don't apply.

#### Scenario: Delete a run of blocks in one undo step

- **WHEN** the page holds `- a\n- b\n\t- b1\n- c\n- d\n`, `b` and `c` are selected, and the person presses Backspace
- **THEN** Neovim receives one `workspace/applyEdit`, the buffer holds `- a\n- d\n`, unsaved, and the editor opens at the end of `a`
- **AND** one `u` in Neovim brings back `b`, `b1` and `c`

#### Scenario: A selected child goes with its parent

- **WHEN** `b` and `b1` are selected and the person presses Delete
- **THEN** the buffer holds `- a\n- c\n- d\n`

#### Scenario: Delete the first block

- **WHEN** only `a` is selected and the person presses Delete
- **THEN** the buffer holds the page without `a`, and no editor opens

#### Scenario: A deletion from an older version

- **WHEN** the person types in Neovim after the browser drew the page, and then deletes the selection
- **THEN** the browser reports that the page changed, the selection stays, and Neovim receives no request

### Requirement: Indent and move the selected blocks

With blocks selected as the requirement `Select blocks in the browser` says, the live view SHALL indent, outdent and move them together, as Logseq 0.10.15 does:

- Tab and Shift+Tab SHALL indent and outdent the selected blocks with their children, as Logseq's `on-tab` runs `indent-outdent-blocks` on the selection ([`config.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/modules/shortcut/config.cljs#L319-L324), [`editor.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/editor.cljs#L1765-L1773)). The blocks that move SHALL be the first selected block and each block after it at its level under the same parent, up to the last selected block. The block editor's Tab and Neovim's `lsg.indentBlocks` choose the blocks that move by the same rule.
- `Mod+Shift+Up` and `Mod+Shift+Down` on macOS, and `Alt+Shift+Up` and `Alt+Shift+Down` elsewhere, SHALL move the same blocks together above the block before them or below the block after them, as Logseq's `move-up-down` runs `move-blocks-up-down` on the selection ([`config.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/modules/shortcut/config.cljs#L285-L291), [`editor.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/editor.cljs#L1731-L1755), [`core.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/modules/outliner/core.cljs#L760-L800)). The blocks SHALL cross into the parent's neighbour as the requirement `Move a block from the block editor` says for one block.

Each key SHALL send one edit request naming the shown version, the first and the last selected block, which the server turns into one `workspace/applyEdit`, so Neovim records one undo step. Once the page is drawn at the version that holds the edit, the blocks that moved SHALL be selected at their new lines, and a selected block that did not move SHALL leave the selection. An edit refused as `stale` SHALL be reported beside the first selected block and leave the selection as it was. When nothing can move, such as Tab on a page's first block, the page SHALL stay as it is.

Moving blocks decides no page that `lsg` knows, so the page cases of Logseq parity don't apply.

#### Scenario: Tab indents the selection

- **WHEN** the page holds `- a\n- b\n- c\n`, `b` and `c` are selected, and the person presses Tab
- **THEN** the buffer holds `- a\n\t- b\n\t- c\n`, one undo in Neovim brings back the old text, and `b` and `c` are still selected

#### Scenario: Shift+Tab outdents the selection

- **WHEN** the page holds `- a\n\t- b\n\t- c\n`, `b` and `c` are selected, and the person presses Shift+Tab
- **THEN** the buffer holds `- a\n- b\n- c\n`

#### Scenario: A selected child moves with its parent

- **WHEN** the page holds `- a\n- b\n\t- b1\n- c\n`, `b`, `b1` and `c` are selected, and the person presses Tab
- **THEN** the buffer holds `- a\n\t- b\n\t\t- b1\n\t- c\n`

#### Scenario: The move key moves the selection up

- **WHEN** the page holds `- a\n- b\n\t- b1\n- c\n`, `b`, `b1` and `c` are selected, and the person presses the move-up key
- **THEN** the buffer holds `- b\n\t- b1\n- c\n- a\n` in one undo step, and `b`, `b1` and `c` are still selected

#### Scenario: The move key moves the selection down

- **WHEN** the page holds `- a\n- b\n- c\n`, `a` and `b` are selected, and the person presses the move-down key
- **THEN** the buffer holds `- c\n- a\n- b\n`

#### Scenario: Nothing above to indent under

- **WHEN** the page's first block is selected and the person presses Tab
- **THEN** the buffer is unchanged and the block is still selected

### Requirement: Copy and cut the selected blocks

With blocks selected, `Mod+C` SHALL copy them to the system clipboard as a Markdown outline, as Logseq's `shortcut-copy` copies the selection with `copy-selection-blocks` ([`config.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/modules/shortcut/config.cljs#L325-L333), [`editor.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/editor.cljs#L1001-L1014)). The outline SHALL hold each selected block with its children, in page order, from the text of the shown version. The lines SHALL lose the indentation of the shallowest selected block, so that block starts at the outline's left edge, and SHALL lose their `id::` lines, as Logseq's `copy-to-clipboard-without-id-property!` removes them. The outline SHALL end without a newline and without blank lines after the last block. A line inside a code fence SHALL keep its text. The outline is the text that pasting an outline as blocks reads, which [Issue #2270](https://github.com/codekiln/logseq-gardener/issues/2270) adds.

`Mod+X` SHALL copy the selection the same way and then remove the selected blocks as the requirement `Delete the selected blocks` says, as Logseq's `shortcut-cut` copies and then deletes the selection ([`editor.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/editor.cljs#L3131-L3138), [`editor.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/editor.cljs#L3200-L3216)). When the copy fails, nothing SHALL be removed.

The browser SHALL ask `lsg lsp` for the outline with the block text request and a list of `lines`; the request names the shown version and is refused as `stale` when Neovim has changed the page since. The keys SHALL act only while the focus is outside every text field, so the browser's own copy and cut work in the block editor and in a plugin's input.

Copying blocks decides no page that `lsg` knows, so the page cases of Logseq parity don't apply.

#### Scenario: Mod+C copies the selection with its children

- **WHEN** the page holds `- a\n\t- b\n\t  id:: 6576e5b0-0000-4000-8000-000000000001\n\t\t- b1\n\t- c\n- d\n`, `b` and `c` are selected, and the person presses `Mod+C`
- **THEN** the clipboard holds `- b\n\t- b1\n- c`, and the buffer and the selection are unchanged

#### Scenario: Mod+X cuts the selection

- **WHEN** the page holds `- a\n- b\n\t- b1\n- c\n`, `b` is selected, and the person presses `Mod+X`
- **THEN** the clipboard holds `- b\n\t- b1`, the buffer holds `- a\n- c\n` in one undo step, and the editor opens at the end of `a`

### Requirement: Select every block on the page

`Mod+Shift+A`, Command+Shift+A on macOS and Control+Shift+A elsewhere, SHALL select every shown block of the page's own outline in page order, as Logseq 0.10.15's `select-all-blocks!` does ([`editor.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/editor.cljs#L3683-L3694)). A shown block is one inside no collapsed block, as the requirement `Select blocks in the browser` counts it for Shift+Down: a collapsed block SHALL be selected and the blocks it hides SHALL NOT.

The key SHALL work with the focus outside every text field, whether or not blocks are selected, and in the block editor, as Logseq binds it in its `global-prevent-default` group ([`config.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/modules/shortcut/config.cljs#L343-L344)). In the block editor, the key SHALL send the text as Escape does, close the editor and, once the edit settles, select every shown block. In any other text field, the key SHALL do what the browser does.

The selection SHALL then behave as any other selection: its keys act on every selected block.

Selecting blocks decides no page `lsg` knows, so the page cases of Logseq parity don't apply.

#### Scenario: Select every block from a selection

- **WHEN** the page holds `- a\n- b\n\t- b1\n- c\n`, `a` is selected, and the person presses `Mod+Shift+A`
- **THEN** `a`, `b`, `b1` and `c` are selected

#### Scenario: Select every block from the block editor

- **WHEN** the person edits `a`, types `!`, and presses `Mod+Shift+A`
- **THEN** the buffer holds `a!`, the editor is closed, and every block is selected

#### Scenario: A collapsed block's children stay unselected

- **WHEN** `b` is collapsed with its child `b1` hidden, nothing is selected, and the person presses `Mod+Shift+A`
- **THEN** `a`, `b` and `c` are selected and `b1` is not

#### Scenario: The selection keys act on the whole page

- **WHEN** every block is selected and the person presses Backspace
- **THEN** Neovim receives one `workspace/applyEdit` that removes every block

### Requirement: Format text with Logseq's keys in the block editor

In the live view's block editor, where `Mod` is Command on macOS and Control elsewhere, `Mod+B`, `Mod+I`, `Mod+Shift+H` and `Mod+Shift+S` SHALL format text as Logseq 0.10.15's `format-text!` does ([`config.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/modules/shortcut/config.cljs#L220-L231), [`editor.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/editor.cljs#L106-L163)), with the Markdown markers `**`, `*`, `==` and `~~`:

- The selection SHALL first lose the whitespace at its ends, and a selection of only whitespace SHALL count as no selection.
- When the marker sits just before and just after the selection, the key SHALL remove both markers and select the same text.
- Otherwise, with text selected, the key SHALL wrap it in the marker and put the caret after the text, before the closing marker.
- With no selection, the key SHALL write the marker twice and put the caret between the two.

`Mod+L` SHALL write a Markdown link as Logseq 0.10.15's `html-link-format!` does ([`config.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/modules/shortcut/config.cljs#L340-L341), [`editor.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/editor.cljs#L170-L196)): `[]()` with the caret in the brackets when nothing is selected; `[](link)` with the caret in the brackets when the selection is a URL, a page reference or a block reference; and `[text]()` with the caret in the parentheses for other selected text.

The keys SHALL change only the editor's text, which reaches Neovim when the person leaves the block, and SHALL keep the browser's own action for the key from running. Other modifiers, such as `Alt`, leave the key to the browser. The keys change text within one block and decide no page `lsg` knows, so the page cases of Logseq parity don't apply.

#### Scenario: Bold a selection

- **WHEN** the editor holds `make this bold`, the person selects `this` and presses `Mod+B`
- **THEN** the editor holds `make **this** bold` with the caret after `this`, and the Neovim buffer is unchanged until the person leaves the block

#### Scenario: Each marker

- **WHEN** the person selects a word and presses `Mod+I`, `Mod+Shift+H` or `Mod+Shift+S`
- **THEN** the word is wrapped in `*`, `==` or `~~`

#### Scenario: Spaces stay outside the markers

- **WHEN** the editor holds `a word here` and the person selects `word ` with its trailing space and presses `Mod+B`
- **THEN** the editor holds `a **word** here`

#### Scenario: A second press removes the markers

- **WHEN** the editor holds `make **this** bold`, the person selects `this` and presses `Mod+B`
- **THEN** the editor holds `make this bold` with `this` selected

#### Scenario: Empty markers around the caret

- **WHEN** the person presses `Mod+B` with no selection
- **THEN** the editor writes `****` with the caret between the two pairs, and a second `Mod+B` removes them

#### Scenario: Link selected text

- **WHEN** the person selects `docs` and presses `Mod+L`
- **THEN** the editor holds `[docs]()` with the caret inside the parentheses

#### Scenario: Link a selected URL

- **WHEN** the person selects `https://logseq.com` and presses `Mod+L`
- **THEN** the editor holds `[](https://logseq.com)` with the caret inside the brackets

#### Scenario: Two page references are a label

- **WHEN** the person selects `[[a]] and [[b]]` and presses `Mod+L`
- **THEN** the editor holds `[[[a]] and [[b]]]()` with the caret inside the parentheses

#### Scenario: Empty link

- **WHEN** the person presses `Mod+L` with no selection
- **THEN** the editor writes `[]()` with the caret inside the brackets

#### Scenario: The text reaches Neovim on leaving

- **WHEN** the person bolds a word and presses `Escape`
- **THEN** the Neovim buffer holds the bolded word, unsaved

### Requirement: Cycle a task's marker from the block editor

In the live view's block editor, `Mod+Enter`, Command+Enter on macOS and Control+Enter elsewhere, SHALL act as Logseq 0.10.15's `cycle-todo!` does while a block is edited ([`editor.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/editor.cljs#L757-L772)): the browser SHALL send the editor's text with the action `cycle`, and `lsg lsp` SHALL ask the editor that made the page version for one edit that gives the block that text and then moves the block to its next task state as `lsg.cycleTask` does, following `:preferred-workflow` and writing the `CLOCK:` line while the garden tracks time. A block whose first line holds no text that `lsg.cycleTask` marks, such as an empty line, a property or a code fence, SHALL get the garden's first marker and a space right after its bullet, as Logseq's `cycle-marker` writes the marker at the start of the editor's text.

Once the page version that holds the edit is drawn, the editor SHALL open again on the block, with the caret moved as Logseq's `compute-pos-delta-when-change-marker` moves it: by the new marker's length minus the old marker's, plus one when the block had no marker and minus one when the marker is removed, and never before the start of the text. The key changes one block's marker and decides no page `lsg` knows, so the page cases of Logseq parity don't apply.

#### Scenario: Typed text and the marker land as one edit

- **WHEN** the page holds `- buy milk\n` in a garden with the default workflow, and the person changes the text to `buy oat milk` and presses `Mod+Enter`
- **THEN** Neovim is asked for one edit, its buffer holds `- LATER buy oat milk\n`, unsaved, and the editor is open on the block with the caret six characters further on

#### Scenario: The todo workflow

- **WHEN** the garden's `config.edn` sets `:preferred-workflow :todo` and the person presses `Mod+Enter` three times in the editor of `- buy milk`
- **THEN** the buffer holds `- TODO buy milk`, then `- DOING buy milk` with a `:LOGBOOK:` that holds an open `CLOCK:` line, then `- DONE buy milk` with that line closed

#### Scenario: DONE goes back to no marker

- **WHEN** the person presses `Mod+Enter` in the editor of `- DONE buy milk` with the caret at the end
- **THEN** the buffer holds `- buy milk` and the caret is at the end of `buy milk`

#### Scenario: An empty block becomes a task

- **WHEN** the person presses `Mod+Enter` in the editor of an empty block, in a garden with the default workflow
- **THEN** the block's line is `- LATER ` and the caret is after the space

#### Scenario: A heading keeps its marks

- **WHEN** the person presses `Mod+Enter` in the editor of `- ## plans`
- **THEN** the block's line is `- ## LATER plans`

#### Scenario: A block that opens a code fence

- **WHEN** the page holds `- ```\n  x\n  ```\n` and the person changes `x` to `x y` and presses `Mod+Enter`
- **THEN** the buffer holds `- LATER ```\n  x y\n  ```\n`, as Logseq writes it

### Requirement: Cycle the task markers of the selected blocks

With blocks selected as the requirement `Select blocks in the browser` says, `Mod+Enter`, Command+Enter on macOS and Control+Enter elsewhere, SHALL move each selected block on to its next task state, as Logseq 0.10.15's `cycle-todo!` runs `cycle-todos!` on a selection ([`editor.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/editor.cljs#L745-L772)). Each block SHALL move on from the marker it has, following `:preferred-workflow` and writing the `CLOCK:` line while the garden tracks time, as the requirement `Cycle a task's marker from the block editor` says for one block. A selected block whose own lines are all blank SHALL stay as it is, as Logseq skips a block with empty content; a block that holds only properties is marked, because Logseq's content holds the property lines.

The browser SHALL send one request to `/_lsg/live/edit` with `action` `cycle`, the first selected block's line as `line`, the other selected blocks' lines as `lines`, and the page version it shows. A `cycle` request with `lines`, even an empty list, SHALL act on those blocks and ignore `content`. `lsg lsp` SHALL plan every block over the text of that version and send the result to the editor as one `workspace/applyEdit`, so Neovim records one undo step, and SHALL leave the buffer unsaved. A line that starts no block SHALL make the edit `stale`. When no block changes, `lsg lsp` SHALL answer that the edit landed and ask the editor for nothing.

Once the page is drawn at the version that holds the edit, the same blocks SHALL be selected. An edit refused as `stale` SHALL be reported beside the first selected block and leave the selection as it was.

Cycling the selected blocks changes one page's text and decides no page `lsg` knows, so the page cases of Logseq parity don't apply.

#### Scenario: Each selected block moves from its own marker

- **WHEN** the page holds `- buy milk\n- DONE read\n- \n- c\n` in a garden with the default workflow that doesn't track time, `buy milk`, `read` and the empty block are selected, and the person presses `Mod+Enter`
- **THEN** Neovim receives one `workspace/applyEdit`, the buffer holds `- LATER buy milk\n- read\n- \n- c\n`, unsaved, and the same three blocks are still selected

#### Scenario: A task that starts gets its clock

- **WHEN** the garden tracks time, a selected block reads `LATER call`, and the person presses `Mod+Enter`
- **THEN** the block reads `NOW call` and its `:LOGBOOK:` holds an open `CLOCK:` line, in the same edit as the other selected blocks

#### Scenario: Only empty blocks are selected

- **WHEN** only an empty block is selected and the person presses `Mod+Enter`
- **THEN** the buffer is unchanged and Neovim receives no request

#### Scenario: A cycle from an older version

- **WHEN** the person types in Neovim after the browser drew the page, and then presses `Mod+Enter` on the selection
- **THEN** the browser reports that the page changed, the selection stays, and Neovim receives no request

### Requirement: Draw a new block reference before the page is saved

The live view SHALL render each page it draws from a buffer with `render_text_with`, passing the text of every other open buffer, so a block reference shows a block whose `id::` only an unsaved buffer holds, as Logseq 0.10.15 shows the referenced block's text as soon as the reference is chosen ([`block-reference`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/block.cljs#L866-L871)). When a buffer changes, the view SHALL also redraw each other page it shows from a buffer whose text names the id of a block whose lines or children the change wrote, gave an id or took one away, and each such page that holds an embed; it SHALL send a browser no update when the page draws the same as before.

Block references make no page, so the page cases of the Logseq parity rule don't apply.

#### Scenario: Reference a block on the same page

- **WHEN** the person types `((` in a block of `pages/Apple.md`, chooses another block of the page that has no id, and leaves the block
- **THEN** the browser shows the reference with the chosen block's text, with no notice that the change waits for a save

#### Scenario: Reference a block on another open page

- **WHEN** `pages/Pie.md` is open in Neovim, and the person references its block `- apple pie recipe`, which has no id, from a block of `pages/Apple.md`
- **THEN** the browser that shows `Apple` draws the reference as `apple pie recipe` before either page is saved

#### Scenario: The referenced block changes

- **WHEN** the person then edits the block `apple pie recipe` in the buffer of `pages/Pie.md`
- **THEN** the browser that shows `Apple` redraws the reference with the new text

#### Scenario: A change the reference doesn't show

- **WHEN** the person edits another block of `pages/Pie.md`
- **THEN** the browser that shows `Apple` gets no update

#### Scenario: A page embed of another open page

- **WHEN** `pages/Apple.md` embeds `[[Pie]]`, both are open, and the person edits `Pie`
- **THEN** the browser that shows `Apple` redraws the embed with the new text

### Requirement: Paste blocks in the block editor

In the live view's block editor, a paste of plain text SHALL make blocks as Logseq 0.10.15's `paste-copied-text` does ([`paste.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/paste.cljs#L118-L177)):

- Text with a line that starts, after spaces or tabs, with `-`, `*`, `+` or `#` signs and then a space, a tab or the line's end SHALL become the blocks of that outline, with their nesting kept. A `-`, `*` or `+` marker SHALL be left out of the block's text, a heading line without indentation SHALL start a block that keeps the heading, and other lines SHALL continue the block above.
- Other text with a blank line SHALL become one top-level block for each paragraph between blank lines, with each line of a paragraph a line of its block.
- Other text, text of blank lines alone, and any paste with the caret inside a code fence, SHALL go in at the caret, replacing the selection.

The browser SHALL send a paste that makes blocks as one edit request that carries the editor's text and the pasted text, so the edited block's text and every new block land in one `workspace/applyEdit` and one undo step in Neovim. The edited block SHALL keep its text, a selection included, as Logseq's block paste does, and the new blocks SHALL go, as Logseq's `paste-blocks` places them ([`editor.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/editor.cljs#L2013-L2078)): in place of the edited block when its text is blank, it has no `id::` line and it has no children or one block is pasted; as its first children when it has children; and otherwise right after it at its indentation. Each nesting step SHALL be a tab past the first pasted block's indentation.

`lsg lsp` SHALL report the result as it reports a text edit, and a `landed` answer SHALL name the line of the last pasted block and the page version that holds it. Once the browser has drawn that version, it SHALL open the editor on that block at the end of its text.

A paste changes blocks within one page and decides no page `lsg` knows. A page reference in pasted text makes a page as a reference typed in Neovim does, so the page cases of Logseq parity follow the requirement `Draw the page from the buffer`.

#### Scenario: Paste an outline

- **WHEN** the person edits the block `third` of `- first\n\t- child\n- second\n  continued\n- third\n` and pastes `- a\n  - b\n- c`
- **THEN** the buffer ends with `- third\n- a\n\t- b\n- c\n`, unsaved, in one undo step, and the editor opens at the end of `c`

#### Scenario: Paste paragraphs

- **WHEN** the person edits the block `third` and pastes `One line.\nStill one.\n\nTwo.`
- **THEN** the buffer ends with `- third\n- One line.\n  Still one.\n- Two.\n`

#### Scenario: Paste a single line

- **WHEN** the person edits the block `third` with the caret after `th` and pastes `ree, th`
- **THEN** the editor holds `three, third`, and no request is sent until the person leaves the editor

#### Scenario: Paste into an empty block

- **WHEN** the person edits an empty block with no children and pastes `- a\n- b`
- **THEN** the block is replaced by `- a` and `- b` at its indentation

#### Scenario: Paste into a block with children

- **WHEN** the person edits the block `first`, which has the child `child`, and pastes `- a\n- b`
- **THEN** `a` and `b` go in as the first children of `first`, before `child`, with `child`'s indentation

#### Scenario: Paste keeps text typed before it

- **WHEN** the person changes the text of `third` to `third, edited` and pastes `- a\n- b` without leaving the editor
- **THEN** the buffer holds `- third, edited\n- a\n- b\n` from that block on, from one `workspace/applyEdit`

#### Scenario: Paste inside a code fence

- **WHEN** the caret is inside a code fence in the editor and the person pastes `- a\n- b`
- **THEN** the text goes in at the caret, inside the fence

### Requirement: Paste a web page's HTML in the block editor

In the live view's block editor, outside a code fence, a paste whose clipboard holds `text/html` SHALL convert the HTML to Markdown as Logseq 0.10.15's `html-parser/convert` does ([`html_parser.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/extensions/html_parser.cljs)), and SHALL use the Markdown in place of the plain text, as `paste-copied-text` does ([`paste.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/paste.cljs#L155-L177)):

- Markdown that makes blocks, as the requirement `Paste blocks in the block editor` tests pasted text, SHALL become those blocks, placed as that requirement places them, in one `workspace/applyEdit` and one undo step in Neovim. Each list item SHALL be a block, a nested list SHALL give child blocks, and each heading SHALL be a block that keeps its `#` signs.
- Other Markdown SHALL go in at the caret in place of the selection.
- HTML that converts to blank text, or that holds a tag Logseq's converter refuses, such as `figure` or `header`, or an image with no `src`, SHALL keep the plain-text paste.
- A paste started with `Mod+Shift+V`, as Logseq's raw paste is, and HTML that holds the live view's own address SHALL keep the plain-text paste.

The design lists the conversions that differ from Logseq's: whitespace between list items and table rows, a table's cells, a link around an image and HTML comments.

A paste changes blocks within one page and decides no page `lsg` knows. A page reference in pasted text makes a page as a reference typed in Neovim does, so the page cases of Logseq parity follow the requirement `Draw the page from the buffer`.

#### Scenario: Paste a nested HTML list

- **WHEN** the person edits the block `third` at the end of a page and pastes HTML `<ul><li>a<ul><li>b</li></ul></li><li>c</li></ul>` with the plain text `a\nb\nc`
- **THEN** the buffer ends with `- third\n- a\n\t- b\n- c\n`, unsaved, in one undo step, and the editor opens at the end of `c`

#### Scenario: Paste HTML headings

- **WHEN** the person edits the block `third` and pastes HTML `<h2>Title</h2><p>Text</p><h3>Sub</h3>`
- **THEN** the buffer ends with `- third\n- ## Title\n\n  Text\n- ### Sub\n`, as Logseq's parser puts a paragraph under the heading above it

#### Scenario: Paste HTML with whitespace between the tags

- **WHEN** the person pastes HTML whose source puts a line break and spaces before each `<li>` of a nested list
- **THEN** the blocks are the same as for the HTML without the whitespace

#### Scenario: Paste formatted text

- **WHEN** the person edits the block `third` with the caret after `th` and pastes HTML `<b>bold</b> and <a href="https://example.com">link</a>`
- **THEN** the editor holds `th**bold** and [link](https://example.com)ird`, and no request is sent until the person leaves the editor

#### Scenario: Paste HTML Logseq's converter refuses

- **WHEN** the person pastes HTML `<figure>one</figure>` with the plain text `one`
- **THEN** the text `one` goes in at the caret

#### Scenario: Paste plain text with Mod+Shift+V

- **WHEN** the person presses `Mod+Shift+V` with HTML `<ul><li>a</li><li>b</li></ul>` and the plain text `a\n\nb` on the clipboard
- **THEN** the plain text goes in at the caret

#### Scenario: Paste blocks copied from the live view

- **WHEN** the person pastes HTML copied from the live view, whose bullets link to the view's address
- **THEN** the plain text goes in as it did before HTML was converted

#### Scenario: Paste HTML inside a code fence

- **WHEN** the caret is inside a code fence and the person pastes HTML `<ul><li>a</li></ul>` with the plain text `a`
- **THEN** the text `a` goes in at the caret, inside the fence

### Requirement: Paste or drop a file in the block editor

When the person pastes in the block editor and the clipboard holds files but no plain text and no HTML, or drops files on the block editor, the live view SHALL save each file in the garden's `assets/` folder and write its link at the caret, as Logseq 0.10.15's `editor-on-paste!` and `upload-asset` do ([`paste.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/paste.cljs#L219-L259), [`upload-asset`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/editor.cljs#L1530-L1559)). A paste whose clipboard holds text SHALL keep the editor's text paste, as Logseq's does unless its `:editor/preferred-pasting-file?` setting is on.

The browser SHALL send each file's bytes in its own request to `POST /_lsg/live/asset`, with the page's path and the file's name in the query and the token in the request header that edits use. The view SHALL name the copy as `lsg.addAsset` names it, `<stem>_<milliseconds>_<count><extension>`, raising the count past a name already taken, SHALL write it without replacing any file, and SHALL answer with the copy's path and the link `lsg.addAsset` gives: `![name](../assets/…)` for an image, audio, video or PDF file and `[name](../assets/…)` for any other file, relative to the page's folder. A request without the token, with a page path that is absolute or holds `..`, with no file name or one that holds `:`, or whose body ends before its `Content-Length`, SHALL copy nothing and leave no partial file.

The editor SHALL put each link at the caret as Logseq's `commands/insert!` does: one space between the link and the text before it, unless the link starts the text or a line, one space before the text after it, and the caret after the link. The link SHALL reach Neovim as the block's text when the person leaves the block, as typed text does.

#### Scenario: Paste a screenshot

- **WHEN** the person pastes a clipboard that holds only an image named `image.png` in the block editor of `journals/2026_12_31.md`, with the caret after `see`
- **THEN** `assets/` holds `image_<ms>_0.png` with the image's bytes, and the editor's text reads `see ![image.png](../assets/image_<ms>_0.png)` with the caret after the link

#### Scenario: Drop a PDF

- **WHEN** the person drops `report.pdf` on the block editor of `pages/Fruit.md`
- **THEN** `assets/` holds `report_<ms>_0.pdf`, and the editor writes `![report.pdf](../assets/report_<ms>_0.pdf)` at the caret

#### Scenario: Drop a file Logseq links without embedding

- **WHEN** the person drops `notes.zip` on the block editor
- **THEN** the editor writes `[notes.zip](../assets/notes_<ms>_0.zip)` at the caret, without `!`

#### Scenario: Drop two files

- **WHEN** the person drops `a.png` and `b.png` on the block editor
- **THEN** both land in `assets/`, and the editor writes both links at the caret, one space apart

#### Scenario: A paste with text keeps the text

- **WHEN** the clipboard holds a file and its name as plain text
- **THEN** the editor pastes the text, and nothing is added to `assets/`

#### Scenario: A request without the token

- **WHEN** a request posts a file's bytes to `/_lsg/live/asset` without the token
- **THEN** the view answers `403`, and `assets/` holds no new file

#### Scenario: A page path outside the garden

- **WHEN** a request with the token names the page `../outside.md`
- **THEN** the view answers `400`, and `assets/` holds no new file

#### Scenario: A body cut short

- **WHEN** a request with the token ends its body before its `Content-Length`
- **THEN** `assets/` holds no new file

### Requirement: Find and run commands in a palette with Mod+Shift+P

In the live view of a page an editor has open, `Mod+Shift+P`, where Mod is Command on macOS and Control elsewhere, SHALL open a command palette, as Logseq 0.10.15's `:command-palette/toggle` opens its search in commands mode ([`config.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/modules/shortcut/config.cljs#L366-L367), [`cmdk.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/cmdk.cljs#L196-L213)).

- The palette SHALL list the live view's commands that Logseq's palette lists, each with Logseq's English name for it and the key that runs it in the view: `Rotate the TODO state`, `Move block up`, `Move block down`, `Indent block`, `Outdent block`, `Collapse`, `Expand`, `Toggle open blocks (collapse or expand all blocks)`, `Edit selected block`, `Delete selected blocks`, `Copy (copies either selection, or block reference)`, `Cut`, `Select content above`, `Select content below`, `Select all blocks`, `HTML Link`, `Undo` and `Redo`.
- The palette SHALL list only the commands that act where it opened: in the block editor, on the selected blocks, or on the page with neither.
- With an empty query, the palette SHALL list the commands in the reverse order of their Logseq ids, as Logseq lists commands no one has run. Typing SHALL keep the commands whose name has a fuzzy score above zero, at most twenty, highest score first, with the score of `site/fuzzy.js` on the lowercased query and name.
- Up and Down SHALL move the highlight, Enter or a click SHALL run the highlighted command and close the palette, and Escape SHALL close it and return to where it opened.
- A command SHALL run as its key does where the palette opened: the block editor keeps its text and caret while the palette is open, and the selection stays.
- The commands SHALL be one list, each entry with Logseq's id, its name and its keys, so more commands can be added to it.

The palette acts on a page the view already shows and decides no page that `lsg` knows, so the page cases of Logseq parity don't apply.

#### Scenario: Find a command by part of its name

- **WHEN** the person presses `Mod+Shift+P` in the block editor and types `rotate`
- **THEN** the palette lists `Rotate the TODO state` first, with `Mod+Enter` as its key

#### Scenario: Run a command on the edited block

- **WHEN** the person edits the block `- buy milk`, opens the palette, types `rotate` and presses Enter
- **THEN** the palette closes, the block's marker changes as `Mod+Enter` changes it, and the editor is open on the block

#### Scenario: Run a command on the selection

- **WHEN** two blocks are selected and the person opens the palette and runs `Indent block`
- **THEN** both blocks are indented as `Tab` indents them, and they stay selected

#### Scenario: Only commands that act here

- **WHEN** the person opens the palette with no block edited or selected
- **THEN** the palette lists `Collapse`, `Expand`, `Toggle open blocks (collapse or expand all blocks)`, `Select all blocks`, `Undo` and `Redo`, and not `Indent block`

#### Scenario: Close without running

- **WHEN** the person opens the palette in the block editor and presses Escape
- **THEN** the palette closes, nothing is sent, and the editor has the focus with its text and caret as before

### Requirement: Open Logseq's block menu with a right-click

In the live view of a page an editor has open, a right-click on the bullet of a block of the page's own outline SHALL make that block the only selected block and open Logseq 0.10.15's block menu beside the pointer, as `block-context-menu-content` in [`content.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/content.cljs#L168-L300) does. A right-click anywhere else while blocks are selected SHALL open Logseq's selection menu, as `custom-context-menu-content` does. Any other right-click, such as on a block of an embed, SHALL keep the browser's own menu.

The block menu SHALL list, in this order and with a line between the groups: Open in sidebar; Copy block ref, Copy block embed, Copy / Export as.., Cut, Delete selected blocks; Make a Flashcard, Toggle number list; Expand all, Collapse all. Open in sidebar SHALL be left out when the page has no right sidebar to open. The selection menu SHALL list: Cut, Delete selected blocks, Copy, Copy / Export as.., Copy block ref, Copy block embed; Make a Flashcard, Toggle number list, Rotate the TODO state; Expand all, Collapse all. An item that has a key in the view SHALL show the key. `Up` and `Down` SHALL move between the items, `Enter` SHALL choose one, and `Escape` or a click outside the menu SHALL close it. The browser's script SHALL build each menu from one list of items.

The items SHALL act on the selected blocks:

- Open in sidebar SHALL show the block in the right sidebar, as a Shift-click on its bullet does.
- Copy / Export as.. SHALL open the export dialog that the requirement `Copy blocks as text, OPML or HTML from the block menu` describes.
- Copy block ref SHALL send the edit action `reference` from the block menu and `references` from the selection menu, Copy block embed SHALL send `embeds`, and each SHALL copy the answer's `text`.
- Cut, Delete selected blocks and Copy SHALL do what `Mod+X`, `Backspace` and `Mod+C` do on the selection.
- Make a Flashcard SHALL send the edit action `card`, and Toggle number list the edit action `number-list`.
- Rotate the TODO state SHALL do what `Mod+Enter` does on the selection.
- Collapse all SHALL close each selected block and every open block with children under it, and Expand all SHALL open each selected block and every closed block under it, in one fold request, as Logseq's `collapse-all!` and `expand-all!` do ([`editor.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/editor.cljs#L3623-L3666)).

The edit request SHALL take the actions `reference`, `references`, `embeds`, `number-list` and `card` with `lines`, the first lines of the other selected blocks, and SHALL change every block in one `workspace/applyEdit`:

- `reference`, `references` and `embeds` SHALL give each block without an `id::` line a new id, written where `lsg.writeBlockId` writes it, and the answer SHALL hold `text`: `((id))` of the request's block for `reference`, as Logseq's `copy-block-ref!` copies it; one `- ((id))` line per block, indented by level with a blank line between them, for `references`, and one `{{embed ((id))}}` per block for `embeds`, as Logseq's `copy-block-refs` and `copy-block-embeds` write them ([`editor.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/editor.cljs#L1016-L1064)). When every block has an id, the answer SHALL come without an edit.
- `number-list` SHALL remove `logseq.order-list-type:: number` from every block when any of them has it, and otherwise write it on every block, as `lsg.toggleNumberList` does.
- `card` SHALL add ` #card` to the end of the first line of each block that doesn't name the `card` page, as Logseq's `batch-make-cards!` does ([`srs.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/extensions/srs.cljs#L780-L807)), and SHALL leave the other blocks as they are.

A line that starts no block SHALL make the answer `stale`. The browser SHALL show why an item did not land beside the first selected block, as for the selection's keys.

The menu edits blocks of a page the view already shows and decides no page that `lsg` knows, so the page cases of Logseq parity don't apply.

#### Scenario: Right-click a bullet

- **WHEN** the person right-clicks the bullet of the block `- first` while the block `- second` is selected
- **THEN** only `- first` is selected and the block menu opens, starting with Open in sidebar and ending with Collapse all

#### Scenario: Right-click the selection

- **WHEN** two blocks are selected and the person right-clicks the text of one of them
- **THEN** the selection menu opens, starting with Cut, and both blocks stay selected

#### Scenario: Close the menu

- **WHEN** the menu is open and the person presses `Escape`
- **THEN** the menu closes and nothing is sent

#### Scenario: Copy a reference to a block without an id

- **WHEN** the buffer holds `- first\n- second\n` and the person chooses Copy block ref on `- second`
- **THEN** Neovim is asked for one edit, its buffer holds `- first\n- second\n  id:: <new id>\n`, and the clipboard holds `((<new id>))`

#### Scenario: Copy a reference to a block with an id

- **WHEN** the block holds `id:: 6745a1b2-0000-4000-8000-000000000001` and the person chooses Copy block embed
- **THEN** no edit is sent and the clipboard holds `{{embed ((6745a1b2-0000-4000-8000-000000000001))}}`

#### Scenario: Copy references to selected blocks

- **WHEN** the blocks `- a` and its child `- b`, both with ids, are selected and the person chooses Copy block ref
- **THEN** the clipboard holds `- ((<id of a>))\n\n\t- ((<id of b>))`

#### Scenario: Make a flashcard

- **WHEN** the selected blocks are `- question` and `- old #card`, and the person chooses Make a Flashcard
- **THEN** the buffer holds `- question #card` and `- old #card`, in one edit

#### Scenario: Toggle a number list

- **WHEN** the person chooses Toggle number list on the block `- one`
- **THEN** the buffer holds `- one\n  logseq.order-list-type:: number\n`, and choosing it again removes the line

#### Scenario: Collapse all

- **WHEN** the page holds `- a\n\t- b\n\t\t- c\n- d\n\t- e\n` and the person chooses Collapse all on `a`
- **THEN** one edit gives `a` and `b` the line `collapsed:: true`, and `d` stays open

#### Scenario: Cut from the menu

- **WHEN** the person chooses Cut on the block `- first` of `- first\n\t- child\n- next\n`
- **THEN** the clipboard holds `- first\n\t- child` and the buffer holds `- next\n`

### Requirement: Pick a block's heading from the block menu

In the live view, the block menu and the selection menu SHALL open with Logseq 0.10.15's row of heading buttons above their items, as `ui/menu-heading` draws it in [`ui.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/ui.cljs#L1174-L1210): `H1` to `H6`, Auto heading and Remove heading, each with Logseq's title, such as "Heading 1". In the block menu, the button for the heading the block has SHALL be turned off, reading `heading::` first and then the block's `#` marks; Remove heading SHALL be turned off when the block has no heading. The selection menu SHALL turn off no button. `Up` and `Down` SHALL treat the row as one item, and `Left` and `Right` SHALL move between its buttons.

A button SHALL send the edit action `heading` with `heading` set to `1` to `6`, `auto` or `none`, and `lines`, the first lines of the other selected blocks. The edit request SHALL change every selected block in one `workspace/applyEdit`, as Logseq's `set-heading!` and `batch-set-heading!` change a Markdown block ([`editor.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/editor.cljs#L3822-L3885)):

- a level SHALL write that many `#` marks before the block's text, replacing marks it has, and SHALL remove its `heading::` line;
- `auto` SHALL write `heading:: true` and remove the block's `#` marks;
- `none` SHALL remove both.

A block that has the heading already, or whose first line holds no text for `#` marks, SHALL stay as it is. When no block changes, the answer SHALL be `landed` without an edit. A line that starts no block SHALL make the answer `stale`.

The row edits blocks of a page the view already shows and decides no page that `lsg` knows, so the page cases of Logseq parity don't apply.

#### Scenario: Make a block a heading

- **WHEN** the buffer holds `- first\n- second\n` and the person right-clicks the bullet of `- second` and chooses `H2`
- **THEN** Neovim is asked for one edit and its buffer holds `- first\n- ## second\n`

#### Scenario: Auto heading replaces the marks

- **WHEN** the block holds `- ## second` and the person chooses Auto heading
- **THEN** the block holds `- second\n  heading:: true`

#### Scenario: Remove a heading from the selection

- **WHEN** the selected blocks are `- # a` and `- b` with `heading:: true`, and the person right-clicks the selection and chooses Remove heading
- **THEN** one edit leaves `- a` and `- b`, with no `heading::` line

#### Scenario: The current heading is turned off

- **WHEN** the person right-clicks the bullet of `- ## second`
- **THEN** the menu's `H2` button is turned off and the others work

#### Scenario: Nothing to change

- **WHEN** the only selected block holds `- ## second` and the request asks for heading `2`
- **THEN** the answer is `landed` and no edit is sent

### Requirement: Draw a page whose buffer holds no blocks

When the text of an open page holds only whitespace, the live view SHALL draw the page as if its text were one empty block, `-`, with the block on line 1, instead of keeping the last drawing and waiting for a save. The block SHALL show the hint "Click here to edit...", which is not part of the block's text, as Logseq 0.10.15 draws a page with no blocks as `dummy-block` ([`page.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/page.cljs#L113-L148), [`page-blocks-cp`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/page.cljs#L167-L184)).

Clicking the block SHALL open the block editor with empty text. `lsg lsp` SHALL answer the block text request, completion and each edit action on line 1 of such a page as if the page's text were `-`, followed by a newline when the buffer ends with one, and SHALL send the editor the difference between the buffer's real text and the planned text, as for any other edit.

This holds however the buffer was emptied, from the browser or in Neovim. It decides how one open page draws, not which pages `lsg` knows: the page stays a page of the prepared site, so the page cases of Logseq parity don't apply.

#### Scenario: Delete every block from the browser

- **WHEN** the page holds `- a\n- b\n`, the person selects every block and presses Backspace
- **THEN** the buffer holds no block, and the browser shows one empty block with the hint "Click here to edit..." and no notice

#### Scenario: Empty the buffer in Neovim

- **WHEN** the person runs `ggdG` in the page's buffer
- **THEN** the browser shows one empty block with the hint, and no notice

#### Scenario: Write the first block again

- **WHEN** the browser shows the empty page, the person clicks the block, types `pear` and presses Escape
- **THEN** the buffer holds `- pear`, unsaved, and the browser shows the block `pear`

#### Scenario: Enter in the empty block

- **WHEN** the person clicks the block, types `pear` and presses Enter
- **THEN** the buffer holds `- pear\n-`, and the editor opens on the new block

### Requirement: Toggle a block's fold with Mod+;

`Mod+;`, Command+; on macOS and Control+; elsewhere, SHALL fold or open blocks as Logseq 0.10.15's `toggle-collapse!` does ([`editor.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/editor.cljs#L3586-L3621), bound as `:editor/toggle-block-children` in [`config.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/modules/shortcut/config.cljs#L316-L317)):

- In the block editor, the key SHALL open the block when its text holds a `collapsed::` line, and otherwise fold it when it has children, sending the text typed so far with the fold in one edit, as `Mod+Up` and `Mod+Down` do. A block without children and without a `collapsed::` line SHALL send nothing.
- With blocks selected, the first selected block's fold in the file SHALL decide: when it is folded, the key SHALL open every selected block; otherwise it SHALL fold every selected block that has children. The folds SHALL go to Neovim in one edit, and the blocks SHALL stay selected.
- With no block edited or selected, the key SHALL do nothing.

The command palette SHALL list the key as "Toggle expand/collapse" in the block editor and on a selection.

Folding decides no page `lsg` knows, so the page cases of Logseq parity don't apply.

#### Scenario: Fold the edited block with its typed text

- **WHEN** the person edits `a`, which has a child, types ` one`, and presses `Mod+;`
- **THEN** Neovim receives one edit that writes `a one` and `collapsed:: true` under it, and the editor opens again on `a`

#### Scenario: Open the edited block

- **WHEN** the edited block's text holds `collapsed:: true` and the person presses `Mod+;`
- **THEN** Neovim receives one edit that removes the `collapsed::` line

#### Scenario: A block without children sends nothing

- **WHEN** the person edits a block with no children and presses `Mod+;`
- **THEN** Neovim receives no edit and the editor stays open

#### Scenario: The first selected block decides

- **WHEN** `a` is folded, `d` is open with a child, both are selected, and the person presses `Mod+;`
- **THEN** Neovim receives one edit that opens `a`, `d` stays open, and both stay selected

### Requirement: Select the block above or below with Alt+Up and Alt+Down

`Alt+Up` and `Alt+Down`, Option on macOS, SHALL select blocks as Logseq 0.10.15's `select-block-up-down` does ([`editor.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/editor.cljs#L1249-L1289), bound as `:editor/select-block-up` and `:editor/select-block-down` in [`config.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/modules/shortcut/config.cljs#L295-L299)):

- In the block editor, the key SHALL send the text as Escape does, close the editor and select the block, whatever row the caret is on.
- With blocks selected, the key SHALL add the shown block above or below, or drop the block added last when the selection grew the other way, as `Shift+Up` and `Shift+Down` do.
- With no block edited or selected, the key SHALL do what the browser does.

The command palette SHALL list the keys as "Select block above" and "Select block below" in the block editor and on a selection.

Selecting blocks decides no page `lsg` knows, so the page cases of Logseq parity don't apply.

#### Scenario: Select the edited block from any row

- **WHEN** the person edits `a`, types `!` on a second row of its text, and presses `Alt+Up`
- **THEN** the buffer holds the typed text, the editor is closed, and `a` is selected

#### Scenario: Grow and shrink the selection

- **WHEN** `a` is selected and the person presses `Alt+Down` twice and then `Alt+Up`
- **THEN** the selection grows to the two blocks below `a`, skipping the blocks inside a folded block, and then drops the block added last

### Requirement: Follow a link from the block editor with Logseq's keys

In the block editor of the live view, `Mod+O` and `Mod+Shift+O`, where Mod is Command on macOS and Control elsewhere, SHALL act on the link nearest the caret, as Logseq 0.10.15's `follow-link-under-cursor!` and `open-link-in-sidebar!` do ([`editor.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/editor.cljs#L1102-L1186)):

- The links SHALL be the page links `[[name]]`, the block references `((uuid))`, the tags, and for `Mod+O` also the web addresses that match `[^\s\(\[]+://[^\s\)\]]+`, in the editor's text. A tag SHALL be `#[[name]]`, or `#` followed by characters other than spaces that start with neither `#` nor `+`, at the start of the text or after a space; its name SHALL end before trailing `,`, `.`, `;`, `:`, `!`, `?` or `)`. A heading's `##` is no tag.
- A link SHALL score 0 when the caret is inside it or at either end, and otherwise minus its distance from the caret. The link with the highest score SHALL win. On a tie, the kind of link SHALL decide first, a page link before a block reference, a block reference before a tag and a tag before a web address, and among links of one kind the earlier SHALL win.
- With no link in the text, the key SHALL change nothing and the editor SHALL stay open.
- `Mod+O` on a web address SHALL open it in a new browser tab, send nothing, and leave the editor open.
- `Mod+O` on a page link, a tag or a block reference SHALL save the block's text with the edit request, as leaving the block does, and SHALL then click the link's element in the redrawn block, so the page opens as the requirement `Open the clicked page in Neovim` says, or the browser goes to the referenced block.
- `Mod+Shift+O` on a page link, a tag or a block reference SHALL save the block's text, SHALL Shift-click the link's element in the redrawn block, so the site's right sidebar opens the page or block, and SHALL open the editor again on the block at the same caret. Where the page has no right sidebar, `Mod+Shift+O` SHALL change nothing.
- A block reference's element SHALL be the block reference link whose address ends in `#block-` and the uuid. A page link's or tag's element SHALL be the one at the same position among the block's page links and tags, when the block draws as many of them as its text holds, with a page embed's header counting for its `[[name]]`. Otherwise it SHALL be the block's page link or tag whose text, without a leading `#`, is the link's name in any letter case.
- When the link has no element, such as a page the garden hides, the editor SHALL open again at the caret and the view SHALL say there is no page to open.

Logseq's command palette lists neither key, so the live view's palette SHALL NOT list them.

The keys use the addresses the site already gives each link, so they don't change which pages `lsg` knows, and the page cases of Logseq parity follow the requirement `Open the clicked page in Neovim`. Logseq 0.10.15 passes a block reference's uuid to `insert-first-page-block-if-not-exists!`, which opens or creates a page named after the uuid; the live view goes to the block instead, as a click on the reference does. Logseq binds the keys in [`config.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/modules/shortcut/config.cljs#L214-L219).

#### Scenario: Follow a page link

- **WHEN** the person edits the block `- see [[Pear]]` with the caret inside `Pear` and presses `Mod+O`
- **THEN** the browser posts a visit to the route of `Pear`, loads that page, and Neovim opens `pages/Pear.md` while following is on

#### Scenario: Save the typed text first

- **WHEN** the person types ` and [[Pear]]` at the end of the block `- see` and presses `Mod+O`
- **THEN** Neovim's buffer holds `- see and [[Pear]]` before the browser loads the page of `Pear`

#### Scenario: The nearest of several links

- **WHEN** the block is `- [[Apple]] and #Pear` and the caret is just after `and`
- **THEN** `Mod+O` opens `Pear`, which is nearer the caret than `Apple`

#### Scenario: Follow a web address

- **WHEN** the caret is inside `https://example.com/` in the block editor and the person presses `Mod+O`
- **THEN** the address opens in a new tab, nothing is sent, and the editor stays open

#### Scenario: Follow a block reference

- **WHEN** the caret is on `((6790b2f4-0000-4000-8000-000000000001))` and the person presses `Mod+O`
- **THEN** the browser goes to the address of that block's link, ending in `#block-6790b2f4-0000-4000-8000-000000000001`

#### Scenario: Open a page in the sidebar

- **WHEN** the page has a right sidebar, the caret is on `[[Pear]]` and the person presses `Mod+Shift+O`
- **THEN** the right sidebar shows `Pear` and the editor is open on the block at the same caret

#### Scenario: No link in the block

- **WHEN** the block `- plain text`, or `- ## Heading`, is in the editor and the person presses `Mod+O`
- **THEN** nothing is sent and the editor stays open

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

### Requirement: Enter on the zoomed block adds its first child

In the live view's block editor, Enter on the block the view is zoomed into SHALL add the new block as that block's first child, as Logseq 0.10.15 does: `insert-new-block!` calls `insert-new-block-aux!` with `sibling? false` when `block-self-alone-when-insert?` finds that the edited block is the zoomed one ([`editor.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/editor.cljs#L457-L462), [`insert-new-block!`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/editor.cljs#L536-L568)).

- The browser SHALL send the split with `child: true` when the edited block is the zoomed one, and SHALL NOT send it otherwise.
- With `child`, `lsg lsp` SHALL split the block at the cursor as Enter does, and put the new block, holding the text after the cursor, before the block's other children. It SHALL do so when the block has no children, taking the block's indentation plus a tab, when the block writes `collapsed:: true`, and when the text before the cursor is blank, so no empty block goes in above.
- The new block SHALL take the indentation of the block's first child when the block has children.
- The view SHALL stay zoomed into the block and open the editor at the start of the new child.

Enter on a block inside the zoom that is not the zoomed block SHALL act as the requirement `Write an outline from the block editor` says.

This decides no page `lsg` knows, so the page cases of Logseq parity don't apply.

#### Scenario: Enter at the end of the zoomed block with no children

- **WHEN** the view is zoomed into `b` of `- a\n\t- b\n- c\n`, the person edits `b` with the cursor at the end, and presses Enter
- **THEN** the page reads `- a\n\t- b\n\t\t-\n- c\n`, the view stays zoomed into `b`, and the editor opens on the new empty block

#### Scenario: Enter in the middle of the zoomed block with children

- **WHEN** the view is zoomed into `b` of `- a\n  - b\n    - c\n`, the person edits `b` as `bx` with the cursor after `b`, and presses Enter
- **THEN** the page reads `- a\n  - b\n    - x\n    - c\n`

#### Scenario: Enter on a collapsed zoomed block

- **WHEN** the view is zoomed into `b`, which writes `collapsed:: true` and has the child `c`, and the person presses Enter at the end of `b`
- **THEN** the new block goes in above `c` as `b`'s first child, and `b` keeps `collapsed:: true`

#### Scenario: Enter at the start of the zoomed block

- **WHEN** the view is zoomed into `b`, and the person presses Enter with the cursor at the start of `b`
- **THEN** no block goes in above `b`; `b` keeps its properties and loses its text, and its new first child holds the text `b`

#### Scenario: Enter on a child inside the zoom

- **WHEN** the view is zoomed into `b`, the person edits its child `c` with the cursor at the end, and presses Enter
- **THEN** the new block follows `c` at `c`'s indentation, as Enter does with no zoom

### Requirement: Copy blocks as text, OPML or HTML from the block menu

In the live view, the block menu SHALL list Copy / Export as.. after Copy block embed, and the selection menu SHALL list it after Copy, as `block-context-menu-content` and `custom-context-menu-content` do in [`content.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/content.cljs#L57-L63). The item SHALL open Logseq 0.10.15's export dialog, `export-blocks` in [`export.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/export.cljs), for the selected blocks: Text, OPML and HTML buttons, the result in a read-only text box, and the options Logseq shows for the chosen format:

- for Text: the indentation style (`dashes`, `spaces` or `no-indent`), `[[text]] -> text`, remove emphasis, remove #tags, newline after block, remove properties, and `level <=` with `all` or `1` to `9`;
- for OPML and HTML: `[[text]] -> text`, remove emphasis, remove #tags and `level <=`.

The dialog SHALL open on Text. Changing the format or an option SHALL show the new result. The dialog SHALL keep the indentation style and the remove options for the next time it opens, as Logseq keeps them. Copy to clipboard SHALL copy the result, as HTML as well as text for HTML, and SHALL then read Copied to clipboard!. Save to file SHALL save the result as a `.txt`, `.opml` or `.html` file. `Escape` or a click outside the dialog SHALL close it.

The dialog SHALL ask `lsg lsp` for the result with `/_lsg/live/export`, naming the page version, the first lines of the selected blocks, the format and the options. `lsg lsp` SHALL answer with what Logseq's `export-blocks-as-markdown`, `export-blocks-as-opml` and `export-blocks-as-html` in [`frontend/handler/export/`](https://github.com/logseq/logseq/tree/0.10.15/src/main/frontend/handler/export) give for the selected top-level blocks and their children:

- Text SHALL write each block at its level with tabs and, for `dashes`, a `-`; `no-indent` SHALL write each block's text without indentation;
- OPML SHALL write an OPML 2.0 document titled `untitled`, with one `<outline text="…">` per block;
- HTML SHALL write one `<ul>` with an `<li>` per block;
- a block reference SHALL be replaced by the referenced block's first line, and an embed of a block or a page by its blocks, to a depth of five embeds, as `replace-block&page-reference&embed` does;
- `level <= N` SHALL keep only the blocks whose level is `N` or less, counting a selected top-level block as level 1 and its children as level 2.

A line that starts no block, or a page version the editor has moved past, SHALL make the answer `stale`. The dialog SHALL ask about the version the view shows now, and SHALL say when the blocks it opened on are gone. Tab SHALL stay inside the dialog while it is open.

The dialog exports blocks of a page the view already shows. It follows a block reference or an embed as Logseq's exporter does, through the index's block ids and the page names Logseq's `db/get-page` resolves, and decides no page that `lsg` knows, so the page cases of Logseq parity don't apply beyond that: an embed of a page with no file SHALL give nothing, as Logseq's `get-page-content` gives nothing for it.

#### Scenario: Copy a block as text

- **WHEN** the buffer holds `- a **b** [[P]]\n\t- c\n` and the person chooses Copy / Export as.. on `a`
- **THEN** the dialog shows `- a **b** [[P]]\n\t- c` under Text

#### Scenario: Leave out brackets and emphasis

- **WHEN** the dialog shows `- a **b** [[P]]` and the person checks `[[text]] -> text` and remove emphasis
- **THEN** the dialog shows `- a b P`

#### Scenario: Copy as OPML

- **WHEN** the person chooses OPML for the blocks `- a` with the child `- c`
- **THEN** the dialog shows an OPML document whose body holds `<outline text="a">` with `<outline text="c"/>` inside it

#### Scenario: Copy as HTML

- **WHEN** the person chooses HTML for the block `- a **b**`
- **THEN** the dialog shows `<ul>` holding `<li>a <b>b</b></li>`, and Copy to clipboard puts it on the clipboard as HTML and as text

#### Scenario: A block reference shows the referenced text

- **WHEN** the block holds `- see ((<id>))` and the block with that id holds `- target`
- **THEN** the text result is `- see target`

#### Scenario: Keep only the top level

- **WHEN** the blocks are `- a\n\t- b` and the person chooses `level <=` `1`
- **THEN** the text result is `- a`

#### Scenario: The page changed

- **WHEN** Neovim changed the page after the view drew it, and the dialog asks for a result with the old version
- **THEN** the answer is `stale` and the dialog says so

### Requirement: Copy a block as a PNG image from the export dialog

When Copy / Export as.. opens from a block's bullet menu, the export dialog SHALL show a PNG button after HTML, as `export-blocks` in Logseq 0.10.15's [`export.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/export.cljs) does for one block. When it opens from the selection menu, the dialog SHALL leave PNG out, as Logseq does for a selection.

PNG SHALL show, in place of the text box, a preview of the block and its children as the page draws them, at one image pixel for each CSS pixel, on the page's background color, with a Transparent background checkbox that starts unchecked each time PNG is chosen. While the image is drawn, the dialog SHALL hide the preview and say so. Checking it SHALL draw the image again with a transparent background. The image SHALL leave out the live view's selection highlight. The text options SHALL be hidden while PNG is chosen.

Copy to clipboard SHALL put the image on the clipboard as `image/png`, and Save to file SHALL save it as a `.png` file named as the other formats' files are. When the browser can't draw the image, the dialog SHALL say so.

The image draws a block the view already shows and decides no page that `lsg` knows, so the page cases of Logseq parity don't apply.

#### Scenario: Copy a block as an image

- **WHEN** the person opens Copy / Export as.. from the bullet menu of `- a` with the child `- c`, and chooses PNG
- **THEN** the dialog shows a PNG preview of `a` and `c` on the page's background, and Copy to clipboard puts an `image/png` on the clipboard

#### Scenario: Transparent background

- **WHEN** PNG is chosen and the person checks Transparent background
- **THEN** the preview is drawn again, and its pixels outside the text are transparent

#### Scenario: No PNG for a selection

- **WHEN** the person selects blocks and opens Copy / Export as.. from the selection menu
- **THEN** the dialog shows Text, OPML and HTML, and no PNG

### Requirement: Keep the live view and Neovim zoomed into the same block

While following is on, the live view and the editor that last sent `lsg.liveView` SHALL show the same zoom of the page the view shows, whichever of them zooms.

- The Neovim plugin SHALL send `lsg.liveZoom` with the buffer's URI and the first line, counted from 1, of the block the current window zooms into, or `null` when the window shows the whole page, when that differs from what it last sent for the buffer: after `:Lsg zoom`, a cursor move, and on entering a window or a buffer. It SHALL send nothing while following is off, before it opened the view, or in a buffer with no `lsg lsp`.
- `lsg lsp` SHALL hear `lsg.liveZoom` only from the editor that leads the view. It SHALL send each browser on the page `{"zoom": line}` or `{"zoom": null}` after the page's redraw, and a browser that loads the page later the last line it heard, marked `remembered`. Turning following off SHALL forget the lines.
- On `{"zoom": line}`, the browser SHALL zoom into the block of the page's own outline whose `data-lsg-line` is that line, and on `{"zoom": null}` SHALL show the whole page, with one history entry; a zoom to the block already zoomed SHALL change nothing. While the block editor is open, the browser SHALL zoom when it closes. A page that opened at a zoom's address SHALL keep that zoom over a `remembered` one.
- When the person zooms in the browser, by key, bullet, breadcrumb link, Back or Forward, or the view zooms out because the editor opened outside the zoom, the browser SHALL post a visit with `zoom` true, the page's route, the zoomed block's `data-lsg-line` as `line` and the version it shows, or no `line` for the whole page. A zoom that only follows its block through a redraw, a zoom Neovim asked for, and a page that opens at a zoom's address SHALL post nothing.
- On a visit with `zoom` true, under the same conditions as the requirement `Move Neovim's cursor to the clicked block`, `lsg lsp` SHALL send the leading editor the request `lsg/zoom` with the page's URI and the `line`, or no `line`, instead of `window/showDocument`. When a visit names a line that `lsg lsp` can't read from the leading editor's text, it SHALL send nothing.
- The plugin SHALL answer `lsg/zoom` by zooming to the block on that line, or out to the whole page, the current window when it shows the page, else the first window of the current tab page that shows it, else the current window after opening the page in it. The cursor SHALL stay where it is when the zoom shows it, and otherwise move to the zoomed block's first line. The plugin SHALL NOT send that zoom back with `lsg.liveZoom`.

Logseq 0.10.15 has one window and one zoom, so it has no rule for two views; this follows [Issue #2391](https://github.com/codekiln/logseq-gardener/issues/2391). Zooming decides no page `lsg` knows, so the page cases of Logseq parity don't apply.

#### Scenario: A zoom in Neovim zooms the browser

- **WHEN** the view shows `pages/Outline.md`, whose block `b` starts on line 2, and the person runs `:Lsg zoom` on `b` in Neovim
- **THEN** the plugin sends `lsg.liveZoom` with the page's URI and 2, and the browser shows only `b` and its children

#### Scenario: Zooming out in Neovim zooms the browser out

- **WHEN** the window is zoomed into the top-level block `a` and the person runs `:Lsg zoom out`
- **THEN** the plugin sends `lsg.liveZoom` with `null`, and the browser shows the whole page

#### Scenario: Entering a window that isn't zoomed

- **WHEN** one window is zoomed into `b`, and the person moves to another window on the same page that isn't zoomed
- **THEN** the plugin sends `lsg.liveZoom` with `null`, and the browser shows the whole page

#### Scenario: A zoom in the browser zooms Neovim

- **WHEN** the person clicks the bullet of `b` on line 2 in the browser, while the leading Neovim's buffer holds the text the browser shows
- **THEN** the browser posts a visit with `zoom` true and `line` 2, `lsg lsp` sends that Neovim `lsg/zoom` with the page's URI and line 2, and the window that shows the page zooms into `b` without sending the zoom back

#### Scenario: The browser zooms out to the page

- **WHEN** the browser is zoomed into `a`, a top-level block, and the person presses `Mod+,` in its editor
- **THEN** the browser posts a visit with `zoom` true and no `line`, and `lsg lsp` sends `lsg/zoom` with no `line`

#### Scenario: A page opened at a zoom's address keeps it

- **WHEN** Neovim's window last showed the whole page, and the person opens the page at `#zoom/2`
- **THEN** the view stays zoomed into the block at `2`

#### Scenario: The page changed since the browser drew it

- **WHEN** the browser posts a zoom visit with a version older than the page's latest
- **THEN** `lsg lsp` sends no `lsg/zoom`

#### Scenario: Following is off

- **WHEN** following is off and the person zooms in either Neovim or the browser
- **THEN** the other side doesn't zoom

### Requirement: Make a template from the block menu

In the live view, the block menu SHALL hold Make a Template after Delete and before Make a Flashcard, as Logseq 0.10.15's `block-template` draws it in [`content.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/content.cljs#L110-L165). The selection menu SHALL NOT hold it, as Logseq's does not. Choosing it SHALL replace the item, inside the open menu, with Logseq's form: the text "What's the template's name?", a name field that takes the focus, and a Submit button. When the block has children, the form SHALL also show the switch "Including the parent block in the template?", on by default. `Enter` in the name field SHALL do nothing, as in Logseq, whose shortcuts the form turns off; `Tab` SHALL move through the form, and `Escape`, or the focus leaving the menu, SHALL close the menu.

Submit SHALL trim the name and do nothing when it is blank. Otherwise it SHALL send the edit action `template` with `template`, the name, and `including_parent`, `false` only when the switch is shown and off. The edit request SHALL:

- answer `exists`, with no edit, when a block of the garden already writes `template::` with the name in any letter case, as Logseq's `template-exists?` compares them;
- otherwise write `template:: <name>` on the request's block in one `workspace/applyEdit`, replacing a `template::` line the block has or adding the line after its last property line, and write `template-including-parent:: false` the same way when `including_parent` is `false`, as Logseq's `set-block-property!` writes them.

On `exists` the form SHALL stay open, keep the focus in the name field, and the view SHALL show Logseq's warning, "Template already exists!", as an `error` notice that stays until the person closes it, as Logseq shows it with `notification/show!` and the status `:error`. On `landed` the menu SHALL close. A name that holds a line break SHALL make the request a bad request. A line that starts no block SHALL make the answer `stale`.

The item writes a property on a block of a page the view already shows, and decides no page that `lsg` knows, so the page cases of Logseq parity don't apply.

#### Scenario: Make a template of a block without children

- **WHEN** the buffer holds `- first\n- second\n`, and the person right-clicks the bullet of `- second`, chooses Make a Template, types ` Daily ` and clicks Submit
- **THEN** Neovim is asked for one edit and its buffer holds `- first\n- second\n  template:: Daily\n`, and the form showed no switch

#### Scenario: Leave out the parent block

- **WHEN** the block `- meeting` has a child, and the person chooses Make a Template, turns the switch off, types `Meeting` and submits
- **THEN** the block holds `- meeting\n  template:: Meeting\n  template-including-parent:: false` above its child

#### Scenario: A name another template has

- **WHEN** a page of the garden holds a block with `template:: Daily`, and the person submits the name `daily` for another block
- **THEN** the answer is `exists`, no edit is sent, the form stays open, and an error notice says "Template already exists!"

#### Scenario: A blank name

- **WHEN** the person submits a name of only spaces
- **THEN** no request is sent and the form stays open

### Requirement: Pick a block's background color from the block menu

In the live view, the block menu and the selection menu SHALL open with Logseq 0.10.15's row of color swatches above the heading row, as `ui/menu-background-color` draws it in [`ui.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/ui.cljs#L78-L91) and `content.cljs` places it ([`content.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/content.cljs#L32-L40)): one swatch for each of `yellow`, `red`, `pink`, `green`, `blue`, `purple` and `gray`, titled with the color's name, such as "Yellow", and a Remove background button. `Up` and `Down` SHALL treat the row as one item, and `Left` and `Right` SHALL move between its buttons.

A button SHALL send the edit action `background-color` with `color` set to the swatch's color or `none`, and `lines`, the first lines of the other selected blocks. The edit request SHALL refuse any other `color`. It SHALL change every selected block in one `workspace/applyEdit`, as Logseq's `set-block-property!` and `batch-add-block-property!` change a Markdown block:

- a color SHALL replace the value of the block's `background-color::` line, or add `background-color:: <color>` after the block's last property line;
- `none` SHALL remove the block's `background-color::` line.

When no block changes, the answer SHALL be `landed` without an edit. A line that starts no block SHALL make the answer `stale`.

The row edits blocks of a page the view already shows and decides no page that `lsg` knows, so the page cases of Logseq parity don't apply.

#### Scenario: Color a block

- **WHEN** the buffer holds `- first\n- second\n` and the person right-clicks the bullet of `- second` and chooses the yellow swatch
- **THEN** Neovim is asked for one edit and its buffer holds `- first\n- second\n  background-color:: yellow\n`

#### Scenario: Change a block's color

- **WHEN** the block holds `- second\n  background-color:: red\n  id:: <uuid>` and the person chooses blue
- **THEN** the block holds `- second\n  background-color:: blue\n  id:: <uuid>`

#### Scenario: Remove the color from the selection

- **WHEN** the selected blocks are `- a` with `background-color:: red` and `- b` with `background-color:: green`, and the person right-clicks the selection and chooses Remove background
- **THEN** one edit leaves `- a` and `- b` with no `background-color::` line

#### Scenario: Nothing to change

- **WHEN** the only selected block holds `background-color:: yellow` and the request asks for `yellow`
- **THEN** the answer is `landed` and no edit is sent

### Requirement: Drag a block by its bullet within the page

In the live view, a person SHALL be able to drag the bullet of a block of the page's own outline and drop it on another shown block of that outline, as Logseq 0.10.15 does ([`block.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/block.cljs#L2623-L2671), [`dnd.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/dnd.cljs#L11-L58)).

- While the person drags over a block, the view SHALL draw a line where the blocks will land and choose the place as Logseq's `block-drag-over` does: `top` when the block is the first in its list and the pointer is within 16 pixels of the block's top, otherwise `nested` when the pointer is more than 50 pixels right of the block's left edge, otherwise `sibling`.
- The dragged blocks SHALL be the selected blocks when the dragged bullet's block is selected, and that block alone otherwise. Of the dragged blocks, only those inside no other dragged block SHALL move, each with its children, in page order.
- `top` SHALL put the blocks right before the target, at the target's level. `sibling` SHALL put them after the target and its children, at the target's level. `nested` SHALL put them before the target's other children, at the level of its children. Each moved line SHALL keep its indentation relative to its block, and the blocks SHALL keep their `id::` and other properties.
- A `nested` drop SHALL leave the target's `collapsed::` property as it is, as Logseq's `insert-blocks` does.
- A drop on a dragged block or on a block inside one SHALL change nothing, as Logseq's `move-blocks` refuses it.
- The drop SHALL send one edit request naming the shown version, the dragged blocks, the target and the place, which the server turns into one `workspace/applyEdit`, so Neovim records one undo step. An open block editor SHALL save its text first. An edit refused as `stale` SHALL be reported beside the dragged block. After the drop, no block SHALL be selected.

A block of another page, such as one in the right sidebar or in a linked reference, SHALL take no drop.

Moving blocks decides no page that `lsg` knows, so the page cases of Logseq parity don't apply.

#### Scenario: Drop a block after another as its sibling

- **WHEN** the page holds `- a\n\t- a1\n- b\n- c\n` and the person drags `c`'s bullet onto `a`, near `a`'s left edge
- **THEN** the buffer holds `- a\n\t- a1\n- c\n- b\n`, and one undo in Neovim brings back the old text

#### Scenario: Drop a block before the first block

- **WHEN** the page holds `- a\n- b\n- c\n` and the person drags `c`'s bullet onto the top edge of `a`
- **THEN** the buffer holds `- c\n- a\n- b\n`

#### Scenario: Drop a block under another as its first child

- **WHEN** the page holds `- a\n\t- a1\n- b\n\t- b1\n` and the person drags `b`'s bullet onto `a`, more than 50 pixels right of `a`'s left edge
- **THEN** the buffer holds `- a\n\t- b\n\t\t- b1\n\t- a1\n`

#### Scenario: Drop a child out to the top level

- **WHEN** the page holds `- a\n\t- a1\n- b\n` and the person drags `a1`'s bullet onto `b`, near `b`'s left edge
- **THEN** the buffer holds `- a\n- b\n- a1\n`

#### Scenario: Drag the selection

- **WHEN** the page holds `- a\n- b\n- c\n- d\n`, `a` and `b` are selected, and the person drags `a`'s bullet onto `d`, near `d`'s left edge
- **THEN** the buffer holds `- c\n- d\n- a\n- b\n`, and no block is selected

#### Scenario: Drop inside the dragged block

- **WHEN** the page holds `- a\n\t- a1\n- b\n` and the person drags `a`'s bullet onto `a1`
- **THEN** the buffer is unchanged

#### Scenario: A block keeps its properties

- **WHEN** the page holds `- a\n- b\n  id:: 6500a0b0-0000-4000-8000-000000000001\n  collapsed:: true\n\t- b1\n` and the person drags `b`'s bullet onto `a`, more than 50 pixels right of `a`'s left edge
- **THEN** the buffer holds `- a\n\t- b\n\t  id:: 6500a0b0-0000-4000-8000-000000000001\n\t  collapsed:: true\n\t\t- b1\n`

### Requirement: Show Logseq's page items in More

In the live view, More on a page that a Neovim buffer holds SHALL show Logseq 0.10.15's page items that the view supports, with Logseq's labels and in the order of Logseq's `page-menu` ([page_menu.cljs](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/page_menu.cljs#L60-L175)): Add to favorites or Unfavorite, Copy page URL, Delete page, then after the site's View as slides, Open in directory, Open with default app, and Make public or Make private. The site's own items SHALL stay.

- Each time More opens, the browser SHALL ask `lsg lsp` for the page's title, whether `:favorites` in `logseq/config.edn` holds the page without regard to letter case, whether the page's leading properties set `public:: true`, and the name of the garden's folder, and SHALL label the items from the answer.
- The page items SHALL be absent while the view is zoomed into a block, as Logseq shows no page menu for a block's page, and on a page the view shows with no file.
- Delete page SHALL be absent on the Contents page, as Logseq leaves it out there.
- Make public and Make private SHALL be absent while the view shows the page's file instead of its buffer, such as a page that waits for a save because another page embeds its blocks, since the view edits only what it draws from the buffer.
- The published site's More SHALL stay as it is.

This decides no page `lsg` knows, so the page cases of Logseq parity don't apply: the items act on the page the view already shows.

#### Scenario: More on a page that is not a favorite

- **WHEN** the live view shows `Pear`, `:favorites` holds no `pear`, and the person opens More
- **THEN** More shows Add to favorites, Copy page URL, Delete page, View as slides, Open in directory, Open with default app and Make public, then the site's theme items

#### Scenario: More on a favorite, public page

- **WHEN** `:favorites` holds `"pear"` and `Pear` starts with `public:: true`, and the person opens More on `Pear`
- **THEN** More shows Unfavorite and Make private

#### Scenario: More while zoomed into a block

- **WHEN** the view is zoomed into a block of `Pear` and the person opens More
- **THEN** More shows only the site's items

### Requirement: Favorite a page from More

Add to favorites and Unfavorite SHALL ask the editor session that holds the page's buffer, with the request `lsg/favorite` and the page's document, to add the page's title to `:favorites` in `logseq/config.edn` or take it out. lsg's Neovim plugin SHALL answer by running `lsg.toggleFavorite` on the page and saving `logseq/config.edn`, as `\F` does, so the file changes at once, as Logseq writes it ([page.cljs](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/page.cljs#L342-L350)).

#### Scenario: Add a page to favorites

- **WHEN** the person chooses Add to favorites on `Pear`
- **THEN** the editor gets `lsg/favorite` with the URI of `Pear`'s file, `logseq/config.edn` holds `"Pear"` in `:favorites` once lsg's plugin has run `lsg.toggleFavorite`, and the next time More opens it shows Unfavorite

#### Scenario: The page is no longer open in Neovim

- **WHEN** the person chooses Add to favorites after Neovim closed the page's buffer
- **THEN** no request goes to an editor and the view says the page is no longer open in Neovim

### Requirement: Delete a page from More

Delete page, in More or in the title's menu, SHALL first ask in the browser with Logseq's dialog: the question `Are you sure you want to delete this page and its file?` and the buttons Cancel and Yes, with the focus on Yes ([page_menu.cljs](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/page_menu.cljs#L31-L53)). Cancel, `Escape` or a click outside the dialog SHALL close it and change nothing. Yes SHALL ask the editor session that holds the page's buffer, with the request `lsg/deletePage` and the page's document, to delete the page. lsg's Neovim plugin SHALL answer by deleting the page as `:Lsg delete` does after its question, without asking again. When the page's buffer or `logseq/config.edn` has unsaved changes, Neovim SHALL refuse and say so there, as `:Lsg delete` does.

#### Scenario: Delete a page

- **WHEN** the person chooses Delete page on `Pear` and then Yes
- **THEN** the editor gets `lsg/deletePage` with the URI of `Pear`'s file, and once lsg's plugin has run `lsg.deletePage`, the file is in `logseq/.recycle/`

#### Scenario: Cancel

- **WHEN** the person chooses Delete page on `Pear` and then Cancel
- **THEN** no request goes to the editor and the file stays

### Requirement: Make a page public or private from More

Make public SHALL write `public:: true` and Make private SHALL write `public:: false` in the page's leading properties, as Logseq's `update-public-attribute!` does through `add-property!` ([page_property.cljs](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/util/page_property.cljs#L10-L31)). The edit SHALL go through the Neovim buffer as the block menu's edits do, with the page version check and one undo step.

- When the leading properties hold a `public::` line, the first such line SHALL take the new value and keep its key as written.
- When they hold none, a `public::` line SHALL go first among them.
- Leading properties SHALL count whether the file writes them bare at the top or in a first bullet that holds only properties.
- When the page has no leading properties, a line `public:: true` SHALL go above the outline, with no bullet.

#### Scenario: Make public on a page with no properties

- **WHEN** `Pear` reads `- a\n` and the person chooses Make public
- **THEN** `Pear` reads `public:: true\n- a\n`

#### Scenario: Make private on a public page

- **WHEN** `Pear` reads `alias:: P\npublic:: true\n\n- a\n` and the person chooses Make private
- **THEN** `Pear` reads `alias:: P\npublic:: false\n\n- a\n`

#### Scenario: Make public with properties in a first bullet

- **WHEN** `Pear` reads `- alias:: P\n  tags:: fruit\n- a\n` and the person chooses Make public
- **THEN** `Pear` reads `- public:: true\n  alias:: P\n  tags:: fruit\n- a\n`

### Requirement: Copy a page's Logseq URL from More

Copy page URL SHALL copy `logseq://graph/<graph>?page=<page>` to the clipboard, as Logseq's `copy-page-url` does ([url.cljs](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/util/url.cljs#L55-L65)), where `<graph>` is the name of the garden's folder encoded with `encodeURI`, and `<page>` is the page's title encoded with `encodeURIComponent`.

#### Scenario: Copy the URL of a page with a space in its title

- **WHEN** the garden's folder is `my-garden` and the person chooses Copy page URL on `Big Pear`
- **THEN** the clipboard holds `logseq://graph/my-garden?page=Big%20Pear`

### Requirement: Open a page's file or folder from More

Open with default app SHALL ask the editor that holds the page's buffer to open the page's file with the computer's default app, and Open in directory SHALL ask it to open the folder that holds the file, each with `window/showDocument` and `external: true`. An editor that does not announce `window.showDocument.support` SHALL get no request, and the view SHALL say that the editor can't open files.

#### Scenario: Open the page's file

- **WHEN** the person chooses Open with default app on `Pear`, whose file is `pages/Pear.md`
- **THEN** the editor gets `window/showDocument` for the URI of `pages/Pear.md` with `external: true`

#### Scenario: Open the page's folder

- **WHEN** the person chooses Open in directory on `Pear`
- **THEN** the editor gets `window/showDocument` for the URI of the `pages` folder with `external: true`

### Requirement: Open the page menu with a right-click on the page's title

In the live view, a right-click on the page's title SHALL open a menu beside the pointer with the page items that More shows, in More's order and with More's labels: Add to favorites or Unfavorite, Copy page URL, View as slides, Open in directory, Open with default app, Make public or Make private, then the items plugins add. Logseq 0.10.15 shows `page-menu` there, the same items as its More ([content.cljs](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/content.cljs#L328-L359)).

- Before the menu opens, the browser SHALL ask `lsg lsp` for the page's state, as More does, and SHALL label the items from the answer.
- Each item SHALL do what the same item in More does.
- View as slides SHALL be absent when the site's More doesn't offer it, such as on a narrow window.
- Make public and Make private SHALL be absent when More leaves them out.
- The menu SHALL take the block menu's keys: `Up` and `Down` move between the items, `Enter` chooses one, and `Escape`, `Tab` or a click outside the menu closes it.
- The right-click SHALL open this menu even while blocks are selected, as Logseq checks the title before the selection.
- While the view is zoomed into a block, or on a page the view shows with no file, the right-click SHALL keep the browser's own menu, as More then shows no page items.
- The published site SHALL keep the browser's menu on the title.

This decides no page `lsg` knows, so the page cases of Logseq parity don't apply: the items act on the page the view already shows.

#### Scenario: Right-click the title of a page that is not a favorite

- **WHEN** the live view shows `Pear`, `:favorites` holds no `pear`, and the person right-clicks the title `Pear`
- **THEN** a menu opens at the pointer with Add to favorites, Copy page URL, View as slides, Open in directory, Open with default app and Make public, and no theme items

#### Scenario: Choose an item from the title's menu

- **WHEN** the person right-clicks the title `Pear` and chooses Add to favorites
- **THEN** `:favorites` in `logseq/config.edn` holds `"Pear"`, as after Add to favorites in More, and the next right-click on the title shows Unfavorite

#### Scenario: Right-click the title while blocks are selected

- **WHEN** two blocks of `Pear` are selected and the person right-clicks the title
- **THEN** the page menu opens, not the selection menu

#### Scenario: Right-click the title while zoomed

- **WHEN** the view is zoomed into a block of `Pear` and the person right-clicks where the title was
- **THEN** no page menu opens

### Requirement: Open a new page from its link before the save

When a browser asks the live view for a route the prepared site does not serve, the view SHALL ask `render_new_page` with each open buffer's newest text, and SHALL serve the first page it answers as any page is served, with the view's script. A visit to that route SHALL open, while following is on, the file Logseq would create for the page's title, without writing it, as `Open the clicked page in Neovim` says for a page with no file. After a buffer changes, the view SHALL draw each page it serves this way again and send each browser that shows it what changed; when no buffer names the page any more, the view SHALL stop drawing it, and the browser SHALL keep its last drawing until the save, with a notice that no open page links to it. The view SHALL ask the buffers in the order of their paths, so the same buffer answers each time when two name the page. The save SHALL prepare the garden again, and the browser SHALL then show the prepared page.

This matches Logseq 0.10.15, which opens the page a link names as soon as the block holds the link ([Logseq/Concept/Logical-Page](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/Logseq___Concept___Logical-Page.md)). The pages it serves are the ones `render_new_page` draws, so the page cases of Logseq parity follow that requirement in the one-page-render specification.

#### Scenario: A click on a new link

- **WHEN** the person types `[[Plum]]` in the buffer of `pages/Pear.md`, no page is named `Plum`, and clicks the new link in the browser before saving
- **THEN** the browser shows the page `Plum`, with the block of `pages/Pear.md` in its linked references
- **AND** with following on, Neovim opens the file Logseq would create for `Plum`, and no file is written

#### Scenario: Typing while the new page shows

- **WHEN** the browser shows the new page `Plum` and the person adds a second block with `[[Plum]]` to the buffer of `pages/Pear.md`
- **THEN** the browser's page `Plum` lists both blocks in its linked references

#### Scenario: A route no buffer names

- **WHEN** a browser asks for a route that neither the prepared site nor any open buffer's text gives a page
- **THEN** the view answers 404

### Requirement: Notices at the top right

The live view SHALL draw notices in a stack fixed at the top right of the window, above the page and its menus, as Logseq 0.10.15 draws its notifications ([`ui.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/ui.cljs#L246-L327)). Each notice SHALL show an icon for its status, `success`, `warning`, `error` or information, in the site's colors, its text with line breaks kept, and a close button labelled `Close`. A new notice SHALL go below the notices already shown. When more than one notice shows, the stack SHALL start with a `Clear all` button that closes every notice. An `error` notice SHALL have the role `alert` and every other notice the role `status`, so a screen reader announces it. Notices SHALL stay on screen while the page redraws.

A result the view shows for no block, such as the browser refusing the clipboard for Copy page URL, or a page menu item that didn't land, SHALL show as a `warning` notice that closes after 6 seconds, in place of the box above the page. The box above the page SHALL keep showing the view's lasting states: why the newest text waits for a save, and a lost connection to Neovim.

#### Scenario: The clipboard refuses Copy page URL

- **WHEN** the browser refuses to write the clipboard and the person chooses Copy page URL in More
- **THEN** a warning notice at the top right says the browser refused to write the clipboard, and it closes after 6 seconds

#### Scenario: Several notices

- **WHEN** two notices show and the person clicks `Clear all`
- **THEN** both notices close and the `Clear all` button goes

### Requirement: Go to the next, previous or tomorrow's journal with Logseq's keys

In the live view, outside every text field and with no Control, Alt or Command key, `g` then `n` within a second SHALL open the journal of the day after the journal on screen, `g` then `p` the journal of the day before, and `g` then `t` tomorrow's journal, as Logseq 0.10.15's `go-to-next-journal!`, `go-to-prev-journal!` and `go-to-tomorrow!` do ([journal.cljs](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/journal.cljs#L15-L37), [config.cljs](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/modules/shortcut/config.cljs#L460-L467)). On a page that is not a journal, `g n` and `g p` SHALL count from today.

- The browser SHALL post the key to `POST /_lsg/live/journal` with the route it shows and the token in the request header that edits use. A request without the token SHALL be refused with 403.
- `lsg lsp` SHALL work out the day as `lsg.openJournal` does for `next`, `previous` and `tomorrow`, and SHALL answer with the journal's route. While following is on, it SHALL also ask the Neovim that leads the view to open that journal as `lsg.openJournal` opens it: with `window/showDocument`, and with the journal template written into the buffer of a new journal of today or a later day. With following off, Neovim SHALL be asked nothing.
- The browser SHALL load the answered route, as a click on a link loads a page, so Back returns to the page before.
- A journal with no file SHALL open too. When no page names it, the view SHALL draw it as an empty page, as the requirement `An empty page for a name no page has` says. When a page names it, the view SHALL open the page that name makes.
- In a garden whose `logseq/config.edn` sets `:feature/enable-journals? false`, the keys SHALL do nothing, the route SHALL answer no journal, and Neovim SHALL be asked nothing.
- The view's palette, `Mod+Shift+P`, SHALL list `Go to next journal`, `Go to previous journal` and `Go to tomorrow` with their keys, outside the block editor, and the site search's commands SHALL list them beside `Go to journals`, while journals are on. On the published site the keys SHALL do nothing and SHALL NOT be listed, as it publishes only journals with a file.

The journal on screen is the page the route shows, by these cases:

- a journal with a file, and a journal with no file that a link names: its date;
- a page with a file, a page only links, tags or a property value name, a namespace parent with no file, and the pages Logseq makes for property keys and in every graph, such as `TODO` and `Contents`: no journal, so today;
- an alias: the browser shows the page the alias names, so that page decides;
- a page hidden by `public:: false` or by `:hidden`: the view shows no such page, so the case doesn't apply;
- a name in a different letter case: the route names one page whatever the case of the link that led there, so the case doesn't apply.

#### Scenario: The next day's journal

- **WHEN** the browser shows the journal of 2026-12-30, whose file exists, and the person presses `g` then `n`
- **THEN** the browser opens the journal of 2026-12-31, and with following on, Neovim opens `journals/2026_12_31.md`

#### Scenario: The day before

- **WHEN** the browser shows the journal of 2026-12-30 and the person presses `g` then `p`
- **THEN** the browser opens the journal of 2026-12-29

#### Scenario: Tomorrow

- **WHEN** today is 2027-01-01 and the person presses `g` then `t` on any page
- **THEN** the browser opens the journal of 2027-01-02, and with following on, Neovim opens `journals/2027_01_02.md` with the journal template written into its buffer, unsaved

#### Scenario: A journal with no file

- **WHEN** no file or link gives the journal of 2026-12-31 and the person presses `g` then `n` on the journal of 2026-12-30
- **THEN** the browser shows the page `Dec 31st, 2026` with one empty block, no file is written, and after the person saves the journal in Neovim, the browser shows the saved page at the same address

#### Scenario: A page that is no journal

- **WHEN** today is 2027-01-01, the browser shows `pages/Fruit.md` and the person presses `g` then `p`
- **THEN** the browser opens the journal of 2026-12-31

#### Scenario: Following off

- **WHEN** following is off and the person presses `g` then `n`
- **THEN** the browser opens the next journal and Neovim is asked nothing

#### Scenario: Journals turned off

- **WHEN** the garden sets `:feature/enable-journals? false` and the person presses `g` then `n`
- **THEN** the browser stays on its page, Neovim is asked nothing, and neither the palette nor the site search lists a journal command

#### Scenario: In the block editor

- **WHEN** the person types `g` then `n` in the block editor
- **THEN** the text holds `gn` and no journal opens

### Requirement: Rename a page by editing its title

In the live view, a click on the page's title SHALL replace the title with an input that holds the title and has the focus, as Logseq 0.10.15's `page-title` does ([page.cljs](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/page.cljs#L312-L356)). The click SHALL do nothing when it holds Shift, when the page is a journal, while the view is zoomed in, and on a page that no Neovim buffer holds.

`Enter`, or the input losing the focus, SHALL act on the name as Logseq's `blur-fn` does ([page.cljs](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/page.cljs#L242-L311)), after trimming it and taking off double quotes around it:

- The same name SHALL close the input and change nothing.
- An empty name SHALL show the warning `Illegal page name!` and put the old name back in the input, which keeps the focus.
- Otherwise the browser SHALL ask `lsg lsp` with `POST /_lsg/live/rename`, naming the page's file and the new name, what the name would do. `lsg lsp` SHALL plan the rename as `textDocument/rename` plans it, and SHALL answer `same` for an empty plan, `merge` when the plan merges the page into another or when the new name differs from the title in more than letter case and a link, tag or property value names it, `rename` for any other plan, and the refusal's message when the plan is refused.
- For `merge` the browser SHALL ask `Page “<name>” already exists, merge to it?`, and for `rename` `Do you really want to change the page name to “<name>”?`, with Delete page's dialog: Cancel and Yes, the focus on Yes. Cancel, `Escape` or a click outside SHALL put the old name back in the input, which keeps the focus.
- A refusal SHALL show its message as a warning and put the old name back in the input, which keeps the focus.

`Escape` in the input SHALL put the old name back and close the input.

Yes SHALL send the name with `POST /_lsg/live/rename` and `run: true`. `lsg lsp` SHALL plan the rename again, send its workspace edit to the editor session that holds the page's buffer as one `workspace/applyEdit`, and answer the browser once the editor answers. When the editor applied the edit, the answer SHALL name the address of the renamed page, or of the page it merged into, and the browser SHALL go to that address. When the editor refuses the edit, does not answer in time, or no longer holds the page, the view SHALL say so and the input SHALL close with the old name. When the editor applied the edit and the view can't name the new page's address, the view SHALL say that Neovim renamed the page and ask the person to open it again from Neovim. After a merge, the editor SHALL show the page the renamed page merged into once the renamed page's file is gone, as after `textDocument/rename`.

The page cases of Logseq parity:

- A page with a file: the title renames it, as the scenarios show.
- A page that only a link, a tag or a property value names, and a namespace parent with no file: no buffer holds the page, so the title does nothing, as for any page the view shows with no file.
- An alias: a new name that is another page's alias is refused, as `textDocument/rename` refuses it, and links written with the renamed page's own aliases stay.
- A journal with a file, and a journal with no file: the title does nothing, as Logseq's does for a journal.
- A name in another letter case: renames the page, and does not merge.
- A page hidden by `public:: false` or by `:hidden` in `logseq/config.edn`: renames as any page with a file does, since Logseq renames it too.
- The pages Logseq makes for property keys and in every graph: with a file, such as `contents.md`, the title renames it, as Logseq's title does; with no file, the title does nothing.

#### Scenario: Rename a page

- **WHEN** the view shows `Pear`, which `Fruit` links to as `[[Pear]]`, and the person clicks the title, types `Pears`, presses `Enter` and answers Yes
- **THEN** the editor gets one `workspace/applyEdit` that renames `pages/Pear.md` to `pages/Pears.md` and changes the link to `[[Pears]]`, and once the editor has applied it, the browser shows the page at `Pears`'s address

#### Scenario: Merge into another page

- **WHEN** the view shows `Pear`, the garden has `Apple`, and the person renames `Pear` to `apple`
- **THEN** the browser asks `Page “apple” already exists, merge to it?`, and Yes goes to `Apple`'s address once the editor has applied the merge

#### Scenario: Change the letter case

- **WHEN** the person renames `Pear` to `pear`
- **THEN** the browser asks `Do you really want to change the page name to “pear”?`

#### Scenario: The same name

- **WHEN** the person clicks the title of `Pear` and presses `Enter` without typing
- **THEN** the input closes and no request goes to the editor

#### Scenario: An empty name

- **WHEN** the person clears the input and presses `Enter`
- **THEN** the view warns `Illegal page name!`, the input holds `Pear` again, and no request goes to the editor

#### Scenario: Cancel

- **WHEN** the person renames `Pear` to `Pears` and answers Cancel, or presses `Escape` in the dialog
- **THEN** the input holds `Pear` with the focus, and no request goes to the editor

#### Scenario: Escape

- **WHEN** the person types `Pears` in the input and presses `Escape`
- **THEN** the title shows `Pear` and no request goes to the editor

#### Scenario: A refused name

- **WHEN** another page has the alias `Pome` and the person renames `Pear` to `Pome`
- **THEN** the view warns with `lsg lsp`'s reason, the input holds `Pear`, and no request goes to the editor

#### Scenario: A journal

- **WHEN** the view shows a journal and the person clicks its title
- **THEN** no input opens

#### Scenario: A namespace parent

- **WHEN** the garden has `Fruit` and `Fruit/Pear`, and the person renames `Fruit` to `Produce`
- **THEN** the edit also renames `Fruit/Pear` to `Produce/Pear`, as `textDocument/rename` does

### Requirement: An empty page for a name no page has

When a journal key, a plugin's `host.openPage` or a plugin's `host.createPage` goes to a name that no file or name gives a page, the live view SHALL draw an empty page, as Logseq 0.10.15's page view adds the page to its database with no file and shows it with one empty block and the hint "Click here to edit..." ([page.cljs](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/page.cljs#L113-L148), [page.cljs](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/page.cljs#L405-L460)).

- The page SHALL show the title as given and one empty block with that hint. A journal title in the garden's format SHALL draw a journal page.
- The page SHALL be at the route publishing gives the title, so the page the file makes once saved takes the same address. The same name in another letter case SHALL go to the same page. When another page holds that route, no empty page SHALL be drawn.
- The page SHALL stay until a preparation gives its route or its file a page, as the save of its file does; a preparation for another file's save SHALL keep it. The same name in another letter case SHALL make its file the one that call opens.
- The page's file SHALL be the file a link to the name opens. While a Neovim buffer holds that file and the buffer is empty, the empty block SHALL be the buffer's first line: typing in it SHALL write the buffer, as typing in a block of any page does, and Logseq writes the page's file. Once the buffer holds text, the page SHALL keep its drawing without the hint and say that the text shows after the save, because the garden has no page to draw the text on until the file exists. While no buffer holds the file, the block SHALL take no edit.
- A visit to the page, such as the one `host.openPage` makes, SHALL open its file in Neovim while following is on, as a visit to a journal with no file does.

The page cases of Logseq parity:

- a page with a file, a page only a link, a tag or a property value names, an alias, and a namespace parent with no file: a page the live view already draws, so no empty page is drawn;
- a journal with a file, or one a link names: its page, so no empty page; a journal with neither: an empty journal page;
- a name in a different letter case from a page's title: finds that page; a name no page has, in any case: the one empty page;
- a page hidden by `public:: false`: drawn by the live view as any page; a page hidden by `:hidden`: Logseq doesn't read it, so its name gets an empty page, unless the file is at the path a link to the name opens, where the name finds nothing;
- a property key's page: drawn by the live view; a page Logseq creates in every graph, such as `TODO`, that nothing names: an empty page titled as Logseq spells it.

#### Scenario: A name no page has

- **WHEN** a plugin calls `host.openPage("Quince")` and no file, link, tag or property names `Quince`
- **THEN** the browser shows the page `Quince` with one empty block that reads "Click here to edit...", and no file is written

#### Scenario: Typing in the empty block

- **WHEN** the browser shows the empty page `Quince`, Neovim holds an empty buffer for `pages/Quince.md`, and the person types `ripe` in the empty block
- **THEN** the buffer holds `- ripe`, and the page says the text shows after the save

#### Scenario: The saved file takes the address

- **WHEN** the person saves `pages/Quince.md` in Neovim
- **THEN** the browser shows the saved page `Quince` at the empty page's address

#### Scenario: Another letter case

- **WHEN** a plugin calls `host.openPage("quince")` after `host.openPage("Quince")` drew an empty page
- **THEN** the browser goes to the same page

#### Scenario: No buffer holds the file

- **WHEN** the browser shows the empty page `Quince` before Neovim holds `pages/Quince.md`
- **THEN** the empty block takes no edit, and no file is written
