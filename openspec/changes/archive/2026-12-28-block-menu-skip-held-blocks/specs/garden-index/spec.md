## MODIFIED Requirements

### Requirement: Block candidates

For a block reference, the index SHALL offer each block id that a block writes, with the text of the block Logseq gives the id and the title of its page. When the typed text holds at least three characters, it SHALL also offer each block that writes no id, with its first line and the title of its page. The index SHALL leave out the block that holds the cursor and each of its parent blocks, with an id or without one, as Logseq 0.10.15's `get-matched-blocks` does ([editor.cljs#L1655-L1668](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/editor.cljs#L1655-L1668)), so a block never refers to itself or to a block that holds it. A candidate's label SHALL be the block's first line.

A block SHALL match when its text holds every word of the typed text, without regard to letter case. A block's text SHALL be every line of the block up to the next bullet or a heading line at the top level, which Logseq reads as a block of its own, without its children, its indentation, its dash and the property lines whose key Logseq 0.10.15 hides: its hidden built-in keys such as `id`, `collapsed` and `heading`, the card scheduling keys and the keys in `:block-hidden-properties`. Logseq's `((` menu searches the same text: `block->index` indexes a block's content after `remove-built-in-properties` takes those keys out ([`search/db.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/search/db.cljs#L23-L35), [`property.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/util/property.cljs#L361-L377)). Each candidate SHALL carry the block's text as lines. A candidate SHALL insert the id followed by `))`.

The page cases of [Logseq parity](https://github.com/codekiln/logseq-gardener/blob/main/.claude/rules/logseq-parity.md) do not apply: the requirement decides which blocks match, and each candidate names the page of the file that holds the block.

#### Scenario: A block by its text

- **WHEN** the typed text after `((` is `pear ripens`
- **THEN** the candidate is the block `A pear ripens after picking.` on the page `Fruit/Pear`, and it inserts that block's id and `))`

#### Scenario: Words on a later line of the block

- **WHEN** the typed text after `((` is `blue roof` and the block `- Meeting notes` has the line `We chose the blue roof.` under it
- **THEN** the candidate's label is `Meeting notes`, and its text is `Meeting notes` and `We chose the blue roof.`

#### Scenario: A child's words

- **WHEN** the typed text after `((` is `child roof` and only a child of `Meeting notes` holds `child`
- **THEN** the candidate is the child and not `Meeting notes`

#### Scenario: Properties Logseq shows and hides

- **WHEN** a block writes `colour:: red`, `id::`, `card-last-score::` and `secret::`, and `:block-hidden-properties` lists `secret`
- **THEN** typing `colour red` after `((` offers the block, and typing words of the id, `card` or `secret` with the block's own words offers nothing

#### Scenario: A block without an id

- **WHEN** the typed text after `((` is `cool cellar` and the block `Keeps for months in a cool cellar.` writes no id
- **THEN** a candidate offers that block with a new id, inserts the new id and `))`, and carries the edit that writes the id on the block

#### Scenario: The block being typed

- **WHEN** the typed text after `((` is `apart pear` in the block `- See ((apart pear`
- **THEN** no candidate is the block `See ((apart pear`

#### Scenario: The parent blocks of the block being typed

- **WHEN** the typed text after `((` is `roof plan` in a block under `Roof plan parent`, which writes an id and sits under `Roof plan outline`, which also writes one, and `Roof plan sibling` and its child `Roof plan nephew` sit beside `Roof plan parent`
- **THEN** the candidates are `Roof plan sibling` and `Roof plan nephew`, and none is the block being typed, `Roof plan parent` or `Roof plan outline`

#### Scenario: Short typed text

- **WHEN** the typed text after `((` is `co`
- **THEN** every candidate is a block that already writes an id
