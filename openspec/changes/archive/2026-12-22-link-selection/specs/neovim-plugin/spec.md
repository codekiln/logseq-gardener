## ADDED Requirements

### Requirement: Turn a selection into a Markdown link

In a buffer the `logseq_gardener` client is attached to, the plugin SHALL set the `link_selection` key, `<localleader>l` in visual mode by default, with the which-key description `Link the selection`. The key SHALL run `:Lsg link` on the selection. `:Lsg link` with a range SHALL act on the last visual selection, and SHALL write the link in one change:

- a selection that is a URL with a scheme and `://`, a `[[page]]` reference or a `((block))` reference becomes `[](selection)`, and the cursor goes between the brackets;
- any other selection becomes `[selection]()`, and the cursor goes between the parentheses.

`:Lsg link` with no range SHALL write `[]()` after the cursor's position, as Insert mode would at the cursor, and put the cursor between the brackets. In each case Neovim SHALL then be in Insert mode. A selection over more than one line, a linewise selection and a block selection SHALL change nothing and say to select text on one line.

Logseq 0.10.15 does the same with `mod+l` ([config.cljs](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/modules/shortcut/config.cljs#L340-L341), [editor.cljs](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/editor.cljs#L170-L192), [config.cljs](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/config.cljs#L253-L303)). Insert mode is the LazyVim form of Logseq's editing cursor. The link is plain text and decides no page that lsg knows, offers, shows or publishes, so the page cases of the Logseq parity rule do not apply.

#### Scenario: Selected text becomes the label

- **WHEN** a line reads `- Read the guide today`, the person selects `the guide` with `v` and presses `\l`, then types `https://example.com`
- **THEN** the line reads `- Read [the guide](https://example.com) today`

#### Scenario: A selected URL becomes the target

- **WHEN** a line reads `- See https://example.com/a?b=1 now`, the person selects the URL and presses `\l`, then types `Example`
- **THEN** the line reads `- See [Example](https://example.com/a?b=1) now`

#### Scenario: A selected page reference becomes the target

- **WHEN** the person selects `[[Fruit/Apple]]` and presses `\l`
- **THEN** the selection reads `[]([[Fruit/Apple]])`, and Neovim is in Insert mode between the brackets

#### Scenario: No selection

- **WHEN** the cursor is on the `x` of `- x` and the person runs `:Lsg link`
- **THEN** the line reads `- x[]()`, and Neovim is in Insert mode between the brackets

#### Scenario: One undo

- **WHEN** the person turns `the guide` into a link, presses `Esc` and then `u`
- **THEN** the line reads `- Read the guide today`

#### Scenario: A selection over two lines

- **WHEN** the person selects from one line into the next and presses `\l`
- **THEN** the buffer is unchanged, Neovim stays in Normal mode, and Neovim says to select text on one line
