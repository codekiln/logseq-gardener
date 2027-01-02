## ADDED Requirements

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
