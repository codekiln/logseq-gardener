## Context

[Issue #1419 · lsg lsp holds about 440 MB per Neovim on logseq-encode-garden](https://github.com/codekiln/logseq-gardener/issues/1419) recorded one Neovim running two `lsg lsp` processes "for the same worktree". Its table lists each Neovim's working folder, not the root each server serves. A Neovim serves any garden whose file it opens: on 2026-12-29 a Neovim whose working folder is the dotfiles repository ran an `lsg lsp` for logseq-encode-garden, because an agent opened a garden page in it. The two processes in #1419 were about the same size, 69 MB and 65 MB, the size of logseq-garden. The evidence supports this explanation: the agent in the `memory-hill-climb` worktree opened a page of logseq-garden's main checkout, and the Neovim correctly started a second server for that second garden. The worktree is gone, so this can't be confirmed.

Reproduced in Neovim 0.13.0 with the plugin from this checkout, none of the paths the issue lists gives a second client for one garden:

- Neovim resolves symbolic links in a buffer's folder, so a page opened through a link has the real path, and the root matches.
- `:lsp restart` stops the old client; its `lsg lsp` exits on `shutdown` and `exit`.
- A change to `logseq/config.edn` reloads the running server; no client restarts.

One path the plugin itself controls does give a second client: the garden start screen calls `vim.lsp.start` with a root string it builds, and a root given through a link differs from the root a page gives, so `vim.lsp.start` doesn't reuse the running client. The start screen reads Neovim's working folder, which Neovim keeps as a real path, so this does not happen today. It would as soon as any caller passes a path that isn't real.

The change does not decide which pages `lsg` knows, so the page cases in `.rulesync/rules/logseq-parity.md` do not apply.

## Goals / Non-Goals

**Goals:**

- One client per garden in a Neovim, by construction rather than by relying on Neovim resolving buffer paths.
- A check in CI that fails when one Neovim has two clients for one garden, or a restart leaves a process behind.
- A warning in `:checkhealth lsg` so a person who sees two servers can find out which and stop one.

**Non-Goals:**

- Sharing one `lsg lsp` between Neovims, or between a worktree and its checkout. [Issue #1936 · Plan one lsg lsp shared by every Neovim on a garden](https://github.com/codekiln/logseq-gardener/issues/1936) plans that.

## Decisions

**Resolve the root once, where a client starts.** `server.lsp_root(source)` returns `garden_root(source)` passed through `vim.uv.fs_realpath`. The `root_dir` function and the start screen's `client(root)` both use it. `garden_root` stays as it is, because blink.cmp calls it several times per keystroke ([Issue #1294](https://github.com/codekiln/logseq-gardener/issues/1294)), and a client starts far less often. The alternative, resolving inside `garden_root`, adds a system call to each keystroke for no gain there.

**Treat a worktree and its checkout as two gardens.** They hold different files, so one index can't answer for both. Serving the checkout's buffers from the worktree's index would show links and pages that are not in the file the person edits.

**Warn in `:checkhealth lsg`, and check in `mise run lsp:nvim-check`.** `server.duplicates()` groups the running clients by the real path of their root. The health check reports each group of two or more, and the Neovim check fails on any group. The advice names the newer client, since the older one has every buffer that opened first.

## Risks / Trade-offs

- [A person who opened the garden through a link sees the real path in `:LspInfo`] → `:checkhealth vim.lsp` (`:LspInfo`) now shows the real path. The server already reports the real path in `lsg/status`, so the two agree.
- [The cause in #1419 stays unconfirmed] → The check and the health warning catch a second client from any cause, and the issue gets a comment with what was tried.
