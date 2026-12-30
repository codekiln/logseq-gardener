## ADDED Requirements

### Requirement: List the pages linked to and from the page

`:Lsg graph` and its key, `\g` by default, SHALL offer, with `vim.ui.select` and the page's title as the prompt, the pages that `lsg.pageGraph` answers for the current page, each marked `→` when the page links to it or tags it, `←` when it links to the page, `↔` both ways, followed by `(tag)` for one of the page's tags and `(no file)` for a page that has no file yet. `:Lsg graph journals` and its key, `\G` by default, SHALL do the same with the journals that link to the page, as Logseq's Show Journals switch adds them. Picking a page with a file SHALL open it, and picking a page without a file SHALL open it as `:Lsg page` does. A page with no linked pages SHALL say `No pages link to or from this page`.

#### Scenario: Follow a page the page links to

- **WHEN** `\g` is pressed in `pages/Apple.md`, which links to `Fruit`, and `→ Fruit` is picked
- **THEN** `pages/Fruit.md` opens

#### Scenario: Add the journals

- **WHEN** `journals/2026_12_01.md` links to `Apple` and `\G` is pressed in `pages/Apple.md`
- **THEN** the picker offers `← Dec 1st, 2026`, which `\g` leaves out

#### Scenario: Nothing linked

- **WHEN** `\g` is pressed in a page that links to nothing and that nothing links to
- **THEN** the command says `No pages link to or from this page`
