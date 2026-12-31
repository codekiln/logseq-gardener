## ADDED Requirements

### Requirement: Complete page names, tags and properties in the block editor

The live view's block editor SHALL offer completion after `[[`, after `#` and in a property line, as Logseq 0.10.15 starts the page search on `[[`, the tag search on `#` ([`commands.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/commands.cljs#L651-L655)) and the property search on `::`, and shows the matches in a menu under the caret ([`editor.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/editor.cljs#L105-L176)).

After each change to the editor's text, when the text before the caret on its line holds `[[`, `#` or `::`, the browser SHALL post to `/_lsg/live/complete` with the view's token a body holding `source`, `line`, `version`, the editor's text as `content` and the caret as `caret`, counted in UTF-16 code units. `lsg lsp` SHALL put `content` in place of the block's own lines in the text of that version, written with the block's indent and bullet, and SHALL answer with the items `textDocument/completion` gives at the caret in that text, in the same order. Each item SHALL carry its `label`, its `detail` when it has one, and `from`, `to` and `text`: the part of the editor's text the item replaces, in UTF-16 code units, and the text that replaces it. `lsg lsp` SHALL answer with no items for a completion context other than a page link, a tag, a property key or a property value, and SHALL answer as `/_lsg/live/block` does for a page version that is not the latest or a page no editor has open.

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

#### Scenario: A slash command opens no menu

- **WHEN** the browser posts `content` `/TOD` for a block
- **THEN** `lsg lsp` answers with no items

#### Scenario: A stale version

- **WHEN** the browser posts a `version` older than the page's latest version
- **THEN** `lsg lsp` answers `409` with `result` `stale`
