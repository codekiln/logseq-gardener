## Context

### How the preview runs today

`lsg preview --graph ROOT` binds a port on `127.0.0.1`, prints its address on the first line of stdout, and prepares the garden on a thread of its own. Each line of standard input names a file an editor saved, so the server renders that page at once instead of waiting for its file watcher. The server runs until it is killed.

`lua/lsg/preview.lua` starts one `lsg preview --graph ROOT` for each garden the first time `:Lsg preview` (`\v`) runs in a Neovim, writes the path of each buffer it writes to the server's standard input, and kills the server when Neovim exits. Two Neovims on one garden each start a server, and each server holds a prepared copy of the garden. On 2026-12-30, with two LazyVims previewing different pages of a copy of logseq-encode-garden, the shared server's memory footprint was 1,384 MB, as `footprint` on macOS reports it, and each `lsg preview` client's was under 2 MB. Before this change each LazyVim's server held its own copy of that size.

### The shared `lsg lsp` plan

`openspec/changes/share-lsg-lsp-between-editors`, planned in [PR #1975](https://github.com/codekiln/logseq-gardener/pull/1975) and built in [PR #1981](https://github.com/codekiln/logseq-gardener/pull/1981), makes `lsg lsp` a relay to one server for each garden:

- the socket is `lsg-<version>-<key>.sock` in `$XDG_RUNTIME_DIR/lsg/`, or `lsg-<uid>/` in the system's temporary folder, a folder only its user can open;
- `<key>` is the 64-bit FNV-1a hash of the garden root's real path and the real path of the running `lsg`;
- a relay that finds no server takes a lock on a file beside the socket, looks again, and starts the server in a new session (`setsid`), waiting up to 10 seconds for it to listen;
- the relay sends one line naming the root and the executable, and the server answers `ok`, or `other` after a hash collision;
- the server exits 60 seconds after its last session ends, or once its sessions end after its socket file is removed or replaced;
- `--alone` serves in one process, tests point `XDG_RUNTIME_DIR` at a folder of their own, and Windows always serves alone.

## Goals / Non-Goals

**Goals:**

- Every editor that previews one garden, under one user, with one build of `lsg`, uses one prepared copy of the garden.
- A page one editor saves reloads in every browser tab that shows it, whichever editor opened the tab.
- The preview's server is found, started and stopped by the same rules as the shared `lsg lsp`, so the two plans read as one design.
- Neovim's `:Lsg preview` and a person's `lsg preview` in a terminal need no new setting.

**Non-Goals:**

- Serve the preview from the shared `lsg lsp` process. The preview's prepared site and the language server's index are different data, and the preview runs without an editor's language server, such as from a terminal. One process would save the second process's own memory, a few megabytes, and not the prepared copy, which is the cost this change removes.
- Share one preview between a garden and its worktrees. A worktree holds its own files, as the shared `lsg lsp` plan decided.

## Decisions

### `lsg preview` connects each editor to the garden's server

`lsg preview` finds the garden root as today, and then acts as a client of the garden's shared preview server. It connects to the server's Unix socket and sends one line naming the root and its executable. The server answers `ok ADDRESS` or `other`. The client prints the address as its first line on stdout, exactly as `lsg preview` prints it today, so the plugin opens the page as soon as it reads the line. The client then sends each line it reads on standard input to the server, and prints each line the server sends on stderr. When standard input ends and is not a terminal, the editor has gone, even if it could not stop the client, as after a crash, so the client ends its session and exits with status 0. Otherwise a crashed Neovim's client would keep the shared server, and its prepared garden, running for good. When a terminal's input ends, the client keeps the session until the person stops it. When the server closes the socket, the client prints the server's last message and exits with status 1, so the plugin's message, "Lsg preview stopped", names the reason.

The client waits up to 5 seconds for the server's answer, so a server that has stopped answering cannot hold every new editor. When no server answers, the client starts one under the lock, the way the `lsg lsp` relay does: its own executable in a hidden mode, `lsg preview --serve-garden ROOT`, in a new session, with standard input and output closed. The server binds the socket, then the port, and then prepares the garden, so a client gets the address before the garden is ready, and the browser's request waits for the preparation, as it waits today. When the server cannot start, or answers `other`, the client serves the garden alone in its own process and says why on stderr.

The server sends each message it prints, such as `prepared 11629 pages in 9000 ms` or `left out README: ...`, to every connected client, which prints it on stderr. A person who runs `lsg preview` in a terminal sees what they see today. The server gives each client a second to take a message and then forgets the client, so a Neovim suspended with Ctrl-Z, which stops reading, never holds the server up.

Alternatives considered:

- A state file under `$XDG_STATE_HOME/lsg/preview/` with the address and the process id, checked with `GET /_lsg/revision`, as the issue suggested. The server could not tell when its editors leave, so it would either run forever or stop while another editor uses it, and a process id in a file can name another program after a restart. A socket closes when its process ends, and each connection is an editor. Rejected for [My/Principle/Make Illegal States Unrepresentable](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Make%20Illegal%20States%20Unrepresentable.md): a server that has gone no longer answers on its socket, so a client can tell, and a socket file it leaves behind is replaced under the lock.
- The Neovim plugin finds and starts the shared server itself. Only Neovim would share, and the plugin would need its own lock and fallback. Rejected for [My/Principle/Simplify/Create Uniform Interfaces](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Simplify___Create%20Uniform%20Interfaces.md), as the `lsg lsp` plan rejected it.

### A garden's preview socket sits beside its language server's socket

The preview socket is `lsg-<version>-<key>.preview`, in the same folder as the shared `lsg lsp`'s `lsg-<version>-<key>.sock`, with the same key. A person listing the folder sees each garden's two servers under one name. The lock is `lsg-<version>-<key>.preview.lock`, apart from the language server's lock, so starting one server never waits on the other.

The `.preview` ending keeps the path as short as the language server's. macOS limits a socket's path to 104 bytes, and a test's socket folder inside the system's temporary folder comes close to it.

This change copies the shared `lsg lsp`'s folder, key and lock code into the `lsg` binary, because PR #1981 is still open. Once both merge, [Issue #1984](https://github.com/codekiln/logseq-gardener/issues/1984) moves that code into one module both servers use.

### The server exits 60 seconds after its last editor leaves

A session is one connected `lsg preview`. A new server waits at least 10 seconds for its first session, the time the client that started it waits for it to listen. When the last session ends, the server waits 60 seconds, or the seconds `LSG_PREVIEW_IDLE_EXIT_SECONDS` names, and exits unless a session connects meanwhile. The wait covers closing one Neovim before opening another, and `lsg:restart-nvims`, each of which would otherwise prepare the garden again. A browser tab does not count: the server exists for its editors, and a tab left open after every editor closes would otherwise hold the prepared copy for good. A tab whose server has exited shows the browser's connection error on its next reload, and the next `\v` starts a server again.

When the server finds that its socket file is gone or belongs to another server, it stops accepting sessions and exits once its sessions end, so a removed socket never leaves a server nobody can reach.

### Every session's saves go to the one server

The server reads each session's lines as it read its own standard input: each names a saved file. A save from any editor renders the page from its new text and wakes every tab waiting on that page, so two editors on one page both see the change.

### An editor that joins sees the server's latest messages

The server sends each session its messages, such as a file it left out or a failed preparation, and it keeps the latest few hundred. A session that joins first receives those kept messages, then each new one. Without them, an editor that joins after the garden was prepared would never learn why a page is missing. On a fast machine the first editor can join after preparing has already finished, so the editor that started the server would miss them too.

### `lsg preview --alone` and `--port N` serve in one process

`--alone` skips the socket and serves the garden in the process, as `lsg preview` does today. `--port N` with a port other than 0 also serves alone, because a person who names a port wants that port, and the shared server's port is chosen once by whoever started it. Windows always serves alone, as Rust's standard library has Unix sockets only on Unix.

The tests in `tests/preview.rs` point `XDG_RUNTIME_DIR` at a folder of their own and set the idle wait to a fraction of a second, so each test runs through a shared server and leaves none behind.

## Risks / Trade-offs

- [A crash in the shared server ends every editor's preview of that garden.] → Each client exits with the server's last message, the plugin forgets the server, and the next `\v` starts a new one.
- [The server runs in the control group of the editor that started it. Closing that tmux window ends the preview for every editor.] → The next `\v` in another editor starts it again. The shared `lsg lsp` plan carries the same risk and leaves a separate scope to the memory plan.
- [The folder, key and lock code exists twice until the follow-up merges.] → Both copies follow one plan, and the follow-up issue tracks merging them.
- [A garden's first `\v` after the last editor left waits for a full preparation again.] → The 60-second wait covers restarts; a longer gap pays the cost today's preview pays on every first `\v`.

## Migration Plan

No migration. Neovim keeps running `lsg preview --graph ROOT` and now shares the garden's server. A person who wants a server of their own runs `lsg preview --alone`.
