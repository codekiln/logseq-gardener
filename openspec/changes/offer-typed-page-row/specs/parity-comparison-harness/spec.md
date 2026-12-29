## MODIFIED Requirements

### Requirement: Check that completion offers every page in Logseq's export

`mise run parity:pages --garden <path>` SHALL build a release `lsg`, take Logseq's export of the garden from `--export` or build it as `parity:logseq-export` does, and read every page from the export's page list. For each page it SHALL type `[[` and the page's title in an unsaved buffer and count the page as offered when completion lists it among its first ten items, comparing names without the spaces at their ends and without regard to letter case, as Logseq's menu trims each name. A page that completion offers only in another letter case from Logseq's title SHALL count as offered in another spelling, since Logseq's `[[` menu shows the title as Logseq keeps it.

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

### Requirement: Count expected differences apart in the completion page check

`mise run parity:pages` SHALL NOT ask completion for a page of Logseq's export whose name is a block id, since only `[[…]]` references make pages and Logseq writes block references as `((uuid))`, or a flashcard property such as `card-repeats`, which the Logseq app makes no page for. After asking, it SHALL also put apart a page that completion lists only past its first ten items, because lsg orders the menu as Logseq does and Logseq's menu ranks such a page past its first ten too, and a page completion does not offer whose name is that of a Markdown file outside `pages/` and `journals/` that a fresh checkout of the garden's repository would not hold, such as a file git ignores or a file in a repository nested in the garden, which lsg leaves out as [Issue #252](https://github.com/codekiln/logseq-gardener/issues/252) decided. The report SHALL list each group with its reason and SHALL NOT count them as misses or let them change the exit status of `--check`.

#### Scenario: A block id from a block reference
- **WHEN** a block writes `{{embed ((6571d0b4-1f2a-4c3d-9e8f-0123456789ab))}}` and Logseq's export lists that id as a page
- **THEN** the report lists it under expected differences with the reason that block references make no page, and the missed count leaves it out

#### Scenario: A flashcard property
- **WHEN** a card block writes `card-repeats:: 1` and Logseq's export lists the page `card-repeats`
- **THEN** the report lists it under expected differences

#### Scenario: A page Logseq ranks past the first ten
- **WHEN** completion lists the page `1/9/9` twelfth after `[[1/9/9`, behind shorter names such as `19/9`
- **THEN** the report lists `1/9/9` under expected differences, and the missed count leaves it out

#### Scenario: A page from a git-ignored file
- **WHEN** git ignores `tools/` and Logseq's export lists the page `issue_1` from `tools/issue_1.md`
- **THEN** the report lists `issue_1` under expected differences when completion does not offer it

### Requirement: Read Logseq's `[[` menu in the desktop app

`mise run parity:menu --garden <path> <query>...` SHALL open a copy of the garden, without `.git` and `assets/`, in the Logseq 0.10.15 desktop app with a throwaway home folder, wait until Logseq has parsed the garden, however long a large garden takes up to the task's parse limit, type `[[` and each query into a block, and report for each query the items of Logseq's menu in order, marking the item that makes a new page. The report SHALL go to stdout and to `logseq-menu.md` and `logseq-menu.json` in a new run directory. The task SHALL change no file of the garden.

The app SHALL come from `--app`, otherwise from Logseq.app on macOS, otherwise from the official 0.10.15 Linux release archive pinned in `scripts/parity/logseq-export/source.json`, which SHALL match its pinned SHA-256 before it is unpacked into `~/.cache/logseq-gardener/logseq-app/`. The Node packages SHALL be installed from a committed lockfile.

#### Scenario: The fixture garden
- **WHEN** a developer runs `mise run parity:menu --garden tests/fixtures/lsp-garden fru`
- **THEN** the report lists `Fruit`, `fru` marked as a new page, `Fruit/Pear`, `Fruit/Apple` and `Fruit/Quince`, in that order

#### Scenario: No Logseq app
- **WHEN** the machine has no Logseq.app, no `--app` is passed and the cache is empty
- **THEN** the task downloads the pinned release archive once, checks its SHA-256 and caches the app for later runs

#### Scenario: Archive digest mismatch
- **WHEN** the downloaded archive differs from its pinned SHA-256
- **THEN** the task stops before it unpacks anything and names the expected and the found digest

#### Scenario: A large garden
- **WHEN** a developer runs `mise run parity:menu` on a garden of many thousand pages
- **THEN** the task waits for Logseq to parse the garden and reports each menu
