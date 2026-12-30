## Why

Each Neovim starts its own `lsg preview` server the first time `\v` runs for a garden, and each server prepares the whole garden. Two Neovims previewing pages of logseq-encode-garden hold two prepared copies of it. codekiln asked for the third milestone of [Issue #1319 · Epic: live preview of the current page in a browser](https://github.com/codekiln/logseq-gardener/issues/1319) in these words: "Two LazyVim sessions in two tmux panes, open to the same garden and previewing different pages, share the same computational resources: one shared server per garden." [Issue #1331](https://github.com/codekiln/logseq-gardener/issues/1331) tracks it.

The plan for one shared `lsg lsp` ([PR #1975](https://github.com/codekiln/logseq-gardener/pull/1975), `openspec/changes/share-lsg-lsp-between-editors`) already settles how an editor finds a garden's server, starts it and lets it go. The preview follows the same rules, so a person learns them once, and a garden's two servers sit side by side in one folder.

## What Changes

- `lsg preview` connects to the garden's shared preview server through a Unix socket, and starts the server when none answers. It still prints the address on its first line, passes each saved file it reads on standard input to the server, and prints the server's messages on stderr. Neovim, and a person running `lsg preview` in a terminal, need no new setting.
- The socket sits beside the shared `lsg lsp`'s socket and has the same key, made from the garden's folder and the `lsg` build.
- The server exits 60 seconds after its last `lsg preview` leaves. A browser tab alone does not keep it running.
- `lsg preview --alone`, and `--port N`, serve the garden in this process, as `lsg preview` does today. Windows always serves alone.
- The preview How To and `lsg preview help` say that editors on one garden share one server.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `live-page-preview`: `lsg preview` shares one server for each garden and build of `lsg`, the server's lifetime follows its editors, and `--alone` serves in one process.

## Impact

- `src/preview/shared.rs`, new: the socket's folder, key and lock, the client that connects or starts the server, and the server's sessions and idle exit. `src/preview.rs` sends the server's messages to every session.
- `src/cli.rs` and `src/help.rs`: `--alone` and the hidden flag that runs the shared server.
- `Cargo.toml`: `libc` on Unix, for `flock`, `setsid` and the user id, as `crates/logseq-gardener-lsp` uses it.
- `tests/preview.rs`: every test runs through a shared server in a socket folder of its own; new tests cover two clients on one garden, the idle exit and `--alone`.
- `logseq-gardener-docs/pages/lsg___How-To___Preview-a-Page-in-a-Browser.md` and the docs journal.
- `lua/lsg/preview.lua` still starts `lsg preview --graph ROOT` once for each garden in a Neovim and stops it when Neovim exits. Its message when the preview stops now names the error.
- `.mise/tasks/lsp/nvim-check`: a socket folder of the run's own and a short idle wait, so the check leaves no server running.
