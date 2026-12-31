## MODIFIED Requirements

### Requirement: Build Logseq's own export of a garden

`mise run parity:logseq-export` SHALL build a static export of a garden, `tests/fixtures/parity-garden` by default, by running `lsg.first-load` from `.mise/tasks/parity/logseq-export/src/` with `nbb-logseq` and the code of tag `0.10.15` of logseq/logseq. `lsg.first-load` SHALL load the garden into a database as the Logseq 0.10.15 app does on its first load (`parse-files-and-create-default-files-inner!` in `src/main/frontend/handler/repo.cljs`): with Logseq's parser, saving the files in batches of 100 and after each whiteboard, leaving out a file whose page title an earlier file in the load has, and listing the files as the app does, `remove-ignore-files` included. It SHALL then call `logseq.publishing/export`. The npm packages SHALL be installed from a committed lockfile.

The export code SHALL come from a local ghq checkout of logseq/logseq that holds the pinned commit, otherwise from GitHub. Either copy SHALL match a pinned digest before it is used, and the task SHALL cache it under `~/.cache/logseq-gardener/`.

The built publishing frontend SHALL come from the folder passed with `--static-dir`, otherwise from Logseq.app on macOS, otherwise from the official 0.10.15 release archive, which SHALL match its pinned SHA-256 before it is unpacked into the cache. The frontend's files SHALL match a pinned digest. A Logseq.app frontend of another version SHALL leave the task to use the release archive; a `--static-dir` folder that fails the digest SHALL stop the task.

The task SHALL record the export's log in the run directory. It SHALL list the files the export failed to copy into its `assets/` folder in the report without counting them as differences, and it SHALL stop when the export fails. When the export runs out of memory, the task SHALL stop with a message that says so and names the heap it had, `--full` and `--memory`.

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

### Requirement: Build the same garden with lsg for the export comparison

`mise run parity:logseq-export` SHALL build `lsg` from the checkout and publish the garden into the same run directory. For the fixture garden it SHALL use `--filename-format triple-lowbar --include Tools --journals`, for the docs graph the options `docs:site` uses, and for logseq-encode-garden in a `--full` run the options `parity:build` uses without `--search`. For another garden it SHALL use the `lsg publish` options passed to the task, and it SHALL stop when another garden is given without options. It SHALL read the published pages' titles and URLs from the site's `lsg-site.json`.

#### Scenario: Fixture garden by default
- **WHEN** a contributor runs `mise run parity:logseq-export` without arguments
- **THEN** the task publishes `tests/fixtures/parity-garden` with `--filename-format triple-lowbar --include Tools --journals`

#### Scenario: Docs graph
- **WHEN** a contributor runs `mise run parity:logseq-export --garden logseq-gardener-docs`
- **THEN** the task publishes `logseq-gardener-docs` with `--filename-format triple-lowbar --include lsg --include Diataxis --homepage lsg --search --readable-urls`

#### Scenario: Another garden without options
- **WHEN** a contributor passes `--garden` with a garden other than the fixture garden, `logseq-gardener-docs` and the `--full` run's logseq-encode-garden, and no `lsg publish` options
- **THEN** the task stops and asks for the options that select the garden's pages

### Requirement: Check that completion offers every page in Logseq's export

`mise run parity:pages` SHALL check the garden passed with `--garden`, `tests/fixtures/parity-garden` by default. It SHALL build a release `lsg`, take Logseq's export of the garden from `--export` or build it as `parity:logseq-export` does, and read every page from the export's page list. For each page it SHALL type `[[` and the page's title in an unsaved buffer and count the page as offered when completion lists it among its first ten items, comparing names without the spaces at their ends and without regard to letter case, as Logseq's menu trims each name. A page that completion offers only in another letter case from Logseq's title SHALL count as offered in another spelling, since Logseq's `[[` menu shows the title as Logseq keeps it.

The task SHALL write a Markdown and a JSON report in a new run directory, grouping missed pages as property keys, task markers and priorities, block ids, and other pages, and listing each page offered in another spelling with Logseq's title and `lsg`'s. With `--check` it SHALL exit 1 when completion misses a page or offers one in another spelling.

#### Scenario: A property key with no page file
- **WHEN** a block in the garden has the property `rating:: 5` and no page file is named `rating`
- **THEN** Logseq's export lists the page `rating`, and the report lists it as a missed property key if completion leaves it out

#### Scenario: A name with a space at its end
- **WHEN** Logseq's export lists the page `MacOS ` and completion offers `MacOS` among its first ten items after `[[MacOS `
- **THEN** the report counts `MacOS ` as offered

#### Scenario: Reuse an export
- **WHEN** the task is passed `--export` with the folder of an earlier export of the same garden
- **THEN** it skips building Logseq's export and reads the page list from that folder

#### Scenario: A page offered in another spelling
- **WHEN** Logseq's export titles a page `author` and completion offers it as `Author`
- **THEN** the report lists `author` with `Author` under pages offered in another spelling, and `--check` exits 1

## ADDED Requirements

### Requirement: Keep the export within an agent's memory budget

`mise run parity:pages` and `mise run parity:logseq-export` SHALL keep a run without arguments within 1 GB of memory, the limit each agent on the project runs under. Without `--full`, Logseq's export SHALL run with a Node heap of 640 MB unless `NODE_OPTIONS` sets one.

With `--full`, each task SHALL check logseq-encode-garden, found with `ghq`, or the garden passed with `--garden`, and SHALL run itself again in a systemd user scope of its own with `MemoryMax` set by `--memory`, 8G by default, outside the scope of the process that started it. Logseq's export SHALL then get a Node heap of three quarters of that limit unless `NODE_OPTIONS` sets one. Where `systemd-run` is missing, the task SHALL run in place with that heap. `mise run parity:perf --advanced-queries` and `--first-party`, which export the whole garden, SHALL run in such a scope too, with its limit set by `--memory`. Each task's `#USAGE` SHALL name `--full` or `--memory`.

When the export runs out of heap or is killed, the task SHALL stop with a message that names running out of memory and the flag that gives the run more, instead of Node's crash output.

#### Scenario: Default run within the budget
- **WHEN** a contributor runs `mise run parity:pages` in a systemd scope with `MemoryMax=1G`
- **THEN** the task checks the fixture garden and finishes without the kernel killing a process

#### Scenario: Large garden without --full
- **WHEN** Logseq's export of the garden needs more than its 640 MB heap
- **THEN** the task stops with a message that the export ran out of memory, its heap, and that `--full` and `--memory` give it more

#### Scenario: Full run
- **WHEN** a contributor runs `mise run parity:pages --full`
- **THEN** the task checks logseq-encode-garden in a new systemd scope with `MemoryMax=8G`, and Logseq's export gets a heap of 6144 MB

#### Scenario: Heap chosen in NODE_OPTIONS
- **WHEN** `NODE_OPTIONS` holds `--max-old-space-size=4096` and the task runs with `--full`
- **THEN** Logseq's export runs with a heap of 4096 MB
