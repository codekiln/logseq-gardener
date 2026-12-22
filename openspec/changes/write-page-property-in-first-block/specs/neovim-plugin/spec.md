## ADDED Requirements

### Requirement: A property typed on a page's first block becomes a page property

Unless the option `editing` is `false`, when a line of a Logseq graph buffer that has only blank lines above it reads `- `, then a key with no space or colon, then `:: `, the plugin SHALL delete the line's `- `, as soon as the person types the space after `::` or, when the keys came from a macro or `.`, when Insert mode ends. Logseq 0.10.15 writes a page's first block without its dash when the block's first line holds `:: `, and reads the lines before the first `-` as the page's properties ([`file/core.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/modules/file/core.cljs#L34-L46)). `u` SHALL undo the whole insert, the dash included.

#### Scenario: Tag a page above its first block

- **WHEN** the buffer holds `- Ada wrote the first program.` and the user presses `gg`, `O`, types `tags:: [[Person]]` and presses `Esc`
- **THEN** the buffer holds `tags:: [[Person]]` and then `- Ada wrote the first program.`

#### Scenario: A property typed on a new page's empty bullet

- **WHEN** the buffer holds `-` and the user presses `A`, types `alias:: Countess` and presses `Esc`
- **THEN** the buffer holds `alias:: Countess`

#### Scenario: A block that is not the page's first

- **WHEN** the buffer holds `- Ada` and `- Babbage` and the user presses `G`, `O` and types `type:: person`
- **THEN** the new line reads `- type:: person`

#### Scenario: `::` later in a block's text

- **WHEN** the buffer holds `- Ada` and the user presses `gg`, `O` and types `write tags:: here`
- **THEN** the new line reads `- write tags:: here`
