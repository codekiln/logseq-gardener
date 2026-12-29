## Why

`lsg`'s Neovim plugin is Lua that calls the `lsg` program, and the two change together in each release. A reader updates them in two places, the plugin through lazy.nvim and `lsg` through mise, and nothing keeps them on the same release while `lsg` releases several times a day. A plugin ahead of its server calls commands the server lacks. codekiln keeps them in step with code in their dotfiles, which other readers don't have ([Issue #1666](https://github.com/codekiln/logseq-gardener/issues/1666)). LazyVim users already know one answer: blink.cmp downloads the prebuilt binary of its own release tag and checks its checksum, so `:Lazy` then `U` updates both. The other choices were to keep the warning in `:checkhealth lsg`, or to have the plugin run `mise`, which not every reader uses. Design's Context compares them and says what is still unproven.

## What Changes

- The plugin downloads the prebuilt `lsg` of its own release from the GitHub release, checks it against the release's SHA-256 checksum, and starts that `lsg` for `lsg lsp` and `lsg preview`. lazy.nvim runs the download as the plugin's build step when it installs or updates the plugin, through a `build.lua` file, so `:Lazy` then `U` updates the plugin and `lsg` together. Any other plugin manager gets the same download when `setup` runs and finds no `lsg` for the release.
- The option `cmd` no longer defaults to `{ "lsg", "lsp" }`: left unset, the plugin chooses the `lsg` to run. Setting `cmd` still runs that command, which is how a reader keeps a `lsg` they installed another way.
- An `lsg` built in the plugin's own folder, `target/release/lsg`, wins over the download, so a checkout of the repository runs its own build.
- When the platform has no prebuilt `lsg`, or the download fails, the plugin runs the `lsg` on `PATH` and says why.
- `:checkhealth lsg` says which `lsg` the plugin runs, where it came from and its version, and warns when that version differs from the plugin's.
- The install guide, the book's first lesson and `:help lsg` say that the plugin brings its own `lsg`, and that mise installs `lsg` for the command line.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `neovim-plugin`: the plugin chooses and downloads the `lsg` it runs; the install, server start and health check requirements change to match.

## Impact

- New `lua/lsg/release.lua` and `build.lua`; changes to `lua/lsg/init.lua`, `lua/lsg/server.lua`, `lua/lsg/preview.lua` and `lua/lsg/health.lua`.
- The plugin now needs `curl` and `tar` to download, and `sha256sum`, `shasum` or `certutil` to check the checksum.
- Downloads go to `stdpath("data")/lsg/bin/`, beside the book's copy in `stdpath("data")/lsg/`.
- Docs: `lsg/How-To/Edit-a-Logseq-Graph-in-Neovim`, the book's first lesson, `doc/lsg.txt`.
- codekiln's dotfiles can drop their local-plugin loading and the plugin checkout in `lsg:update` once this releases; that is a separate change in the dotfiles.

## Citations

- [My/Principle/Simplify/Prefer Standards and Defaults](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Simplify___Prefer%20Standards%20and%20Defaults.md)
- [My/Principle/Converge-on-Well-Designed-Tool-Ecosystems](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Converge-on-Well-Designed-Tool-Ecosystems.md)
- [My/Principle/Simplify/Minimize Surface Area](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Simplify___Minimize%20Surface%20Area.md)
- [My/Principle/Make the Right Thing Easy and the Wrong Thing Hard](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Make%20the%20Right%20Thing%20Easy%20and%20the%20Wrong%20Thing%20Hard.md)
- [My/Principle/Explicit is better than Implicit](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Explicit%20is%20better%20than%20Implicit.md)
- [Goals for work on lsg](../../../.rulesync/rules/goals.md): "A feature should work well with no configuration."
