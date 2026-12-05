## ADDED Requirements

### Requirement: Answer completion of the slash commands that write a code block

After a `/`, the server SHALL offer `Calculator` after `Query function` and `Code block` after `Embed Twitter tweet`, in Logseq 0.10.15's order, when it has the buffer's text. A chosen command SHALL replace the typed command with the block's lines: `Code block` an opening and a closing fence, with the cursor after the opening backticks, and `Calculator` a `` ```calc `` fence, an empty line and a closing fence, with the cursor on the empty line. Each later line SHALL start at the block's indent. When text comes before the `/` on its line, the block SHALL start on the next line. Text after the typed command SHALL follow on the line after the block, at the block's indent.

#### Scenario: A code block in an empty block

- **WHEN** a client applies the item `Code block` in `- /code`
- **THEN** the buffer reads `` - ``` `` and then `` ``` `` two spaces past the bullet, with the cursor after the first backticks

#### Scenario: A calculator after text

- **WHEN** a client applies the item `Calculator` in `\t- sum /calc`
- **THEN** the buffer reads `\t- sum `, then `` \t  ```calc ``, an empty line at the block's indent with the cursor, and `` \t  ``` ``

#### Scenario: Text after the command

- **WHEN** a client applies the item `Code block` in `- /code tail`
- **THEN** the line after the closing fence reads `  tail`
