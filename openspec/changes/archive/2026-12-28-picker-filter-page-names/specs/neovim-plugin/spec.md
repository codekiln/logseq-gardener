## MODIFIED Requirements

### Requirement: Show page names in pickers and the quickfix list

When `picker_names` is on, its default, each row of a snacks.nvim picker whose file is a page or journal of a garden that a running `logseq_gardener` client serves SHALL show the page's title from `lsg.pageTitles` in place of the file's path, and keep the icon, line, column and text that snacks.nvim draws around it. A title wider than the row's room SHALL lose namespace parts from the front, shown as `…/`, and keep the page's own name whole. The preview of such a row SHALL be titled with the file's path relative to the working folder. Every other row SHALL look as snacks.nvim and the user's config make it.

The text that snacks.nvim matches what the user types against SHALL hold the title of such a row after the text the source gave the item, so typing the title the row shows, or part of it, keeps the row, and typing the file's path keeps it as before. With `picker_names` off, or for a row that shows a path, the matched text SHALL be the source's own.

When the user's config leaves `'quickfixtextfunc'` empty, the plugin SHALL set it, so each quickfix or location list entry in such a garden shows `title|line col N| text`, and every other entry keeps Neovim's own format.

`require("lsg").setup({ picker_names = false })`, and the `Snacks.toggle` with id `lsg_picker_names` on `<leader>uR` in a garden buffer, SHALL turn the names off, and the rows show paths. Without snacks.nvim, `<leader>uR` SHALL flip the setting and say so.

The title is the one Logseq 0.10.15 shows for the page in its Linked References ([`reference.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/reference.cljs#L190-L245)). The row shows the title, so the title is what a reader types: a row matches by the title it shows, and in another letter case as snacks.nvim's smart case decides. For the page cases of `.claude/rules/logseq-parity.md`: a page with a file shows its title; an alias, a page that only links, tags or property values name, and a namespace parent with no file have no file, so no row points to them; a journal with a file shows its title in the graph's format, and one without a file has no row; a page written in another letter case shows its file's title; a page with `public:: false` is still a page in the app and shows its title; a file in a folder that `:hidden` in `logseq/config.edn` names is no page in Logseq, so its row keeps its path; the pages Logseq creates in every graph and for property keys have no file unless the graph writes one.

#### Scenario: References list pages by name

- **WHEN** LazyVim opens `pages/Recipes.md` of the fixture garden, with `pages/lemon-notes.md` titled `Fruit/Citrus/Lemon/Notes on Lemons and Limes From the Market` linking `[[Fruit/Apple]]`, and the user presses `gr` on `[[Fruit/Apple]]`
- **THEN** the rows start with `Recipes:`, `Fruit:`, `Jan 2nd, 2026:` and `Fruit/Citrus/Lemon/Notes on Lemons and Limes From the Market:`, and no row shows `.md`

#### Scenario: A narrow row keeps the page's own name

- **WHEN** the row for `pages/lemon-notes.md` has less room than its title
- **THEN** it starts with `…/Notes on Lemons and Limes From the Market`

#### Scenario: The preview shows the path

- **WHEN** the first row is selected
- **THEN** the preview's title is the row's file path, such as `journals/2026_01_02.md`

#### Scenario: Type a title that differs from the file name

- **WHEN** `gr` on `[[Fruit/Apple]]` lists `pages/lemon-notes.md`, titled `Fruit/Citrus/Lemon/Notes on Lemons and Limes From the Market`, and the user types `'Fruit/Citrus`
- **THEN** that row is the only one left

#### Scenario: Type a journal's title

- **WHEN** the same picker lists `journals/2026_01_02.md` and the user types `'Jan 2nd`
- **THEN** the journal's row, `Jan 2nd, 2026`, is the only one left

#### Scenario: Type the path

- **WHEN** the user types `'lemon-notes`
- **THEN** the row for `pages/lemon-notes.md` is the only one left

#### Scenario: A file outside the garden keeps its path

- **WHEN** a picker lists a Markdown file in the folder above the garden
- **THEN** its row shows the file's path

#### Scenario: The quickfix list shows page names

- **WHEN** the quickfix list holds an entry at line 1, column 3 of `pages/Fruit___Apple.md`, one at line 4 of `journals/2026_01_02.md` and one in a file outside the garden
- **THEN** the quickfix window shows `Fruit/Apple|1 col 3| An apple`, `Jan 2nd, 2026|4| TODO buy more` and the third entry's path

#### Scenario: With the names off, a title matches no row

- **WHEN** the user turns the names off with `<leader>uR`, presses `gr` on `[[Fruit/Apple]]` and types `'Jan 2nd`
- **THEN** no row is left

#### Scenario: Turn the names off

- **WHEN** the user presses `<leader>uR` in a garden buffer and then `gr`
- **THEN** the rows show file paths, and a second `<leader>uR` shows names again
