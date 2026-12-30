## MODIFIED Requirements

### Requirement: Changes made outside the editor

When the client supports dynamic registration of `workspace/didChangeWatchedFiles`, the server SHALL register watchers for `**/*.md` and `logseq/config.edn` beneath the garden root, since Logseq reads Markdown files from every folder, and SHALL index each reported path the index holds. Otherwise the server SHALL watch the note folders itself, and the garden root and each other folder that holds a Markdown file the index holds without their subfolders, and SHALL notice a change within five seconds. A created or changed Markdown file SHALL be indexed from disk unless a buffer is open for it, and a deleted one SHALL leave the index. A reported Markdown file outside the note folders that the index does not hold SHALL make the server list the files outside the note folders again, so a new file joins the index when a fresh checkout would hold it. A reported path in a folder or file whose name starts with a dot SHALL change nothing. A change to `logseq/config.edn` SHALL reload the settings and rebuild the index.

#### Scenario: The client reports a new file

- **WHEN** a file appears beneath `pages/` and the client sends `workspace/didChangeWatchedFiles` for it
- **THEN** `lsg/status` reports one more document

#### Scenario: The server watches by itself

- **WHEN** the client does not support dynamic registration and a file beneath `pages/` changes on disk
- **THEN** the index reflects the change within five seconds

#### Scenario: A README appears at the root

- **WHEN** `README.md` appears at the garden root, reported by the client or noticed by the server's own watcher
- **THEN** `lsg/status` reports one more document, and `[[README]]` leads to `README.md`

#### Scenario: The filename format changes

- **WHEN** `logseq/config.edn` changes from `:file/name-format :triple-lowbar` to no such key
- **THEN** `lsg/status` reports the legacy format, and page names resolve by the legacy rules

### Requirement: Watch the assets folder

When the client supports dynamic registration of `workspace/didChangeWatchedFiles`, the server SHALL also register a watcher for `assets/**` beneath the garden root. Otherwise the server SHALL also watch the garden's `assets/` folder itself when the folder exists as the server starts.

#### Scenario: Read the registered watchers

- **WHEN** a client that supports dynamic registration reads the server's `client/registerCapability` request
- **THEN** the watchers hold the patterns `**/*.md`, `logseq/config.edn` and `assets/**`
