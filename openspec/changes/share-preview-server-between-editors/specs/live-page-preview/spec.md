## ADDED Requirements

### Requirement: Share one preview server for each garden

On Linux and macOS, `lsg preview` without `--alone` and with `--port 0` SHALL use one shared server for each garden root and each `lsg` executable. It SHALL connect to the Unix socket `lsg-<version>-<key>.preview` in `$XDG_RUNTIME_DIR/lsg/`, or, when `XDG_RUNTIME_DIR` is unset or empty, in `lsg-<uid>/` in the system's temporary folder, created with mode `0700`. `<key>` SHALL be the 16-hexadecimal-digit FNV-1a hash that the shared `lsg lsp` uses for the same garden root and executable, both with symbolic links resolved. It SHALL send one line naming the root and the executable, and the server SHALL answer `ok ADDRESS` when it serves that root for that executable, and `other` otherwise.

When no server answers, `lsg preview` SHALL take an exclusive lock on `lsg-<version>-<key>.preview.lock`, look again, remove a socket file no server answers on, and start the server in a new session with its own executable, waiting up to 10 seconds for it to listen. When the server cannot start, or answers `other`, `lsg preview` SHALL say why on stderr and serve the garden alone in its own process.

Once connected, `lsg preview` SHALL print the server's address as its first line on stdout, send each line it reads on standard input to the server, and print each line the server sends on stderr. The server SHALL treat a line from any session as a file an editor saved, and SHALL send every message it prints to every session. When the server closes the session, `lsg preview` SHALL exit with status 1. When its standard input ends and is not a terminal, `lsg preview` SHALL end its session and exit with status 0.

This requirement decides how a preview is shared, not which pages it serves, so the page cases of Logseq parity behave as the requirement `Serve a garden's pages as publishing renders them` says.

#### Scenario: Two editors preview one garden

- **WHEN** two `lsg preview --graph ROOT` processes run for one fixture garden with one runtime folder
- **THEN** both print the same address, the runtime folder holds one `.preview` socket, and that address serves a page that each one opens

#### Scenario: A save from one editor reloads the other's page

- **WHEN** two `lsg preview` processes share a server, and the second one's standard input names a page file that changed on disk
- **THEN** the page the first one opened serves the new text

#### Scenario: An editor that crashed

- **WHEN** the process that started `lsg preview` closes its standard input without stopping it
- **THEN** `lsg preview` exits with status 0, and the shared server exits once its wait ends

#### Scenario: A worktree has its own preview

- **WHEN** `lsg preview` runs for a garden and for another folder holding the same files
- **THEN** each prints its own address, and the runtime folder holds two `.preview` sockets

#### Scenario: A socket left by a crashed server

- **WHEN** the runtime folder holds the garden's `.preview` socket file and no server listens on it
- **THEN** `lsg preview` removes it, starts a server and prints its address

### Requirement: Stop the shared preview after its last editor leaves

The shared preview server SHALL exit 60 seconds after its last session ends, or after the number of seconds `LSG_PREVIEW_IDLE_EXIT_SECONDS` names, unless a session connects meanwhile, and SHALL remove its socket when it exits. A browser's requests SHALL NOT keep the server running. When the server's socket file is removed or replaced by another server's, the server SHALL accept no more sessions and SHALL exit once its sessions end.

#### Scenario: The last editor leaves

- **WHEN** `LSG_PREVIEW_IDLE_EXIT_SECONDS` is `1` and the only `lsg preview` of a shared server is stopped
- **THEN** within a few seconds the server's address no longer answers and its socket is gone

#### Scenario: An editor returns within the wait

- **WHEN** the only `lsg preview` of a shared server stops, and another starts for the same garden before the wait ends
- **THEN** the new one prints the same address

### Requirement: Serve one editor alone

`lsg preview --alone`, `lsg preview --port N` with `N` other than 0, and `lsg preview` on Windows SHALL serve the garden in their own process, use no socket, and stop when they are stopped, as the requirement `Serve a garden's pages as publishing renders them` describes.

#### Scenario: Preview alone

- **WHEN** `lsg preview --alone --graph ROOT` runs
- **THEN** it prints an address that serves the garden's pages, and the runtime folder holds no `.preview` socket
