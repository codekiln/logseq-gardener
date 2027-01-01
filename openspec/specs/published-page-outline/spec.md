## Purpose

Define how the published page shows its title and outline like Logseq: styling, task markers, collapse and expand, block zoom and the outline's performance budgets.

## Requirements

### Requirement: Style the title and outline like Logseq

The publisher SHALL mark the root outline of each page and each journal-feed article with the `outline` class and style it as Logseq's published site does: the page title at 36px, weight 300, 24px above the content; no browser list markers; a 6px round bullet centred in a 14px column at every depth, with a hover disc; children indented 29px with a 2px guide line; 2px block padding and a 1.6 line height. Headings `h1`–`h6` SHALL use Logseq's sizes and weights (32px/300, 24px/300, 19.2px/600, 16px/600, 13.28px/600, 12px/600), with a 1px bottom rule under h1 and h2, and keep their bullet. Colours SHALL come from theme tokens in both themes. The outline SHALL follow page properties directly, with no empty paragraph between them. Lists inside a block's content and Linked References contexts SHALL keep their current style.

#### Scenario: Headings and bullets on a fixture page
- **WHEN** a reader opens `1Password/Account/Service` at 1280px wide
- **THEN** the title's computed size and weight are 36px and 300, the h1, h2 and h3 blocks match Logseq's sizes, weights and rules, no outline item shows a list marker, and each level's bullet sits within 2px of its x position in Logseq's build

#### Scenario: No empty paragraph
- **WHEN** a page has page properties followed by a blank line and an outline
- **THEN** the published page has no empty paragraph between the properties and the outline

### Requirement: Render task markers

The publisher SHALL render a task block's marker before its text as Logseq does: a disabled unchecked checkbox and the marker word as a label for TODO, DOING, NOW, LATER, WAIT, WAITING and IN-PROGRESS; a disabled checked checkbox for DONE; no checkbox or label for CANCELED and CANCELLED. A priority SHALL render with its brackets, `[#A]`, linked to page `A` when that page is published.

The publisher SHALL put a task's checkbox, label, priority and text in one `span` whose class is the task's marker word in lower case, the class Logseq 0.10.15 gives a task's title ([block.cljs L1965-1967](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/block.cljs#L1965-L1967)). The built-in stylesheet SHALL draw a line through `.done`, `.canceled` and `.cancelled`, as Logseq's stylesheet does ([common.css L216-221](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/common.css#L216-L221)). A rule for the same classes in the file passed with `--stylesheet` SHALL take precedence over the built-in line.

#### Scenario: Mixed tasks
- **WHEN** a page has DOING, TODO and DONE blocks
- **THEN** the DOING and TODO blocks show unchecked disabled checkboxes and their labels, and the DONE block shows a checked disabled checkbox and a line through its first line

#### Scenario: Priority
- **WHEN** a block reads `TODO [#A] ship` and page `A` is not published
- **THEN** the block shows `[#A]` as text after the TODO label

#### Scenario: Logseq's task classes
- **WHEN** a page has blocks marked TODO, DONE, CANCELED and CANCELLED
- **THEN** each block's first line is in a `span` with the class `todo`, `done`, `canceled` or `cancelled`

#### Scenario: A `--stylesheet` rule turns off the strike-through on done and cancelled tasks
- **WHEN** the site is published with `--stylesheet` naming a file that holds `.done, .canceled, .cancelled { text-decoration: none; }`
- **THEN** in a browser, DONE, CANCELED and CANCELLED blocks show no line through, and without the stylesheet they show one

### Requirement: Collapse and expand any block

On a page with an outline, readers SHALL be able to collapse and expand any block that has children by its own stable, focusable arrow or by the strip over its children's guide line. Each arrow SHALL have a target at least 24px square directly left of and vertically centered on its owning bullet, including heading bullets. Moving continuously from a nested block's text through its gutter to its arrow SHALL retain that arrow's owner. Closed arrows SHALL remain visible without hover; keyboard focus and touch pointers SHALL expose usable controls before hover. Arrow activation SHALL toggle only its owner and update its accessible expanded state. The initializer SHALL be idempotent and support newly inserted page and journal-feed outlines; native authored disclosures SHALL remain usable without JavaScript. A collapsed block SHALL show its bullet on a filled disc. The state SHALL last only in the open tab. Navigating to a block anchor inside a reader-collapsed block SHALL expand its collapsed ancestors.

#### Scenario: Collapse an ordinary block
- **WHEN** a reader clicks the arrow on `Important limitations` on `1Password/Account/Service`, then clicks it again
- **THEN** its children are hidden and its bullet shows the filled disc, and the second click shows the children again

#### Scenario: Linked block inside a folded block
- **WHEN** a reader has collapsed a block and then follows a link to a block anchor inside it
- **THEN** the collapsed block expands and the target is visible

#### Scenario: Stable nested pointer target
- **WHEN** a reader moves continuously from a nested heading through its gutter to its arrow
- **THEN** the same block owns the arrow throughout and one click toggles only that block

#### Scenario: Keyboard and touch before hover
- **WHEN** a reader first reaches an expanded or closed parent using a keyboard or touch pointer
- **THEN** its own focusable control is available, a closed arrow is already visible, and native activation updates its expanded state

#### Scenario: Heading alignment and replacement content
- **WHEN** plain blocks and headings are initialized, or a host inserts replacement page or journal content and initializes it repeatedly
- **THEN** each expandable block has one arrow at least 24px square centered on its own bullet, leaf blocks have none, and existing zoom, fragment and collapse behavior remains available

### Requirement: Zoom into a block

Clicking a bullet, or pressing Enter on a focused bullet, SHALL open the zoomed view of that block at `<page>#zoom/<identifier>`, using the SDK's identifier for the block. The zoomed view SHALL show a breadcrumb and then the block as the outline's root, with its bullet and all its descendants expanded, and SHALL hide the page title, page properties, the namespace hierarchy section, Linked References and every other block. The breadcrumb SHALL hold a link to the page, then up to three nearest ancestors as links to their own zoomed views, with `⋯` after the page when more ancestors are hidden, and SHALL omit the zoomed block. Leaving the zoom address SHALL restore the page view with the reader's earlier collapse state. In a journal-feed article, a bullet SHALL open the journal's page at the block's zoom address. An unknown identifier SHALL leave the page view.

#### Scenario: Zoom into a nested collapsed block
- **WHEN** a reader opens `rw-cli` at `#zoom/1.1.1.2`, the collapsed block below `rw-cli list - list items in Readwise/Reader`
- **THEN** the breadcrumb reads `rw-cli › rw-cli - An open-source… › Commands › rw-cli list - list items in Readwise/Reader`, the block and its children are shown expanded, and the title and Linked References are hidden

#### Scenario: Stable address
- **WHEN** a reader saves a zoom address for a block without `id::` and the unchanged garden is published again
- **THEN** the address opens the same block

#### Scenario: Back to the page
- **WHEN** a reader in a zoomed view presses the browser's Back button
- **THEN** the page view returns with the blocks the reader had collapsed still collapsed

### Requirement: Keep the outline within performance budgets

The outline SHALL add no file per block and no graph data to the browser. `lsg-outline.js` SHALL be at most 8 KB uncompressed and load after the page's `load` event. The outline CSS SHALL add at most 1.5 KB gzip to each page. The `tmux` fixture page SHALL stay under 100 KB gzip and grow by at most 2 KB gzip. A bullet click on `tmux` SHALL paint the zoomed view within 50 ms on the desktop profile and 150 ms on the phone profile. The existing budgets for data and script before the title and for peak heap SHALL hold. CI SHALL check the script and page sizes, and the comparison harness SHALL record the zoom time.

#### Scenario: Budgets in CI
- **WHEN** `parity:budgets` runs on the fixture garden
- **THEN** it fails if `lsg-outline.js` exceeds 8 KB, the outline styles exceed 1.5 KB gzip, or the largest fixture page exceeds its size budget

#### Scenario: Zoom timing recorded
- **WHEN** `parity:perf --record` runs on the encode garden
- **THEN** the `lsg/Ref/Logseq-Compatibility/Performance` page gains the zoom time on `tmux` for both profiles, marked when over budget

### Requirement: Break long words to fit the screen

The publisher SHALL break a word in an outline block that does not fit the block's width, as Logseq's block content does, so no outline block makes the page wider than the screen. A word that fits SHALL NOT break. Code blocks SHALL keep their own horizontal scrolling.

#### Scenario: Long page reference on a phone
- **WHEN** a reader opens `GitP/A/Session/26/10/24-Sat` at 390×844 with every block expanded
- **THEN** the page is 390px wide and each `Ableton/Live/Mode/Arrangement` link ends within the screen

### Requirement: Report rejected property names as a diagnostic

Where the publisher shows Logseq's "Invalid property names" warning for a block's properties or a page's leading properties, it SHALL report one diagnostic for that properties block, under the file that holds it. The message SHALL be `Invalid property names: ` followed by the names the warning shows, in the same order, separated by `, `. A block shown in an embed, Linked References or query results SHALL report the diagnostic under its own file, once, and not at all when that file reports it for its own page. The diagnostic SHALL leave the exit status and the published files unchanged.

#### Scenario: A block that starts with a property in code

- **WHEN** a page holds the block `` - `Logseq_Entity:: [[Visible/Asset]]` identifies a local asset. ``
- **THEN** the report holds one diagnostic for that page's file, ``Invalid property names: `logseq-entity``

#### Scenario: Page properties with two rejected names

- **WHEN** a page's leading properties include the lines `` `owner_name:: x `` and `` `Kind:: y ``
- **THEN** the report holds one diagnostic for that page's file, ``Invalid property names: `owner-name, `kind``

#### Scenario: An embedded block

- **WHEN** page `Visible/Hub` embeds page `Visible/Asset`, whose block starts with `` `logseq-entity:: [[Visible/Asset]]` ``
- **THEN** the report holds the diagnostic once, under the file of `Visible/Asset`, and none under the file of `Visible/Hub`

#### Scenario: Encode garden

- **WHEN** the encode garden at `cbab08523e` is published
- **THEN** the report holds 14 such diagnostics on 12 pages, and at `9860577214`, after the blocks were rewritten, none

### Requirement: Hide the bullet of a block with no text

Where the SDK reports that Logseq hides a block's bullet, the publisher SHALL add the class `lsg-empty` to the block's list item, in a page's outline, in an embed and in a Linked References copy. The shared stylesheet SHALL hide that block's bullet while the pointer is not over the block's row and show it while the pointer is over the row, as Logseq does. The block SHALL keep its bullet element, so the outline script and View as slides still find the block. Pages SHALL load no script for this.

#### Scenario: Asset page of the encode garden

- **WHEN** a reader opens `Logseq/Entity/Asset` published from the encode garden
- **THEN** the block under "Frontmatter and body" that shows Logseq's "Invalid property names" warning has no visible bullet, and its bullet appears while the pointer is over the block

#### Scenario: Encode garden

- **WHEN** the encode garden is published
- **THEN** the blocks without a visible bullet are the blocks without a visible bullet in Logseq's build of the same garden

### Requirement: Show Logseq's warning for rejected property names

Where a block or a page has property names that Logseq rejects, the publisher SHALL show Logseq's warning in place of their properties: a `div.invalid-properties.mb-2` holding a `div.warning` titled "Invalid properties" with the text "Invalid property names: " and a `button.p-1.mr-2` for each name the SDK reports, followed by a `code` element with Logseq's text "Property name begins with a non-numeric character and can contain alphanumeric characters and . * + ! - _ ? $ % & = < >. If -, + or . are the first character, the second character (if any) must be non-numeric." The warning SHALL use Logseq's styles in both themes: the warning colours, a 7px bottom margin, buttons with 3.5px padding, a 7px right margin and no border or background, and the code text wrapping as written. The buttons SHALL have no action, as in Logseq. The styles SHALL come from the site's shared stylesheet, and pages SHALL load no script for the warning.

#### Scenario: Asset page of the encode garden

- **WHEN** a reader opens `Logseq/Entity/Asset` published from the encode garden
- **THEN** the block under "Frontmatter and body" shows no text and the warning with one button, `` `logseq-entity ``, with the same markup as Logseq's build

#### Scenario: Encode garden

- **WHEN** the encode garden is published
- **THEN** the warning appears on the same 13 blocks of the same 11 pages as in Logseq's build, with the same names, and on no other block

#### Scenario: Page properties

- **WHEN** a page's leading properties include the line `` `owner_name:: x ``
- **THEN** the published page shows the warning with the button `` `owner-name `` before its outline

### Requirement: Draw a block's background color

The site SHALL draw a block's `background-color::` property behind the block's first line, as Logseq 0.10.15's `block-title` draws it ([`block.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/block.cljs#L1947-L1974)), on the element that holds the line's text and with the class `with-bg-color`:

- a value that is one of Logseq's built-in colors, `yellow`, `red`, `pink`, `green`, `blue`, `purple` or `gray` ([`ui.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/ui.cljs#L59-L66)), SHALL draw `var(--ls-highlight-color-<color>)`, falling back to Logseq's light and dark values for that color through `light-dark()`, so the color follows the site's theme and a garden's `custom.css` can set the variable;
- any other value SHALL be drawn as written, with white text, as Logseq draws it. A value that holds `;`, `{`, `}`, `\`, a quote, `<`, `>` or a control character SHALL draw no color, so the value can't add other style properties.

The property key is read in any letter case. `background_color::` draws nothing, as Logseq reads only `:background-color`. The property draws no page, so the page cases of Logseq parity don't apply.

#### Scenario: A built-in color

- **WHEN** a block holds `- Buy milk` with `background-color:: yellow`
- **THEN** the block's text is inside an element with class `with-bg-color` and style `background-color:var(--ls-highlight-color-yellow,light-dark(#fef2a4,#3e3000))`

#### Scenario: A color written as a hex value

- **WHEN** a block holds `background-color:: #533e7d`
- **THEN** the element's style is `background-color:#533e7d;color:white`

#### Scenario: A heading with a color

- **WHEN** a block holds `- ## Plan` with `background-color:: blue`
- **THEN** the `<h2>` element carries the class and the style

#### Scenario: A value that is not a color

- **WHEN** a block holds `background-color:: red;position:fixed`
- **THEN** the block draws no background color
