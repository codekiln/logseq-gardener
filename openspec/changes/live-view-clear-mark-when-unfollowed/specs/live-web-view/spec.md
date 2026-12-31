## MODIFIED Requirements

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
