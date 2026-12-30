## MODIFIED Requirements

### Requirement: Build Logseq's own export of a garden

`mise run parity:logseq-export` SHALL build a static export of a garden, the docs graph by default, by running `lsg.first-load` from `.mise/tasks/parity/logseq-export/src/` with `nbb-logseq` and the code of tag `0.10.15` of logseq/logseq. `lsg.first-load` SHALL load the garden into a database as the Logseq 0.10.15 app does on its first load (`parse-files-and-create-default-files-inner!` in `src/main/frontend/handler/repo.cljs`): with Logseq's parser, saving the files in batches of 100 and after each whiteboard, leaving out a file whose page title an earlier file in the load has, and listing the files as the app does, `remove-ignore-files` included. It SHALL then call `logseq.publishing/export`. The npm packages SHALL be installed from a committed lockfile.

The export code SHALL come from a local ghq checkout of logseq/logseq that holds the pinned commit, otherwise from GitHub. Either copy SHALL match a pinned digest before it is used, and the task SHALL cache it under `~/.cache/logseq-gardener/`.

The built publishing frontend SHALL come from the folder passed with `--static-dir`, otherwise from Logseq.app on macOS, otherwise from the official 0.10.15 release archive, which SHALL match its pinned SHA-256 before it is unpacked into the cache. The frontend's files SHALL match a pinned digest. A Logseq.app frontend of another version SHALL leave the task to use the release archive; a `--static-dir` folder that fails the digest SHALL stop the task.

The task SHALL record the export's log in the run directory. It SHALL list the files the export failed to copy into its `assets/` folder in the report without counting them as differences, and it SHALL stop when the export fails.

#### Scenario: Export code from a local checkout
- **WHEN** a ghq checkout of logseq/logseq holds tag `0.10.15` and the cache is empty
- **THEN** the task archives the pinned paths from that checkout, checks their digest and caches them

#### Scenario: Export code from GitHub
- **WHEN** no local checkout holds the pinned commit
- **THEN** the task fetches only the pinned paths from GitHub and uses them after their digest matches

#### Scenario: Digest mismatch
- **WHEN** the Logseq source or a `--static-dir` frontend differs from its pinned digest
- **THEN** the task stops before it builds anything and names the expected and the found digest

#### Scenario: No Logseq.app
- **WHEN** the machine has no Logseq.app 0.10.15 and no `--static-dir` is passed
- **THEN** the task downloads the pinned release archive once, checks its SHA-256, and caches the frontend for later runs

#### Scenario: Image named inside a code example
- **WHEN** the export logs that it failed to copy an image file that a code example names
- **THEN** the report lists the file, and the task's exit status depends only on the page comparison
