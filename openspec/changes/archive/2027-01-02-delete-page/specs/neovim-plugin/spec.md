## ADDED Requirements

### Requirement: Delete the page in the buffer

`:Lsg delete` and its key, `\D` by default, SHALL ask with `vim.ui.select` and Logseq's prompt, `Are you sure you want to delete this page and its file?`, with the rows `Yes` and `Cancel`, Yes first, as Logseq's dialog focuses Yes ([`page_menu.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/page_menu.cljs#L31-L53)). On Yes it SHALL run `lsg.deletePage` on the buffer's page, save `logseq/config.edn` when the page left the favorites, open the home page that `\~` opens in each window that showed the buffer, as Logseq goes home, delete the buffer, and say `Deleted <page>`. Cancel, or no choice, SHALL change nothing. While the buffer has unsaved changes, or `logseq/config.edn`'s buffer has unsaved changes, the command SHALL refuse and ask for a save first, as Vim's `:bdelete` refuses a changed buffer, and SHALL not ask.

#### Scenario: Delete a page

- **WHEN** `\D` is pressed in `pages/Recipes.md` and `Yes` is picked
- **THEN** the prompt was Logseq's question, `pages/Recipes.md` is gone, `logseq/.recycle/pages_Recipes.md` holds its text, and no buffer holds `pages/Recipes.md`

#### Scenario: Cancel

- **WHEN** `:Lsg delete` runs in `pages/Recipes.md` and `Cancel` is picked
- **THEN** `pages/Recipes.md` and its buffer stay

#### Scenario: Unsaved changes

- **WHEN** `pages/Recipes.md` has unsaved changes and `\D` is pressed
- **THEN** nothing is asked, the file stays, and the plugin asks for a save first
