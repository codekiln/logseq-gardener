## Why

codekiln wants a person whose preferences match theirs to get a working garden editor from one install, and wants their own Neovim config to stay close to LazyVim's defaults. lsg's Neovim plugin falls short of that in a garden. LazyVim's Markdown extra starts a second language server, Marksman, and a linter, markdownlint, and both report Logseq's own format as errors; only code in codekiln's dotfiles keeps Marksman out ([Issue #1143](https://github.com/codekiln/logseq-gardener/issues/1143)). The plugin's keys also sat on LazyVim's menus, because codekiln's local leader was set to Space, a setting codekiln says they never asked for ([Issue #1137](https://github.com/codekiln/logseq-gardener/issues/1137)). Each gap can be closed in every reader's config or once in the plugin. This change closes them in the plugin and keeps the keys, and the design's Context compares the other options.

## What Changes

This change is half of a joint design. The other half is the OpenSpec change `converge-nvim-on-lazyvim-defaults` in [codekiln/dotfiles](https://github.com/codekiln/dotfiles), which decides every customization in codekiln's Neovim config and removes the Space local leader.

- Add the option `exclude_markdown_tools`, on by default. In a garden buffer Marksman doesn't start and LazyVim's `markdownlint-cli2` linter doesn't run. A Markdown file outside a garden keeps both.
- Add `require("lsg").garden_root(bufnr)`, so a config that sets its own Marksman `root_dir` can ask the plugin whether a buffer is in a garden.
- `:checkhealth lsg` warns when `maplocalleader` equals `mapleader`, and when Marksman is attached to a garden buffer.
- Keep `<localleader>` and every default key. `mise run nvim:lazyvim-check` gains a check that no default key meets a LazyVim key under LazyVim's own leader keys, and checks for the option above.
- The Neovim guide and the cheat sheet describe the option and say what to expect when the local leader equals the leader.

The option and the keys wait on codekiln: the design's Open Questions hold the decisions that [Issue #1137](https://github.com/codekiln/logseq-gardener/issues/1137) and [Issue #1143](https://github.com/codekiln/logseq-gardener/issues/1143) ask for, each with a recommendation.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `neovim-plugin`: adds the `exclude_markdown_tools` option, the `garden_root` function and a requirement that default keys meet no LazyVim key; the health check and the LazyVim check each gain cases.

## Impact

- `lua/lsg/`: a new option in `init.lua`, Marksman's `root_dir` in `server.lua`, two warnings in `health.lua`, and a small module the linter spec calls.
- `lazy.lua`: an optional spec for `mfussenegger/nvim-lint`.
- `tests/nvim/lazyvim.lua` and `.mise/tasks/nvim/lazyvim-check`: the new checks. The check needs Marksman and `markdownlint-cli2` installed where it runs.
- `logseq-gardener-docs/pages/`: the Neovim guide, the cheat sheet and a journal entry.
- codekiln's dotfiles drop their own garden test for Marksman once a release carries the option.

## Citations

- [My/Principle/Converge-on-Well-Designed-Tool-Ecosystems](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Converge-on-Well-Designed-Tool-Ecosystems.md): the plugin ships codekiln's setup as defaults, and its keys fit LazyVim.
- [My/Principle/Simplify/Prefer Standards and Defaults](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Simplify___Prefer%20Standards%20and%20Defaults.md): the keys follow LazyVim's own leader keys and its convention for keys that belong to one kind of file.
- [My/Principle/Prefer-Modular-Solutions](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Prefer-Modular-Solutions.md): the plugin reaches Marksman and markdownlint only through the settings Neovim and LazyVim document for that purpose, and one option turns the behaviour off.
- [My/Principle/Make it Obvious](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Make%20it%20Obvious.md): the health check says when a setting puts the plugin's keys on LazyVim's menus.
