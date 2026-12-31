## Purpose

Define safe published namespace destinations, ancestor navigation, and child discovery.

## Requirements

### Requirement: Derive safe namespace destinations

The publisher SHALL derive namespace navigation only from slash-separated prefixes of selected visible original page titles. Selected source pages SHALL retain their existing routes and content. Missing or ordinarily unselected intermediate namespaces SHALL receive navigation-only destinations derived from visible prefixes, without importing unselected source content, aliases, properties, or assets. The publisher SHALL classify stored source-title visibility before selection and SHALL suppress generated destinations matching any private or visibility-withheld source title, including ancestors outside include roots. Aliases SHALL create no hierarchy nodes. A generated prefix colliding with a selected alias SHALL remain without a generated destination. A generated destination SHALL take the spelling Logseq 0.10.15 keeps for the prefix: that of the file that refers to it, by a title under it or by a name its blocks write, and spells it on the Logseq app's first load, among every file of the garden that Logseq reads, published or not, though a file outside the publication adds no destination, as the `garden-index` requirement "Spell a page without a file as the Logseq app's first load does" defines, with a name a block writes winning over the file's title, as the `garden-index` requirement "Spell a title's namespace parent as Logseq keeps it" defines. The Hierarchy section's rows SHALL use that spelling. Route or unresolved name collisions SHALL fail before output creation.

#### Scenario: Missing intermediate namespaces
- **WHEN** only Instruments/Synth/Preset is selected and visible
- **THEN** Instruments and Instruments/Synth receive navigation-only destinations linked to the visible descendant

#### Scenario: Unselected ordinary ancestor
- **WHEN** Instruments has an unselected source body and Instruments/Synth is selected and visible
- **THEN** the generated Instruments destination contains navigation derived from visible descendants and no source body, alias, property, or asset from the unselected document

#### Scenario: Private ancestor outside include roots
- **WHEN** Secret is private and only Secret/PublicChild is included and visible
- **THEN** Secret receives no generated route or linked standalone destination and none of its source content or assets appears in output

#### Scenario: Hidden-only branch
- **WHEN** excluded or private pages are the only source of a namespace prefix
- **THEN** that prefix and its descendants contribute no generated navigation title or destination

#### Scenario: Alias collision
- **WHEN** a selected source page declares an alias equal to a potential generated namespace prefix
- **THEN** the prefix receives no synthetic route and existing source alias, embed, and homepage resolution retains its behavior

#### Scenario: The file Logseq reads last in a batch spells a generated destination
- **WHEN** `first.md` has the title `tree/A` and `second.md` has the title `Tree/B`, both in one batch, and both are selected and visible
- **THEN** the generated destination is titled `Tree`, and with readable URLs its folder is `Tree/`

#### Scenario: A block's link wins over its file's title
- **WHEN** `pages/tmux___Session___Window.md` exists and `pages/tmux___Session___picker.md`, which Logseq reads last in the batch, writes `[[tmux/session/Window]]`
- **THEN** the generated destination for the prefix is titled `tmux/session`

#### Scenario: A skipped journal spells a generated destination
- **WHEN** the garden is published without journals, `Deno/Q/Why install deno globally` is selected and visible, `journals/2024_01_01.md` writes `[[DENO/Q]]`, and a whiteboard ends the first batch after it
- **THEN** the generated destination for the prefix is titled `DENO/Q`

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

### Requirement: Preserve index and source publication contracts

The complete page index SHALL list each selected source page, generated namespace destination and reference-only page once with its full logical title and local route. SiteReport.pages SHALL continue counting selected source documents only. Page references, tags and page-valued properties SHALL resolve to generated namespaces through the shared page-name index. Generated namespaces SHALL remain separate from alias, block, transclusion, and homepage lookup. Homepage output, source routes, media rendering, and transclusion behavior SHALL retain their existing contracts.

#### Scenario: Indexed synthetic ancestors
- **WHEN** one selected source page requires two generated namespace ancestors
- **THEN** the complete index lists all three destinations and the source page count remains one

#### Scenario: Generated namespace is selected as homepage or embed
- **WHEN** a caller requests a source-absent generated namespace as homepage or a source page embeds it
- **THEN** homepage validation fails or the embed keeps its existing unavailable fallback, respectively

#### Scenario: Retained rendering
- **WHEN** a selected homepage includes supported media and selected-content transclusions
- **THEN** hierarchy navigation is added while its existing rendered content, media destinations, block links, and transclusions retain their behavior

#### Scenario: Text link to a generated namespace
- **WHEN** a selected page's block links `[[AI]]`, and `AI` is a generated namespace destination because `AI/General` is selected
- **THEN** the link opens the generated `AI` page and the build reports no unresolved reference for it

### Requirement: Space hierarchy path separators

The default stylesheet SHALL give hierarchy slash separators an 8px horizontal margin on either side and 30% opacity. Separators SHALL remain unlinked text, and paths SHALL retain natural wrapping.

#### Scenario: Read namespace segments
- **WHEN** a generated page displays the hierarchy path `GitP/A/Session/26/10/22-Thu`
- **THEN** each slash has 8px of space on both sides at 30% opacity while the existing segment links remain intact

#### Scenario: Wrap a long path
- **WHEN** a hierarchy path exceeds the available width on a narrow screen
- **THEN** the path continues to wrap without a forced no-wrap separator container

### Requirement: Distinguish namespace destinations

The publisher SHALL visibly label generated namespace pages as Namespace. Links to generated namespace destinations, including hierarchy segments, All pages rows, and page references and tags in page text, SHALL have a distinction beyond color and an accessible Namespace name; hierarchy rows and All pages rows SHALL carry no Namespace badge. Selected stored source pages SHALL retain ordinary page labels even when empty. Classification SHALL use only selected visible source routes: missing and ordinarily unselected source ancestors SHALL have the same Namespace presentation. Withheld and alias-conflicting ancestors SHALL retain their existing unavailable behavior. Full logical anchor text in the page index SHALL remain unchanged. Source-only alias, embed, homepage, route, and count contracts SHALL remain intact.

#### Scenario: Generated and stored destinations

- **WHEN** a selected stored page needs a generated ancestor, and another selected stored page has an empty body
- **THEN** only the generated ancestor has the Namespace page status and the distinct link style, including in hierarchy segments and All pages rows

#### Scenario: Unselected ancestor privacy

- **WHEN** one generated ancestor has an ordinary unselected source file and another has no source file
- **THEN** both have identical Namespace status without source file paths, content, or existence claims

#### Scenario: Safe index labels and private gaps

- **WHEN** the index and hierarchy include generated destinations while a private or alias-conflicting prefix is unavailable
- **THEN** generated index anchors keep their exact full logical names, generated links identify Namespace status, and unavailable prefixes receive no new route

#### Scenario: Rows without badges

- **WHEN** a reader opens `tmux`, whose rows include paths through the generated `tmux/Command`, and All pages, which lists `tmux/Command`
- **THEN** no hierarchy row or All pages row shows a Namespace badge and the generated links keep their style

#### Scenario: Page reference in text

- **WHEN** a block links `[[Ableton/Live]]`, a generated namespace destination
- **THEN** the link has the distinct link style and the accessible Namespace name

### Requirement: Load long hierarchy lists as the reader scrolls

A page's HTML SHALL hold at most the first 100 hierarchy rows. The publisher SHALL write the remaining rows, in order, to fragment files in the site's `_refs/` directory, about 500 rows per file. When the reader scrolls near the end of the loaded rows, the references script SHALL fetch the next file and append its rows. Without scripts, the section SHALL end with a link to the first fragment, and each fragment SHALL be a readable page linking to the next. Fragments SHALL follow the same escaping, link and withholding rules as in-page rows.

#### Scenario: Large namespace root
- **WHEN** a reader opens `Person`
- **THEN** the page holds 100 rows, scrolling to the end of the list loads the rest in order, and the full list matches the namespace index's rows

#### Scenario: Scripts off
- **WHEN** a reader with scripts disabled opens `Person`
- **THEN** the section shows 100 rows and a link to the first fragment, which shows the next rows and links to the next fragment

#### Scenario: Short list
- **WHEN** a page has at most 100 rows
- **THEN** all rows are in the page and no hierarchy fragment is written for it

### Requirement: Keep the hierarchy section within budgets

The `[hierarchy]` table in `docs/parity/budgets.toml` SHALL set: at most 100 inline rows, hierarchy styles at most 0.5 KB gzip on every page, `references.js` growth at most 1 KB minified, each hierarchy fragment at most 100 KB gzip, peak phone heap at most 20 MB after scrolling `Microfreak`'s list to the end, and whole-garden build time at most 10% above the build before this change. `parity:budgets` SHALL check the size budgets in CI, including that `Person` and `Microfreak` stay within the `[desktop]` and `[phone]` first-paint budgets and that a fixture namespace grown by 2,000 pages leaves its root page's size unchanged within 1 KB; `parity:perf` SHALL mark the others.

#### Scenario: Grown namespace
- **WHEN** 2,000 pages are added under one namespace in the `parity:budgets` fixture garden
- **THEN** the namespace root's page grows by at most 1 KB and every hierarchy fragment stays within 100 KB gzip
