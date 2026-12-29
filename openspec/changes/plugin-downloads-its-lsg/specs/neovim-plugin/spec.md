## ADDED Requirements

### Requirement: Run the lsg of the plugin's own release

`setup` SHALL choose the command that starts `lsg lsp` once, taking the first of these that applies: the `cmd` option when the config sets it; `target/release/lsg` in the plugin's folder when that file exists; the `lsg` downloaded for the plugin's release, at `stdpath("data")/lsg/bin/vX.Y.Z/lsg`, where `X.Y.Z` is `version` in the plugin's `Cargo.toml`; and, when the platform has no prebuilt `lsg` or the download failed, the `lsg` on `PATH`, or with none on `PATH` the newest `lsg` downloaded for an earlier release. `lsg preview` SHALL run the same `lsg`. The `cmd` option SHALL default to unset.

#### Scenario: The plugin's release is downloaded

- **WHEN** the plugin's `Cargo.toml` says `0.0.210`, `stdpath("data")/lsg/bin/v0.0.210/lsg` exists, the plugin's folder has no `target/release/lsg`, the config sets no `cmd`, and the `lsg` on `PATH` is `0.0.205`
- **THEN** the `logseq_gardener` client runs `stdpath("data")/lsg/bin/v0.0.210/lsg lsp`

#### Scenario: The config sets cmd

- **WHEN** the config sets `cmd = { "lsg", "lsp" }`
- **THEN** the client runs the `lsg` on `PATH`, and the plugin downloads nothing

#### Scenario: A checkout with its own build

- **WHEN** the plugin's folder holds `target/release/lsg` and the config sets no `cmd`
- **THEN** the client runs that `lsg`, and the plugin downloads nothing

#### Scenario: A platform without a prebuilt lsg

- **WHEN** Neovim runs on Linux on ARM and the config sets no `cmd`
- **THEN** the client runs the `lsg` on `PATH`, and the plugin downloads nothing

### Requirement: Download the lsg of the plugin's release

The plugin SHALL download `logseq-gardener-<target>.tar.xz`, or `.zip` on Windows, and its `.sha256` from the GitHub release `vX.Y.Z` of `codekiln/logseq-gardener`, for the cargo-dist target of the platform: `x86_64-unknown-linux-gnu`, `aarch64-apple-darwin`, `x86_64-apple-darwin` or `x86_64-pc-windows-msvc`. It SHALL refuse an archive whose SHA-256 differs from the `.sha256`, or whose SHA-256 it can't compute, and keep nothing from it. It SHALL unpack the archive's `lsg` into a temporary folder in `stdpath("data")/lsg/bin/` and rename that folder to `vX.Y.Z`, and then remove every release folder there but the two newest.

lazy.nvim SHALL run the download after it installs or updates the plugin, through `build.lua` at the plugin's root, so `:Lazy` then `U` updates the plugin and its `lsg` together. The build SHALL fail with the reason when the download fails. When `setup` finds no `lsg` for the release and the platform has a prebuilt one, it SHALL download it in the background, say so with `vim.notify`, and enable the server when the download ends, so a page already open gets its client. When that download fails, `setup` SHALL warn once, naming `:checkhealth lsg`, and run the fallback `lsg`.

#### Scenario: lazy.nvim updates the plugin

- **WHEN** `:Lazy` then `U` moves the plugin from `v0.0.209` to `v0.0.210`
- **THEN** `build.lua` downloads the `v0.0.210` archive, checks its checksum, and leaves `stdpath("data")/lsg/bin/v0.0.210/lsg`

#### Scenario: A checksum that differs

- **WHEN** the downloaded archive's SHA-256 differs from its `.sha256`
- **THEN** the download fails with a message that names the checksum, and `stdpath("data")/lsg/bin/` gains no release folder

#### Scenario: A plugin manager without a build step

- **WHEN** `vim.pack.add` installs the plugin at `v0.0.210`, the config calls `setup()` and Neovim opens a page of a Logseq graph
- **THEN** the plugin downloads the `v0.0.210` `lsg` in the background, and the `logseq_gardener` client attaches to the page once it ends

#### Scenario: Offline

- **WHEN** the download fails because the network is down, and the `lsg` on `PATH` is `0.0.205`
- **THEN** Neovim warns once that it runs the `lsg` on `PATH`, naming `:checkhealth lsg`, the client runs that `lsg`, and the next Neovim to start tries the download again

#### Scenario: Older downloads

- **WHEN** `stdpath("data")/lsg/bin/` holds `v0.0.208` and `v0.0.209`, and the plugin downloads `v0.0.210`
- **THEN** the folder holds `v0.0.209` and `v0.0.210`

## MODIFIED Requirements

### Requirement: Install with one lazy.nvim spec

The repository root SHALL be a Neovim plugin: `lua/lsg/` holds its modules, `plugin/lsg.lua` defines the `:Lsg` command, `lazy.lua` holds the plugin's own lazy.nvim specs, and `build.lua` downloads the `lsg` of the plugin's release. The lazy.nvim spec `{ "codekiln/logseq-gardener", version = "*", opts = {} }` SHALL install the plugin and its `lsg`, and call `require("lsg").setup({})`. `setup` SHALL register every feature. `lua/` SHALL hold one top-level module, `lsg`, so lazy.nvim finds `setup` without a `main` field. The plugin SHALL run on Neovim 0.12 and newer and SHALL need no other plugin.

#### Scenario: Install in LazyVim

- **WHEN** a LazyVim config holds the install spec and Neovim opens a page of a Logseq graph
- **THEN** the `logseq_gardener` client attaches to the buffer and `\jj` opens today's journal

#### Scenario: Install without lazy.nvim

- **WHEN** a config installs the repository with `vim.pack.add` and calls `require("lsg").setup()`
- **THEN** Neovim behaves as it does with the lazy.nvim spec

### Requirement: Start the server in a Logseq graph

`setup` SHALL configure the server `logseq_gardener` with `vim.lsp.config`, running `lsg lsp` with the `lsg` that "Run the lsg of the plugin's own release" chooses, for `markdown` buffers whose folder or a folder above it holds `logseq/config.edn`, and SHALL enable it with `vim.lsp.enable`. The option `cmd` SHALL replace the command. The plugin SHALL leave nvim-lspconfig's spec unchanged, and SHALL put each of its autocommands in the augroup `lsg`, which `setup` clears.

#### Scenario: A page of a Logseq graph

- **WHEN** Neovim opens `pages/Recipes.md` in the fixture Logseq graph
- **THEN** a `logseq_gardener` client attaches with the Logseq graph's root as its root

#### Scenario: A Markdown file outside a Logseq graph

- **WHEN** Neovim opens a Markdown file in a folder with no `logseq/config.edn` at or above it
- **THEN** no `logseq_gardener` client attaches

#### Scenario: Another spec gives nvim-lspconfig an init

- **WHEN** a LazyVim config holds the install spec and a second spec `{ "neovim/nvim-lspconfig", init = function() end }`
- **THEN** the client attaches to a Logseq page and the plugin's keys exist in that buffer

### Requirement: Health check

`:checkhealth lsg` SHALL report the `lsg` the plugin runs: where it came from (the `cmd` option, the plugin's own build, the release download, or `PATH`), its path, the version `lsg --version` prints, and the plugin's version, read from `version` in the plugin's `Cargo.toml`. It SHALL warn when the two versions differ, and report an error when no `lsg` can run. It SHALL say when a download is running or failed, with the reason, and when the platform has no prebuilt `lsg`. It SHALL say, as information, when the `lsg` on `PATH` is a different version from the one the plugin runs. It SHALL also report whether Neovim is 0.12 or newer, whether the current buffer is in a Logseq graph, and whether a `logseq_gardener` client is attached to it. It SHALL warn when `vim.g.maplocalleader` equals `vim.g.mapleader`, saying that the plugin's `<localleader>` keys then share their first key with the `<leader>` menus, and naming the `keys` option. It SHALL warn when a `marksman` client is attached to a Logseq graph buffer while `exclude_markdown_tools` is on.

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
