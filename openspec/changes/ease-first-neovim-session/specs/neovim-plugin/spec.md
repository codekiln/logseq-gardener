## ADDED Requirements

### Requirement: A new page or journal opens with one empty bullet

Unless the option `editing` is `false`, a buffer of a Logseq graph's `pages/` folder whose file does not exist and whose buffer is empty SHALL be given one line, `-`, and no file written. `:Lsg journal` SHALL do the same for a journal of a day that has no file and for which the server wrote no template.

#### Scenario: Today's journal has no file

- **WHEN** the user presses `\jj` in a graph whose `logseq/config.edn` names no journal template and today's journal has no file
- **THEN** the buffer holds `-` and no file is on disk

#### Scenario: A link to a page with no file

- **WHEN** the user presses `gd` on `[[Weekend Plan]]` and the graph has no page of that name
- **THEN** the buffer at `pages/Weekend Plan.md` holds `-` and no file is on disk

#### Scenario: A journal template

- **WHEN** the graph's `logseq/config.edn` names a journal template and the user opens today's journal
- **THEN** the buffer holds the template's blocks and no extra `-`

#### Scenario: A file with text

- **WHEN** the user opens a page whose file holds text
- **THEN** the buffer holds that text unchanged

### Requirement: The first text typed on an empty bullet follows a space

Unless the option `editing` is `false`, the first character typed at the end of a line of a Logseq graph buffer that holds only an optional indent and `-` SHALL be inserted after one space.

#### Scenario: Start the first block

- **WHEN** the buffer holds `-` and the user presses `A` and types `Capture a thought`
- **THEN** the line is `- Capture a thought`

#### Scenario: A line with text

- **WHEN** the user presses `A` on the line `- Plan` and types the word `more` after a space
- **THEN** the line is `- Plan more`

### Requirement: Turn off blink.cmp's Snippets source in a Logseq graph buffer

`lazy.lua` SHALL hold an optional spec for `saghen/blink.cmp` whose Snippets source is disabled in a Markdown buffer of a Logseq graph, and stays on in a buffer of another type under the graph, unless the option `hide_snippets_source` is `false`. The server's own items, including its snippet-format items, SHALL stay.

#### Scenario: Type a word that fuzzy-matches a snippet

- **WHEN** blink.cmp is installed and the user types `- Capture a thought` in a Logseq page
- **THEN** the completion menu offers no item from the Snippets source
- **AND** Enter at the end of the line starts a new block

#### Scenario: A Markdown file outside a Logseq graph

- **WHEN** the user types in a Markdown file with no `logseq/config.edn` at or above it
- **THEN** the Snippets source is on as LazyVim sets it
