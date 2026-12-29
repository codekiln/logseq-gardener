## MODIFIED Requirements

### Requirement: Check that completion offers every page in Logseq's export

`mise run parity:pages --garden <path>` SHALL build a release `lsg`, take Logseq's export of the garden from `--export` or build it as `parity:logseq-export` does, and read every page from the export's page list. For each page it SHALL type `[[` and the page's title in an unsaved buffer and count the page as offered when completion lists it among its first ten items. A page that completion offers only in another letter case from Logseq's title SHALL count as offered in another spelling, since Logseq's `[[` menu shows the title as Logseq keeps it.

The task SHALL write a Markdown and a JSON report in a new run directory, grouping missed pages as property keys, task markers and priorities, block ids, and other pages, and listing each page offered in another spelling with Logseq's title and `lsg`'s. With `--check` it SHALL exit 1 when completion misses a page or offers one in another spelling.

#### Scenario: A property key with no page file
- **WHEN** a block in the garden has the property `rating:: 5` and no page file is named `rating`
- **THEN** Logseq's export lists the page `rating`, and the report lists it as a missed property key if completion leaves it out

#### Scenario: Reuse an export
- **WHEN** the task is passed `--export` with the folder of an earlier export of the same garden
- **THEN** it skips building Logseq's export and reads the page list from that folder

#### Scenario: A page offered in another spelling
- **WHEN** Logseq's export titles a page `author` and completion offers it as `Author`
- **THEN** the report lists `author` with `Author` under pages offered in another spelling, and `--check` exits 1
