## MODIFIED Requirements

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
