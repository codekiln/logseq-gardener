## MODIFIED Requirements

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

### Requirement: Wait for a save when the garden must be prepared again

When `render_text` answers `PrepareAgain` for a change, the browser SHALL keep the last page it drew from the buffer for as long as the change waits, and SHALL show a notice that names the reason and says the change shows after the page is saved. After a file of the garden changes on disk, the view SHALL prepare the garden again, render each page that a browser shows from the text of the latest change any editor made to it, send each browser its page and remove the notice when the render succeeds. A browser SHALL never be offered a reload because the garden was prepared again.

#### Scenario: A link to a new page

- **WHEN** the person types `[[Plum]]` and no page is named `Plum`
- **THEN** the browser keeps the previous page and shows a notice that the change shows after a save

#### Scenario: The save shows the change

- **WHEN** the person then saves the page
- **THEN** the browser shows the block with the link to `Plum` and the notice goes away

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
