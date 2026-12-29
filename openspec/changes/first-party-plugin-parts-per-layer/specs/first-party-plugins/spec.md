## MODIFIED Requirements

### Requirement: Turn plugins on in config.edn

The publisher and `lsg lsp` SHALL read the top-level `:lsg/plugins` key of the garden's `logseq/config.edn` as a vector of keywords, each naming a first-party plugin to turn on, with the same parser. An absent key or an empty vector SHALL turn on no plugin in any layer. The same key inside a nested map SHALL be ignored. The key SHALL be the only way to turn on a first-party plugin, for the CLI, for SDK callers, for the language server and for the Neovim plugin alike.

#### Scenario: Two plugins

- **WHEN** `logseq/config.edn` holds `:lsg/plugins [:podcast-episode :sequence-header]`
- **THEN** the build runs both plugins and writes both plugins' files

#### Scenario: No key

- **WHEN** a garden's `logseq/config.edn` has no `:lsg/plugins` key, or holds `:lsg/plugins []`
- **THEN** every generated file is identical to the same build before this change, and every answer of `lsg lsp` is identical to its answer before this change

#### Scenario: Logseq ignores the key

- **WHEN** the fixture garden with `:lsg/plugins [:podcast-episode :sequence-header]` is exported by Logseq 0.10.15 through `parity:logseq-export`
- **THEN** Logseq shows no configuration error and its export equals the export of the same garden without the key

## ADDED Requirements

### Requirement: A part for each layer under one id

Each first-party plugin SHALL declare which parts it has: a site part, a server part that runs in `lsg lsp`, and a Neovim part that runs in the Neovim plugin. Turning a plugin on SHALL turn on every part it has, and a layer where the plugin has no part SHALL behave as if the plugin were off. `page-maturity` SHALL have all three parts; `ableton-set`, `podcast-episode` and `sequence-header` SHALL have only a site part.

#### Scenario: One entry turns on every part

- **WHEN** `logseq/config.edn` holds `:lsg/plugins [:page-maturity]` and Neovim opens a page with `maturity:: budding`
- **THEN** the published page shows the Budding label, completion after `maturity::` offers the three stages, and Neovim's top line shows the stage after the page title

#### Scenario: Plugin with only a site part

- **WHEN** `logseq/config.edn` holds `:lsg/plugins [:sequence-header]`
- **THEN** every answer of `lsg lsp` is identical to its answer for the garden without the key, and Neovim turns on no plugin part

### Requirement: Server parts add to the server's answers

`lsg lsp` SHALL run the server part of each turned-on plugin when it answers semantic tokens, completion, hover and diagnostics. A server part SHALL only add tokens, completion items, hover sections and diagnostics after the server's own; the server's own results SHALL be unchanged in content and order. Parts SHALL run in plugin id order, and no part SHALL see another part's results. A plugin that is off SHALL run no code in the server.

#### Scenario: Own results unchanged

- **WHEN** a garden turns on `page-maturity` and the editor asks for completion after `[[` on a page
- **THEN** the items are identical to the items for the same garden without the key

#### Scenario: Part added after the server's results

- **WHEN** a garden turns on `page-maturity` and the editor asks for hover on the value of `maturity:: seedling`
- **THEN** the hover holds the plugin's section after any text the server returns for that position without the plugin

### Requirement: Tell the editor which plugins are on

After the `initialized` notification, `lsg lsp` SHALL send the notification `lsg/plugins` with `{ "plugins": [<id>, …] }`, listing in id order the turned-on plugins that have a Neovim part. It SHALL send the notification again whenever a change to `logseq/config.edn`, from the editor's buffer or from disk, changes that list, and SHALL send nothing when the list stays the same. When the list changes, the server SHALL also ask the client to fetch semantic tokens and inlay hints again.

#### Scenario: Start

- **WHEN** `lsg lsp` starts in a garden whose `logseq/config.edn` holds `:lsg/plugins [:page-maturity :sequence-header]`
- **THEN** after `initialized` the client receives `lsg/plugins` with `{ "plugins": ["page-maturity"] }`

#### Scenario: Key edited while the server runs

- **WHEN** the person removes `:page-maturity` from `:lsg/plugins` and saves `logseq/config.edn`
- **THEN** the client receives `lsg/plugins` with `{ "plugins": [] }`, and completion after `maturity::` no longer offers the plugin's stages

#### Scenario: Unrelated edit

- **WHEN** the person changes `:favorites` in `logseq/config.edn` and the plugin list stays the same
- **THEN** the client receives no `lsg/plugins` notification

### Requirement: Neovim turns parts on from the server

The Neovim plugin SHALL handle `lsg/plugins` for each `logseq_gardener` client and SHALL turn on the Neovim part of each listed plugin for that client's buffers, and turn off each part no longer listed, without a restart. A Neovim part SHALL ship inside the `lsg` Neovim plugin, so the person's Neovim configuration needs no change to use it. Two clients for two gardens SHALL each follow their own list.

#### Scenario: Part turned on for open buffers

- **WHEN** Neovim has a page of a garden open and the person adds `:page-maturity` to that garden's `:lsg/plugins` and saves
- **THEN** the page's top line shows its stage without reopening the buffer

#### Scenario: Two gardens

- **WHEN** Neovim has a page open from a garden that turns on `page-maturity` and a page from a garden that does not
- **THEN** only the first page's top line shows a stage

#### Scenario: Install spec unchanged

- **WHEN** a LazyVim config holds only the install spec `{ "codekiln/logseq-gardener", version = "*", opts = {} }` and opens a garden that turns on `page-maturity`
- **THEN** the page-maturity Neovim part runs

### Requirement: Keep the server running on an entry it cannot use

When `:lsg/plugins` holds an entry that is not a keyword, names a plugin this `lsg` does not ship, or repeats a name, `lsg lsp` SHALL turn on every other entry, SHALL keep serving, and SHALL send a `window/showMessage` warning with the text the publisher prints for the same value. When the value is not a vector, the server SHALL turn on no plugin and send the same kind of warning. It SHALL send the warning once when it starts and once for each change of `logseq/config.edn` that leaves a problem, and none when the file has none.

#### Scenario: Misspelled name next to a known one

- **WHEN** `logseq/config.edn` holds `:lsg/plugins [:page-maturity :podcast-epsiode]`
- **THEN** the server answers requests, `page-maturity`'s parts are on, and the editor shows a warning that names `:podcast-epsiode`, the `lsg` version and the shipped plugins

#### Scenario: Value is not a vector

- **WHEN** `logseq/config.edn` holds `:lsg/plugins :page-maturity`
- **THEN** the server answers requests with no plugin on, and the editor shows a warning that the value must be a vector

### Requirement: Show turned-on plugins in checkhealth

`:checkhealth lsg` SHALL list, for each attached garden, the plugins its `:lsg/plugins` turns on, and for each one whether its Neovim part is running. A garden with no plugins SHALL show a line saying none are on.

#### Scenario: One plugin on

- **WHEN** a person runs `:checkhealth lsg` with a page open from a garden that turns on `page-maturity` and `sequence-header`
- **THEN** the report lists `page-maturity` with its Neovim part running and `sequence-header` with no Neovim part

### Requirement: Code from outside lsg only in the site

The language server and the Neovim plugin SHALL run only first-party parts compiled into or shipped with `lsg`. Neither SHALL load code named by a `--plugin` manifest, by a file in the garden, or by any setting of the garden.

#### Scenario: Garden names a manifest plugin

- **WHEN** a garden's `logseq/config.edn` holds `:lsg/plugins [:recorder]`, the id of a `--plugin` manifest in the garden
- **THEN** `lsg lsp` loads no code for it and warns that `:recorder` is not a plugin this `lsg` ships
