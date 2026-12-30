## ADDED Requirements

### Requirement: Share one server between the editors of a garden

On Linux and macOS, `lsg lsp` SHALL serve each editor through one shared server for the garden, unless it runs with `--alone`. After reading the editor's `initialize` request and finding the garden root, `lsg lsp` SHALL connect to the Unix socket `lsg-<version>-<key>.sock`, where `<version>` is the running `lsg`'s version and `<key>` is the 64-bit FNV-1a hash of the garden root's real path and the real path of the running `lsg` executable, written as 16 hexadecimal digits, in `$XDG_RUNTIME_DIR/lsg/`, or when `$XDG_RUNTIME_DIR` is unset in `lsg-<uid>/` in the system's temporary folder, a folder only its user can open. Before it forwards `initialize`, it SHALL name the garden root and its executable to the server, and SHALL serve the editor alone when the server answers that it serves another garden. It SHALL then pass messages between the editor and the server unchanged, and exit with status 0 after the session ends with `shutdown` and `exit`, and with status 1 otherwise. When no server answers, `lsg lsp` SHALL hold an exclusive lock on a lock file beside the socket while it starts one, in a new session so the server outlives the editor, so two editors that start together start one server. When the server cannot start, `lsg lsp` SHALL serve the editor alone and log the reason to the editor.

#### Scenario: Two editors share one server

- **WHEN** two clients each run `lsg lsp` with a root inside the fixture garden
- **THEN** both sessions answer `lsg/status` with the same server process id and `sessions` 2, and one process has loaded the garden

#### Scenario: Two editors start together

- **WHEN** two clients run `lsg lsp` on a garden with no running server at the same moment
- **THEN** one shared server starts, and both sessions are served by it

#### Scenario: A symbolic link to the garden

- **WHEN** one client's root is the garden folder and another's is a symbolic link to it
- **THEN** both sessions are served by one server

#### Scenario: A worktree of the garden

- **WHEN** one client's root is a garden and another's is a copy of it in another folder, as a Git worktree is
- **THEN** each folder has its own server

#### Scenario: Two versions of lsg

- **WHEN** a client runs `lsg lsp` of one version and another client runs `lsg lsp` of another version on the same garden
- **THEN** each version has its own server

### Requirement: Keep each editor's unsaved text apart

The shared server SHALL keep each session's open documents, their versions, and the diagnostics, inlay hints and code lenses it sent, apart from every other session's. For each path, the garden index SHALL hold the text of the latest `didOpen` or `didChange` from any session, a `didOpen` of saved text included, and the file's text when no session has the path open; when a session closes a path that another session holds open, the index SHALL take that session's text. A request at a position in a session's document SHALL be answered from that session's text. Answers about the whole garden, such as references, SHALL come from the index. Completion's page names SHALL leave out the pages that the asking session has open, and only those. A command whose edit would change a page whose text in the index came from another session SHALL refuse with an error that names the page and says another editor has unsaved changes there. The server's own requests and every edit that a session's command produces SHALL go to that session only. A change that affects every session, such as a change to `logseq/config.edn` or to a file on disk, SHALL reach every session.

#### Scenario: Two editors with different unsaved text

- **WHEN** two sessions open `pages/Recipes.md`, and one changes a link to `[[Malus]]` into `[[Pear]]` without saving
- **THEN** `lsg/occurrence` at that link answers `Pear` to the session that changed it and `Malus` to the other

#### Scenario: Garden-wide answers follow the latest change

- **WHEN** one session adds `[[Plum]]` to an open page without saving, no page is named `Plum`, and the other session does not have that page open
- **THEN** completion in the other session offers `Plum` among the page names, and completion in the session that typed it leaves `Plum` out, as it does today

#### Scenario: Closing one editor's buffer

- **WHEN** two sessions hold different unsaved text for `pages/Recipes.md`, the other session's text links to `[[Pear]]`, and the session that changed it last closes the page
- **THEN** references to `Pear` sent from a third session include `pages/Recipes.md`

#### Scenario: A rename edits only its own editor

- **WHEN** one session renames a page
- **THEN** that session's answer holds the edit, and the other session receives no `workspace/applyEdit` request

#### Scenario: A rename that would edit another editor's unsaved page

- **WHEN** one session holds unsaved text in `pages/Recipes.md`, and another session renames `Fruit/Apple`, which that page links to
- **THEN** the rename answers an error that names `pages/Recipes.md`, and no session receives a `workspace/applyEdit` request

#### Scenario: Diagnostics reach each editor

- **WHEN** two sessions have the same page open, it holds a block reference `((uuid))`, and the file that holds the referenced block is deleted on disk
- **THEN** both sessions receive the page's new diagnostic about the missing block

### Requirement: Stop the shared server when its editors leave

The shared server SHALL exit 60 seconds after its last session ends, or after the number of seconds in `LSG_LSP_IDLE_EXIT_SECONDS` when that variable is set, removing its socket. A session that connects within those 60 seconds SHALL cancel the exit. When the server's socket file is removed or replaced, the server SHALL accept no new session and SHALL exit when its last session ends. A `shutdown` and `exit` from one session SHALL end that session only.

#### Scenario: The last editor leaves

- **WHEN** the only session sends `shutdown` and `exit`
- **THEN** the shared server keeps running for 60 seconds, then exits and removes its socket

#### Scenario: An editor returns within the wait

- **WHEN** a session connects 10 seconds after the last one ended
- **THEN** it is served by the same server, without loading the garden again

#### Scenario: One editor of two leaves

- **WHEN** two sessions are connected and one sends `shutdown` and `exit`
- **THEN** the other session's next request is answered

### Requirement: Serve one editor alone

`lsg lsp --alone` SHALL serve the editor over standard input and output in its own process, connect to no socket and start no shared server. On Windows `lsg lsp` SHALL always serve alone. `lsg lsp help` SHALL describe the shared server and `--alone`.

#### Scenario: Two editors alone

- **WHEN** two clients each run `lsg lsp --alone` on the fixture garden
- **THEN** each session answers `lsg/status` with its own process id and `sessions` 1

## MODIFIED Requirements

### Requirement: Changes made outside the editor

A shared server SHALL watch the garden's files itself and register no watcher with any editor. When the server serves alone and the client supports dynamic registration of `workspace/didChangeWatchedFiles`, the server SHALL register watchers for `**/*.md` and `logseq/config.edn` beneath the garden root, since Logseq reads Markdown files from every folder, and SHALL index each reported path the index holds. Otherwise the server SHALL watch the note folders itself, and the garden root and each other folder that holds a Markdown file the index holds without their subfolders, and SHALL notice a change within five seconds. A created or changed Markdown file SHALL be indexed from disk unless a buffer is open for it, and a deleted one SHALL leave the index. A reported Markdown file outside the note folders that the index does not hold SHALL make the server list the files outside the note folders again, so a new file joins the index when a fresh checkout would hold it. A reported path in a folder or file whose name starts with a dot SHALL change nothing. A change to `logseq/config.edn` SHALL reload the settings and rebuild the index.

#### Scenario: The client reports a new file

- **WHEN** a server serving alone has registered its watchers, a file appears beneath `pages/` and the client sends `workspace/didChangeWatchedFiles` for it
- **THEN** `lsg/status` reports one more document

#### Scenario: The server watches by itself

- **WHEN** the client does not support dynamic registration and a file beneath `pages/` changes on disk
- **THEN** the index reflects the change within five seconds

#### Scenario: A shared server watches by itself

- **WHEN** a client that supports dynamic registration is served by a shared server
- **THEN** the server sends it no `client/registerCapability` request for watched files, and a file that changes beneath `pages/` is indexed within five seconds

#### Scenario: A README appears at the root

- **WHEN** `README.md` appears at the garden root, reported by the client or noticed by the server's own watcher
- **THEN** `lsg/status` reports one more document, and `[[README]]` leads to `README.md`

#### Scenario: The filename format changes

- **WHEN** `logseq/config.edn` changes from `:file/name-format :triple-lowbar` to no such key
- **THEN** `lsg/status` reports the legacy format, and page names resolve by the legacy rules

### Requirement: Status requests

The server SHALL answer `lsg/status` with the garden root, the filename format, the journal title and file name formats, the position encoding, whether the client or the server watches files, the number of documents, pages, journals and open buffers, the time the last load took in milliseconds, the server's process id, whether the server is shared, and `sessions`, the number of editors it serves. The position encoding and the open buffers SHALL be those of the session that asks. The server SHALL answer `lsg/occurrence`, given a text document and a position, with null when nothing is there, and otherwise with the occurrence's kind, its range, its name range, its target, and what the target resolves to: a document's URI and title, a block's document URI and range, or a statement that the page or block has no file or is ambiguous.

#### Scenario: Ask what a link points at

- **WHEN** a client sends `lsg/occurrence` for a position inside `[[Malus]]`, an alias of the page `Fruit/Apple`
- **THEN** the result's kind is a page link and its resolution names the URI of `pages/Fruit___Apple.md` and the title `Fruit/Apple`

#### Scenario: Ask how many editors share the server

- **WHEN** two sessions share a server and one sends `lsg/status`
- **THEN** the answer says the server is shared and serves 2 sessions
