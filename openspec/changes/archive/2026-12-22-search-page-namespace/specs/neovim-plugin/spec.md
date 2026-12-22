## ADDED Requirements

### Requirement: Search the text of a namespace's pages

`:Lsg search [name]` SHALL run `lsg.namespaceFiles` with the name, or with the current buffer's document when no name is given, and SHALL open the snacks.nvim grep picker limited to the answer's files, titled with `Search` and the page's name. The command line SHALL complete the name with the server's `lsg.pageNames` answer, as `:Lsg page` does. When snacks.nvim is not installed, or on Windows when the files' paths would not fit on `rg`'s command line, which Windows limits to 32,767 characters, it SHALL ask for the text with `vim.ui.input`, search the files for it, and put each match in the quickfix list. When the answer is null, as on a journal, it SHALL say that the page has no namespace to search, and when the answer has no files, it SHALL say that no page in that namespace has a file. `:Lsg <Tab>` SHALL list `search`.

When the client attaches, the plugin SHALL map `<localleader>/` in normal mode to `:Lsg search`, with the which-key description `Search this namespace`, under the action name `search` of the option `keys`. With a count, `<localleader>/` SHALL search the namespace that many levels above the current page, so `1\/` on `Fruit/Apple/Fuji` searches `Fruit/Apple` and `2\/` searches `Fruit`; a count past the top level searches the top level. The key's mnemonic: `/` starts a search in Vim, and `/` joins the parts of a namespaced page name. `<localleader>/` SHALL be a key that neither LazyVim nor its extras map; `mise run nvim:lazyvim-check` checks this for every default key.

#### Scenario: Search from a page in the namespace

- **WHEN** LazyVim opens `pages/Fruit___Apple.md` in a garden that also holds `pages/Fruit.md`, `pages/Fruit___Apple___Fuji.md` and `pages/Vegetables.md`, each holding the word `crisp`, and the user types `\/` then `crisp`
- **THEN** the grep picker lists the matches in `pages/Fruit___Apple.md` and `pages/Fruit___Apple___Fuji.md` and none in the other files

#### Scenario: Search a level up with a count

- **WHEN** LazyVim opens `pages/Fruit___Apple___Fuji.md` in that garden and the user types `2\/` then `crisp`
- **THEN** the grep picker lists the matches in `pages/Fruit.md`, `pages/Fruit___Apple.md` and `pages/Fruit___Apple___Fuji.md`

#### Scenario: Search a namespace named on the command line

- **WHEN** the user types `:Lsg search fru<Tab>`, completes `Fruit`, presses Enter and types `crisp`
- **THEN** the grep picker lists the matches in `pages/Fruit.md`, `pages/Fruit___Apple.md` and `pages/Fruit___Apple___Fuji.md`

#### Scenario: A journal

- **WHEN** the user types `\/` in a journal
- **THEN** Neovim says the page has no namespace to search and opens no picker

#### Scenario: Without snacks.nvim

- **WHEN** snacks.nvim is not installed and the user runs `:Lsg search Fruit` and answers `crisp`
- **THEN** the quickfix list holds the matches in the files under `Fruit`, and only those
