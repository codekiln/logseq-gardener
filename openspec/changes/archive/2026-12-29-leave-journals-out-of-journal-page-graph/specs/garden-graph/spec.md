## MODIFIED Requirements

### Requirement: Return a page's neighbourhood

The SDK SHALL return a page's page graph as Logseq builds it: the page, the pages it refers to through itself and its aliases, the pages that refer to it, and its tags, with edges from the page to each page it refers to and each tag, from each referring page to the page, between any two of the other nodes, and the namespace edges among them. Referring journal pages SHALL be included only when journals are on, on a journal page too, as Logseq 0.10.15's [`get-pages-that-mentioned-page`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/db/model.cljs#L1201-L1225) adds `[?mentioned-page :block/journal? false]` whenever Show Journals is off. Journal pages the page refers to SHALL be included either way, as Logseq's referenced pages keep them.

#### Scenario: Small neighbourhood

- **WHEN** the neighbourhood of `Foam` is computed on the encode garden with journals off
- **THEN** it holds the nodes and edges Logseq's Page graph shows for `Foam`, minus pages `lsg` does not publish and their references

#### Scenario: Journals toggle

- **WHEN** a journal page refers to `tmux` and the neighbourhood of `tmux` is computed with journals on
- **THEN** that journal page is a node with an edge to `tmux`, and with journals off it is absent

#### Scenario: Journals that name a journal page

- **WHEN** the journal `Oct 21st, 2026` refers to the journal `Oct 22nd, 2026`, and the neighbourhood of `Oct 22nd, 2026` is computed with journals off
- **THEN** `Oct 21st, 2026` is absent, and with journals on it is a node flagged journal-only with an edge to `Oct 22nd, 2026`

#### Scenario: Journals a journal page names

- **WHEN** the journal `Oct 22nd, 2026` refers to the journal `Oct 23rd, 2026`, and the neighbourhood of `Oct 22nd, 2026` is computed with journals off
- **THEN** `Oct 23rd, 2026` is a node with an edge from `Oct 22nd, 2026`

#### Scenario: A page that names a journal page

- **WHEN** the page `tmux` refers to the journal `Oct 22nd, 2026`, and the neighbourhood of `Oct 22nd, 2026` is computed with journals off
- **THEN** `tmux` is a node with an edge to `Oct 22nd, 2026`
