## MODIFIED Requirements

### Requirement: Evaluate simple queries over the reference index

The SDK SHALL evaluate a simple query over the selected visible documents with Logseq's meaning: `[[page]]` and `#tag` match blocks whose path references include the page or one of its aliases; `and`, `or` and `not` combine; `"text"` matches block source, case-sensitive; a bare word matches nothing; `task` and `todo` match task markers; `priority` matches priorities; `between` matches blocks on journals dated in the inclusive range, with `today`, `yesterday`, `tomorrow`, a journal page reference, or ±N `d`, `w`, `m` or `y` from the build date; `property` matches block properties; `page` matches blocks on a page; `page-property`, `page-tags`, `all-page-tags` and `namespace` return pages; `sort-by` orders the results; `sample` keeps N results chosen by a generator seeded with the query's block id. A query whose forms all return pages SHALL return pages; otherwise it SHALL return blocks. Any other form SHALL be an unsupported-form error naming the form. Withheld sources SHALL contribute nothing.

`between` SHALL also take a timestamp key before its dates, as Logseq 0.10.15's [`build-between-three-arg`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/db/query_dsl.cljs#L214-L229) does: `created-at` or `last-modified-at`, in any letter case, with `-` or `_`, and with or without a leading `:`. Its dates SHALL be those of the two-date form plus `now` and ±N `h` or `n`. The clause SHALL match no block, because Logseq 0.10.15 looks the key up as a string in a property map keyed by keywords and so matches none. When the key is another one, or a date is a page reference that names no journal, the SDK SHALL drop the clause, as Logseq does. The query builder text SHALL show the clause as `between: <key as written> ~ <end>`.

The clause decides no page's existence, so the page cases of the Logseq parity rule do not apply; a journal page reference as a date follows the two-date form.

#### Scenario: Path references
- **WHEN** the SDK evaluates `(and [[yazi]] [[card]])` over the encode garden at commit `083106d`
- **THEN** it returns 18 blocks on 13 pages

#### Scenario: Page results
- **WHEN** the SDK evaluates `(page-tags [[CLI/Tool]])` over the same garden
- **THEN** it returns 60 pages

#### Scenario: Relative dates
- **WHEN** the SDK evaluates `(between -30d today)` over the same garden with a build date of 2026-10-27
- **THEN** it returns 76 blocks

#### Scenario: Text
- **WHEN** the SDK evaluates `"lightweight database"` over the same garden
- **THEN** it returns 1 block

#### Scenario: Unsupported form
- **WHEN** the SDK evaluates `(frobnicate x)`
- **THEN** it returns an unsupported-form error naming `frobnicate`

#### Scenario: Timestamp between matches no block
- **WHEN** the SDK evaluates `(between created-at -7d today)` with a build date of 2026-10-27 over a garden whose journal for 2026-10-20 has a block with `created-at:: 1792800000000`
- **THEN** it returns no block, and `(not (between created-at -7d today))` returns every block

#### Scenario: Timestamp between reads Logseq's dates and spellings
- **WHEN** the SDK parses `(between CREATED_AT [[Oct 1st, 2026]] now)`, `(between :last_modified_at -1y +2m)` and `(between created-at -1w -12h)`
- **THEN** each parses as a timestamp `between` with the key as written, and the builder text of `(between created-at -7d today)` is `between: created-at ~ today`

#### Scenario: Timestamp between drops where Logseq drops
- **WHEN** the SDK parses `(and (task TODO) (between rating -7d today))` or `(between created-at [[tmux]] today)`
- **THEN** the `between` clause is dropped, leaving `(task TODO)` and a blank query
