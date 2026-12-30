## Why

Every Neovim with a garden open starts its own `lsg lsp`, and each one reads and indexes the whole garden. On a copy of logseq-encode-garden one server holds 271 MB of private memory, so the four Neovims [Issue #1419](https://github.com/codekiln/logseq-gardener/issues/1419) counted on that garden would hold about 1.1 GB for one garden's text. codekiln's memory plan for the agent fleet counts on one server for each garden. A process that serves many editors must keep each editor's unsaved text apart. It must also keep working for an editor that starts `lsg lsp` itself. Neovim could connect to a socket itself, but a small relay process inside `lsg lsp` serves every editor and costs about 4 MB. The weak points are a crash that ends every editor's session, and memory charged to the editor that started the server. The measurements are in the design's Context.

## What Changes

- `lsg lsp` connects each editor to one server for the garden, through a socket named for the garden's folder and the `lsg` build. When no server answers, it starts one. The editor still runs `lsg lsp` over standard input and output, and sees the same protocol.
- The server keeps each editor's open buffers, versions and diagnostics apart, and answers a request from that editor's own text. Answers about the whole garden come from one index that holds the text of the latest change to each page. A command that would edit a page another editor holds unsaved refuses.
- The server watches the garden's files itself, so it keeps watching whichever editors leave.
- The server exits 60 seconds after its last editor leaves.
- `lsg lsp --alone` serves one editor in one process, as `lsg lsp` does today. The tests use it, and Windows always serves alone.
- `lsg/status` reports how many editors the server serves, and `:checkhealth lsg` shows it.
- The live web view draws a page from the editor that changed it last, and sends a browser's edit to that editor.
- When the shared server ends without being asked, the Neovim plugin starts the client again for the garden's open buffers.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `language-server`: adds the shared server, its sessions, its exit and `--alone`; the server always watches files itself; `lsg/status` reports the sessions.
- `live-web-view`: a page is drawn from the latest change any editor made, its version counts changes from every editor, and an edit goes to the editor that made the latest change.
- `neovim-plugin`: `:checkhealth lsg` reports the editors that share the server, and the plugin starts the client again after the shared server ends.

## Impact

- `crates/logseq-gardener-lsp`: a session type split out of `Server`, a socket listener and the relay, routing of the server's own requests and notifications to one session or to all of them.
- `src/cli.rs`: the `--alone` flag and the hidden mode that runs the shared server.
- `lua/lsg/server.lua` and `lua/lsg/health.lua`.
- The tests in `tests/lsp*.rs` run `lsg lsp --alone`; new tests run two sessions against one server.
- No new dependency: Rust's standard library has Unix sockets and file locks, and the socket's name uses a hash written in a few lines.

## Citations

- [My/Principle/Simplify/Prefer Standards and Defaults](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Simplify___Prefer%20Standards%20and%20Defaults.md)
- [My/Principle/Simplify/Minimize Surface Area](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Simplify___Minimize%20Surface%20Area.md)
- [My/Principle/Simplify/Create Uniform Interfaces](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Simplify___Create%20Uniform%20Interfaces.md)
- [My/Principle/Make Illegal States Unrepresentable](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Make%20Illegal%20States%20Unrepresentable.md)
- [My/Principle/Make it Obvious](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Make%20it%20Obvious.md)
- [My/Principle/Problem/Solving/3 - Incremental and Iterative Improvement](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Problem___Solving___3%20-%20Incremental%20and%20Iterative%20Improvement.md)
- [Omarchy/Plan/Memory-Stable-Agent-and-Editor-Setup](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/Omarchy___Plan___Memory-Stable-Agent-and-Editor-Setup.md)
