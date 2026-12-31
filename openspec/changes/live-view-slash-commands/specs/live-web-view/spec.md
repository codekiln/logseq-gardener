## MODIFIED Requirements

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

## ADDED Requirements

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
