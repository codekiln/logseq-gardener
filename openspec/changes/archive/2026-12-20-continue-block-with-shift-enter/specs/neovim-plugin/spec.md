## ADDED Requirements

### Requirement: Continue a block on a new line with Shift+Enter

Unless the option `editing` is `false`, `<S-CR>` and `<M-CR>` in insert mode in a Logseq graph buffer SHALL write a new line that continues the block under the cursor, indented two spaces further than the line that holds the block's bullet, with no bullet. With the completion menu open, in a code fence, or above the first block, the keys SHALL keep their own meaning.

#### Scenario: A block at the top level

- **WHEN** the buffer holds `- Apple`, the cursor is at the end of the line, and the user presses `<S-CR>` and types `more`
- **THEN** the buffer holds `- Apple` and `  more`

#### Scenario: A nested block

- **WHEN** the cursor is at the end of `\t- Pear` and the user presses `<M-CR>` and types `more`
- **THEN** the buffer holds `\t- Pear` and `\t  more`

#### Scenario: A line that already continues a block

- **WHEN** the cursor is at the end of `  more` under `- Apple` and the user presses `<S-CR>` and types `again`
- **THEN** the new line is `  again`

#### Scenario: Enter still starts a block

- **WHEN** the cursor is at the end of `- Apple` and the user presses Enter and types `Pear`
- **THEN** the buffer holds `- Apple` and `- Pear`
