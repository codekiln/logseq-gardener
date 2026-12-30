## 1. Sessions inside one process

- [ ] 1.1 Split `Server` into the shared part (index, queries, watcher, plugins, live view) and a `Session` (connection, capabilities, encoding, buffers, versions, detached parses, sent diagnostics, hints and lenses, rename merge, request ids), and pass the session to every request and notification handler
- [ ] 1.2 Send every message to an editor through a session, and put the session's number in the server's own request ids, so a response returns to the code that waits on it
- [ ] 1.3 Keep the index's text for a path as the latest change from any session, hand the index another session's text when one closes the path, and keep a session's own parse for a buffer whose text differs from the index's
- [ ] 1.4 Answer requests at a position from the session's own parse, and garden-wide requests from the index
- [ ] 1.5 Send refreshes and changed diagnostics to every session after a change on disk or in `logseq/config.edn`
- [ ] 1.6 Run the main loop over every session's channel with `crossbeam_channel::Select`, and test two sessions on one in-process server against the scenarios of "Keep each editor's unsaved text apart"
- [ ] 1.7 Check with `mise run lsp:perf` that completion, hover and references keep their speed on logseq-encode-garden

## 2. The shared server and the relay

- [ ] 2.1 Add `--alone`, serving as today, and run every test in `tests/lsp*.rs` with it
- [ ] 2.2 Add the socket folder and name: `$XDG_RUNTIME_DIR/lsg/` or `lsg-<uid>/` in the temporary folder with mode `0700`, and `lsg-<version>-<key>.sock` with the FNV-1a key of the root's real path
- [ ] 2.3 Add the hidden mode that runs the shared server: bind the socket, accept sessions on a listener thread, close a session whose garden root differs from its own, and load the garden after binding
- [ ] 2.4 Make `lsg lsp` read `initialize`, find the root, connect, and otherwise take the lock, start the server with `setsid`, wait up to 10 seconds for the socket, and relay; serve alone when the server cannot start, logging the reason
- [ ] 2.5 Remove a socket file that no server answers, under the lock, before starting a server
- [ ] 2.6 Exit 60 seconds after the last session ends, cancel the exit when a session connects, and exit once idle when the socket file is gone or replaced
- [ ] 2.7 Watch the garden's files in the server itself when it is shared, and register no watcher with a client
- [ ] 2.8 Add `pid`, `shared` and `sessions` to `lsg/status`
- [ ] 2.9 Serve alone on Windows
- [ ] 2.10 Test the scenarios of "Share one server between the editors of a garden", "Stop the shared server when its editors leave" and "Serve one editor alone", each with its own socket folder under the test's temporary folder
- [ ] 2.11 Describe the shared server and `--alone` in `lsg lsp help` and on `lsg/Ref/Command-Line`

## 3. The live view and the plugin

- [ ] 3.1 Number each page's versions in the live view, remember the session and buffer version behind each, and send an edit to that session
- [ ] 3.2 Update the plugin host plan in `openspec/changes/live-plugin-host-api` to name a block by its line and the page version the view numbers
- [ ] 3.3 Report the shared server, its process id and its editors in `:checkhealth lsg`
- [ ] 3.4 Start the client again for a garden's open buffers after an exit no one asked for, at most once a minute, and check it in `mise run lsp:nvim-check`
- [ ] 3.5 Say how editors share the server, and how to serve alone with `cmd`, on `lsg/How-To/Edit-a-Logseq-Graph-in-Neovim`

## 4. Measure

- [ ] 4.1 Open four Neovims on a copy of logseq-encode-garden with `mise run nvim:try --garden`, and record the private memory of the server and of each relay from `/proc/<pid>/smaps_rollup`; the design predicts about 271 MB and 4 MB
- [ ] 4.2 Record the time from a second Neovim's first key press to its first answer, against the 1.4 seconds a new server takes to load
