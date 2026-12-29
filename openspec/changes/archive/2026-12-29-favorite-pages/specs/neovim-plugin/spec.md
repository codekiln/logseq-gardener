## ADDED Requirements

### Requirement: List the favorites and add or remove this page

`:Lsg favorites` and its key, `\F` by default, SHALL offer, with `vim.ui.select` and the prompt `Favorites`, a first row that reads `☆ Add <page> to favorites`, or `★ Remove <page> from favorites` when the page is a favorite, followed by the favorites that `lsg.favorites` answers, each by its name, with `(no file)` for a page that has no file yet. Picking the first row SHALL do what `:Lsg favorites toggle` does. Picking a page with a file SHALL open it, and picking a page without a file SHALL open it as `:Lsg page` does. With no favorites and no page, the command SHALL say so. `:Lsg favorites toggle`, and the `favorite_toggle` key, which has no key by default, SHALL run `lsg.toggleFavorite` for the page, save `logseq/config.edn` once the edit lands in its buffer, as Logseq saves the file, and say `Added <page> to favorites` or `Removed <page> from favorites`. While the buffer of `logseq/config.edn` has unsaved changes, the toggle SHALL refuse and ask for a save first, so the server's edit lands on the text it read.

#### Scenario: Add the page from the picker

- **WHEN** `logseq/config.edn` has no favorites and `\F` is pressed in `pages/Recipes.md` and the first row is picked
- **THEN** the picker offered only `☆ Add Recipes to favorites`, and `logseq/config.edn` is saved with `:favorites ["Recipes"]`

#### Scenario: Open a favorite

- **WHEN** `Recipes` is a favorite and `\F` is pressed in `pages/Fruit___Apple.md` and `Recipes` is picked
- **THEN** the picker offered `☆ Add Fruit/Apple to favorites` and `Recipes`, and `pages/Recipes.md` opens

#### Scenario: Take the page out without the picker

- **WHEN** `Recipes` is a favorite and `:Lsg favorites toggle` runs in `pages/Recipes.md`
- **THEN** `logseq/config.edn` is saved with `:favorites []`
