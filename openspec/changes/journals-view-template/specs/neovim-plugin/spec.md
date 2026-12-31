## MODIFIED Requirements

### Requirement: Edit journals in the Journals view

The Journals view that `<localleader>ja` and `:Lsg journals` open SHALL be a buffer the person edits, as Logseq 0.10.15 edits each journal's blocks in its Journals view ([`journal.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/journal.cljs#L26-L93)). Each journal's lines, between its `# ` title and its linked references, SHALL be that journal's text. `:w` SHALL save each journal whose lines changed to the journal's file, through the file's buffer, and SHALL create the file of a journal that had none. A journal whose lines did not change SHALL keep its file untouched, and a journal with no file whose only line is still `-` SHALL get no file. When `lsg lsp` sends a `template` for today's journal, the view SHALL show the template's text as today's lines in place of `-`, as Logseq 0.10.15's Journals view shows today's journal with the default journal template ([`create-today-journal!`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/page.cljs#L823-L850)), and `:w` SHALL save today's journal with those lines and any edits to them, even when they did not change. When the person deletes every line of the template from a journal with no file, `:w` SHALL write no file.

The titles, the linked references and the empty lines between journals SHALL stay as the view drew them. When an edit changed one of them, `:w` SHALL write no file and SHALL name the first changed line. When a journal's file or open buffer changed after the view drew it, `:w` SHALL write no file and SHALL name the journal. After a save, the view SHALL draw again from the files. While the view holds changes that are not saved, coming back to it SHALL keep them, and more journals SHALL load only after a save.

`lsg lsp` SHALL attach to the view, so completion, `K`, `gd` and `gr` work in it as in a page, and the view's text SHALL add no page, link or reference to the graph. `<CR>` SHALL open the journal or the referencing page at the line under the cursor. The view SHALL leave `gd` to LazyVim, so `gd` follows the link under the cursor.

This requirement keeps the journals the view shows, which the existing journal requirements decide, so the page cases of the Logseq parity rule do not apply.

#### Scenario: Write a block under today's journal

- **WHEN** the person adds a line under today's title in the view and runs `:w`
- **THEN** today's journal file holds the new line, the other journals' files are unchanged, and the view is no longer modified

#### Scenario: A journal with no file gets one

- **WHEN** the view shows a journal with no file as `-`, and the person types `- Met Ana` in its place and runs `:w`
- **THEN** the journal's file is created in the journals folder with `- Met Ana`

#### Scenario: An edit to a linked reference is refused

- **WHEN** the person changes a line under `## 1 Linked Reference` and runs `:w`
- **THEN** no file is written, the message names that line, and the view stays modified

#### Scenario: A journal changed elsewhere is refused

- **WHEN** the person edits a journal in the view, then changes the same journal in its own buffer, comes back and runs `:w` in the view
- **THEN** no file is written and the message names the journal

#### Scenario: Completion in the view

- **WHEN** the person types `[[` in a journal's lines in the view
- **THEN** `lsg lsp` offers page names, and no page of the graph gains a reference from the view's text

#### Scenario: Follow a link in the view

- **WHEN** the person presses `K` and then `gd` on `[[Fruit/Pear]]` in a journal's lines in the view
- **THEN** `K` shows the page's hover, as in a page, and `gd` opens `pages/Fruit___Pear.md`, and `<CR>` on the same line still opens the journal at that line

#### Scenario: Today's journal shows its template

- **GIVEN** `logseq/config.edn` sets `:default-templates {:journals "Daily"}`, the `Daily` template writes `- Notes`, and today's journal has no file
- **WHEN** `\ja` opens the Journals view and the person runs `:w` without an edit
- **THEN** the view shows `- Notes` under today's title, and today's journal file is created holding `- Notes`

#### Scenario: Edit today's template before saving

- **GIVEN** the view shows today's template `- Notes`
- **WHEN** the person adds `  - Met Ana` under it and runs `:w`
- **THEN** today's journal file holds `- Notes` and `  - Met Ana`
