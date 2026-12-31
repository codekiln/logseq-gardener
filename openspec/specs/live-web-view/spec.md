# live-web-view Specification

## Purpose

Show the page Neovim is editing in a browser, drawn from the unsaved buffer as `lsg publish` draws it and redrawn after each change, and let a person change a block's text in the browser and have the change reach the buffer. `lsg lsp` serves the view, so every editor that runs the language server can open it.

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

- **WHEN** the person types `[[Plum]]` and no page is named `Plum`
- **THEN** the browser keeps the previous page and shows a notice that the change shows after a save

#### Scenario: The save shows the change

- **WHEN** the person then saves the page
- **THEN** the browser shows the block with the link to `Plum` and the notice goes away

### Requirement: Edit a block from the browser

In the live view, clicking the text of a block of the page's own outline, away from a link, a checkbox or a button, SHALL open an editor that holds the block's own text: its first line without the bullet and its continuation lines, without its indentation and without its children. Enter SHALL send the text and Escape SHALL close the editor without a change; Shift+Enter SHALL add a line. The browser SHALL send the edit with the block's line and the page version the page was drawn from. `lsg lsp` SHALL refuse an edit whose page version is older than the page's latest, or whose editor has since closed the page, as `stale`, without asking any editor. The browser's request for a block's text SHALL name the page version in the same way. Otherwise it SHALL send a `workspace/applyEdit` request to the editor that made the page's latest version, naming that editor's buffer version, that replaces the block's own lines and keeps the block's bullet and indentation. The edit SHALL leave the buffer unsaved.

`lsg lsp` SHALL report the edit's result to the browser from that editor's next change to the buffer, following the block's first line through that change: `landed` when the block that starts there holds the sent text, `stale` when it does not, `refused` when the editor answers that it did not apply the edit, and `timeout` when no change arrives within 2 seconds. The editor's `applied: true` alone SHALL NOT report the edit as landed. The browser SHALL show a result other than `landed` beside the block.

#### Scenario: An edit lands

- **WHEN** the person clicks the block `second`, changes the text to `second, edited` and presses Enter
- **THEN** the Neovim buffer holds `- second, edited` with the block's continuation lines gone, unsaved, and the browser shows the new text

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

`lsg lsp` SHALL answer the `workspace/executeCommand` command `lsg.liveCursor`, whose arguments are the URI of a document and a line of it counted from 1, with `null`. When the live view runs, the editor that sent the command is the one that last sent `lsg.liveView`, and the document is a page the view publishes, the view SHALL send each browser that shows the page an update whose `cursor` is the line, after any redraw of the page from the same batch of changes, and SHALL send the latest such line to a browser that opens the page later. The command SHALL change nothing when the view does not run, when another editor sent `lsg.liveView` since, or when the document is not a page the view publishes. With no arguments, from the leading editor, the view SHALL forget every line it remembered; it SHALL also forget them when another editor sends `lsg.liveView`.

On a `cursor` update, the browser SHALL put the class `block-highlight` on the last block of the page's own outline whose `data-lsg-line` is at most the line, take it off every other block, open each collapsed block around it in the browser without changing the page's file, and scroll that block's first line to the middle of the window when the line is off screen. After each update that changes blocks, the browser SHALL mark the line again, and scroll only when the marked block is another block than the one it last scrolled to. While the person edits a block in the browser, a `cursor` update SHALL change nothing on the page.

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

#### Scenario: A page opened while following is off

- **WHEN** the view remembered line 3 of `pages/Fruit.md`, the editor sends `lsg.liveCursor` with no arguments, and a browser then subscribes to that page
- **THEN** the browser receives no `cursor` update

#### Scenario: A redraw of the cursor's block

- **WHEN** the person has scrolled the browser away from the marked block and a change in Neovim redraws that block
- **THEN** the browser marks the block again and does not scroll
