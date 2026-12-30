## Context

### What one server costs, and what sharing saves

Measured at 23:22 EST on 2026-12-29 with `lsg` 0.0.244, on a copy of logseq-encode-garden at commit `090574506084` inside this worktree (its `pages/`, `journals/` and `logseq/`, 11,629 documents, without `assets/`), reading `/proc/<pid>/smaps_rollup` 5 seconds after the server answered its first request, three runs with the same numbers:

| Process | Private memory | Resident memory |
|---|---:|---:|
| `lsg lsp` with the garden loaded | 271 MB | 274 MB |
| `lsg lsp` that refused a folder outside any garden and waits for its client | 3.9 MB, 0.8 MB of it written | 6.2 MB |

The server answered its first request 1.4 seconds after `initialize`. The refusing process stands in for a relay: it has read one message and waits on standard input, as a relay does. Most of its private memory is pages of the `lsg` binary, which become shared once a second `lsg` process maps them.

codekiln's memory plan, [Omarchy/Plan/Memory-Stable-Agent-and-Editor-Setup](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/Omarchy___Plan___Memory-Stable-Agent-and-Editor-Setup.md), counts a process's private memory against its budget, and counts on one `lsg lsp` for each garden, shared by every Neovim of it. On 2026-12-21, [Issue #1419](https://github.com/codekiln/logseq-gardener/issues/1419) counted four servers on logseq-encode-garden at about 440 MB each. With today's index, four Neovims on one garden hold about 1,086 MB in four servers, and about 287 MB with one shared server and four relays.

### How `lsg lsp` holds unsaved text today

`lsg lsp` serves one editor over standard input and output. `Server` in `crates/logseq-gardener-lsp/src/server.rs` holds the connection, the client's capabilities and position encoding, the `GardenIndex`, and, by URI, each open buffer's text (`buffers`), its version (`versions`), the parse of a buffer the index holds no document for (`detached`), and the diagnostics, inlay hints and code lenses last sent. `did_open` and `did_change` pass the buffer's text to the index with `GardenIndex::set_buffer`, which replaces the document's parse, so every answer about the garden, such as references and completion's page names, sees the unsaved text. `did_close` reads the file again. One `select!` loop handles the client's messages, the file watcher's events and the live web view's requests, one at a time.

The garden index holds one text for each page, so it cannot hold two editors' different unsaved text for the same page. Completion's page names leave out every page that has an open buffer, so the names don't change while the person types a link.

### Neighbouring work

- [PR #1962](https://github.com/codekiln/logseq-gardener/pull/1962) made one Neovim run at most one client for a garden, whatever path names it, and made `:checkhealth lsg` warn when it runs two. It kept a worktree and its checkout as two gardens.
- [Issue #1935](https://github.com/codekiln/logseq-gardener/issues/1935) cuts the memory a server keeps after it answers a query. It shrinks each server; this change cuts the number of servers.
- The live web view ([Issue #1905](https://github.com/codekiln/logseq-gardener/issues/1905), specified in `openspec/specs/live-web-view`) runs inside `lsg lsp`. It draws a page from the open buffer, names a block by its line in a buffer version, and edits the buffer with `workspace/applyEdit`. The plugin host plan, `openspec/changes/live-plugin-host-api`, names a block by its line and the page's version.
- codekiln's dotfiles start the language servers of an agent's Neovim on codekiln's first key press there ([codekiln/dotfiles#888](https://github.com/codekiln/dotfiles/pull/888)). With a shared server, that first key press attaches to an index already loaded, instead of loading the garden again.

## Goals / Non-Goals

**Goals:**

- Every editor on one garden, under one user, with one `lsg` version, uses one loaded index.
- Each editor sees answers drawn from its own unsaved text, and its edits, diagnostics and server requests reach only it.
- An editor that runs `lsg lsp` over standard input and output works with no change to its configuration.
- Memory that no editor uses goes back to the system within a minute.

**Non-Goals:**

- Share the parse of unchanged files between a garden and its worktrees, in one process that serves several garden folders. A worktree holds its own files, and in codekiln's fleet most worktree Neovims start no server until codekiln types in them. Measuring what a worktree's server holds that main's server already holds comes first.
- Share one server on Windows. Rust's standard library offers Unix sockets only on Unix, and the plugin's users on Windows can share later through a named pipe.

## Decisions

### `lsg lsp` relays each editor to the garden's server

An editor runs `lsg lsp` as it does today. That process reads the editor's `initialize` request, finds the garden root as today, and connects to the garden's shared server through a Unix socket. Before it forwards `initialize`, the relay sends the server one line naming the garden root and the relay's executable, and the server answers `ok`, or `other` when it serves another garden; on `other` the relay serves the editor alone. From then on the relay passes each message unchanged, reading only its method, so it notices `exit`. When the editor closes its end, or the server closes the socket, the relay exits with the status the session ended with: 0 after `shutdown` and `exit`, 1 otherwise. When the folder is in no garden, the relay refuses `initialize` itself, as today.

When no server answers on the socket, the relay takes an exclusive lock on a lock file beside the socket, tries the socket again, and when it still finds no server, starts one: it runs its own executable in a hidden mode that serves the garden, in a new session (`setsid`) so the server outlives the relay and the editor. The server binds the socket and loads the garden after the first session's `initialized`, as `lsg lsp` loads it today. The relay waits up to 10 seconds for the socket, then releases the lock. A second relay that arrives meanwhile waits on the lock and then finds the server. When the server cannot start, the relay serves the editor alone, as `--alone` does, and logs the reason to the editor with `window/logMessage`.

Alternatives considered:

- The Neovim plugin connects to the socket with `vim.lsp.rpc.domain_socket_connect`. It saves the relay's 4 MB, but only Neovim would share, the plugin would need its own start-up lock and its own fallback, and `cmd`, which a person can set, would stop meaning the command that runs the server. Rejected for [My/Principle/Simplify/Create Uniform Interfaces](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Simplify___Create%20Uniform%20Interfaces.md): every editor that runs `lsg lsp` gets the same behavior.
- A TCP port on `127.0.0.1`. Any user on the machine could connect and read a garden. A Unix socket in a folder only its user can open has no such exposure, and needs no port.
- A separate command, such as `lsg lsp --connect`. A person would have to learn and configure it, and the default would stay one server per editor. Rejected for [My/Principle/Simplify/Prefer Standards and Defaults](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Simplify___Prefer%20Standards%20and%20Defaults.md) and `.claude/rules/goals.md`, "Make the defaults good enough to use unchanged".

### A garden is its folder's real path and the `lsg` version

The socket is `lsg-<version>-<key>.sock`, where `<key>` is the 64-bit FNV-1a hash of the garden root's real path and the real path of the running `lsg` executable, written as 16 hexadecimal digits, with symbolic links resolved, as PR #1962 resolves it in the plugin. The hash keeps the path within the operating system's limit on the length of a socket's path, which is shortest on macOS. The folder is `$XDG_RUNTIME_DIR/lsg/`, or when that variable is unset, as on macOS, `lsg-<uid>/` in the system's temporary folder, created with mode `0700`. FNV-1a takes a few lines and no dependency, and produces the same key in every process, which the standard library's hasher does not promise across Rust versions. The relay's opening line lets the server refuse a session for another garden, so a hash collision can only cost memory.

The executable's path is in the key because one server answers with one build's behavior: a checkout's `target/release/lsg` and the release of the same version get separate servers. The version is in the name so a person listing the folder can tell the servers apart. After an update, a Neovim restarted on the new `lsg` starts a new server, and the old one exits once its last editor leaves.

A worktree is its own garden, with its own server, as PR #1962 decided: it holds its own files, and an answer about a page must come from that worktree's text.

Alternatives considered: a key from the garden's Git remote, which would merge a worktree into the checkout it came from and show one folder's files in another's answers; the path itself as the file name, which goes over the length limit on deep folders.

### Each editor is a session, and the index holds the latest change

`Server` splits in two. A `Session` holds what belongs to one editor: its connection, its capabilities and position encoding, its open buffers' text and versions, its detached parses, the diagnostics, inlay hints and code lenses it was last sent, a pending rename merge, and its own counter for request ids. The server keeps one index, one query cache, one watcher, the first-party plugins and the live web view, and a list of sessions. Every function that answers a request takes the session it answers. A message to an editor can only be sent through a session, so an answer cannot reach the wrong editor ([My/Principle/Make Illegal States Unrepresentable](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Make%20Illegal%20States%20Unrepresentable.md)).

For each path, the index holds the text of the latest `didOpen` or `didChange` from any session, and the file's text when no session has the path open. A `didOpen` counts as a change: a second Neovim that opens a page with its saved text replaces another session's unsaved text in the index. When a session closes a path and another session still holds it, the index takes that session's text; otherwise it reads the file again.

A session answers about its own buffers from its own text. After every change to the index's text for a path, the server compares that text with each session's text for the path. A session whose text differs keeps its own parse of that text, as `detached` keeps the Journals view's parse today, and a session whose text matches again drops its own parse. A session looks for its own parse before the index's document, the reverse of `open_document`'s order today, and every answer at a position in that buffer uses it: hover, completion, definition, folding, symbols, semantic tokens, code actions, formatting and the buffer's own diagnostics. Answers about the whole garden, such as references and backlinks, come from the index. Completion's page names leave out the pages that the asking session has open, as they leave out the one editor's open pages today; the names are kept for each set of open pages, so editors with the same pages open share one list. Two Neovims on one page with no unsaved text share one parse and need no second one.

When two editors hold different unsaved text for one page, the garden-wide answers follow the editor that typed last. Neovim already warns about this state with its swap file message, `E325: ATTENTION`, when a second Neovim opens a page that another is editing. Each editor still sees its own page correctly.

Alternatives considered:

- An index for each session that shares unchanged documents. Every cross-page map, such as the links to each page and the page names, would exist once for each session, so memory would grow with each editor, which is what this change removes.
- Refuse the second editor's text for a page another session holds. A person would see answers about text they don't have.

Logseq parity: this changes which unsaved text counts, not which pages exist, and Logseq 0.10.15 runs one editor for a graph, so the page cases of `.claude/rules/logseq-parity.md` behave as they do with one editor today.

### Route each request, edit and notification to its session

The server's own requests, such as `workspace/applyEdit`, `window/workDoneProgress/create` and the refresh requests for inlay hints, code lenses and semantic tokens, carry ids that include the session, so a response returns to the code that waits on it. An edit that a session's command produces, such as a rename or moving a block, goes to that session alone. When the edit would change a page whose text in the index came from another session, the command refuses with a message that names the page and says another editor has unsaved changes there: the edit's ranges come from the other editor's text, and applying them to this editor's copy could damage the page. A change that affects every editor, such as new settings from `logseq/config.edn` or a file changed on disk, sends each session its refresh requests and its changed diagnostics.

The main loop stays one thread. A listener thread accepts sockets and hands each new session's message channel to the loop, which receives from every session with `crossbeam_channel::Select`. Requests from all editors run one at a time, as they do today for one editor. On logseq-encode-garden, PR #1938 measured completion at 85 ms and hover and references at 35 ms at the 95th percentile, so one editor waits on another's request only briefly. Reloading after a `logseq/config.edn` change takes about as long as loading, 1.4 seconds, and holds every editor's requests for that time, where today it holds one editor's.

Only the session that starts the load sees its progress. A session that connects while the garden loads gets its `initialize` answer after the load ends, as a request during loading waits today.

### The shared server watches the files itself

A session's file watcher belongs to its editor and stops when the editor leaves. The shared server watches the garden itself, as it does today for a client without dynamic registration, and registers no watcher with any editor. One watcher serves every editor and keeps working whichever editor leaves. `--alone` keeps today's choice.

### The server exits 60 seconds after its last editor leaves

When the last session ends, the server waits 60 seconds. A session that connects in that time cancels the exit. Then the server removes its socket and exits. The wait covers `:lsp restart`, a Neovim restarted by `lsg:restart-nvims`, and closing one Neovim before opening another, each of which would otherwise load the garden again. The memory plan alerts when a component is over its budget in two samples 5 minutes apart, so a server nobody uses is gone before a second sample can count it.

When the server finds that its socket file is gone or now belongs to another server, it stops accepting sessions and exits once its sessions end, so a removed socket never leaves an unreachable server.

Alternatives considered: exit as soon as the last editor leaves, which loads the garden again on every `:lsp restart`; never exit, which holds memory nobody uses, against the memory plan.

### `lsg lsp --alone` serves one editor, as today

`--alone` skips the socket and serves the editor in its own process, with today's behavior, including registering watchers with the client. The tests in `tests/lsp*.rs` use it, so parallel tests on one fixture garden never share a server, and Windows always serves alone. A test of the shared server points `XDG_RUNTIME_DIR` at a folder of its own, and sets `LSG_LSP_IDLE_EXIT_SECONDS`, which the hidden server mode reads in place of the 60 seconds, so a test waits a second instead of a minute. `mise run lsp:nvim-check` and the live view's browser test start `lsg lsp` through Neovim's default command, so they set both variables too, and leave no server running after CI ends. `lsg lsp help` documents the flag and the sharing.

### The live view follows the editor that changed a page last

One shared server runs one live view for its garden, so a page in the browser can come from any editor. The view numbers each page's versions itself: each change to the page from any session makes the next version, and the view remembers which session and which buffer version made it. A browser's edit names the view's version, as it names the buffer's version today. An edit that names an older version answers `stale`. Otherwise the server sends `workspace/applyEdit` to the session that made that version, naming that session's buffer version, and settles the edit on that session's next change. The view draws a page from the index's text, the latest change from any session, so when one editor closes a page that another still holds, the view draws the other's text. An edit whose version came from a session that has since closed the page answers `stale`. The request for a block's text names the page version in the same way. `lsg.liveView` from any session opens the same view.

A buffer version from one editor means nothing to another, so a version made of only the buffer's number could not tell an edit which editor to go to. The plugin host plan names a block by its line and the page's version; with the view's own numbers, its names stay a line and one number.

### Show the sharing in `lsg/status` and `:checkhealth lsg`

`lsg/status` adds `sessions`, the number of editors the server serves, and `shared`, whether it serves through a socket. `:checkhealth lsg` reports, as information, that the garden's server is shared and how many editors use it. PR #1962's warning about two clients in one Neovim stays as it is ([My/Principle/Make it Obvious](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Make%20it%20Obvious.md)).

### The plugin starts the client again when the shared server ends

When the shared server ends without being asked, every editor's relay exits with status 1 and Neovim detaches the client. The plugin then starts the client again for the garden's open buffers, at most once a minute for a garden, and Neovim sends their text again with `didOpen`. A server that ends again within the minute leaves the buffers detached, and Neovim's own message says the client quit.

### Build it in steps that each ship

The work ships in pull requests that each leave `lsg lsp` working ([My/Principle/Problem/Solving/3 - Incremental and Iterative Improvement](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Problem___Solving___3%20-%20Incremental%20and%20Iterative%20Improvement.md)): sessions inside one process with no socket; then the listener, the relay and `--alone`; then the live view's versions and the plugin's restart. `tasks.md` follows that order, and [Issue #1974 · Build one lsg lsp shared by every Neovim on a garden](https://github.com/codekiln/logseq-gardener/issues/1974) tracks the build.

## Risks / Trade-offs

- [A crash in the shared server ends every editor's session on that garden.] → The plugin starts the client again, and the server loads the garden in about 1.4 seconds. Today a crash ends one editor's session.
- [The server runs in the control group of the editor that started it. In codekiln's fleet that is a Neovim's tmux window scope, so the scope's memory budget counts the server, and closing that window ends the server for every editor.] → The plugin starts the client again in the other editors. A dotfiles change can start the shared server in a scope of its own; that belongs to the memory plan.
- [Two editors with different unsaved text for one page see garden-wide answers from the text typed last.] → Neovim's swap file warns about this state, and the answers about each editor's own page come from its own text.
- [Requests from all editors wait in one queue, and a reload after a settings change holds them all for about 1.4 seconds.] → Other answers take under 100 ms on the largest garden; the speed checks watch for slow ones.
- [The socket folder could be left behind by a crash.] → A relay that cannot connect to a socket file removes it under the lock and starts a server.

## Migration Plan

No migration. Editors keep running `lsg lsp`. The first build that shares starts a server the first time an editor opens a garden. To return to one server for each editor, set the plugin's `cmd` option to `{ "lsg", "lsp", "--alone" }`.
