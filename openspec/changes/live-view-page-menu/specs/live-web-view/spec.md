## ADDED Requirements

### Requirement: Show Logseq's page items in More

In the live view, More on a page that a Neovim buffer holds SHALL show Logseq 0.10.15's page items that the view supports, with Logseq's labels and in the order of Logseq's `page-menu` ([page_menu.cljs](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/page_menu.cljs#L60-L175)): Add to favorites or Unfavorite, Copy page URL, then after the site's View as slides, Open in directory, Open with default app, and Make public or Make private. The site's own items SHALL stay.

- Each time More opens, the browser SHALL ask `lsg lsp` for the page's title, whether `:favorites` in `logseq/config.edn` holds the page without regard to letter case, whether the page's leading properties set `public:: true`, and the name of the garden's folder, and SHALL label the items from the answer.
- The page items SHALL be absent while the view is zoomed into a block, as Logseq shows no page menu for a block's page, and on a page the view shows with no file.
- Make public and Make private SHALL be absent while the view shows the page's file instead of its buffer, such as a page that waits for a save because another page embeds its blocks, since the view edits only what it draws from the buffer.
- The published site's More SHALL stay as it is.

This decides no page `lsg` knows, so the page cases of Logseq parity don't apply: the items act on the page the view already shows.

#### Scenario: More on a page that is not a favorite

- **WHEN** the live view shows `Pear`, `:favorites` holds no `pear`, and the person opens More
- **THEN** More shows Add to favorites, Copy page URL, View as slides, Open in directory, Open with default app and Make public, then the site's theme items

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
