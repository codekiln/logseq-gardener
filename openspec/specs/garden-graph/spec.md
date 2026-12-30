## Purpose

Give the SDK, the CLI, the language server and the publisher one source for a garden's graph: Logseq's nodes and edges under given settings, and one page's neighbourhood.

## Requirements

### Requirement: Return the garden graph with Logseq's rules

The SDK SHALL return a graph of the garden's pages for given settings (journals, orphan pages, built-in pages, excluded pages). Each node SHALL carry its title, its route when the page is published, its degree, and flags for journal, tag, namespace parent, built-in, excluded, orphan and reference-only. Edges SHALL be distinct unordered page pairs from three relations: a reference from a block on one page to another page, a page's `tags::`, and a namespaced page's parent. The operation SHALL be available to the CLI, the language server and the publisher, SHALL derive from the same reference index that answers linked references, and SHALL leave garden files unchanged.

#### Scenario: Three relations

- **WHEN** a block on `Foam` links `Obsidian`, `Foam` has `tags:: Tool`, and `Foam/Plugin` exists
- **THEN** the graph holds the edges `Foam`–`Obsidian`, `Foam`–`Tool` and `Foam/Plugin`–`Foam`

#### Scenario: Distinct edges

- **WHEN** `mise` both links `tmux` in a block and lists `tmux` in its `tags::`
- **THEN** the graph holds one `mise`–`tmux` edge and counts two links toward `N links`

#### Scenario: Read-only

- **WHEN** the graph is computed for a garden
- **THEN** no garden file changes

### Requirement: Drop nested namespace edges

When a block on page A refers to a namespaced page, the SDK SHALL leave out the edge from A to each namespace ancestor that the reference index added for that reference, keeping an ancestor edge only when A links the ancestor itself.

#### Scenario: Child link only

- **WHEN** a block on `tmux` links only `tmux/Command/new-session`
- **THEN** the graph holds `tmux`–`tmux/Command/new-session` and no edge from `tmux` to `tmux/Command`

#### Scenario: Ancestor linked too

- **WHEN** another block on `tmux` links `tmux/Command` directly
- **THEN** the graph also holds `tmux`–`tmux/Command`

### Requirement: Count property names as references

The graph SHALL treat each property name in a block or page's properties as a reference to the page of that name, as Logseq does for file graphs. Other SDK answers, such as linked references, SHALL stay as they are.

#### Scenario: Navigation properties

- **WHEN** `2026/t4/w43` has the properties `prev::` and `next::`
- **THEN** the graph holds edges from `2026/t4/w43` to the reference-only pages `prev` and `next`

### Requirement: Filter nodes by Logseq's settings

The SDK SHALL leave out journal pages and the references they make unless journals are on, Logseq's built-in pages (`NOW`, `LATER`, `TODO`, `DOING`, `DONE`, `WAIT`, `WAITING`, `CANCELED`, `CANCELLED`, `STARTED`, `IN-PROGRESS`, `A`, `B`, `C`, `Favorites`, `Contents`, `card`) unless built-in pages are on, pages with `exclude-from-graph-view:: true` unless excluded pages are on, pages with no edge unless orphan pages are on, and pages whose names look like UUIDs or asset paths always. Edges with an end outside the node set SHALL be dropped. Pages that are private or outside the selected namespaces SHALL never be nodes, and references made only from such pages SHALL create no node or edge.

#### Scenario: Defaults

- **WHEN** the graph is computed with journals, orphan pages, built-in pages and excluded pages off
- **THEN** it holds no journal page, no built-in page, no excluded page and no page without an edge

#### Scenario: Excluded page

- **WHEN** a fixture page sets `exclude-from-graph-view:: true` and excluded pages are off
- **THEN** that page is absent and so are its edges

#### Scenario: Private references

- **WHEN** the only page that links `Secret Project` is private
- **THEN** `Secret Project` is absent from the graph

### Requirement: Include reference-only pages as nodes

A page that exists only because a published page refers to it SHALL be a node flagged reference-only. The node SHALL carry the route of its published reference-only page when the publication has one, and no route otherwise. A name a block writes SHALL bring in its namespace parents as reference-only nodes whether or not the name itself opens a page, including when the name is an alias of a page. A reference-only node that names one of the pages Logseq creates in every graph (`NOW`, `LATER`, `DOING`, `DONE`, `CANCELED`, `CANCELLED`, `IN-PROGRESS`, `TODO`, `WAIT`, `WAITING`, `A`, `B`, `C`, `Favorites`, `Contents`, `card`) SHALL take that spelling as its title, whatever the case of the references that name it.

#### Scenario: Reference-only node

- **WHEN** a published page links `Contrando`, which has no file
- **THEN** `Contrando` is a node flagged reference-only with the route of the reference-only page `Contrando`

#### Scenario: Reference-only node without a page

- **WHEN** a published block reads `TODO write`, and no block links `TODO` and no file holds it
- **THEN** `TODO` is a node flagged reference-only with no route

#### Scenario: Built-in page spelled as in Logseq

- **WHEN** a published page writes `#c` and a later page writes `TODO [#C] write`, and neither `C` nor `TODO` has a file
- **THEN** the reference-only nodes are titled `C` and `TODO`

#### Scenario: Namespace parents of an alias

- **WHEN** `pages/AGI.md` holds `alias:: [[AI/General/Intelligence]]`, and neither `AI/General` nor `AI` has a file
- **THEN** `AI/General` and `AI` are reference-only nodes, `AI/General` has an edge to `AI`, and the page graph of a page that links `AI/General/Intelligence` holds both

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

### Requirement: Update the graph with the index

When one file changes, the SDK SHALL update the graph and the affected neighbourhoods from the reference index's replaced contribution, without rebuilding the index from every file.

#### Scenario: One file changes

- **WHEN** a block linking `Obsidian` is removed from `Foam` and the index replaces `Foam`'s contribution
- **THEN** the graph no longer holds `Foam`–`Obsidian` unless another block on `Foam` still links `Obsidian`

### Requirement: Report a page's namespace parent

The graph index SHALL return, for a node title matched without regard to case, the title of the node's namespace parent: the name before the title's last `/`, whether or not either page has a file. A space before that slash SHALL stay in the parent's title, and that parent SHALL be a node of its own, apart from the page without the space. It SHALL return nothing for a title without `/` or a title the graph does not hold.

#### Scenario: Parent of a page without a file

- **WHEN** a page links `[[Names/Nested]]` and no file holds either `Names/Nested` or `Names`
- **THEN** the namespace parent of `names/nested` is `Names`

#### Scenario: Top-level page

- **WHEN** the graph holds `Names`
- **THEN** `Names` has no namespace parent

#### Scenario: Space before the slash

- **WHEN** a page links `[[MacOS /Applications Folder]]` and a file holds `MacOS`
- **THEN** the namespace parent of `MacOS /Applications Folder` is `MacOS `, a reference-only node, and the graph has no edge from either page to `MacOS`

### Requirement: Name a page without its boundary slashes

A page name that a block writes SHALL lose one slash at its start and one at its end, as Logseq does, before the SDK titles the page or finds its namespace parents. The page SHALL take the shortened name as its title, and its namespace parent SHALL be the text before the last remaining slash.

#### Scenario: Trailing slash

- **WHEN** a published page links `[[a/b/]]`, and neither `a/b` nor `a` has a file
- **THEN** `a/b` is a reference-only node titled `a/b`, it has an edge to its namespace parent `a`, and no node is titled `a/b/`

#### Scenario: Leading slash

- **WHEN** a published page links `[[/D♭)]]`, and `D♭)` has no file
- **THEN** `D♭)` is a reference-only node, and no node is titled `/D♭)`

### Requirement: Title a page that names a date with the date's own weekday

A page name that spells a date in the journal title format, or in `MMM do, yyyy`, `yyyy-MM-dd` or `yyyy_MM_dd`, SHALL name the journal with that date, as Logseq does. When no page with a file answers to the name, the reference-only page SHALL take the title the journal title format gives the date, whatever weekday or spelling the block wrote, and the page SHALL count as a journal. The graph SHALL hold one node for every spelling of the date.

#### Scenario: Wrong weekday
- **WHEN** the title format is `yyyy-MM-dd EEE`, a published page links `[[1967-09-03 Fri]]`, and no file answers to that date
- **THEN** the graph holds a reference-only journal node titled `1967-09-03 Sun` and no node titled `1967-09-03 Fri`

#### Scenario: Other spelling of the date
- **WHEN** the title format is `yyyy-MM-dd EEE`, one page links `[[Sep 3rd, 1967]]`, another links `[[1967-09-03 Fri]]`, and no file answers to that date
- **THEN** both pages have an edge to the one node titled `1967-09-03 Sun`

### Requirement: Spell a repeated alias name with its last spelling

When one `alias::` value writes the same name more than once in different letter case, the SDK SHALL spell the alias with the last of those spellings, as Logseq does. The alias SHALL keep the position of its first occurrence.

#### Scenario: Alias written in two cases
- **WHEN** a page has `alias:: [[homebrew]], [[Homebrew]]`
- **THEN** the alias name reads `Homebrew`, and the page's alias list holds it once

#### Scenario: Position of a repeated alias
- **WHEN** a page has `alias:: [[b]], [[a]], [[B]]`
- **THEN** the aliases read `B`, `a` in that order

### Requirement: Spell an alias name as the first file that refers to it does

An alias name that is no page's title is a page without a file, and SHALL take the spelling that the Logseq 0.10.15 app gives it after it first loads the garden: the spelling of the first file, in the app's spelling order, that refers to the name. That order puts the file in the earliest batch first, and within a batch the file read last, because the app saves each batch of 100 files together and a later file's page map replaces an earlier one's ([`parse-files-and-create-default-files-inner!`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/repo.cljs#L174-L246)). A file refers to the name when it lists it as an alias, writes a reference to it, or has a property of that name. Within that file, the last block that refers to the name SHALL give the spelling. A name that Logseq creates in every graph, such as `todo`, SHALL take Logseq's spelling, `TODO`.

#### Scenario: A block read later in the batch refers to the alias in another case
- **WHEN** `Run` has `alias:: [[Runtime]]` and `Notes`, read before it in the same batch, has the block `- Uses [[runtime]]`
- **THEN** the alias name reads `Runtime`

#### Scenario: A later file in the batch writes the alias
- **WHEN** `pages/p011.md` has `alias:: [[ali probe]]` and `pages/p012.md`, in the same batch, has the block `- [[Ali Probe]]`
- **THEN** the alias name reads `Ali Probe`

#### Scenario: Files disagree
- **WHEN** `Notes` has `- Uses [[runtime]]`, `Other` has `- Uses [[RUNTIME]]` and `Run` has `alias:: [[Runtime]]`, all in one batch
- **THEN** the alias name reads `Runtime`, the spelling of `Run`, which the app reads last

#### Scenario: A file refers to its own alias twice
- **WHEN** `Gear` has `alias:: [[Gadget]]` and two blocks `- Uses [[gadget]]` and `- Uses [[GADGET]]`
- **THEN** the alias name reads `GADGET`

#### Scenario: A property has the name
- **WHEN** `Tool` has `alias:: [[Widget]]` and `Meet`, read before it in the same batch, has the property `widget:: 1`
- **THEN** the alias name reads `Widget`

#### Scenario: Names in one alias value
- **WHEN** a page has `alias:: [[homebrew]], [[Homebrew]]` and no other file refers to the name
- **THEN** the alias name reads `Homebrew`

### Requirement: Spell a page without a file as the last block that names it does

A page without a file SHALL take the spelling that Logseq gives it: the spelling of the last block, in the first file that refers to the page, that names it. A property name SHALL count as a reference to the page of that name, in lower case, and within one block it SHALL win over the names written in the block's text. A page that Logseq creates in every graph, such as `TODO`, SHALL keep Logseq's spelling.

#### Scenario: A block writes a reference and a property name
- **WHEN** a block has `- Uses [[Gadget]]` and the property `gadget:: 1`
- **THEN** the page reads `gadget`

#### Scenario: The property name is in another case
- **WHEN** a block has `- Uses [[PULLEY]]` and the property `Pulley:: 1`
- **THEN** the page reads `pulley`

#### Scenario: A later block has the property
- **WHEN** one block has `- Uses [[Sprocket]]` and a later block of the file has `sprocket:: 1`
- **THEN** the page reads `sprocket`

#### Scenario: A later block has the reference
- **WHEN** one block has the property `cog:: 1` and a later block of the file has `- Uses [[Cog]]`
- **THEN** the page reads `Cog`

#### Scenario: Two blocks write the name in different case
- **WHEN** one block has `- Uses [[Lever]]` and a later block of the file has `- Uses [[lever]]`
- **THEN** the page reads `lever`
