## 1. Choose and download the release's lsg

- [x] 1.1 Add `lua/lsg/release.lua`: the plugin's version from `Cargo.toml`, the cargo-dist target for the platform, the release folder under `stdpath("data")/lsg/bin/`, and the choice of command in the order design decision 3 gives
- [x] 1.2 Add the download to `lua/lsg/release.lua`: `curl` the archive and its `.sha256`, check the SHA-256, unpack `lsg` into a temporary folder, rename it to `vX.Y.Z`, keep the two newest release folders
- [x] 1.3 Add `build.lua` at the root, which runs the download and yields to lazy.nvim while it waits, and fails with the reason
- [x] 1.4 Change `setup` so `cmd` defaults to unset, chooses the command, and when a download is needed runs it in the background and enables the server when it ends, falling back with one warning when it fails
- [x] 1.5 Move `plugin_version` out of `lua/lsg/health.lua` into `lua/lsg/release.lua`, and keep `lua/lsg/preview.lua` deriving `lsg preview` from the chosen command

## 2. Health check

- [x] 2.1 Report the `lsg` the plugin runs, where it came from, its path and version; warn when it differs from the plugin; report a running or failed download, a platform without a prebuilt `lsg`, and a different `lsg` on `PATH`

## 3. Tests

- [x] 3.1 Add `tests/nvim/release.lua`, run by `mise run lsp:nvim-check`: a fake release served from a `file://` folder; the download leaves `bin/vX.Y.Z/lsg`; a wrong checksum leaves nothing; older folders are pruned to two; the choice order for `cmd`, a plugin build, a download and `PATH`; `build.lua` downloads under a coroutine
- [x] 3.2 Keep `tests/nvim/defaults.lua`'s health check passing with the plugin's own build

## 4. Docs

- [x] 4.1 Update `lsg/How-To/Edit-a-Logseq-Graph-in-Neovim`: prerequisites, step 1, step 2's health check, step 4's `cmd` and troubleshooting
- [x] 4.2 Update the book's first lesson, where it says the plugin needs the `lsg` mise installed
- [x] 4.3 Regenerate `doc/lsg.txt` with `mise run nvim:help` for `cmd`'s new default, and keep `cmd` in the help when it has no default
- [x] 4.4 Add the docs journal entry

## 5. Try it

- [x] 5.1 Try the download in LazyVim with `mise run nvim:try`, and a fresh profile whose plugin has no `target/release/lsg`
