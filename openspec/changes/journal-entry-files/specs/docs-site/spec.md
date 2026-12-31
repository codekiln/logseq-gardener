## ADDED Requirements

### Requirement: The published journal includes unfolded entries

Before it builds the site, the Docs site workflow SHALL run `mise run docs:journal-fold`, so each journal page on the site ends with the entries of `logseq-gardener-docs/.journal-entries/` for its day, in merge order, as one top-level block each. A day with entries and no journal file SHALL get a journal page. Entry files are in a hidden folder, so the site SHALL publish no page for an entry file.

This requirement decides which journal pages the site publishes. Logseq 0.10.15 skips hidden folders when it loads a graph, and `lsg` does the same ([lsg/Ref/Garden-Loading](https://github.com/codekiln/logseq-gardener/blob/main/logseq-gardener-docs/pages/lsg___Ref___Garden-Loading.md)), so an entry file is never a page in either. The fold writes ordinary journal files, so every other page case in `.rulesync/rules/logseq-parity.md` loads and publishes as it does today: only the journal with a file and the journal without one are affected, and the scenarios cover both.

#### Scenario: An entry for a day that has a journal

- **WHEN** the site is built on a commit that holds `journals/2026_12_30.md` and the entry file `.journal-entries/2026_12_30/ghi-2133-journal-without-conflicts.md`
- **THEN** the page `2026-12-30` shows the journal's blocks followed by the entry's block

#### Scenario: An entry for a day without a journal

- **WHEN** the site is built on a commit whose only file for 2026-12-31 is `.journal-entries/2026_12_31/ghi-1-first.md`
- **THEN** the site has the page `2026-12-31` with the entry's block, and no page named `ghi-1-first`
