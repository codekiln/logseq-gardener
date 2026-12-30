## ADDED Requirements

### Requirement: Record main-loop stalls while typing

While a person is in insert mode in a buffer that a `logseq_gardener` client is attached to, including a command run from insert mode with `<C-o>` and a Press ENTER prompt reached from it, the plugin SHALL notice when Neovim's main loop stops for one second or more, and SHALL write one line to `lsg-stalls.log` in `stdpath("log")` for that stall, with the local time, the stall's length in milliseconds, the mode `nvim_get_mode` gave when the loop ran again, whether Neovim was blocked waiting for input, Neovim's resident memory in MB, and the buffer's file name. It SHALL keep the session's stalls in memory for `:checkhealth lsg`. The first stall of two seconds or more in a session SHALL show one warning with `vim.notify` that gives the stall's length, mode and memory and names `:checkhealth lsg`. The watch SHALL stop when Neovim enters any other mode, so Neovim does no extra work while idle. The `stall_log` option, `true` by default, SHALL turn the watch off when `false`.

A stall that the record helps explain is the one in [Issue #1638](https://github.com/codekiln/logseq-gardener/issues/1638), where typed letters never appeared: a mode of `r` or memory in the hundreds of MB points to a held Press ENTER prompt, and a mode of `i` with normal memory points to work done on the main loop.

#### Scenario: A stall while typing

- **WHEN** a person types in a page and Neovim's main loop is busy for 1.3 s
- **THEN** `lsg-stalls.log` gains a line with a length of at least 1000 ms, the mode `i` and Neovim's memory
- **AND** no warning shows, because the stall is shorter than two seconds

#### Scenario: A long stall

- **WHEN** a person types in a page and Neovim's main loop is busy for 2.5 s, for the first time in the session
- **THEN** `lsg-stalls.log` gains a line for it, and one warning names the stall's length, the mode and `:checkhealth lsg`
- **AND** a second long stall in the same session adds a line and shows no warning

#### Scenario: Short pauses

- **WHEN** a person types in a page and the main loop's longest pause is 300 ms
- **THEN** `lsg-stalls.log` gains no line

#### Scenario: Outside insert mode or outside a graph

- **WHEN** Neovim is in normal mode, or in insert mode in a Markdown file outside a Logseq graph
- **THEN** the plugin runs no timer and records no stall

#### Scenario: A command run from insert mode

- **WHEN** a person in insert mode in a page presses `<C-o>`, runs a command that holds the main loop for 2.5 s, and is back in insert mode
- **THEN** `lsg-stalls.log` gains a line for the stall, and the watch keeps running after the command

#### Scenario: Turned off

- **WHEN** a config sets `stall_log = false` and a person types in a page while the main loop is busy for 1.3 s
- **THEN** the plugin runs no timer, and `lsg-stalls.log` gains no line

## MODIFIED Requirements

### Requirement: Health check

`:checkhealth lsg` SHALL report the `lsg` the plugin runs: where it came from (the `cmd` option, the plugin's own build, the release download, or `PATH`), its path, the version `lsg --version` prints, and the plugin's version, read from `version` in the plugin's `Cargo.toml`. It SHALL warn when the two versions differ, and report an error when no `lsg` can run. It SHALL say when a download is running or failed, with the reason, and when the platform has no prebuilt `lsg`. It SHALL say, as information, when the `lsg` on `PATH` is a different version from the one the plugin runs. It SHALL also report whether Neovim is 0.12 or newer, whether the current buffer is in a Logseq graph, and whether a `logseq_gardener` client is attached to it. It SHALL warn when `vim.g.maplocalleader` equals `vim.g.mapleader`, saying that the plugin's `<localleader>` keys then share their first key with the `<leader>` menus, and naming the `keys` option. It SHALL warn when a `marksman` client is attached to a Logseq graph buffer while `exclude_markdown_tools` is on. It SHALL list the main-loop stalls the plugin recorded in the running session, newest first, each with its time, length, mode and memory, and the path of `lsg-stalls.log`, as a warning; with none, it SHALL say so as information.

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
