## Context

### The system this plugin completes

`lsg` reads a Logseq garden once and serves what it knows to every tool that asks. Two front ends together replace the Logseq desktop app:

- **Neovim edits.** `lsg lsp` answers completion, hover, go to definition, references, rename, code actions, folding, inlay hints, code lenses, semantic tokens and a set of `lsg.*` commands. Neovim with LazyVim is the editor; the plugin is the thin client that turns the server's answers into Logseq's actions and keys.
- **The published site reads.** `lsg publish` renders the same index as a static site, which plays the part of Logseq's read-only view: page outlines, linked and unlinked references, the hierarchy, the graph, search.

The server and the publisher already share the index and its tests. The Neovim client was never built as a plugin. It exists as Lua on the guide page [lsg/How To/Edit a Garden in Neovim](https://codekiln.github.io/logseq-gardener/lsg/How%20To/Edit%20a%20Garden%20in%20Neovim/) and as a 937-line copy in codekiln's dotfiles, [dotfiles/chezmoi/dot_config/nvim/lua/plugins/logseq-gardener.lua](https://github.com/codekiln/dotfiles/blob/main/chezmoi/dot_config/nvim/lua/plugins/logseq-gardener.lua).

### What failed

The pasted Lua puts its commands and keys in nvim-lspconfig's `init` function. codekiln's [dotfiles/chezmoi/dot_config/nvim/lua/plugins/lsp.lua](https://github.com/codekiln/dotfiles/blob/main/chezmoi/dot_config/nvim/lua/plugins/lsp.lua) gives nvim-lspconfig an `init` too. lazy.nvim merges `opts` tables from every spec of a plugin, but keeps one `init`, so the garden keys, `:LsgJournal` and the other commands never load, and Neovim reports nothing. The namespace picker survived only because it moved into the server's `opts` entry. Every parity feature added another block to paste.

### Where the plugin can live

lazy.nvim installs a plugin by cloning a git repository and adding the clone's root to `runtimepath`. It has no option for a subfolder (lazy.nvim's source at `~/.local/share/nvim/lazy/lazy.nvim/lua/lazy/` has no such setting, checked 2026-12-15). That decides between these places:

| Place | Install spec | Versions | Cost |
| --- | --- | --- | --- |
| `lua/` and `plugin/` at this repository's root | `{ "codekiln/logseq-gardener", version = "*", opts = {} }` | one tag for `lsg` and the plugin | Lua files beside the Rust crate's files |
| `integrations/nvim/` in this repository, as the Brief named it | a spec plus a `config` function that adds the subfolder to `runtimepath` | one tag | the install is Lua to paste again |
| a separate repository, `logseq-gardener.nvim` | `{ "codekiln/logseq-gardener.nvim" }` | two release flows that must agree | a second repository, issue tracker and CI |

blink.cmp, which LazyVim installs by default, puts a Rust crate and its Lua plugin at one repository's root and installs with `version = "*"`, the same shape as the first row. The Brief named `integrations/nvim/` before anyone checked how lazy.nvim installs. The root layout keeps what the Brief asked for: a thin editor client that ships with the index.

### Constraints

- Neovim 0.11 added `vim.lsp.config` and `vim.lsp.enable`, which start a server with no help from nvim-lspconfig. Neovim 0.12 added `vim.lsp.codelens.enable` and `vim.pack`. The repository pins Neovim 0.12.6 in `mise.toml`, and the plugin requires 0.12.
- LazyVim's `lang.markdown` extra formats Markdown on save with `markdownlint-cli2 --fix`, which replaces Logseq's tab indentation with spaces. codekiln's dotfiles turn it off in `lua/config/autocmds.lua`, outside the file this change replaces.
- LazyVim sets `<localleader>` to `\` in `lua/lazyvim/config/options.lua`. Its language extras put language keys under `<localleader>` (Haskell, R, Clojure, Octo), and LazyVim's own keymaps use only `<localleader>r`, for Lua files.
- codekiln uses LazyVim with as few changes as possible, has learned none of `lsg`'s keys, and asked in [Issue #841](https://github.com/codekiln/logseq-gardener/issues/841) for the design that fits LazyVim best and is easiest to learn.

## Goals / Non-Goals

**Goals:**

- A LazyVim user installs the plugin with one plugin spec and gets every Neovim feature `lsg` has, with defaults good enough to use unchanged.
- No other config can turn the plugin off by accident: it owns its startup, its autocommands and its keys.
- Every key has a which-key name and a mnemonic, and every key and behaviour can be changed or turned off with an option.
- The plugin and `lsg` release together, and the health check says when `lsg` is older than the plugin.
- The tests load the plugin the way a user does, including inside LazyVim beside a competing nvim-lspconfig `init`.
- codekiln's dotfiles replace `logseq-gardener.lua` with the install spec.

**Non-Goals:**

- Downloading the `lsg` binary from the plugin, as blink.cmp downloads its library. mise, cargo and the release archives install `lsg` today; a `build` step can come later if readers ask for it.
- Submitting a LazyVim extra upstream, so a user enables `lsg` from `:LazyExtras`.

## Decisions

### The plugin lives at the repository root

`lua/lsg/` holds the modules and `plugin/lsg.lua` defines `:Lsg` and nothing else at startup. A `lazy.lua` at the root holds the plugin's own lazy.nvim specs, such as the blink.cmp setting below. Tests for the plugin go in `tests/nvim/`, beside `tests/journeys/`. The table in Context gives the reasons.

The Lua module is `lsg`, the command's name, so `require("lsg")` and `:Lsg` match what a reader types in a shell. `lua/` holds that one top-level module, so lazy.nvim finds `setup` without a `main` field; lazy.nvim adds `lazy.lua`'s specs under the plugin's own spec, so `lazy.lua` can't name the plugin's `main`.

### Install with one spec

```lua
-- lua/plugins/lsg.lua
return {
  { "codekiln/logseq-gardener", version = "*", opts = {} },
}
```

`opts = {}` makes lazy.nvim call `require("lsg").setup({})`. Outside lazy.nvim, a reader installs the repository with `vim.pack.add` and calls `require("lsg").setup()`. `setup` registers everything; nothing happens before it runs.

The plugin loads at startup and stays small there: `setup` registers the server and a few autocommands, and the modules for commands, keys, folding and editing load on the first garden buffer.

### Start the server with Neovim's own LSP functions

`setup` calls `vim.lsp.config("logseq_gardener", …)` with `cmd = { "lsg", "lsp" }`, `filetypes = { "markdown" }` and a `root_dir` function that calls `on_dir` only for a folder holding `logseq/config.edn`, then `vim.lsp.enable("logseq_gardener")`. The plugin never touches nvim-lspconfig's spec, so another spec's `init` or `opts` can't remove it. LazyVim's own `vim.lsp.config("*", …)` capabilities, such as blink.cmp's, still apply, because Neovim merges `*` into every server.

All of the plugin's autocommands go in one augroup, `lsg`, which `setup` clears, so a second `setup` call replaces the first.

The server keeps the name `logseq_gardener`, which the server's own tests and the journeys already use.

### One `:Lsg` command with subcommands

| Subcommand | What it does | Server command |
| --- | --- | --- |
| `:Lsg journal [day]` | open today's journal, or `tomorrow`, `yesterday`, `next`, `previous` or a date | `lsg.openJournal` |
| `:Lsg page [name]` | open or create a page by its name, completing names | `lsg.openPage` and `lsg.pageNames` (PR #963) |
| `:Lsg hierarchy` | pick one of the pages under this page | `lsg.namespacePages` |
| `:Lsg unlinked` | list this page's unlinked references in the quickfix list | `lsg.unlinkedReferences` |
| `:Lsg status` | show the garden the server read, its page count and the server's version | `lsg/status` |
| `:Lsg ref` / `:Lsg embed` | copy a reference to, or an embed of, the cursor's block | `lsg.blockReference` |
| `:Lsg task` | move the block, or each block of a range, to its next task state | `lsg.cycleTask` |
| `:Lsg priority {A,B,C}` | set the priority of the block, or of each block of a range | `lsg.setPriority` |

`:Lsg <Tab>` lists every subcommand, so a learner finds them without the guide. The subcommand names are the words Logseq's own menus use: Journal, Page, Hierarchy, Unlinked references, Copy block ref, Copy block embed. `:Lsg` takes a line range, which `task` and `priority` use and the other subcommands ignore. A subcommand whose server command the running `lsg` lacks says that `lsg` is too old for it and names the command.

### Keys under `<localleader>`, only in a garden buffer

| Key | Action | Mnemonic |
| --- | --- | --- |
| `\jj` | today's journal | press **j** twice for the journal you use most |
| `\jt` / `\jy` | tomorrow's / yesterday's journal | **t**omorrow, **y**esterday |
| `]j` / `[j` | next / previous journal | LazyVim's `]` and `[` for next and previous |
| `\p` | open or create a page | **p**age |
| `\h` | pages under this page | **h**ierarchy |
| `\u` | unlinked references | **u**nlinked |
| `\yr` / `\ye` | copy block reference / embed | **y**ank a **r**eference, **y**ank an **e**mbed |
| `\t` | next task state (normal and visual) | **t**ask |
| `\a` / `\b` / `\c` | priority A / B / C (normal and visual) | the letter itself |

which-key shows a `garden` group at `\`, a `journal` group at `\j` and a `copy block` group at `\y`. `\y` keeps the copy keys apart from `gr`, which lists references. LazyVim's LSP keys, `gd`, `gr`, `K`, `<leader>cr`, `<leader>ca`, `<leader>ss`, `<leader>cc`, keep working with no plugin code.

The keys are set on `LspAttach` for the `logseq_gardener` client, so a Markdown file outside a garden has none. `<localleader>` follows the reader's own `maplocalleader`.

Options name each key by its action, and `false` turns a key off:

```lua
opts = {
  keys = { journal_today = "<localleader>jj", task = false },
}
```

`<leader>` keys were the alternative. Under `<leader>`, every free letter is a letter some extra may take later: `<leader>t` already belongs to the test extra and `<leader>p` to the yanky extra, both of which the old guide used. `<localleader>` is the place LazyVim's extras keep keys for one kind of file.

### Display and editing defaults in a garden buffer

Each of these is on by default. Each option names what it does, and `false` turns the behaviour off in a garden buffer, including where LazyVim would turn it on: `inlay_hints = false` calls `vim.lsp.inlay_hint.enable(false, { bufnr = buf })`, and `fold = false` sets the window back to LazyVim's Tree-sitter folds.

- `fold`: fold by block with the server's folding ranges, and close `collapsed:: true` blocks when a page opens.
- `inlay_hints`: the grey text after a block reference.
- `codelens`: the count of pages under a namespace page on its first line; `<leader>cc` there opens the picker.
- `highlight`: Logseq's `^^highlight^^` and `==highlight==` in the pale yellow Logseq draws, through a `LsgHighlight` group a colour scheme can override.
- `editing`: Logseq's outline keys. `<Tab>` and `<S-Tab>` indent and outdent a block with its children in insert and visual mode. `<A-j>` and `<A-k>` move a block with its children, where LazyVim moves one line. Enter and `o` start a new block at the same level; Vim's own `<C-d>` then outdents the new block, as Logseq's Enter does on an empty last child, and `<C-u>` deletes the `- ` to continue the block, as Shift+Enter does. `gq` wraps a long block without breaking a link. blink.cmp sets its own insert-mode `<Tab>` on each `InsertEnter` and calls the buffer's own `<Tab>` when it has nothing to do, so the garden key runs through blink's fallback; the LazyVim check tests that path.
- `keep_format`: set `vim.b.autoformat = false`, LazyVim's switch for one buffer, so saving leaves the page's tabs and bullets as Logseq wrote them.
- `hide_path_source`: turn off blink.cmp's Path source in a garden buffer, where the server completes asset links in the form Logseq writes. The setting is a spec in `lazy.lua` marked `optional`, so it applies only when blink.cmp is installed.

Every setting is local to the garden buffer or its windows, so other Markdown files keep LazyVim's behaviour.

### Health check

`:checkhealth lsg` reports whether `lsg` is on `PATH`, `lsg --version` beside the plugin's version, whether Neovim is 0.12 or newer, whether the current buffer is in a garden, and whether the server is attached. The plugin's root is the repository root, so it reads its own version from `Cargo.toml`, which release-plz already updates in each release pull request. It warns only when `lsg` is older than the plugin: the two update through different tools, mise and lazy.nvim, and a newer `lsg` serves an older plugin.

### Release the plugin with `lsg`

The plugin's files ship in the same tag as `lsg`. `version = "*"` makes lazy.nvim check out the newest `vX.Y.Z` tag, and `mise use -g github:codekiln/logseq-gardener` installs the `lsg` of the newest release, so a reader who updates both gets a matching pair.

release-plz already treats the plugin's files as part of the root package. On a copy of `tests/fixtures/release-impact` with this repository's `release-plz.toml`, a `🩹 fix` commit that changed only `lua/lsg/keys.lua` moved every package to the next patch version (release-plz 0.3.169, run 2026-12-15). `mise run release:impact-test` gains that case so a config change can't lose it. The release workflow merges each release pull request by itself, so the plugin's core ships in the release after its pull request merges. Before that release, `version = "*"` checks out a tag with no `lua/`, so the guide shows the install spec only from that release on.

A plugin that meets an older `lsg` still works: each command and key checks the server's `executeCommandProvider` list, as the pasted Lua does today, and the health check shows the mismatch.

### Tests

- `mise run lsp:nvim-check` loads the plugin from the checkout with `nvim --headless --clean`, adds the checkout to `runtimepath` and calls `setup()`. Its existing checks run through `:Lsg` and the default keys.
- `mise run lsp:journeys` loads the plugin the same way.
- A new task, `mise run nvim:lazyvim-check`, starts LazyVim at a pinned commit in a temporary `XDG_CONFIG_HOME`, with the `lang.markdown` extra, blink.cmp, the install spec loading the checkout, and a second spec that gives nvim-lspconfig an `init`, as codekiln's dotfiles do. It opens a page of a copy of the fixture garden and fails unless the client attaches, `\jj` opens today's journal, `<Tab>` in insert mode indents a block with its children, the window folds with the server's ranges, and saving leaves the file unchanged. The headless checks under `--clean` can't see these clashes, because they come from LazyVim's own settings. CI runs it.

### Migrate the guide and the dotfiles

The guide leads with the install spec, the key table and the options. The manual Lua goes, and a short section shows the `runtimepath` install for readers without lazy.nvim. `lsg/Ref/Neovim Cheat Sheet` and the tutorial pages use the default keys.

Each block of the dotfiles file maps to a plugin default:

| Dotfiles block | Plugin default |
| --- | --- |
| `garden_root`, `servers.logseq_gardener`, `mason = false` | server start in `setup` |
| `:LsgJournal`, `<leader>jj/jt/jy`, `]j`, `[j` | `:Lsg journal`, `\jj`, `\jt`, `\jy`, `]j`, `[j` |
| `:LsgCopyBlockRef`, `<leader>yr`, `<leader>ye` | `:Lsg ref`, `:Lsg embed`, `\yr`, `\ye` |
| `:LsgTask`, `<leader>t` | `:Lsg task`, `\t` |
| `:LsgPriority`, `<leader>pa/pb/pc` | `:Lsg priority`, `\a`, `\b`, `\c` |
| `:LsgUnlinked`, `<leader>cu` | `:Lsg unlinked`, `\u` |
| `:LsgPages`, `lsg.namespacePages` handler, `codelens = { enabled = true }` | `:Lsg hierarchy`, `\h`, `codelens` |
| `formatoptions`, `comments`, `formatexpr`, Tab, Alt-j/k | `editing` |
| `fold_with_server` | `fold` |
| `LsgHighlight` | `highlight` |
| blink.cmp Path source | `hide_path_source` |
| `markdownlint-cli2` off in `lua/config/autocmds.lua` | `keep_format` |

When a release carries every row, a dotfiles pull request replaces the file with the install spec and removes the formatter block from `autocmds.lua`. `lua/plugins/marksman.lua` stays in the dotfiles; see the open question below.

### Order of the work

Each step is one pull request with its own GitHub issue under #841:

1. This plan.
2. The plugin's core: `setup`, server start, `:Lsg` with every subcommand the server has today, the default keys, the health check, `lsp:nvim-check` loading the plugin, `nvim:lazyvim-check` in CI, and the release-impact case. Its release is the first one that carries the plugin.
3. Display and editing defaults: `fold`, `inlay_hints`, `codelens`, `highlight`, `editing`, `keep_format`, `hide_path_source`, each added to the LazyVim check.
4. `:Lsg page`: the server's `lsg.openPage` and `lsg.pageNames` from PR #963 and the URL-safe name from #962, with `\p`.
5. The guide, the cheat sheet, the tutorial pages and the journeys.
6. The dotfiles migration.

## Risks / Trade-offs

- [Lua files at the root of a Rust repository confuse a reader of the crate] → `lua/`, `plugin/` and `lazy.lua` are the names every Neovim plugin uses, and the README's layout section names them.
- [A release cut for a Lua-only change makes `lsg` binaries that differ in nothing but version] → accepted: one version for both is simpler than two release flows.
- [A competing setting in LazyVim, such as blink.cmp's `<Tab>` or LazyVim's fold handler, changes a garden default] → the LazyVim check runs these defaults inside LazyVim with the Markdown extra and blink.cmp.
- [`\` is awkward on some keyboard layouts] → `<localleader>` follows the reader's `maplocalleader`, and every key has an option.
- [`<A-j>`, `<A-k>` and `<Tab>` replace LazyVim's keys in a garden buffer] → only in a garden buffer, only where the cursor is on a block, and `editing = false` turns them off.
- [Readers who pasted the guide's Lua get two copies of each command] → the guide's upgrade note says to delete the pasted Lua; the plugin's commands have new names, so the two copies don't collide.
- [The LazyVim check needs network access to clone LazyVim and its plugins] → the task pins LazyVim's commit, and CI caches the clone.
- [Lua-only releases rely on how release-plz assigns files to the root package] → the release-impact test holds the case.

## Migration Plan

Readers move by deleting the pasted Lua and adding the install spec. The server keeps every command the pasted Lua calls, so the pasted Lua works until the reader switches. To roll back, a reader pins `version` to an earlier tag or removes the spec.

## Open Questions

### 1 - Should the plugin keep Marksman and markdownlint out of garden buffers?

> Context from the drafting agent, for question 1.
> LazyVim's `lang.markdown` extra adds Marksman, a Markdown language server, and `markdownlint-cli2` as a linter through nvim-lint (`LazyVim/lua/lazyvim/plugins/extras/lang/markdown.lua`). The formatter half of markdownlint is covered by `keep_format` above, which uses LazyVim's own per-buffer switch.
> In a garden, Marksman reports each Logseq link to a page without a file as "Link to non-existent document"; on one garden page that was all 20 of its errors. markdownlint reports Logseq's outline format, tabs and bullets on every line, as errors. codekiln's dotfiles keep Marksman out with a `root_dir` that refuses a folder holding `logseq/config.edn` ([dotfiles/chezmoi/dot_config/nvim/lua/plugins/marksman.lua](https://github.com/codekiln/dotfiles/blob/main/chezmoi/dot_config/nvim/lua/plugins/marksman.lua), lines 100–125), and turn markdownlint off in `lua/config/autocmds.lua`.
> With an option `exclude_markdown_tools`, on by default, the plugin would detach Marksman when it attaches to a garden buffer (`vim.lsp.buf_detach_client`) and clear nvim-lint's linters for that buffer. Another LazyVim user with the Markdown extra would get no false errors in a garden, and the dotfiles could drop both blocks. The plugin would then reach into two other plugins' behaviour, which [My/Principle/Prefer-Modular-Solutions](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Prefer-Modular-Solutions.md) warns against.
> Without the option, the guide tells LazyVim users how to keep both out, and the dotfiles keep their blocks.
> I recommend the option, on by default: every LazyVim user with the Markdown extra hits the false errors, and one setting turns it off.

<ANSWER_HERE>
