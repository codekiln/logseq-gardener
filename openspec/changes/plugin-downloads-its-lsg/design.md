## Context

### The problem and the options weighed

The plugin's Lua and `lsg lsp` ship in the same release tag, and a new plugin often calls a server command, or reads a server capability, that only the same release has. Today a reader installs the two separately: lazy.nvim installs the plugin at the newest tag (`version = "*"`), and mise installs `lsg` ([lsg/How-To/Edit-a-Logseq-Graph-in-Neovim](../../../logseq-gardener-docs/pages/lsg___How-To___Edit-a-Logseq-Graph-in-Neovim.md)). `:checkhealth lsg` warns when `lsg` is older than the plugin, and that is all.

codekiln's dotfiles keep the two on one release with their own code: `lua/plugins/logseq-gardener.lua` loads the plugin as a local plugin from `~/.local/share/nvim/lsg-plugin/current`, and the `lsg:update` task, on a 15-minute timer, checks the plugin out at the tag of the `lsg` mise installed. A reader without those dotfiles has none of it. [Goals for work on lsg](../../../.rulesync/rules/goals.md) says: "When a feature only works well for codekiln because of code in codekiln's dotfiles, change `lsg`'s defaults so the dotfiles code can go."

The options:

| Option | What the reader does to update | Trade-off |
|---|---|---|
| Keep the health warning | `:Lazy` `U`, then update `lsg` with mise, in either order | Nothing to build. The two drift whenever the reader forgets one step. |
| The plugin follows the `lsg` on `PATH` (the dotfiles' way) | Update `lsg`; the plugin follows | Needs a timer and a checkout outside lazy.nvim; lazy.nvim's own update no longer applies to the plugin. |
| The plugin runs `mise install` for its tag | `:Lazy` `U` | Needs mise, which many LazyVim users don't run, and changes the reader's mise setup from inside Neovim. |
| **The plugin downloads the prebuilt `lsg` of its own tag (chosen)** | `:Lazy` `U` | The plugin carries a downloader and needs `curl`, `tar` and a checksum program. |

The chosen option is what blink.cmp, which LazyVim installs by default, does for its Rust fuzzy matcher. Its `lua/blink/cmp/fuzzy/download/` reads the plugin's own git tag, downloads `<triple><ext>` and `<triple><ext>.sha256` from `https://github.com/saghen/blink.cmp/releases/download/<tag>/`, checks the checksum, and prefers a library built in the plugin's own `target/release/`. Its install guide asks for `version = '1.*'` so the plugin sits on a tag. A LazyVim user already updates blink.cmp's binary with `:Lazy` `U` without knowing it.

What remains unproven: lsg's release workflow pushes the tag before it uploads the archives, so for some minutes a new tag has no archive to download; the design below falls back for that case, and the window's length depends on the release workflow, not on this change. No one has run the download on macOS or Windows yet; CI covers Linux.

### What a release holds

cargo-dist publishes, for each tag `vX.Y.Z`, `logseq-gardener-<target>.tar.xz` (`.zip` on Windows) with a `.sha256` beside it, for the targets in `dist-workspace.toml`: `aarch64-apple-darwin`, `x86_64-apple-darwin`, `x86_64-unknown-linux-gnu` and `x86_64-pc-windows-msvc`. A `.tar.xz` holds the folder `logseq-gardener-<target>/` with `lsg` and the docs; the Windows `.zip` holds `lsg.exe` and the docs at its root, with no folder. The plugin looks in both places. `Cargo.toml` at the tag holds `version = "X.Y.Z"`, which the requirement "Release the plugin with lsg" guarantees.

## Goals / Non-Goals

**Goals:**

- `:Lazy` then `U` updates the plugin and the `lsg` it runs to the same release, for every reader, with the install spec unchanged.
- A reader who wants another `lsg`, such as one built from source or installed with mise, says so with the `cmd` option.
- `:checkhealth lsg` says which `lsg` runs and why.
- codekiln's dotfiles can drop their local-plugin loading and the plugin checkout in `lsg:update`.

**Non-Goals:**

- Prebuilt `lsg` for Linux on ARM and for musl-based Linux. These platforms would need new targets in `dist-workspace.toml`; until then they run the `lsg` on `PATH`.
- Checking GitHub's build attestations for each archive, which would show that lsg's own workflow built the archive.
- Restarting a running Neovim onto the new release after `:Lazy` `U`. codekiln's dotfiles keep doing that with `nvim:restart-stale`.

## Decisions

### 1. The plugin runs the `lsg` of its own release, downloaded from that release

The plugin downloads the archive for its release and platform from `https://github.com/codekiln/logseq-gardener/releases/download/vX.Y.Z/`, rather than asking mise or the reader. It follows the convention a LazyVim user already has from blink.cmp, so `:Lazy` `U` keeps meaning "update this plugin, all of it" ([My/Principle/Converge-on-Well-Designed-Tool-Ecosystems](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Converge-on-Well-Designed-Tool-Ecosystems.md): "I work inside the ecosystem such a tool is built for, so its parts tie together"). The reader needs no setting for it ([My/Principle/Simplify/Prefer Standards and Defaults](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Simplify___Prefer%20Standards%20and%20Defaults.md)), and the install spec stays the one line it is.

Alternative: run `mise install github:codekiln/logseq-gardener@X.Y.Z`. Rejected, because it works only for readers who use mise, and it writes the reader's global mise lockfile from inside Neovim.

### 2. The plugin's release is the `version` in its `Cargo.toml`

The plugin reads its release from `Cargo.toml` in its own folder, as `:checkhealth lsg` already does, rather than from `git describe` as blink.cmp does. `Cargo.toml` is there however the plugin was installed: lazy.nvim, `vim.pack`, or a copy without `.git`. On a commit between releases, such as a reader on `branch = "main"`, `Cargo.toml` names the last release, so the plugin runs that release's `lsg`, a few commits behind its Lua. That is as close as a prebuilt `lsg` can get.

### 3. Which `lsg` runs

`setup` chooses the command once, in this order, and the first that applies wins:

1. **The `cmd` option**, when the reader set it. The reader said what to run ([My/Principle/Explicit is better than Implicit](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Explicit%20is%20better%20than%20Implicit.md)).
2. **`target/release/lsg` in the plugin's folder**, when it exists. That is a build of the same checkout: a contributor's worktree, which `mise run nvim:try` and the CI checks load, or a reader who set `build = "cargo build --release"`. blink.cmp gives its own `target/release/` the same place.
3. **The downloaded `lsg` of the plugin's release**, at `stdpath("data")/lsg/bin/vX.Y.Z/lsg`.
4. **The `lsg` on `PATH`**, when the platform has no prebuilt `lsg` or the download failed. If `PATH` has none either, the newest `lsg` already downloaded for an earlier release.

A `lsg` that mise put on `PATH` therefore no longer decides what the plugin runs; it stays the reader's command-line tool. This is the point of the change: the plugin and its server come from one place. A reader who wants mise's `lsg` in Neovim sets `cmd = { "lsg", "lsp" }`.

The option `cmd` keeps its meaning and its name; only its default changes, from `{ "lsg", "lsp" }` to unset. `lsg preview` keeps deriving its command from the chosen command, as it does today.

Alternative: a `download = false` option, as blink.cmp has. Rejected: setting `cmd` already says "run this one and download nothing", and a second option for the same choice adds surface ([My/Principle/Simplify/Minimize Surface Area](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Simplify___Minimize%20Surface%20Area.md)).

### 4. When the download runs

- **lazy.nvim**: the plugin ships `build.lua` at its root. lazy.nvim runs a plugin's `build.lua` after each install and update when the spec names no `build` ([lazy.nvim's docs, Building](https://lazy.folke.io/developers#building)), so `:Lazy` `U` downloads the new release's `lsg` before Neovim next starts. The build yields once with its message, which lazy.nvim's docs describe as the way to show progress, then suspends its lazy.nvim task until the download calls back, so Neovim goes on and lazy.nvim doesn't resume the build on each pass of its loop. It fails the build with the reason when the download fails, so lazy.nvim's window shows it.
- **Any plugin manager, and a failed build**: when `setup` finds no `lsg` for the release in step 3 and the platform has a prebuilt one, it downloads it in the background, says so with `vim.notify`, and starts the server when the download ends. Until then no `lsg lsp` runs, so a page opened in those seconds gets its client when the download ends: `vim.lsp.enable` attaches to buffers already open. When the download fails, `setup` falls back as step 4 says and warns once, naming `:checkhealth lsg`. Each new Neovim tries again, so a reader who was offline gets the release's `lsg` the next time they start Neovim online.

This also covers the minutes after a tag is pushed and before its archives are uploaded: the build fails, Neovim falls back, and a later start downloads the archive.

### 5. Where the download goes, and how many stay

Each release goes in its own folder, `stdpath("data")/lsg/bin/vX.Y.Z/`. The download is unpacked into a temporary folder beside it and renamed into place, so two Neovims downloading at once never see half a binary, and a running `lsg` is never overwritten; macOS can kill a process whose binary is changed in place, which is why blink.cmp writes to a temporary file and renames it. A temporary folder that a Neovim left behind when it quit mid-download is removed after a day. After a download, the plugin removes the release folders other than the two newest, so a Neovim still running the previous release keeps its `lsg` if its server restarts. The folder sits beside `stdpath("data")/lsg/docs`, the book's copy, so the plugin's files share one folder, and a plugin manager that deletes and reinstalls the plugin's folder keeps the download.

### 6. The checksum

The plugin downloads the archive's `.sha256` from the same release and refuses an archive whose SHA-256 differs, using `sha256sum`, `shasum -a 256` or `certutil`, whichever the platform has. With none of them, the download fails rather than running an unchecked binary ([My/Principle/Make the Right Thing Easy and the Wrong Thing Hard](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Make%20the%20Right%20Thing%20Easy%20and%20the%20Wrong%20Thing%20Hard.md)). This catches a broken or cut-off download. It does not protect against a release whose archive and checksum were both replaced, because both come from the same place; blink.cmp accepts the same limit. The non-goal on attestations is the next step if that matters.

### 7. Platforms without a prebuilt `lsg`

The plugin maps Neovim's `jit.os` and `jit.arch` to a cargo-dist target: Linux x64 to `x86_64-unknown-linux-gnu`, macOS ARM and x64 to the two Apple targets, Windows x64 to `x86_64-pc-windows-msvc`. A musl-based Linux, such as Alpine, can't run the glibc build, so the plugin treats it as having no download, as it does any other platform; the plugin runs the `lsg` on `PATH`, and `:checkhealth lsg` says the platform has no prebuilt `lsg` and how to install one, naming mise and `cargo install`.

### 8. What `:checkhealth lsg` says

The report names the `lsg` the plugin runs, where it came from (the `cmd` option, the plugin's own build, the release download, or `PATH`), its path and its version. It warns when that version differs from the plugin's, in either direction, since either way a command can be missing; for the `cmd` option and `PATH` it advises removing `cmd` or updating that `lsg`. It errors when no `lsg` can run at all. While a download runs, it says so. When the `lsg` on `PATH` is a different version from the one the plugin runs, it says so as information, so a reader who updated mise's `lsg` knows why Neovim didn't change.

### 9. What the docs say

The install guide's prerequisites drop "`lsg` on your `PATH`" for Neovim, and step 1 says the plugin downloads the `lsg` of its release and that `:Lazy` then `U` updates both. Installing `lsg` with mise stays the way to get the command line. The book's first lesson says the same in the book's voice. `:help lsg` describes the new `cmd` default and the order.

## Risks / Trade-offs

- [A new tag has no archives for some minutes] → The build fails with the reason; Neovim falls back to the `lsg` on `PATH` or the previous download, and the next start downloads the archive.
- [The network hangs] → curl gives up when it can't connect within seconds or the download stalls, and Neovim falls back.
- [`curl`, `tar` or a checksum program is missing] → The download fails with the missing program's name, and Neovim falls back. LazyVim already needs `curl` for blink.cmp's download, and Windows 10 and later ship `curl.exe` and `tar.exe`. On Windows the plugin runs the `tar.exe` in `System32`, since Git for Windows' GNU tar can come first on `PATH` and can't read a `.zip`.
- [GNU `tar` without `xz`] → The download fails naming `tar`; `:checkhealth lsg` shows the error. Most Linux systems ship `xz`.
- [A reader relied on mise's `lsg` running in Neovim, such as a newer `lsg` than the plugin] → Behaviour changes after the update. The changelog and the install guide say to set `cmd = { "lsg", "lsp" }` to keep it.
- [Downloads take space] → Two releases stay; older ones are removed.

## Migration Plan

Nothing for a reader to do: the next `:Lazy` `U` installs the release with `build.lua`, which downloads its `lsg`. codekiln's dotfiles load the plugin as a local plugin, which lazy.nvim never builds, so they get the download from `setup` until the dotfiles drop the local plugin in a separate change. To roll back, a reader pins the plugin to an earlier tag, or sets `cmd`.

## Resolved Questions

### 1 - Which `lsg` wins when mise has also installed one?

The plugin's own download, as decision 3 says; `cmd` brings mise's back.

### 2 - What happens on a platform without a prebuilt release?

The plugin runs the `lsg` on `PATH`, as decision 7 says.

### 3 - What happens offline?

The plugin runs the `lsg` it already has, or the one on `PATH`, and tries the download again at the next start, as decision 4 says.

### 4 - What do the install guide and the book's setup lesson say afterwards?

That the plugin brings its own `lsg`, and mise installs `lsg` for the command line, as decision 9 says.

### 5 - Do codekiln's principles cover every decision?

Not all. These decisions rest on judgement rather than a principle codekiln has written, and are listed in the pull request so codekiln can decide whether to write one:

- **Trusting a download** (decision 6): no principle says how much checking a tool's own download needs, such as a checksum from the same release against a pinned checksum like mise's lockfile.
- **Two installs of one tool** (decision 3): no principle says which copy wins when a plugin brings its own copy of a program the reader also installs. The decision follows goals.md's "work well with no configuration" and Converge-on-Well-Designed-Tool-Ecosystems, which point the same way here but don't address it.
- **Network use when the editor starts** (decision 4): [My/Principle/CLI/Centricity/Offline Tools](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___CLI___Centricity___Offline%20Tools.md) is about man pages and source code at hand, and says nothing about a tool that reaches the network on its own.
