## ADDED Requirements

### Requirement: Filter picker rows by page name

When a snacks.nvim picker row shows a page's title, as *Show page names in pickers and the quickfix list* says, the text that snacks.nvim matches what the user types against SHALL hold that title after the text the source gave the item, so typing the title the row shows, or part of it, keeps the row, and typing the file's path keeps it as before. With `picker_names` off, or for a row that shows a path, the matched text SHALL be the source's own. No setting SHALL be needed.

Logseq 0.10.15 filters its Linked References by page name, the name it shows for each group ([`reference.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/reference.cljs#L190-L245)). For the page cases of `.claude/rules/logseq-parity.md`: a page with a file matches by its title, including a `title::` that differs from the file name; a journal with a file matches by its title in the graph's format; a page written in another letter case matches as snacks.nvim's smart case decides, since the row shows the file's title; an alias, a page that only links, tags or property values name, a namespace parent with no file, a journal with no file, and the pages Logseq creates in every graph and for property keys have no row of their own, so there is no row to match; a page with `public:: false` matches by its title as any page does; a file in a folder that `:hidden` names shows its path and matches by it.

#### Scenario: Type a title that differs from the file name

- **WHEN** `gr` on `[[Fruit/Apple]]` lists `pages/lemon-notes.md`, titled `Fruit/Citrus/Lemon/Notes on Lemons and Limes From the Market`, and the user types `'Fruit/Citrus`
- **THEN** that row is the only one left

#### Scenario: Type a journal's title

- **WHEN** the same picker lists `journals/2026_01_02.md` and the user types `'Jan 2nd`
- **THEN** the journal's row, `Jan 2nd, 2026`, is the only one left

#### Scenario: Type the path

- **WHEN** the user types `'lemon-notes`
- **THEN** the row for `pages/lemon-notes.md` is the only one left
