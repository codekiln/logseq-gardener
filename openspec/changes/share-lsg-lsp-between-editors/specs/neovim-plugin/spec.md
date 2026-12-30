## ADDED Requirements

### Requirement: Start the client again after the shared server ends

When a `logseq_gardener` client exits with a non-zero status that no `:lsp stop`, `:lsp restart` or Neovim exit asked for, the plugin SHALL start the client again for the garden's open buffers. It SHALL do so at most once a minute for a garden; after a second exit within that minute it SHALL leave the buffers without a client.

#### Scenario: The shared server ends

- **WHEN** a page of the fixture garden is open and the shared server's process is ended
- **THEN** a new `logseq_gardener` client attaches to the page's buffer, and `lsg/status` answers from a new server

#### Scenario: The server ends twice in a minute

- **WHEN** the shared server is ended, the client starts again, and the new server is ended within a minute
- **THEN** the page's buffer has no `logseq_gardener` client

## MODIFIED Requirements

### Requirement: Health check

`:checkhealth lsg` SHALL report the `lsg` the plugin runs: where it came from (the `cmd` option, the plugin's own build, the release download, or `PATH`), its path, the version `lsg --version` prints, and the plugin's version, read from `version` in the plugin's `Cargo.toml`. It SHALL warn when the two versions differ, and report an error when no `lsg` can run. It SHALL say when a download is running or failed, with the reason, and when the platform has no prebuilt `lsg`. It SHALL say, as information, when the `lsg` on `PATH` is a different version from the one the plugin runs. It SHALL also report whether Neovim is 0.12 or newer, whether the current buffer is in a Logseq graph, and whether a `logseq_gardener` client is attached to it. It SHALL warn when `vim.g.maplocalleader` equals `vim.g.mapleader`, saying that the plugin's `<localleader>` keys then share their first key with the `<leader>` menus, and naming the `keys` option. It SHALL warn when a `marksman` client is attached to a Logseq graph buffer while `exclude_markdown_tools` is on. It SHALL report, as information, whether the current buffer's `logseq_gardener` client is served by a shared server, and for a shared server its process id and the number of editors it serves, read from `lsg/status`. It SHALL list the main-loop stalls the plugin recorded in the running session, newest first, each with its time, length, mode and memory, and the path of `lsg-stalls.log`, as a warning; with none, it SHALL say so as information.

#### Scenario: Matching versions

- **WHEN** the `lsg` the plugin runs prints the version in the plugin's `Cargo.toml` and `:checkhealth lsg` runs in a page of a Logseq graph
- **THEN** every item reports OK, and the `lsg` item names where that `lsg` came from

#### Scenario: A different lsg

- **WHEN** the plugin's `Cargo.toml` says `0.0.130`, the config sets `cmd = { "lsg", "lsp" }`, and `lsg --version` prints `0.0.128`
- **THEN** `:checkhealth lsg` warns that `lsg` 0.0.128 differs from the plugin's 0.0.130, and advises removing `cmd` so the plugin runs the `lsg` of its release

#### Scenario: No lsg can run

- **WHEN** the platform has no prebuilt `lsg` and `lsg` is not on `PATH`
- **THEN** `:checkhealth lsg` reports an error that names `mise use -g github:codekiln/logseq-gardener` as one way to install it

#### Scenario: mise installed a newer lsg

- **WHEN** the plugin runs its downloaded `lsg` 0.0.210 and the `lsg` on `PATH` is 0.0.211
- **THEN** `:checkhealth lsg` reports OK for 0.0.210 and says, as information, that the `lsg` on `PATH` is 0.0.211 and that the plugin runs the `lsg` of its own release

#### Scenario: The local leader equals the leader

- **WHEN** a config sets `vim.g.maplocalleader = " "` in LazyVim and `:checkhealth lsg` runs
- **THEN** the report warns that the plugin's keys share Space with the `<leader>` menus
- **AND** its advice gives the line `vim.g.maplocalleader = "\\"`, the file `lua/config/options.lua`, and a `keys` option entry that moves a single key

#### Scenario: LazyVim's leader keys

- **WHEN** `:checkhealth lsg` runs in LazyVim with its default leader keys
- **THEN** the report holds no warning about the local leader

#### Scenario: Another config replaced Marksman's root

- **WHEN** a config sets its own `root_dir` for `marksman` that starts it in a Logseq graph, and `:checkhealth lsg` runs in a page of a Logseq graph
- **THEN** the report warns that Marksman is attached to the buffer
- **AND** its advice gives a `root_dir` function that calls `require("lsg").garden_root`, ready to paste, and names `:lsp stop marksman` to stop Marksman in the running session

#### Scenario: Stalls while typing

- **WHEN** Neovim's main loop stopped for 1.4 s while a person typed in a page, and `:checkhealth lsg` runs
- **THEN** the report warns with that stall's time, its length of 1.4 s, the mode `i`, Neovim's memory, and the path of `lsg-stalls.log`

#### Scenario: No stalls

- **WHEN** no stall was recorded in the running session and `:checkhealth lsg` runs
- **THEN** the report says, as information, that Neovim's main loop has not stopped for a second or more while typing in a Logseq page

#### Scenario: Two Neovims share the server

- **WHEN** two Neovims have pages of the fixture garden open and `:checkhealth lsg` runs in one of them
- **THEN** the report says, as information, that the garden's server is shared by 2 editors, with the server's process id
