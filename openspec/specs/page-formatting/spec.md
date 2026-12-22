# page-formatting Specification

## Purpose

`lsg fmt` and the language server use one formatter to line up the columns of each Markdown table in a Logseq page, so a table typed with ragged columns reads as a grid in Neovim or any plain-text editor. The formatter leaves a table as written when lining it up would change its text, such as a table with a `|` inside a page link.

## Requirements

### Requirement: Align the tables of a Logseq page

The SDK's `format` module SHALL return the edits that align each table of a page's text, where a table is what lsdoc, the parser `lsg` reads pages with, reads as a table. Each edit SHALL replace whole lines of one table. On each line of a table it rewrites, the formatter SHALL keep the text before the line's first `|` unchanged, and SHALL write each cell as its text trimmed of spaces, padded on the right with spaces to the column's width, with `| ` before the first cell, ` | ` between cells and ` |` after the last. A column's width SHALL be the display width of its widest cell, and at least 3, where a wide East Asian character or an emoji counts as 2 and a combining mark as 0. A row with fewer cells than the table's widest row SHALL get empty cells. A separator row SHALL be rewritten as dashes to each column's width, keeping a `:` at the start or the end of a cell that had one. A `#+TBLFM:` line SHALL stay as written. Every line outside the rewritten tables SHALL stay as written, and formatting the result again SHALL return no edit.

Logseq 0.10.15 saves a table as typed and has no command that aligns its columns, so this is a LazyVim addition.

#### Scenario: A ragged table inside a nested bullet

- **WHEN** the formatter reads `- Fruit\n\t- | Name | Colour |\n\t  |---|:-:|\n\t  | Apple | red |\n` 
- **THEN** the text becomes `- Fruit\n\t- | Name  | Colour |\n\t  | ----- | :----: |\n\t  | Apple | red    |\n`, and formatting it again returns no edit

#### Scenario: A table inside a code fence

- **WHEN** a page holds `- ~~~\n  | a | b |\n  |--|--|\n  ~~~\n` and `- ```\n  |x|y|\n  ```\n`
- **THEN** the formatter returns no edit

#### Scenario: Wide characters and a missing cell

- **WHEN** the formatter reads `| 名前 | x |\n| 🍎 |\n`
- **THEN** the text becomes `| 名前 | x   |\n| 🍎   |     |\n`

#### Scenario: The lines around a table stay as written

- **WHEN** a page holds a property line `tags:: fruit`, a tab-indented block with trailing spaces, and a ragged table
- **THEN** only the table's lines change

### Requirement: Leave a table as written where aligning would change its text

Logseq 0.10.15 splits a table row on every `|`. The formatter SHALL return no edit for a table in which a row holds a `|` inside `[[...]]`, inside inline code or after a backslash, because padding the split cells would change the text inside the link or the code. It SHALL also return no edit for a table with a row that doesn't end with `|` or a separator row that holds `+`, and for a table of one row, such as a row written as a bullet of its own, which has nothing to line up with.

#### Scenario: A pipe inside a page link

- **WHEN** a ragged table holds the cell `[[Fruit|Apple]]`
- **THEN** the formatter returns no edit for that table, and aligns another ragged table on the same page

#### Scenario: Each row in a bullet of its own

- **WHEN** a page holds `- | a | b |\n- | ---- | ---- | ---- |\n`
- **THEN** the formatter returns no edit

#### Scenario: A pipe in inline code and an escaped pipe

- **WHEN** one ragged table holds `` `a|b` `` in a cell and another holds `a\|b`
- **THEN** the formatter returns no edit for either table

### Requirement: Align the tables of files from the command line

`lsg fmt` SHALL align the tables of each Markdown file it is given, or, given none, of every page and journal of the garden at or above the current folder that `lsg lsp` would read. It SHALL write only the files whose text changes and print each one's path. `lsg fmt --check` SHALL write nothing, print `<path>:<line>: table not aligned` for each table the formatter would change, and exit with status 1 when it finds one and 0 otherwise. With `--format json`, both SHALL print one JSON document that lists the files and, for `--check`, the tables. `lsg fmt help` SHALL document the command.

#### Scenario: Check a garden with an unaligned table

- **WHEN** a garden's `pages/Fruit.md` holds a ragged table on line 3 and `lsg fmt --check` runs in the garden
- **THEN** it prints `pages/Fruit.md:3: table not aligned`, exits with status 1 and leaves the file unchanged

#### Scenario: Align, then check again

- **WHEN** `lsg fmt` runs in that garden and then `lsg fmt --check` runs
- **THEN** the first prints `pages/Fruit.md` and aligns the table, and the second prints nothing and exits with status 0
