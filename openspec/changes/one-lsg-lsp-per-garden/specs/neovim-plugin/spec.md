## ADDED Requirements

### Requirement: Run one lsg lsp for each garden

A Neovim SHALL run at most one `logseq_gardener` client for each garden. The plugin SHALL give each client the garden's folder as its root with symbolic links resolved, both when `vim.lsp.enable` starts the client for a page and when the garden start screen starts it, so two paths to one garden name one root and Neovim reuses the running client. A client that `:lsp restart` replaces SHALL leave no `lsg lsp` process running. `:checkhealth lsg` SHALL warn when two `logseq_gardener` clients serve one garden, naming the garden and the clients' ids, and its advice SHALL give a command that stops the newer client by its id.

A worktree and the checkout it came from are two gardens, each with its own files, so each SHALL have its own client.

#### Scenario: Two paths to one garden

- **WHEN** Neovim opens `pages/Recipes.md` in a garden, then opens `pages/Fruit.md` through a symbolic link to the same garden folder
- **THEN** one `logseq_gardener` client runs, and both buffers are attached to it

#### Scenario: The garden start screen names the garden through a link

- **WHEN** a page of a garden is open and the garden start screen asks for the client of that garden through a symbolic link to its folder
- **THEN** the start screen gets the running client, and no second client starts

#### Scenario: Restart the client

- **WHEN** a page of a garden is open and `:lsp restart` runs
- **THEN** one `logseq_gardener` client runs for the garden, and one `lsg lsp` process runs under Neovim

#### Scenario: Change the garden's settings

- **WHEN** a page of a garden is open and `logseq/config.edn` changes on disk
- **THEN** the running client reads the new settings, and no second client starts

#### Scenario: A worktree and its checkout

- **WHEN** Neovim opens a page of a garden and a page of a copy of that garden in another folder, as a Git worktree is
- **THEN** two `logseq_gardener` clients run, one for each folder

#### Scenario: Two clients serve one garden

- **WHEN** two `logseq_gardener` clients run with roots that resolve to one folder, and `:checkhealth lsg` runs
- **THEN** the report warns that the garden has two `lsg lsp` clients, naming the folder and both clients' ids
- **AND** its advice gives a command that stops the newer client by its id, leaving the older one running
