## 1. Find and start the shared server

- [x] 1.1 Add `libc` as a Unix dependency of the `lsg` binary, and a module with the socket folder, the FNV-1a key, the `.preview` socket name and the lock, matching `crates/logseq-gardener-lsp/src/shared.rs` in PR #1981, with unit tests for the hash and the name's length
- [x] 1.2 Add `--alone` and the hidden `--serve-garden ROOT` to `lsg preview`, and serve alone for `--alone`, a port other than 0, and on Windows
- [x] 1.3 Write the client: connect, or start the server under the lock and wait up to 10 seconds; print the address; forward standard input; print the server's lines on stderr; exit 1 when the server closes; serve alone with a reason on stderr when sharing fails

## 2. Serve every session from one server

- [x] 2.1 In the server, bind the socket, then the port; accept sessions on a thread, answer `ok ADDRESS` or `other`, and read each session's lines as saved files
- [x] 2.2 Send every message the server prints to every session
- [x] 2.3 Exit after the idle wait with no sessions, read `LSG_PREVIEW_IDLE_EXIT_SECONDS`, remove the socket on exit, and exit once sessions end when the socket file is removed or replaced

## 3. Tests

- [x] 3.1 Point every test in `tests/preview.rs` at a runtime folder of its own with a short idle wait
- [x] 3.2 Test two clients on one garden, a save from one reloading the other's page, a worktree's own server, a left-behind socket, the idle exit, a return within the wait, and `--alone`

## 4. Documentation and trial

- [x] 4.1 Update `lsg preview help`, the How To `lsg/How-To/Preview-a-Page-in-a-Browser`, and today's docs journal
- [x] 4.2 Try two LazyVims on one copy of logseq-encode-garden with `mise run nvim:try`, previewing different pages, and record one server and its memory in the pull request
- [x] 4.3 Open an issue to move the socket folder, key and lock into one module for `lsg lsp` and `lsg preview` once PR #1981 merges: [Issue #1984](https://github.com/codekiln/logseq-gardener/issues/1984)
