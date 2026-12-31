## ADDED Requirements

### Requirement: Move Neovim's cursor to the clicked block

When the person clicks a block's text in the live view, away from its links and controls, the browser SHALL post a visit to `/_lsg/live/visit` with the view's token, the page's route, the block's `data-lsg-line` as `line`, and the page version the browser shows as `version`, and SHALL still open the block's editor as before. A block without `data-lsg-line`, such as a block of an embed, and a page no editor has open, which carries no block lines, SHALL send no visit.

On a visit with a `line`, to a page that has a file, while following is on for the editor that last sent `lsg.liveView`, `lsg lsp` SHALL send that editor `window/showDocument` for the page's file with `takeFocus` true and an empty `selection` at the start of the block's text on that line: after the `- ` marker, or on the `-` of a line that holds only `-`, counted in the editor's position encoding. `lsg lsp` SHALL read the line from the text the visit's version was drawn from. When the page has a newer version than the one the visit names, when the leading editor's buffer of the page doesn't hold that text, or when the line is past the end of that text, `lsg lsp` SHALL send `window/showDocument` without a `selection`. Each case where a visit asks nothing, as the requirement `Open the clicked page in Neovim` lists them, SHALL also ask nothing here.

Before the browser posts the visit, it SHALL take the clicked block as the block it last scrolled to, so a `cursor` update for that block's line, which Neovim sends once its cursor moves there, marks the block without scrolling the page. When no such update arrives soon after the click, the browser SHALL forget the note. When the browser's editor closes, the browser SHALL mark the block under Neovim's cursor again.

This decides no page that `lsg` knows: the visit opens a page the view already serves, at the file the visit already picks. Logseq 0.10.15 has no editor outside its own window; a click on a block there puts the cursor in that block.

#### Scenario: A click on a block moves Neovim's cursor

- **WHEN** the editor that opened the view has following on and has `pages/Fruit.md` open at the version the browser shows, and the browser posts a visit to the page's route with `line` 3, whose text is `  - pear`
- **THEN** `lsg lsp` sends that editor `window/showDocument` for `pages/Fruit.md` with `takeFocus` true and a selection that starts and ends at line 2, character 4, counted from 0

#### Scenario: Another Neovim drew the page

- **WHEN** two Neovims have `pages/Fruit.md` open, the first opened the view, the second added the unsaved block `    - new` as line 2, and the browser posts a visit with `line` 2 and the version that change made
- **THEN** the first Neovim receives `window/showDocument` for the page with no selection
- **AND** once the first Neovim's buffer holds the same text, a visit with `line` 2 and the newest version selects line 1, character 6

#### Scenario: A click on a page that changed since it was drawn

- **WHEN** the browser posts a visit with a `version` older than the page's latest version
- **THEN** `lsg lsp` sends `window/showDocument` for the page with no selection

#### Scenario: Following is off

- **WHEN** the editor turned following off and the browser posts a visit with a `line`
- **THEN** `lsg lsp` sends no `window/showDocument`

#### Scenario: The browser posts the clicked block's line

- **WHEN** the person clicks the text of the block with `data-lsg-line` 5
- **THEN** the browser posts a visit with the page's route, `line` 5 and the version it shows, and opens the block's editor

#### Scenario: Neovim's answer doesn't scroll the page

- **WHEN** the person clicks the block with `data-lsg-line` 40, off the middle of the window, and the browser then receives `cursor` 40
- **THEN** the block carries `block-highlight` and the browser does not scroll
