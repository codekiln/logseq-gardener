## MODIFIED Requirements

### Requirement: Navigate ancestors and children

Every published source and generated namespace page that has a hierarchy in the namespace index SHALL show a Hierarchy section in the position the published reference sections set; journal pages and pages without a hierarchy SHALL have no section. The rows SHALL follow the garden's `:lsg/hierarchy-rows` setting in `logseq/config.edn`. With `:logseq`, the default, the rows SHALL be every namespace page under the page, as Logseq 0.10.15 lists them: pages with a selected stored page, generated namespace levels, and published pages that only links name. With `:with-files`, the rows for prefixes without a selected stored page SHALL be left out. In both modes a leaf lists its parent's path. The current page SHALL have no row of its own. The publisher SHALL remove top namespace breadcrumb navigation. The section SHALL hold a flat list with one row per path. Each row SHALL show its full path with slash separators, each segment labelled with the row's own spelling and linking independently to its cumulative prefix when that prefix has a destination. When the graph's `:ui/show-brackets?` is on, each segment SHALL show the page-reference brackets that inline page references show. Unavailable private, withheld, or alias-conflicting prefix destinations SHALL remain plain segment text without recreating routes. The section header SHALL be the foldable row with the chevron and the `Hierarchy` heading that the reference sections use, at 16px, weight 700 and 30% opacity, expanded by default. The list SHALL have a `12px 24px` margin, no padding and circle markers, and each row SHALL have `8px 0` margins. Labels and attributes SHALL be escaped. Semantic disclosure controls and links SHALL support keyboard operation, visible focus, and wrapping of long paths on narrow screens.

#### Scenario: Source page with ancestors and children
- **WHEN** A/B/C, A/B/C/D, A/B/C/E, and A/B/C/E/F are selected stored source pages
- **THEN** A/B/C displays the three rows A/B/C/D, A/B/C/E and A/B/C/E/F at the bottom, with separate links for every available cumulative prefix segment and no top breadcrumb

#### Scenario: Missing ancestor destination creates a gap
- **WHEN** Root and Root/Private/PublicChild are visible but Root/Private is withheld
- **THEN** Root's bottom list includes Root/Private/PublicChild, Private remains plain text in its row, and no navigation points to a standalone Root/Private destination

#### Scenario: Namespaced leaf shows its parent
- **WHEN** `tmux/Config/local` has no descendants
- **THEN** its Hierarchy holds the single row `tmux/Config`, with `tmux` and `Config` linked

#### Scenario: Plain page
- **WHEN** a reader opens `Abbreviation`, which has no `/`, no descendants and no namespaced alias
- **THEN** the page has no Hierarchy section

#### Scenario: Page with a namespaced alias
- **WHEN** a reader opens `AGI`, whose alias is `AI/General/Intelligence`
- **THEN** its Hierarchy holds the single row `AI/General`

#### Scenario: Similar sibling namespace
- **WHEN** A/B/C and A/B/Cousin are published
- **THEN** Cousin is absent from C's rows

#### Scenario: Expanded disclosure
- **WHEN** a page with multiple descendant levels is opened
- **THEN** the in-page rows are initially visible and the Hierarchy control can collapse and expand the whole list by keyboard

#### Scenario: Long mobile path
- **WHEN** a deep namespace with long segments is viewed at a narrow mobile width
- **THEN** complete path rows wrap within the available width and every available segment link remains keyboard reachable with visible focus

#### Scenario: Default rows list every level
- **WHEN** a garden without `:lsg/hierarchy-rows` selects `Show/Episode`, `Show/Episode/Asset/Audio/Full/mp3` and `Show/Episode/Asset/Audio/Trimmed/mp3`
- **THEN** `Show/Episode` lists 6 rows: `Asset`, `Asset/Audio`, `Asset/Audio/Full`, `Asset/Audio/Full/mp3`, `Asset/Audio/Trimmed` and `Asset/Audio/Trimmed/mp3` under its path, as Logseq 0.10.15 does

#### Scenario: Default rows list pages that only links name
- **WHEN** a garden without `:lsg/hierarchy-rows` publishes `Fruit` and `Fruit/Apple`, and a published block links `[[Fruit/Quince/Ripe]]`
- **THEN** `Fruit` lists `Fruit/Apple`, `Fruit/Quince` and `Fruit/Quince/Ripe`

#### Scenario: With files, generated intermediate rows are left out
- **WHEN** the garden sets `:lsg/hierarchy-rows :with-files` and a stored page has a stored descendant below several generated namespace levels
- **THEN** only the stored descendant appears as a row, with every available generated prefix still linked in its path with the dotted underline

#### Scenario: With files, a generated current page
- **WHEN** the garden sets `:lsg/hierarchy-rows :with-files` and the current page is a generated namespace with deeper stored descendants
- **THEN** all stored descendant rows appear, while the current page and generated-only descendants have no row

#### Scenario: An unknown value
- **WHEN** `logseq/config.edn` sets `:lsg/hierarchy-rows` to a value other than `:logseq` or `:with-files`
- **THEN** the build reports a diagnostic and uses `:logseq`

#### Scenario: Look on tmux
- **WHEN** a reader opens `tmux` at 1280×800 in the light theme
- **THEN** the heading, list, row and separator computed styles match the `gh-pages` build's within 1px, and each segment shows brackets

