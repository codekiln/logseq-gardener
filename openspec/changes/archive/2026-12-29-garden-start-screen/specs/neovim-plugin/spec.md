## ADDED Requirements

### Requirement: Start LazyVim in a Logseq garden on a garden start screen

When Neovim starts with no file and its working folder is at or below a folder that holds `logseq/config.edn`, the plugin SHALL add a section to snacks.nvim's dashboard, after the header and before the dashboard's own keys. The section's title SHALL name the garden's folder. It SHALL hold these items:

- `t`, Today's journal, which opens today's journal as `:Lsg journal` does;
- `a`, All pages, which starts `:Lsg page ` on the command line, where completion lists the garden's page names, named after Logseq's All pages;
- `F`, Review flashcards, which runs `:Lsg cards`;
- `b`, The LazyVim Logseq book, which runs `:Lsg tutorial`;
- up to five of the garden's files under `pages/` and `journals/` from Neovim's recent files, newest first, each named by its page name or its journal's file name, with snacks.nvim's automatic number keys.

The plugin's `lazy.lua` SHALL add the section through an optional spec for snacks.nvim, so a lazy.nvim install needs no extra lines. A dashboard key SHALL start `lsg lsp` for the garden when no client runs for it, without attaching it to the dashboard, and the first page of the garden that opens SHALL reuse that client. Outside a garden the dashboard SHALL be the one LazyVim draws.

`start_screen` in `require("lsg").setup()` SHALL choose the start screen: `"dashboard"`, the default, adds the section; `"journal"` opens today's journal once the garden's server is ready, and until then the section shows only that the journal is opening, as Logseq 0.10.15 opens a graph on its Journals view with today's journal first; `false` leaves the dashboard as LazyVim draws it.

This requirement opens pages and decides nothing about which pages `lsg` knows, so the Logseq parity cases do not apply.

#### Scenario: The dashboard in a garden

- **WHEN** LazyVim starts with no file in a garden's folder
- **THEN** no key of the section is a key of LazyVim's dashboard or one of Vim's motions `h`, `j`, `k` and `l`, and the dashboard shows the garden's name and the items Today's journal on `t`, All pages on `a`, Review flashcards on `F` and The LazyVim Logseq book on `b`, above LazyVim's own keys

#### Scenario: Today's journal from the dashboard

- **WHEN** the reader presses `t` on the dashboard in a garden
- **THEN** a `logseq_gardener` client starts with the garden as its root and today's journal opens with that client attached

#### Scenario: All pages from the dashboard

- **WHEN** the reader presses `a` on the dashboard in a garden with no `lsg lsp` running, types `Recipes` and presses Enter
- **THEN** a `logseq_gardener` client starts with the garden as its root and `pages/Recipes.md` opens

#### Scenario: Recent pages of the garden

- **WHEN** Neovim's recent files hold a page and a journal of the garden, a file outside it and a file in the garden's `logseq/` folder, and LazyVim starts in the garden's folder
- **THEN** the section lists the page and the journal, and `1` opens the newer of them

#### Scenario: The dashboard outside a garden

- **WHEN** LazyVim starts with no file in a folder outside any garden
- **THEN** the dashboard shows LazyVim's header and keys, and no garden section

#### Scenario: Open today's journal at start

- **WHEN** `start_screen = "journal"` and LazyVim starts with no file in a garden's folder
- **THEN** today's journal opens as soon as the garden's server is ready, and the dashboard's section shows only Opening today's journal… until then

#### Scenario: Turn the section off

- **WHEN** `start_screen = false` and LazyVim starts with no file in a garden's folder
- **THEN** the dashboard shows no garden section
