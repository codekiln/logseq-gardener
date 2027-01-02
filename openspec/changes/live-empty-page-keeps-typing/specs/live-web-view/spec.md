## MODIFIED Requirements

### Requirement: An empty page for a name no page has

When a journal key, a plugin's `host.openPage` or a plugin's `host.createPage` goes to a name that no file or name gives a page, the live view SHALL draw an empty page, as Logseq 0.10.15's page view adds the page to its database with no file and shows it with one empty block and the hint "Click here to edit..." ([page.cljs](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/page.cljs#L113-L148), [page.cljs](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/page.cljs#L405-L460)).

- The page SHALL show the title as given and one empty block with that hint. A journal title in the garden's format SHALL draw a journal page.
- The page SHALL be at the route publishing gives the title, so the page the file makes once saved takes the same address. The same name in another letter case SHALL go to the same page. When another page holds that route, no empty page SHALL be drawn.
- The page SHALL stay until a preparation gives its route or its file a page, as the save of its file does; a preparation for another file's save SHALL keep it. The same name in another letter case SHALL make its file the one that call opens.
- The page's file SHALL be the file a link to the name opens. While a Neovim buffer holds that file and the buffer is empty, the empty block SHALL be the buffer's first line: typing in it SHALL write the buffer, as typing in a block of any page does, and Logseq writes the page's file. While no buffer holds the file, the block SHALL take no edit.
- Once the buffer holds text, the page SHALL draw the text as `PreviewSite::render_unsaved_page` renders it, as Logseq shows a new page's blocks as soon as they are typed, and each block SHALL take edits as on any page. When that render answers that the page must be prepared again, such as for page properties, a link to the page itself or a query, the page SHALL keep its last drawing and say that the change shows after the save, with the reason, as a page with a file does.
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
- **THEN** the buffer holds `- ripe`, and the page shows the block `ripe` without the hint

#### Scenario: Typing on before the save

- **WHEN** the page `Quince` shows the block `ripe` from its unsaved buffer and the person changes the block to `ripe quince`
- **THEN** the edit lands in the buffer, and the page shows `ripe quince` before any file is written

#### Scenario: A change that needs the save

- **WHEN** the person types `alias:: Q` as the first block of the unsaved page `Quince`
- **THEN** the page keeps its last drawing and says the change shows after the save, because the page's properties change

#### Scenario: The saved file takes the address

- **WHEN** the person saves `pages/Quince.md` in Neovim
- **THEN** the browser shows the saved page `Quince` at the empty page's address

#### Scenario: Another letter case

- **WHEN** a plugin calls `host.openPage("quince")` after `host.openPage("Quince")` drew an empty page
- **THEN** the browser goes to the same page

#### Scenario: No buffer holds the file

- **WHEN** the browser shows the empty page `Quince` before Neovim holds `pages/Quince.md`
- **THEN** the empty block takes no edit, and no file is written
