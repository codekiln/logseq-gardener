## MODIFIED Requirements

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

## ADDED Requirements

### Requirement: Delete a page from More

Delete page, in More or in the title's menu, SHALL first ask in the browser with Logseq's dialog: the question `Are you sure you want to delete this page and its file?` and the buttons Cancel and Yes, with the focus on Yes ([page_menu.cljs](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/page_menu.cljs#L31-L53)). Cancel, `Escape` or a click outside the dialog SHALL close it and change nothing. Yes SHALL ask the editor session that holds the page's buffer, with the request `lsg/deletePage` and the page's document, to delete the page. lsg's Neovim plugin SHALL answer by deleting the page as `:Lsg delete` does after its question, without asking again. When the page's buffer or `logseq/config.edn` has unsaved changes, Neovim SHALL refuse and say so there, as `:Lsg delete` does.

#### Scenario: Delete a page

- **WHEN** the person chooses Delete page on `Pear` and then Yes
- **THEN** the editor gets `lsg/deletePage` with the URI of `Pear`'s file, and once lsg's plugin has run `lsg.deletePage`, the file is in `logseq/.recycle/`

#### Scenario: Cancel

- **WHEN** the person chooses Delete page on `Pear` and then Cancel
- **THEN** no request goes to the editor and the file stays
