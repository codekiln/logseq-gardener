## 1. Sessions inside one process

- [x] 1.1 Split `Server` into the shared part (index, queries, watcher, plugins, live view) and a `Session` (connection, capabilities, encoding, buffers, versions, detached parses, sent diagnostics, hints and lenses, rename merge, request ids), and pass the session to every request and notification handler
- [x] 1.2 Send every message to an editor through a session, and put the session's number in the server's own request ids, so a response returns to the code that waits on it
- [x] 1.3 Keep the index's text for a path as the latest change from any session, hand the index another session's text when one closes the path, keep a session's own parse while its text differs from the index's and drop it when the two match, and look for the session's own parse before the index's document
- [x] 1.4 Answer requests at a position from the session's own parse, garden-wide requests from the index, and completion's page names without the asking session's open pages, keeping one list for each set of open pages
- [x] 1.5 Refuse a command whose edit would change a page another session holds unsaved, naming the page
- [x] 1.6 Send refreshes and changed diagnostics to every session after a change on disk or in `logseq/config.edn`
- [x] 1.7 Run the main loop over every session's channel with `crossbeam_channel::Select`, and test two sessions on one in-process server against the scenarios of "Keep each editor's unsaved text apart"
- [x] 1.8 Check with `mise run lsp:perf` that completion, hover and references keep their speed on logseq-encode-garden

## 2. The shared server and the relay

- [x] 2.1 Add `--alone`, serving as today, and run every test in `tests/lsp*.rs` with it
- [x] 2.2 Add the socket folder and name: `$XDG_RUNTIME_DIR/lsg/` or `lsg-<uid>/` in the temporary folder with mode `0700`, and `lsg-<version>-<key>.sock` with the FNV-1a key of the root's and the executable's real paths
- [x] 2.3 Add the hidden mode that runs the shared server: bind the socket, accept sessions on a listener thread, answer the relay's opening line with `ok` or `other`, and load the garden after the first session's `initialized`
- [x] 2.4 Make `lsg lsp` read `initialize`, find the root, connect, and otherwise take the lock, start the server with `setsid`, wait up to 10 seconds for the socket, and relay; serve alone when the server cannot start, logging the reason
- [x] 2.5 Remove a socket file that no server answers, under the lock, before starting a server
- [x] 2.6 Exit 60 seconds, or `LSG_LSP_IDLE_EXIT_SECONDS`, after the last session ends, cancel the exit when a session connects, and exit once idle when the socket file is gone or replaced
- [x] 2.7 Watch the garden's files in the server itself when it is shared, and register no watcher with a client
- [x] 2.8 Add `pid`, `shared` and `sessions` to `lsg/status`
- [x] 2.9 Serve alone on Windows
- [x] 2.10 Test the scenarios of "Share one server between the editors of a garden", "Stop the shared server when its editors leave" and "Serve one editor alone", each with `XDG_RUNTIME_DIR` set to a folder of the test's own and `LSG_LSP_IDLE_EXIT_SECONDS` set to 1
- [x] 2.11 Set both variables in `mise run lsp:nvim-check` and the live view's browser test, so no server outlives them
- [x] 2.12 Describe the shared server and `--alone` in `lsg lsp help` and on `lsg/Ref/Command-Line`

## 3. The live view and the plugin

- [x] 3.1 Number each page's versions in the live view, remember the session and buffer version behind each, draw a page from the latest change any session made, answer `stale` for a version whose session closed the page, and send an edit to the session behind the version
- [x] 3.2 Update the plugin host plan in `openspec/changes/live-plugin-host-api` to name a block by its line and the page version the view numbers
- [x] 3.3 Report the shared server, its process id and its editors in `:checkhealth lsg`
- [x] 3.4 Start the client again for a garden's open buffers after an exit no one asked for, at most once a minute, and check it in `mise run lsp:nvim-check`
- [x] 3.5 Say how editors share the server, and how to serve alone with `cmd`, on `lsg/How-To/Edit-a-Logseq-Graph-in-Neovim`

## 4. Measure

- [x] 4.1 Open two headless Neovims with the plugin on a copy of logseq-encode-garden, and record the private memory of the server and of each relay from `/proc/<pid>/smaps_rollup`, against the same two Neovims on the commit before this change; the design predicts about 271 MB and 4 MB. Two Neovims rather than four, because the computer that measured allows two test Neovims at a time; each further Neovim adds one relay
- [x] 4.2 Record the time from starting a second Neovim to its first `lsg/status` answer, against the time a new server takes to load
