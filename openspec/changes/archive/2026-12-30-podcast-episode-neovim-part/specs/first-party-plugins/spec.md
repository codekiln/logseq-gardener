## MODIFIED Requirements

### Requirement: A part for each layer under one id

Each first-party plugin SHALL declare which parts it has: a site part, a server part that runs in `lsg lsp`, and a Neovim part that runs in the Neovim plugin. Turning a plugin on SHALL turn on every part it has, and a layer where the plugin has no part SHALL behave as if the plugin were off. `page-maturity` and `podcast-episode` SHALL have all three parts; `ableton-set` and `sequence-header` SHALL have only a site part.

#### Scenario: One entry turns on every part

- **WHEN** `logseq/config.edn` holds `:lsg/plugins [:page-maturity]` and Neovim opens a page with `maturity:: budding`
- **THEN** the published page shows the Budding label, completion after `maturity::` offers the three stages, and Neovim's top line shows the stage after the page title

#### Scenario: Podcast player in every layer

- **WHEN** `logseq/config.edn` holds `:lsg/plugins [:podcast-episode]`
- **THEN** the `lsg/plugins` notification lists `podcast-episode` with the parts `site`, `server` and `neovim`, and a page of that garden in Neovim has `<localleader>e`

#### Scenario: Plugin with only a site part

- **WHEN** `logseq/config.edn` holds `:lsg/plugins [:sequence-header]`
- **THEN** every answer of `lsg lsp` is identical to its answer for the garden without the key, and Neovim turns on no plugin part
