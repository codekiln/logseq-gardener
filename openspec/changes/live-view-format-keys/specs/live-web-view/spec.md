## ADDED Requirements

### Requirement: Format text with Logseq's keys in the block editor

In the live view's block editor, where `Mod` is Command on macOS and Control elsewhere, `Mod+B`, `Mod+I`, `Mod+Shift+H` and `Mod+Shift+S` SHALL format text as Logseq 0.10.15's `format-text!` does ([`config.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/modules/shortcut/config.cljs#L220-L231), [`editor.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/editor.cljs#L106-L163)), with the Markdown markers `**`, `*`, `==` and `~~`:

- The selection SHALL first lose the whitespace at its ends, and a selection of only whitespace SHALL count as no selection.
- When the marker sits just before and just after the selection, the key SHALL remove both markers and select the same text.
- Otherwise, with text selected, the key SHALL wrap it in the marker and put the caret after the text, before the closing marker.
- With no selection, the key SHALL write the marker twice and put the caret between the two.

`Mod+L` SHALL write a Markdown link as Logseq 0.10.15's `html-link-format!` does ([`config.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/modules/shortcut/config.cljs#L340-L341), [`editor.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/editor.cljs#L170-L196)): `[]()` with the caret in the brackets when nothing is selected; `[](link)` with the caret in the brackets when the selection is a URL, a page reference or a block reference; and `[text]()` with the caret in the parentheses for other selected text.

The keys SHALL change only the editor's text, which reaches Neovim when the person leaves the block, and SHALL keep the browser's own action for the key from running. Other modifiers, such as `Alt`, leave the key to the browser. The keys change text within one block and decide no page `lsg` knows, so the page cases of Logseq parity don't apply.

#### Scenario: Bold a selection

- **WHEN** the editor holds `make this bold`, the person selects `this` and presses `Mod+B`
- **THEN** the editor holds `make **this** bold` with the caret after `this`, and the Neovim buffer is unchanged until the person leaves the block

#### Scenario: Each marker

- **WHEN** the person selects a word and presses `Mod+I`, `Mod+Shift+H` or `Mod+Shift+S`
- **THEN** the word is wrapped in `*`, `==` or `~~`

#### Scenario: Spaces stay outside the markers

- **WHEN** the editor holds `a word here` and the person selects `word ` with its trailing space and presses `Mod+B`
- **THEN** the editor holds `a **word** here`

#### Scenario: A second press removes the markers

- **WHEN** the editor holds `make **this** bold`, the person selects `this` and presses `Mod+B`
- **THEN** the editor holds `make this bold` with `this` selected

#### Scenario: Empty markers around the caret

- **WHEN** the person presses `Mod+B` with no selection
- **THEN** the editor writes `****` with the caret between the two pairs, and a second `Mod+B` removes them

#### Scenario: Link selected text

- **WHEN** the person selects `docs` and presses `Mod+L`
- **THEN** the editor holds `[docs]()` with the caret inside the parentheses

#### Scenario: Link a selected URL

- **WHEN** the person selects `https://logseq.com` and presses `Mod+L`
- **THEN** the editor holds `[](https://logseq.com)` with the caret inside the brackets

#### Scenario: Two page references are a label

- **WHEN** the person selects `[[a]] and [[b]]` and presses `Mod+L`
- **THEN** the editor holds `[[[a]] and [[b]]]()` with the caret inside the parentheses

#### Scenario: Empty link

- **WHEN** the person presses `Mod+L` with no selection
- **THEN** the editor writes `[]()` with the caret inside the brackets

#### Scenario: The text reaches Neovim on leaving

- **WHEN** the person bolds a word and presses `Escape`
- **THEN** the Neovim buffer holds the bolded word, unsaved
