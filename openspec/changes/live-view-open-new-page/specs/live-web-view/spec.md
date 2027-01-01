## ADDED Requirements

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
