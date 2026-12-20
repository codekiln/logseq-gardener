## Purpose

Define opt-in selected-source search artifacts and deterministic query evaluation.

## Requirements

### Requirement: Selected-source search corpus

The publisher SHALL provide opt-in deterministic search artifacts built from selected visible original source. Stored titles, reference-only page titles and uniquely resolved aliases SHALL participate; generated namespace titles and property-content search SHALL be outside version1. Unresolved or ambiguous reference targets, hidden or excluded pages, macros, query programs, raw HTML, asset metadata and copied/transcluded text MUST contribute no terms or snippets, with one exception: a `{{youtube-timestamp}}` macro with a valid argument SHALL contribute its displayed time, as the published-media-embeds requirement "Show timestamps as text outside the page body" defines. Canonical-title body exclusions SHALL retain title results and remove body records.

#### Scenario: Public source refers to private content

- **WHEN** a selected public page references an excluded or private page and embeds a selected target
- **THEN** the index contains only safe original referring text and the target's own original content, without unavailable reference names or copied embed content

#### Scenario: Host excludes a generated-content slot page

- **WHEN** a host excludes a selected page body
- **THEN** its title remains searchable and its content records are absent

#### Scenario: Reference-only title

- **WHEN** a published block links `[[Deno Deploy]]`, which no file holds
- **THEN** the title index holds `Deno Deploy` with no block records, and the referring block's record holds the words `Deno Deploy`

#### Scenario: Macros in a block

- **WHEN** a published block reads `{{youtube-timestamp 620}} Agent skill {{tweet https://twitter.com/x/status/1}}`
- **THEN** the block's record holds `10:20 Agent skill` and no text from the `tweet` macro

### Requirement: Stable original destinations

Every search result SHALL identify its selected source page and an output-relative route. Content records SHALL use an actually emitted original anchor, preferring globally unique UUIDs and otherwise source offsets. Existing fragment reveal behavior SHALL open collapsed ancestors.

#### Scenario: Searchable child under collapsed parent

- **WHEN** a matching original child is nested inside collapsed source
- **THEN** its result points to an emitted anchor that the fragment reveal helper can expose

### Requirement: Versioned deterministic publication

Manifest, title index, shards and record chunks SHALL declare format version 5. The manifest SHALL be written at the fixed address `lsg-search-manifest.json`, SHALL carry the publication revision, the page URL scheme (`digest` or `readable`) and each page's number of block records in title index order, and SHALL list the title index, every shard and every chunk by content digest. Every generated page SHALL name the manifest's fixed address, without a revision, and SHALL load no search data eagerly. The pure validator SHALL reject unsupported versions, page counts that do not add up to the block total or disagree with the title index, digest mismatch and malformed record shape. A title index entry SHALL carry its page's route only when that route differs from the route its title gives under the manifest's URL scheme; the browser SHALL compute the route otherwise. Hosts SHALL be able to adapt routes using page title and source fragment without rewriting the index.

#### Scenario: Cached corpus from another publication

- **WHEN** a title index, shard or chunk's digest disagrees with the manifest
- **THEN** validation fails and no query results are accepted

#### Scenario: Version 2 data

- **WHEN** the controller receives a manifest that declares format version 2
- **THEN** validation fails with the reload message and no results are shown

#### Scenario: Version 3 data

- **WHEN** the controller receives a manifest that declares format version 3
- **THEN** validation fails with the reload message and no results are shown

#### Scenario: Version 4 data

- **WHEN** the controller receives a manifest that declares format version 4
- **THEN** validation fails with the reload message and no results are shown

#### Scenario: Pages name the fixed manifest

- **WHEN** a garden is published with search
- **THEN** every page links `lsg-search-manifest.json` with no revision in its markup, and the manifest's `revision` field identifies the publication

#### Scenario: Computable routes

- **WHEN** a garden is published with the default page URLs and search
- **THEN** the entry for `Deno Deploy` carries no route, search opens `p-<digest of "Deno Deploy">.html` for it, and an entry whose page was published at another route carries that route

### Requirement: Bounded pure query evaluation

The standalone evaluator SHALL normalize lowercase NFC text and collapse whitespace, bound query length, term count, results per group and plain-text snippet length, and return deterministic order. Empty queries SHALL return no page or block results; malformed and oversized queries SHALL report an explicit bounded error.

#### Scenario: Repeated equivalent Unicode queries

- **WHEN** equivalent composed or decomposed case variants are evaluated against the same index
- **THEN** the entire ordered result list is identical

### Requirement: Split search index

The publisher SHALL write a title index holding every page record, content shards that map normalized words to the blocks that contain them, and record chunks that hold block records. A shard SHALL name each block by its page's slot and its number among that slot's blocks, as the slot requirement defines, and SHALL write each word's blocks as one string of base-32 numbers. A shard SHALL hold the words that start with the same two characters, and SHALL split by the next character while it exceeds the shard budget. A one-character word SHALL be stored in the shard of its single character. A block whose page route and fragment digest is a multiple of 64 SHALL start a new segment of records; within a segment, a record chunk SHALL hold at most 256 consecutive block records, SHALL close at each multiple of 256 records from the segment's start and before the record that would take its gzip size past the chunk budget. The manifest SHALL list each chunk's first block number.

#### Scenario: Large shard splits

- **WHEN** the words starting with `th` exceed the shard budget
- **THEN** the manifest lists shards `thi`, `tho` and the others in place of `th`, and each stays within the budget

#### Scenario: Long blocks split a chunk

- **WHEN** 256 consecutive block records of one segment exceed the chunk budget gzipped
- **THEN** the publisher writes them as several chunks, each within the budget unless it holds a single record, and the browser finds each block's chunk from the listed first block numbers

#### Scenario: Shards name blocks by page

- **WHEN** a word appears in the second and fifth records of the only page in slot 3 and in the first record of the only page in slot 40
- **THEN** its shard entry is `"3103x50"`, the numbers 3, 1, 0, 3, 37 and 0, and the engine reads it as the same three blocks

### Requirement: Fuzzy page title matching

Page results SHALL be the results of the shared page search, the port of Logseq 0.10.15's `page-search`, over every published page title and every uniquely resolved alias, in the order it returns, as Logseq's [search dialog](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/cmdk.cljs) shows them. An alias SHALL be a result of its own, for its page and marked with the alias, as the dialog shows an alias page as its own row.

#### Scenario: Typo still finds the page

- **WHEN** a reader searches `tmx` in the search fixture garden
- **THEN** the page results start with `tmux/Config/local`, marked with its alias `tmux.conf.local`, and then `tmux`, which score the same and keep the order of Logseq's index

#### Scenario: Alias result

- **WHEN** a reader searches `tmux.conf.local`
- **THEN** the only page result is `tmux/Config/local`, marked as matched through its alias `tmux.conf.local`

#### Scenario: A title and its alias

- **WHEN** a reader searches `term` and the page `Terminal` has the alias `term`
- **THEN** the page results are `Terminal` marked with its alias `term`, then `Terminal`

### Requirement: Block word-prefix matching

A block SHALL match when every query word is the start of some word in the block's text. Matches SHALL rank by the number of query words that equal a whole word in the block, then by page title, then by position. The evaluator SHALL report the full match count of each group even when it returns at most 100 results.

#### Scenario: Two-word block query

- **WHEN** a reader searches `logseq query`
- **THEN** blocks containing words starting with `logseq` and with `query` match, and blocks containing only one of them do not

#### Scenario: Count beyond the result limit

- **WHEN** 2,000 blocks match `tmux`
- **THEN** the Blocks group reports a count of 2,000 and returns 100 results

### Requirement: Page slots

Each page with at least one block record SHALL have a slot: its route's 64-bit FNV-1a digest modulo the slot count, which SHALL be the smallest power of two at least four times the number of such pages. A slot's blocks SHALL be its pages' block records, page by page in route byte order and in record order within a page. The engine SHALL compute the same slots from the title index and the manifest's block counts.

#### Scenario: Slot count

- **WHEN** a garden has 9,186 pages with block records
- **THEN** there are 65,536 slots, and they stay 65,536 until such pages number more than 16,384

#### Scenario: Two pages share a slot

- **WHEN** pages `p-a.html` with 3 blocks and `p-b.html` with 2 blocks have the same slot
- **THEN** the slot's blocks 0 to 2 are `p-a.html`'s and its blocks 3 and 4 are `p-b.html`'s
