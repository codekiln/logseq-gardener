## MODIFIED Requirements

### Requirement: Compare rendered pages with Logseq's export

`mise run parity:logseq-export` SHALL serve both builds from one server on 127.0.0.1 and read each page `lsg-site.json` lists as a page or journal in headless Chromium, in the `lsg` build and at the Logseq route of the same title. It SHALL load each Logseq page from a blank page and wait until the document title names the page. It SHALL scroll Logseq's page until the text of its blocks stops growing.

On both sides the task SHALL read the browser's rendered text of the page's blocks, without the page properties box and without Logseq's reference-count badge, and compare the words, ignoring letter case and punctuation and counting repeats. It SHALL read the rows of each build's page properties box as key and value and compare them.

The task SHALL write a JSON report and a Markdown summary into a new directory `.try/parity/<UTC time>/`, naming for each page the words only one build shows, the property rows only one build shows, and a page that did not load. It SHALL list the Logseq pages with blocks that the `lsg` build does not publish. It SHALL exit 1 when any page differs and leave the garden's files unchanged.

#### Scenario: Same words in both builds
- **WHEN** a page's blocks show the same words in both builds
- **THEN** the report counts the page as matching

#### Scenario: Reference-count badge
- **WHEN** Logseq shows a count beside a block that other blocks reference
- **THEN** the count is left out of Logseq's text, and the page matches when the blocks otherwise show the same words

#### Scenario: Word split across highlight spans
- **WHEN** syntax highlighting puts `2` and `px` of `2px` in separate elements
- **THEN** both builds read the word `2px`

#### Scenario: Blocks Logseq renders after scrolling
- **WHEN** Logseq renders the end of a long page only after it is scrolled into view
- **THEN** Logseq's text includes the end of the page

#### Scenario: Property row only in Logseq
- **WHEN** Logseq's properties box on a page shows a row, such as `alias: Logseq Gardener`, that the `lsg` box lacks
- **THEN** the report names that row for the page, and the task exits 1

#### Scenario: Logseq page that does not load
- **WHEN** Logseq's document title never names an `lsg` page's title
- **THEN** the report names the page as missing from Logseq's export, and the task exits 1

#### Scenario: Page outside the lsg options
- **WHEN** Logseq's export holds a page with blocks that the `lsg` options do not select
- **THEN** the report lists the page, and the listing alone leaves the exit status at 0

#### Scenario: Garden unchanged
- **WHEN** the task finishes on a garden in a Git checkout
- **THEN** `git status` reports the same files in the garden as before the run
