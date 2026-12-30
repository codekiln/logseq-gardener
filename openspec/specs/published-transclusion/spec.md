## Purpose

Define how published pages show block references, block embeds and page embeds like Logseq's published site, including nested shades, unavailable targets, Logseq's depth warnings, and the size budgets that keep embeds from slowing first paint.

## Requirements

### Requirement: Render block references like Logseq

The publisher SHALL render a resolved block reference as a link to the block's anchor on its page, holding `span.block-ref` with the SDK's display content: the first line through the inline renderer, a task checkbox for a task marker with the done style for `DONE`, and an inline heading at 1rem for a heading block, as `span.block-ref-heading` with `role="heading"` and its `aria-level`. The reference SHALL use the body text colour, a `0.5px` dashed bottom border in the link colour, `2px 0` padding and `cursor: alias`, in both themes. A labelled reference SHALL show its label inside `span.block-ref`.

#### Scenario: Done task reference
- **WHEN** a reader opens `Claude/Code`
- **THEN** the first block reference shows a checked checkbox and a page reference with its brackets, inside a dashed underline

#### Scenario: Reference destination
- **WHEN** a reader clicks a block reference
- **THEN** the browser opens the referenced block's anchor on its page

### Requirement: Render invalid block references as warnings

The publisher SHALL render a block reference that the SDK cannot resolve as `span.warning` with the title `Block ref invalid`, showing `((uuid))`, and SHALL keep its diagnostic.

#### Scenario: Missing uuid
- **WHEN** a test garden page references a uuid that no published block carries
- **THEN** the page shows `span.warning` titled `Block ref invalid` with `((uuid))` and the build reports a diagnostic

### Requirement: Render embeds as Logseq's wells

The publisher SHALL render a block embed as `div.embed-block` and a page embed as `div.embed-page`, each with Logseq's well: background, 8px radius, 8px margin and `12px 8px` padding, in both themes. The embedded blocks SHALL render through the outline renderer with bullets and collapse arrows, honouring each block's `collapsed::`, with no duplicate HTML IDs. A page embed SHALL start with a header holding the page icon and a link to the page in the link colour at 19.2px and weight 700, with no brackets.

#### Scenario: Block embed outline
- **WHEN** a reader opens `Spotify/Tool/TUI`
- **THEN** the embed shows a shaded well with bullets, and collapsing an embedded block works

#### Scenario: Page embed header
- **WHEN** a reader opens `AI/Coding/History`
- **THEN** each page embed shows a header linking to its phase page

### Requirement: Shade nested embeds

Each nested well SHALL take Logseq's next shade, from level 2 to level 5, the deepest level the nesting limit allows, in both themes.

#### Scenario: Second level
- **WHEN** a reader opens `AI/Coding/History` in the light theme
- **THEN** a well inside a well has the background `rgb(233,236,239)`

### Requirement: Render unavailable embeds like Logseq

The publisher SHALL render nothing for an unavailable block embed, the well and header with no body for a page embed whose page has no published file, and only the header for a self embed. A page that is not published SHALL appear in the header as text, without a link. Each case SHALL keep its diagnostic. Past the nesting limit, the publisher SHALL render `p.warning` reading `Embed depth is too deep` for an embed and `span.warning` reading `Block ref nesting is too deep` for a block reference.

#### Scenario: Unknown block embed
- **WHEN** a test garden page embeds an unknown uuid
- **THEN** the page shows nothing in its place and the build reports a diagnostic

#### Scenario: Depth limit
- **WHEN** a test garden chains seven page embeds
- **THEN** the sixth level shows `Embed depth is too deep`

### Requirement: Show a query box inside an embed

The publisher SHALL render a `{{query}}` macro or a `#+BEGIN_QUERY` block inside a block embed or a page embed as the query box it renders on the block's own page, with no diagnostic. The query SHALL run as its own block on the embedded page, so the block's properties, such as `query-table:: true`, apply, and the results match those on that page. Every page that embeds the query SHALL show the same box, numbered as on the embedded page, and the build SHALL report the query's diagnostics once. A query in an embed that query results show SHALL render the way query results render any query, which the `published-queries` requirement "List block results grouped by page" defines.

Logseq 0.10.15 draws the box in an embed: `macro-cp` in [`src/main/frontend/components/block.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/block.cljs#L1475) calls `macro-query-cp` with no check for `:embed?`, and `block-embed` and `page-embed` render the embedded blocks with their own `:block`, which `custom-query` in [`src/main/frontend/components/query.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/query.cljs#L150) takes as the query's block.

This requirement decides how an embedded block renders, not which pages `lsg` knows, so the page cases of the Logseq parity rule do not apply.

#### Scenario: Query in a page embed
- **WHEN** page `A` holds `{{query (task TODO)}}` and a `TODO` block, and page `B` holds `{{embed [[A]]}}`
- **THEN** `B` shows `A`'s query box with the `TODO` block in its results, and the build reports no `Unsupported` diagnostic

#### Scenario: Query in a block embed keeps its block's properties
- **WHEN** a block on page `A` with `query-table:: true` holds `{{query (task TODO)}}`, and page `B` embeds its parent block with `{{embed ((uuid))}}`
- **THEN** `B` shows the query's results as a table

#### Scenario: Advanced query in a page embed
- **WHEN** page `A` holds a `#+BEGIN_QUERY` block titled `Open tasks`, and page `B` embeds `A`
- **THEN** `B` shows a query box titled `Open tasks`

#### Scenario: Query after an embed in the same block
- **WHEN** a block on page `C` with `query-table:: true` holds `{{embed [[A]]}} {{query (task TODO)}}`
- **THEN** `C`'s own query shows its results as a table

### Requirement: Keep transclusion within budgets

The transclusion styles every page carries SHALL stay within 1 KB gzip. Transclusion SHALL add no script beyond the outline script. The fixture page that embeds the most SHALL stay within the 100 KB first-paint budget. `parity:budgets` SHALL check the style size in CI and SHALL fail when no fixture page holds an embed.

#### Scenario: Budget check
- **WHEN** CI runs `parity:budgets`
- **THEN** it fails if the transclusion styles exceed 1 KB gzip, if no fixture page holds an embed, or if an embedding fixture page exceeds 100 KB gzip
