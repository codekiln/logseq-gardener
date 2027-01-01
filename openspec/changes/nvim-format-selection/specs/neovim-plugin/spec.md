## ADDED Requirements

### Requirement: Bold, italicize, highlight and strike a selection

In a buffer the `logseq_gardener` client is attached to, the plugin SHALL set these keys in visual mode by default, under a which-key group named `format` at `<localleader>f`:

| Key name | Default key | Description | Runs | Marker |
|---|---|---|---|---|
| `bold` | `<localleader>fb` | `Bold the selection` | `:Lsg bold` | `**` |
| `italic` | `<localleader>fi` | `Italicize the selection` | `:Lsg italic` | `*` |
| `highlight` | `<localleader>fh` | `Highlight the selection` | `:Lsg highlight` | `==` |
| `strike` | `<localleader>fs` | `Strike through the selection` | `:Lsg strike` | `~~` |

Each subcommand with a range SHALL act on the last visual selection and change the line in one change that `u` undoes:

- the selection SHALL first lose the whitespace at its ends, the characters JavaScript's `trim` removes, as the live view does;
- when the marker sits just before and just after what remains, the subcommand SHALL remove both markers;
- otherwise the subcommand SHALL write the marker before and after it.

Afterwards Neovim SHALL be in Normal mode with the cursor on the last character of the text, and the `'<` and `'>` marks SHALL be on the text, so `gv` selects it again. When no text remains after the whitespace comes off, and when the subcommand has no range, it SHALL write the marker twice, where the selection ended or after the cursor's position, and start Insert mode between the two. A selection over more than one line, a linewise selection and a block selection SHALL change nothing and say to select text on one line.

Logseq 0.10.15 does the same with `mod+b`, `mod+i`, `mod+shift+h` and `mod+shift+s` ([config.cljs](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/modules/shortcut/config.cljs#L220-L231), [editor.cljs](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/editor.cljs#L131-L163), [config.cljs](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/config.cljs#L196-L241)), and the live view's block editor writes the same text. The markers are plain text and decide no page that lsg knows, offers, shows or publishes, so the page cases of the Logseq parity rule do not apply.

#### Scenario: Bold a word

- **WHEN** a line reads `- Read the guide today`, and the person selects `guide` with `v` and presses `\fb`
- **THEN** the line reads `- Read the **guide** today`, Neovim is in Normal mode on the `e` of `guide`, and `gv` selects `guide`

#### Scenario: The same key takes the markers off

- **WHEN** a line reads `- Read the **guide** today`, and the person selects `guide` and presses `\fb`
- **THEN** the line reads `- Read the guide today`

#### Scenario: Each key writes its marker

- **WHEN** the person selects `guide` in `- Read the guide today` and presses `\fi`, `\fh` or `\fs`
- **THEN** the line reads `- Read the *guide* today`, `- Read the ==guide== today` or `- Read the ~~guide~~ today`

#### Scenario: Spaces at the ends stay outside

- **WHEN** the person selects `guide ` with its trailing space and presses `\fb`
- **THEN** the line reads `- Read the **guide** today`

#### Scenario: Bold and italic

- **WHEN** the person selects `guide`, presses `\fi`, then `gv` and `\fb`
- **THEN** the line reads `- Read the ***guide*** today`

#### Scenario: Italics inside bold take a marker off

- **WHEN** the line reads `- Read the **guide** today`, and the person selects `guide` and presses `\fi`
- **THEN** the line reads `- Read the *guide* today`, because the `*` on each side reads as the italics marker, as it does in Logseq

#### Scenario: A selection of only spaces

- **WHEN** a line reads `- a  b`, and the person selects the two spaces, presses `\fb` and types `z`
- **THEN** the line reads `- a  **z**b`, and Neovim is in Insert mode

#### Scenario: No selection

- **WHEN** the cursor is on the `x` of `- x` and the person runs `:Lsg bold`, then types `y`
- **THEN** the line reads `- x**y**`, and Neovim is in Insert mode

#### Scenario: One undo

- **WHEN** the person bolds `guide` and presses `u`
- **THEN** the line reads `- Read the guide today`

#### Scenario: A selection over two lines

- **WHEN** the person selects from one line into the next and presses `\fb`
- **THEN** the buffer is unchanged, Neovim is in Normal mode, and a message says to select text on one line
