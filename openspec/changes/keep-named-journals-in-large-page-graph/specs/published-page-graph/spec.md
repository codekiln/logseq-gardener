## MODIFIED Requirements

### Requirement: Load neighbourhoods per page

The publisher SHALL write each published page's neighbourhood, with journal nodes flagged, to `_graph/p/<hash>.json`, matching the page's route, when its gzip size is at most 100 KB. The card SHALL fetch that file only when it opens or the route changes, and lay it out in the graph worker with Logseq's default forces before its first frame. For a page whose neighbourhood exceeds 100 KB gzip, in a garden with journals, the publisher SHALL instead write to the same path a file that lists the titles of the journals the page names or tags, when that file is at most 100 KB gzip. With that file, the card SHALL fetch `_graph/journals.bin`, draw the page and its neighbours from it at the global positions, and, while Show Journals is off, leave out every journal other than the page itself and the listed journals, as Logseq 0.10.15 keeps the pages a page names ([`get-page-referenced-pages`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/db/model.cljs#L1201-L1225)) and leaves out only the journals that mention it. When neither file fits, or the garden has no journals, the publisher SHALL write no file, and the card SHALL fetch `_graph/default.bin` (or `journals.bin` with Show Journals on) and draw the neighbourhood from it at the global positions.

The rule decides only which journals stay. A page with a file, a page that only links, tags or property values name, an alias, a namespace parent, a name in a different letter case, a hidden page and the pages Logseq creates in every graph keep the treatment the global file gives them, because none of them is a journal. A journal without a file names nothing, so it has no neighbourhood large enough to reach the fallback.

#### Scenario: Small page

- **WHEN** a reader opens the card on `Foam`
- **THEN** the browser fetches `Foam`'s neighbourhood file and no global graph file

#### Scenario: Very large page

- **WHEN** a reader opens the card on `Logseq`, whose neighbourhood holds 60,000 edges
- **THEN** the browser fetches `Logseq`'s small file and the journals graph file, and draws `Logseq`'s neighbourhood from it without the journals that mention `Logseq`

#### Scenario: Very large page that names a journal

- **WHEN** a page over the limit names the journal `2026-12-27 Sun`, and a reader opens its card with Show Journals off
- **THEN** the card shows `2026-12-27 Sun`, and turning Show Journals on adds the journals that name the page

#### Scenario: Very large journal page

- **WHEN** a journal page over the limit is open and a reader opens its card with Show Journals off
- **THEN** the card draws the journal page and the pages it names, not "This page has no page graph."
