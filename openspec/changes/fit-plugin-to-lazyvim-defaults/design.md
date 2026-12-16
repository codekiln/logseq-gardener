## Context

### A joint design with codekiln's dotfiles

This change and the OpenSpec change `converge-nvim-on-lazyvim-defaults` in [codekiln/dotfiles](https://github.com/codekiln/dotfiles) were designed together. The dotfiles change decides every customization in codekiln's Neovim config: keep it, drop it, or move it upstream. This change holds the part that lands in lsg's plugin, and the decisions about the plugin's own keys and options. Both follow what codekiln wrote on 2026-12-16, recorded on [My/Principle/Converge-on-Well-Designed-Tool-Ecosystems](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Converge-on-Well-Designed-Tool-Ecosystems.md):

> What I want is for someone whose preferences match mine to have a seamless experience. And I want my dotfiles to converge on widely adopted tools I use deeply with sensible defaults and minimal customizations. And I want to follow tools that have community around them that has a high sense of design. LazyVim, as explained in the book LazyVim for Ambitious Developers, is meant to work within an ecosystem where everything ties together.

### Where the local leader came from

[Issue #1137 · Plugin keys under a Space local leader sit on LazyVim's leader groups](https://github.com/codekiln/logseq-gardener/issues/1137) reports that the plugin's single-letter keys land on LazyVim's `<Space>a`, `<Space>b`, `<Space>c`, `<Space>u` and `<Space>t` groups in codekiln's Neovim. The cause is one line in codekiln's dotfiles, `vim.g.maplocalleader = " "`.

- codekiln says they never asked for that line. It first appears in [codekiln/dotfiles@d10c4e2 · Unblock mac setup with brew mise chezmoi](https://github.com/codekiln/dotfiles/commit/d10c4e2) on 2026-05-08, a commit of 150 files under codekiln's name with no co-author line; the v4 reset removed it, and [codekiln/dotfiles@218e192 · chezmoi-manage nvim config + add render-markdown.nvim](https://github.com/codekiln/dotfiles/commit/218e192), co-authored by an AI agent, added it back on 2026-06-05. The LazyVim migration in [codekiln/dotfiles@0a63c3f · Replace hand-rolled nvim config with LazyVim](https://github.com/codekiln/dotfiles/commit/0a63c3f) carried it over as an "intentional" difference.
- LazyVim sets `maplocalleader` to `\` (`lua/lazyvim/config/options.lua`, line 3, read at LazyVim 16.0.3, commit `855de226`).
- *LazyVim for Ambitious Developers* never mentions a local leader. It calls the leader menus "Space mode" and names `<Space>a`, `<Space>c`, `<Space>t` and `<Space>u` as LazyVim's own menus.
- The Space local leader also puts priority A, `<Space>a` in a garden buffer, in front of `<Space>az`, the spell review key codekiln's dotfiles add for garden pages.

### Where LazyVim puts keys that belong to one kind of file

Read in LazyVim's source at commit `855de226`:

- LazyVim's own keymaps use `<localleader>r` to run Lua, only in Lua files.
- The extras for Octo, R, Haskell and TeX put their keys under `<localleader>`, with which-key groups such as `<localleader>a` and `<localleader>c` in the R extra.
- Extras that add one or a few keys for a language put them in LazyVim's `<leader>c` code menu, such as `<leader>cp` for the Markdown preview and `<leader>cv` for Python's virtual environment.
- Under `<leader>`, LazyVim and its extras already use `a`, `b`, `c`, `d`, `e`, `f`, `g`, `h`, `l`, `n`, `o`, `p`, `q`, `r`, `s`, `t`, `u`, `w` and `x`.

The plugin has a keymap of its own, like the R and Octo extras, so by LazyVim's conventions its keys belong under `<localleader>`. With LazyVim's `\`, the plugin's keys meet nothing.

### What the Markdown extra adds to a garden buffer

LazyVim's `lang.markdown` extra (`lua/lazyvim/plugins/extras/lang/markdown.lua`) adds these to a garden buffer:

- Marksman, a Markdown language server, through `opts.servers.marksman` of nvim-lspconfig. In a garden it reports each link to a page without a file as "Link to non-existent document", it answers completion and go to definition beside `lsg lsp`, and it reads every Markdown file under the repository. On 2026-12-04, Marksman was still loading the logseq-gardener repository 150 seconds after a garden page opened ([codekiln/dotfiles#264 · Marksman starts in a Logseq garden that sits in a subfolder of a repository](https://github.com/codekiln/dotfiles/issues/264)).
- `markdownlint-cli2` as a linter, through nvim-lint. It reports Logseq's tabs and bullets as errors. On 2026-08-15 one garden page showed 20 Marksman errors and 47 markdownlint warnings (the proposal of the dotfiles change `2026-08-15-fix-nvim-markdown-defaults`).
- `markdownlint-cli2 --fix` as a formatter on save. The plugin's `keep_format` option already stops it.

codekiln's dotfiles keep Marksman out of gardens with their own `root_dir` function. They hide the markdownlint warnings only because they hide all diagnostics. A LazyVim user who installs the plugin gets both sets of false errors.

### How a plugin can keep another tool out of one buffer

| Way | Works without LazyVim | Marksman starts | What can go wrong |
| --- | --- | --- | --- |
| Set Marksman's `root_dir` with `vim.lsp.config` | yes | never, in a garden | a config that sets its own Marksman `root_dir` later replaces the plugin's |
| An optional spec in `lazy.lua` that sets `opts.servers.marksman` on nvim-lspconfig | no | never, in a garden | lazy.nvim calls `require(main).setup(opts)` for a plugin that has `opts` and no `config` function (`lua/lazy/core/loader.lua`), so a plain lazy.nvim config that lists nvim-lspconfig would get an error |
| Detach Marksman on `LspAttach` | yes | on every garden page, then it is stopped | Marksman starts and reads the repository each time |
| Leave both tools alone | yes | always | every reader fixes it in their own config |

For markdownlint, LazyVim documents a setting made for this: `opts.linters.<name>.condition` on nvim-lint, "to dynamically enable/disable linters based on the context" (`lua/lazyvim/plugins/linting.lua`). The plugin already uses the same kind of optional spec for blink.cmp's Path source.

lazy.nvim loads a plugin's `lazy.lua` specs before the user's own specs (`Spec.new` in `lua/lazy/core/plugin.lua` calls `load_pkgs` before it parses the user's spec), so a user's setting for the same key replaces the plugin's.

## Goals / Non-Goals

**Goals:**

- A LazyVim user with the Markdown extra installs the plugin and sees no false errors in a garden, with no other change to their config.
- The plugin's default keys meet nothing in LazyVim under LazyVim's own leader keys, and a check keeps it so.
- A person whose setup puts the plugin's keys on LazyVim's menus can find out why from `:checkhealth lsg`.
- codekiln's dotfiles keep no garden logic of their own.

**Non-Goals:**

- Offer `lsg` as a LazyVim extra, so a user turns it on from `:LazyExtras`.
- Draw a table in a nested block with its borders over its rows for every reader. Today that needs codekiln's fork of render-markdown.nvim, and the fix belongs in render-markdown.nvim.
- Lint and format Markdown outside a garden with `rumdl`, the linter codekiln's repositories use, in place of markdownlint.

## Decisions

### Each default, and the principle it serves

| Item | Decision | Principle |
| --- | --- | --- |
| `<localleader>` as the home of the garden keys | keep | [Converge-on-Well-Designed-Tool-Ecosystems](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Converge-on-Well-Designed-Tool-Ecosystems.md): it is where LazyVim's extras put a keymap that belongs to one kind of file |
| `\jj`, `\jt`, `\jy` for today's, tomorrow's and yesterday's journal | keep | [Converge-on-Well-Designed-Tool-Ecosystems](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Converge-on-Well-Designed-Tool-Ecosystems.md): the keys meet nothing in LazyVim |
| `]j`, `[j` for the next and previous journal | keep | [Prefer Standards and Defaults](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Simplify___Prefer%20Standards%20and%20Defaults.md): LazyVim's `]` and `[` mean next and previous |
| `\p` to open or create a page, `\P` for a page beside this one | keep | [Converge-on-Well-Designed-Tool-Ecosystems](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Converge-on-Well-Designed-Tool-Ecosystems.md) |
| `\h` for the pages under this page | keep | [Converge-on-Well-Designed-Tool-Ecosystems](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Converge-on-Well-Designed-Tool-Ecosystems.md) |
| `\u` for unlinked references | keep | [Converge-on-Well-Designed-Tool-Ecosystems](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Converge-on-Well-Designed-Tool-Ecosystems.md) |
| `\yr`, `\ye` to copy a block reference or embed | keep | [Converge-on-Well-Designed-Tool-Ecosystems](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Converge-on-Well-Designed-Tool-Ecosystems.md) |
| `\t` for the next task state | keep, pending Open Question 1 | [Avoid Cognitive Load](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Simplify___Avoid%20Cognitive%20Load.md): one key for the action used most on a task |
| `\a`, `\b`, `\c` for priority A, B and C | keep, pending Open Question 1 | [Avoid Cognitive Load](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Simplify___Avoid%20Cognitive%20Load.md): the key is the letter Logseq writes |
| `<Tab>`, `<S-Tab>` to indent and outdent a block | keep | [Parity-With-Logseq](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Pref___Dev___Tool___logseq-gardener___Parity-With-Logseq.md): Logseq's own keys |
| `<A-j>`, `<A-k>` to move a block with its children | keep | [Parity-With-Logseq](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Pref___Dev___Tool___logseq-gardener___Parity-With-Logseq.md): LazyVim's move-line keys, moving what Logseq moves |
| Enter, `o`, `O` start a block; `gq` wraps a block | keep | [Parity-With-Logseq](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Pref___Dev___Tool___logseq-gardener___Parity-With-Logseq.md) |
| The options `fold`, `inlay_hints`, `codelens`, `highlight`, `editing`, `hide_path_source` | keep | [Converge-on-Well-Designed-Tool-Ecosystems](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Converge-on-Well-Designed-Tool-Ecosystems.md): the plugin ships the setup as defaults |
| `keep_format`, which stops LazyVim's Markdown formatter in a garden | keep | [Make the Right Thing Easy and the Wrong Thing Hard](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Make%20the%20Right%20Thing%20Easy%20and%20the%20Wrong%20Thing%20Hard.md): saving a page can't rewrite it |
| Marksman kept out of gardens by code in codekiln's dotfiles | move into the plugin as `exclude_markdown_tools`, pending Open Question 2 | [Converge-on-Well-Designed-Tool-Ecosystems](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Converge-on-Well-Designed-Tool-Ecosystems.md): the dotfiles keep only the install spec |
| markdownlint's warnings in a garden, hidden in codekiln's Neovim only because all diagnostics are hidden | add to the plugin under the same option, pending Open Question 2 | [Converge-on-Well-Designed-Tool-Ecosystems](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Converge-on-Well-Designed-Tool-Ecosystems.md) |
| The Space local leader in codekiln's dotfiles | drop, in the dotfiles change | [Prefer Standards and Defaults](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Simplify___Prefer%20Standards%20and%20Defaults.md): nobody asked for it, and LazyVim's `\` is the default |
| A warning in `:checkhealth lsg` when the local leader equals the leader | add | [Make it Obvious](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Make%20it%20Obvious.md) |
| A check that no default key meets a LazyVim key | add | [Make the Right Thing Easy and the Wrong Thing Hard](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Make%20the%20Right%20Thing%20Easy%20and%20the%20Wrong%20Thing%20Hard.md) |
| The Markdown formatter block in the dotfiles' `lua/config/autocmds.lua` | stays in the dotfiles | [Prefer-Modular-Solutions](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Prefer-Modular-Solutions.md): the plugin's settings stop at the garden; the block covers Markdown outside one |
| The table border fix in codekiln's fork of render-markdown.nvim | stays out of the plugin; move upstream to render-markdown.nvim | [Minimize Surface Area](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Simplify___Minimize%20Surface%20Area.md): what a plain Markdown file shows wrong belongs to the renderer |

The dotfiles change holds the row for every other file of codekiln's Neovim config.

### Keep the keys under `<localleader>`

The keys stay as the `neovim-plugin` spec lists them. With LazyVim's leader keys they meet nothing, each has a mnemonic, and codekiln's dotfiles go back to LazyVim's `\`.

Regrouping the single-letter keys under prefixes, which Issue #1137 recommended, doesn't remove the overlap for a person who sets Space as local leader. Under Space, LazyVim and its extras use `u` for the ui menu, `t` for tests, `p` for yank history and `h` for Harpoon, so `\u`, `\t`, `\p` and `\h` land on LazyVim keys whether or not the priority keys go under a prefix. LazyVim's own extras for R and Octo have the same overlap with such a setting. Open Question 1 asks codekiln to confirm.

### `exclude_markdown_tools` uses the setting each tool documents

The option is on by default and covers both tools, because a person who wants one of them in a garden is rare enough to set it in their own config.

- **Marksman.** `setup` calls `vim.lsp.config("marksman", { root_dir = … })`. The function calls `on_dir` for no buffer in a garden. Outside a garden it calls `on_dir` with the root found from Marksman's `root_markers`, so Marksman starts where it does without the plugin. A server starts only when `on_dir` is called, so in a garden no Marksman process starts. `vim.lsp.config` is Neovim's own function, the one the plugin already uses for `lsg lsp`, and it works with or without LazyVim and nvim-lspconfig. The plugin still leaves nvim-lspconfig's spec alone.
- **markdownlint.** `lazy.lua` gains an optional spec for `mfussenegger/nvim-lint` that sets `opts.linters["markdownlint-cli2"].condition` to a function that is false for a file in a garden. This is LazyVim's documented setting. Outside LazyVim, nvim-lint ignores `condition`, and the guide says so.

The table in Context holds the reasons against the other ways. Detaching Marksman after it attaches would start it on every garden page.

When a person's config sets its own `root_dir` for Marksman, that function replaces the plugin's, because the later setting wins. Such a config calls `require("lsg").garden_root(bufnr)` and returns early when it gets a folder. `:checkhealth lsg` warns when Marksman is attached to a garden buffer, so the person can see that the plugin's setting was replaced.

### `garden_root` is public

`require("lsg").garden_root(bufnr)` returns the folder that holds `logseq/config.edn` at or above the buffer, or nil. It is the test the plugin uses to start `lsg lsp`, so another config asks the plugin and keeps no copy of the test. codekiln's dotfiles use it in the `root_dir` that keeps Marksman out of nested git worktrees.

### The health check names a setup that puts keys on LazyVim's menus

`:checkhealth lsg` warns when `vim.g.maplocalleader` equals `vim.g.mapleader`. The warning says that the plugin's `<localleader>` keys then share their first key with the `<leader>` menus, and names the `keys` option and LazyVim's default `\`. The plugin keeps following the person's `maplocalleader`; it changes no key for them.

Each warning also says how to fix the problem, so a person can act on it without looking anything up. codekiln asked for this: "sounds great. I like things that are user friendly like this. but be sure to not just warn but make it easy to solve, if possible." (codekiln, 2026-12-16, in chat with mn-kb-2026-12-15)

- The local leader warning's advice gives the line to add, `vim.g.maplocalleader = "\\"`, and the file LazyVim reads it from, `lua/config/options.lua`. It also gives the `keys` option entry that moves a single key, for a person who wants to keep Space.
- The Marksman warning's advice gives a `root_dir` function to paste into the person's Marksman config. The function calls `require("lsg").garden_root(bufnr)` and returns no root for a garden buffer. The advice also names `:lsp stop marksman`, which stops Marksman in the running session.
- The plugin never edits a person's config file. A health check reports and advises; the person applies the change.

### The LazyVim check tests the keys and the option

`mise run nvim:lazyvim-check` gains these checks:

- In a Markdown buffer outside a garden, where the plugin sets no key, `mapcheck` finds no mapping that equals, starts or extends a default key of the `Default keys in a garden buffer` table. The outline keys `<Tab>`, `<S-Tab>`, `<A-j>` and `<A-k>` are left out, because they replace LazyVim's keys on purpose.
- A garden page has a `logseq_gardener` client and no `marksman` client, and nvim-lint's `condition` for `markdownlint-cli2` is false for it.
- A Markdown file beside the garden has a `marksman` client.

The check gives Marksman a stand-in server that answers in the Neovim process and declares the capabilities that make LazyVim set its LSP keys, such as `<leader>ca`. It reads markdownlint's `condition` from nvim-lint's settings instead of running markdownlint. So the check tests LazyVim's real wiring with no tools to install. (Changed during implementation: the design first installed both tools with Mason. The stand-in needs no network or Node in CI, and it also lets the key check see LazyVim's LSP keys.)

## Risks / Trade-offs

- [The plugin changes when another plugin's server starts] → it uses the settings Neovim and LazyVim document for this, changes them only for garden buffers, and one option turns it off. Open Question 2 asks codekiln whether that is acceptable.
- [A config that sets its own Marksman `root_dir` loses the plugin's] → that config makes one call, to `garden_root`, and the health check reports Marksman in a garden buffer.
- [The plugin's `setup` must run before Neovim starts Marksman for a buffer] → the plugin loads at startup, as its install spec does today. A person who loads the plugin lazily gets Marksman on the first garden page; the guide says to keep the install spec as written.
- [Outside LazyVim, markdownlint still runs through nvim-lint] → the guide shows the line for a plain nvim-lint config.
- [The LazyVim check uses a stand-in Marksman, so it can miss a change in how the real Marksman starts] → the stand-in goes through `vim.lsp.config` and `vim.lsp.enable` like the real one, and the check tests only where it starts.
- [A person with Space as local leader still has the overlap] → the health check and the guide say so, and the `keys` option sets any key to another one.

## Migration Plan

Each step is a pull request under [Issue #841 · Ship lsg's Neovim setup with LazyVim defaults that install in a few lines](https://github.com/codekiln/logseq-gardener/issues/841):

- codekiln answers the Open Questions, and the artifacts change if an answer differs from the recommendation.
- The plugin gains the option, the function, the health warnings and the checks, and a release carries them.
- The dotfiles change `converge-nvim-on-lazyvim-defaults` removes the Space local leader at any time, and removes the dotfiles' own garden test for Marksman after that release.

To go back, a person sets `exclude_markdown_tools = false`.

## Open Questions

### 1 - With LazyVim's `\` restored in your dotfiles, should the plugin keep its keys as they are?

> Context from the drafting agent, for question 1.
>
> This answers the Decision that [Issue #1137 · Plugin keys under a Space local leader sit on LazyVim's leader groups](https://github.com/codekiln/logseq-gardener/issues/1137) asks for. The issue's options assumed the Space local leader was yours. It was set by an agent, and the dotfiles change removes it.
>
> What you would see on `logseq-gardener-docs/pages/lsg.md`:
>
> - **Keep the keys (recommended).** With `\`, `\a` sets priority A, `\t` sets the next task state, and `<Space>a`, `<Space>c`, `<Space>t` and `<Space>u` open LazyVim's menus as the book describes. A person who sets Space as local leader keeps today's overlap, and `:checkhealth lsg` tells them why.
> - **Group priority and task under prefixes.** With `\`, priority A becomes a two-letter key under a new prefix. A person with Space as local leader still has `<Space>u`, `<Space>t`, `<Space>p` and `<Space>h` on LazyVim's ui menu, test menu, yank history and Harpoon keys.
> - **Fall back to `\` when the local leader equals the leader.** The keys work for that person, but the plugin ignores a setting they made.
>
> I recommend keeping the keys: they meet nothing with LazyVim's defaults, LazyVim's R and Octo extras behave the same way under a Space local leader, and no regrouping removes the overlap.

> "sounds good." (codekiln, 2026-12-16, in chat with mn-kb-2026-12-15, on dropping `maplocalleader = " "`, returning to `\` and keeping every key under `<localleader>`)

### 2 - Should the plugin keep Marksman and markdownlint out of garden buffers, on by default?

> Context from the drafting agent, for question 2.
>
> This answers the Decision that [Issue #1143 · Keep Marksman and markdownlint out of garden buffers in lsg's Neovim plugin?](https://github.com/codekiln/logseq-gardener/issues/1143) asks for.
>
> What a LazyVim user with the Markdown extra would see on `logseq-gardener-docs/pages/lsg.md`:
>
> - **Yes, on by default (recommended).** Only `logseq_gardener` attaches. The page shows `lsg lsp`'s own diagnostics and nothing from Marksman or markdownlint. `README.md` at the repository root still gets Marksman and markdownlint. Your dotfiles drop their garden test for Marksman.
> - **No.** Marksman starts beside `lsg lsp` and reports "Link to non-existent document" for each link to a page without a file, and markdownlint reports Logseq's tabs and bullets. The guide tells each reader what to add to their config, and your dotfiles keep their test.
>
> The measurements behind this are from 2026-08-15 and 2026-12-04, cited in Context. I did not run them again for this design.
>
> The cost of yes is that the plugin sets when Marksman starts and when LazyVim's linter runs, in garden buffers only, which [My/Principle/Prefer-Modular-Solutions](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Prefer-Modular-Solutions.md) asks a module to avoid. It does so through `vim.lsp.config` and LazyVim's `condition` setting, and a person's own setting for either replaces the plugin's.
>
> I recommend yes: Marksman and `lsg lsp` both answering completion in one buffer is a fault for every reader, and one option turns the behaviour off.

> "ok, sounds good." (codekiln, 2026-12-16, in chat with mn-kb-2026-12-15, on `exclude_markdown_tools` on by default, with the Marksman garden test moved from the dotfiles into the plugin)
