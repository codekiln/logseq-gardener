## Purpose

The person publishing a garden can turn on plugins that ship inside `lsg`, such as a podcast player, with one entry in the garden's `logseq/config.edn`. That one entry turns the plugin on in every layer it has a part for: the published site, the `lsg lsp` language server and the Neovim plugin. Every garden that turns a plugin on runs the same code at the same `lsg` version, and a garden that turns none on gets the same site and the same editor answers as before.

## Requirements

### Requirement: Plugins shipped inside lsg

`lsg` SHALL ship the first-party plugins `ableton-set`, `page-maturity`, `podcast-episode` and `sequence-header`. Each SHALL have a manifest that passes the checks a `--plugin` manifest passes, with its module and stylesheets built into the `lsg` binary. A turned-on plugin's files SHALL be written to `plugins/<id>/` and listed in `lsg-site.json` as a manifest plugin's are, with the `lsg` version as the plugin's version. A build SHALL read no file outside the garden for a first-party plugin.

#### Scenario: Files written for a turned-on plugin

- **WHEN** a garden turns on `podcast-episode` and is published by `lsg` 0.0.40
- **THEN** the output holds the plugin's module and stylesheet under `plugins/podcast-episode/`, and `lsg-site.json` lists the plugin with version `0.0.40`

#### Scenario: Files absent for a plugin left off

- **WHEN** a garden turns on `sequence-header` only
- **THEN** the output holds no `plugins/podcast-episode/` folder and `lsg-site.json` lists only `sequence-header`

### Requirement: Turn plugins on in config.edn

The publisher and `lsg lsp` SHALL read the top-level `:lsg/plugins` key of the garden's `logseq/config.edn` as a vector of keywords, each naming a first-party plugin to turn on, with the same rules for a valid entry. An absent key or an empty vector SHALL turn on no plugin in any layer. The same key inside a nested map SHALL be ignored. The key SHALL be the only way to turn on a first-party plugin, for the CLI, for SDK callers, for the language server and for the Neovim plugin alike.

#### Scenario: Two plugins

- **WHEN** `logseq/config.edn` holds `:lsg/plugins [:podcast-episode :sequence-header]`
- **THEN** the build runs both plugins and writes both plugins' files

#### Scenario: No key

- **WHEN** a garden's `logseq/config.edn` has no `:lsg/plugins` key, or holds `:lsg/plugins []`
- **THEN** every generated file is identical to the same build before this change, and every answer of `lsg lsp` is identical to its answer before this change

#### Scenario: Logseq ignores the key

- **WHEN** the fixture garden with `:lsg/plugins [:podcast-episode :sequence-header]` is exported by Logseq 0.10.15 through `parity:logseq-export`
- **THEN** Logseq shows no configuration error and its export equals the export of the same garden without the key

### Requirement: Stop on an unknown or malformed entry

Before it creates the output directory, the publisher SHALL stop with an error when `:lsg/plugins` is not a vector, holds an entry that is not a keyword, names a plugin this `lsg` does not ship, or names a plugin twice. The error SHALL name `logseq/config.edn`, the entry, the `lsg` version and the names of the plugins it ships.

#### Scenario: Misspelled name

- **WHEN** `logseq/config.edn` holds `:lsg/plugins [:podcast-epsiode]`
- **THEN** the build stops before the output directory exists, and the error names `:podcast-epsiode`, the `lsg` version, `:ableton-set`, `:podcast-episode` and `:sequence-header`

#### Scenario: String entry

- **WHEN** `logseq/config.edn` holds `:lsg/plugins ["podcast-episode"]`
- **THEN** the build stops before the output directory exists, and the error says the entry must be a keyword

#### Scenario: Repeated name

- **WHEN** `logseq/config.edn` holds `:lsg/plugins [:sequence-header :sequence-header]`
- **THEN** the build stops before the output directory exists, and the error names `:sequence-header`

### Requirement: One id namespace with manifest plugins

A turned-on first-party plugin SHALL share one id namespace with `--plugin` manifests and in-process build plugins. A build in which two of them have the same id SHALL stop before the output directory exists, with an error that names the id, `logseq/config.edn` and the other plugin's manifest or caller. All plugins SHALL be ordered by id.

#### Scenario: Manifest with a first-party id

- **WHEN** a garden turns on `sequence-header` and the build also passes `--plugin` with a manifest whose `id` is `sequence-header`
- **THEN** the build stops before the output directory exists and names the id, `logseq/config.edn` and the manifest

#### Scenario: Manifest and first-party plugin together

- **WHEN** a garden turns on `podcast-episode` and the build passes `--plugin tests/fixtures/plugins/recorder/lsg-plugin.json`
- **THEN** both plugins run, and the output equals the build with the same plugins given in any order

### Requirement: Choose pages by type and properties

A first-party plugin SHALL choose its pages from the published pages by their authored page properties, including the pages a `logseq-entity::` value names, whether or not the garden hides the property from readers. It SHALL add metadata only to published pages, take every value it writes from published content, and name no garden page outside the entity types and properties its specification lists.

#### Scenario: Hidden entity property

- **WHEN** a garden hides `logseq-entity` with `:block-hidden-properties` and a published page carries `logseq-entity:: [[Logseq/Entity/Podcast/Episode]]` and a recording
- **THEN** the page gets the `podcast-episode` entry, and no generated file holds the hidden property's value

#### Scenario: Another namespace

- **WHEN** the fixture page `Tools/Plugins/Show/Episode One` carries `logseq-entity:: [[Logseq/Entity/Podcast/Episode]]` and a recording
- **THEN** it gets the same player behaviour as a `GitP/A/Session` page

#### Scenario: Withheld page

- **WHEN** a page of the episode type is withheld by `public:: false` or excluded by namespace selection
- **THEN** no generated file holds its recording, chapters or metadata

### Requirement: Plugin code only where used

Each first-party plugin with a module SHALL use `on-demand` activation and add an entry only to pages it applies to. A page without an entry for a plugin SHALL request none of that plugin's files unless a page visited earlier in the same document had an entry. No first-party plugin SHALL add a script that runs before first paint.

#### Scenario: Page without an episode

- **WHEN** a reader opens `GitP/A/Session` directly on a site with both plugins on
- **THEN** the browser requests no file under `plugins/podcast-episode/`

#### Scenario: Asset page reached from an episode

- **WHEN** a reader starts the recording on `GitP/A/Session/26/10/24-Sat` and follows the link to `GitP/A/Session/26/10/24-Sat/Asset/Audio/Full/mp3`
- **THEN** the recording keeps playing and the browser makes no second request for the plugin's module

### Requirement: Budget rows for every first-party plugin

`docs/parity/budgets.toml` SHALL hold a `[plugins.<id>]` table for every first-party plugin with `script_styles_gzip_kb`, `page_growth_gzip_kb`, `phone_heap_growth_mb` and `build_ms_per_page`. A test SHALL fail when a shipped plugin has no table or a table lacks a key. `parity:budgets` and `parity:build-bench` SHALL check the rows they measure in CI.

#### Scenario: Plugin without a table

- **WHEN** a first-party plugin is added to `lsg` without a `[plugins.<id>]` table
- **THEN** `mise run test` fails and names the plugin

#### Scenario: Module over budget

- **WHEN** `podcast-episode`'s module and stylesheet grow past 8 KB gzip
- **THEN** `mise run parity:budgets` fails and names the plugin and the row

#### Scenario: Slow build step

- **WHEN** a copy of the pinned encode garden with the plugin turned on builds more than 0.05 ms per published page slower than a copy without the key, as the median over paired rounds
- **THEN** `parity:build-bench` in CI fails and names the plugin

### Requirement: First paint independent of garden size

With first-party plugins on, a page's first paint SHALL stay within the `[desktop]` and `[phone]` budgets, a page without a plugin entry SHALL grow by at most 0.5 KB gzip over the build without plugins, and the size plugins add to a page SHALL stay the same when the garden gains 2,000 pages. Plugins SHALL add no search record, and the search files SHALL equal the build without plugins.

#### Scenario: Garden grows

- **WHEN** `parity:budgets` builds the fixture garden with both plugins on, then again with 2,000 more pages
- **THEN** the plugin-added size of the fixture episode page and of `Tools/Queries` is the same in both builds

#### Scenario: Search unchanged

- **WHEN** the fixture garden is built with `--search`, once with both plugins on and once without the key
- **THEN** the search files of the two builds are identical

### Requirement: Measured against Logseq on the whole encode garden

`parity:perf --first-party` SHALL build the whole encode garden with both plugins on and measure each fixture page in that build and in Logseq's build of the same garden commit: time to the title, data and script before the title, peak JavaScript heap on the phone profile, and the heap after playing a recording across 20 navigations. `--record` SHALL write the rows to the Performance page and mark each value over its budget.

#### Scenario: Recorded rows

- **WHEN** `mise run parity:perf --first-party --record` runs on the encode garden
- **THEN** the Performance page has a First-party plugins section with a row per fixture page, profile and build, and each `lsg` value within budget is unmarked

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

### Requirement: Server parts add to the server's answers

`lsg lsp` SHALL run the server part of each turned-on plugin when it answers completion, hover and diagnostics. A server part SHALL only add completion items, hover sections and diagnostics after the server's own; the server's own results SHALL be unchanged in content and order. The server SHALL leave out a part's completion item whose label one of its own items already has. A server part MAY answer `workspace/executeCommand` commands named `lsg.<plugin id in camel case>`; such a command for a plugin that is off SHALL answer with an error that names the plugin and `logseq/config.edn`. Parts SHALL run in plugin id order, and no part SHALL see another part's results. A plugin that is off SHALL run no code in the server.

#### Scenario: Own results unchanged

- **WHEN** a garden turns on `page-maturity` and the editor asks for completion after `[[` on a page
- **THEN** the items are identical to the items for the same garden without the key

#### Scenario: Command of a plugin that is off

- **WHEN** a garden does not turn on `page-maturity` and the client runs `lsg.pageMaturity`
- **THEN** the server answers with an error that names `page-maturity` and `logseq/config.edn`

#### Scenario: Part added after the server's results

- **WHEN** a garden turns on `page-maturity` and the editor asks for hover on the value of `maturity:: seedling`
- **THEN** the hover holds the plugin's section after any text the server returns for that position without the plugin

### Requirement: Tell the editor which plugins are on

After the `initialized` notification, `lsg lsp` SHALL send the notification `lsg/plugins` with `{ "plugins": [{ "id": <id>, "parts": [<part>, …] }, …] }`, listing every turned-on plugin in id order with the parts it has, each part one of `site`, `server` and `neovim`. It SHALL send the notification again whenever a change to `logseq/config.edn` on disk changes that list, and SHALL send nothing when the list stays the same. When the list changes, the server SHALL also publish diagnostics again for every open document.

#### Scenario: Start

- **WHEN** `lsg lsp` starts in a garden whose `logseq/config.edn` holds `:lsg/plugins [:page-maturity :sequence-header]`
- **THEN** after `initialized` the client receives `lsg/plugins` listing `page-maturity` with the parts `site`, `server` and `neovim`, then `sequence-header` with the part `site`

#### Scenario: Key edited while the server runs

- **WHEN** the person removes `:page-maturity` from `:lsg/plugins` and saves `logseq/config.edn`
- **THEN** the client receives `lsg/plugins` with `{ "plugins": [] }`, completion after `maturity::` on a page in a garden that uses no stage offers none of the three stages, and the server publishes diagnostics again without the plugin's hints

#### Scenario: Unrelated edit

- **WHEN** the person changes `:favorites` in `logseq/config.edn` and the plugin list stays the same
- **THEN** the client receives no `lsg/plugins` notification

### Requirement: Neovim turns parts on from the server

The Neovim plugin SHALL handle `lsg/plugins` for each `logseq_gardener` client, keep the list, and turn on the Neovim part of each listed plugin for that client's buffers, and turn off each Neovim part no longer listed, without a restart. A Neovim part SHALL ship inside the `lsg` Neovim plugin, so the person's Neovim configuration needs no change to use it. Two clients for two gardens SHALL each follow their own list.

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

When `:lsg/plugins` holds an entry that is not a keyword, names a plugin this `lsg` does not ship, or repeats a name, `lsg lsp` SHALL turn on every other entry, SHALL keep serving, and SHALL send one `window/showMessage` warning that names every bad entry in the words the publisher uses for it, with the `lsg` version and the names of the plugins it ships. When the value is not a vector, the server SHALL turn on no plugin and send the same kind of warning. It SHALL send the warning once when it starts and once for each change of `logseq/config.edn` on disk that leaves a problem, and none when the file has none.

#### Scenario: Misspelled name next to a known one

- **WHEN** `logseq/config.edn` holds `:lsg/plugins [:page-maturity :podcast-epsiode]`
- **THEN** the server answers requests, `page-maturity`'s parts are on, and the editor shows a warning that names `:podcast-epsiode`, the `lsg` version and the shipped plugins

#### Scenario: Two bad entries

- **WHEN** `logseq/config.edn` holds `:lsg/plugins [:podcast-epsiode "page-maturity"]`
- **THEN** one warning names `:podcast-epsiode` as a plugin this `lsg` does not ship and says `"page-maturity"` must be a keyword

#### Scenario: Value is not a vector

- **WHEN** `logseq/config.edn` holds `:lsg/plugins :page-maturity`
- **THEN** the server answers requests with no plugin on, and the editor shows a warning that the value must be a vector

### Requirement: Show turned-on plugins in checkhealth

`:checkhealth lsg` SHALL list, for each attached garden, the plugins its `:lsg/plugins` turns on as the latest `lsg/plugins` notification lists them, with each plugin's parts and whether its Neovim part is running. A garden with no plugins SHALL show a line saying none are on.

#### Scenario: One plugin on

- **WHEN** a person runs `:checkhealth lsg` with a page open from a garden that turns on `page-maturity` and `sequence-header`
- **THEN** the report lists `page-maturity` with its Neovim part running and `sequence-header` with no Neovim part

### Requirement: Code from outside lsg only in the site

The language server and the Neovim plugin SHALL run only first-party parts compiled into or shipped with `lsg`. Neither SHALL load code named by a `--plugin` manifest, by a file in the garden, or by any setting of the garden.

#### Scenario: Garden names a manifest plugin

- **WHEN** a garden's `logseq/config.edn` holds `:lsg/plugins [:recorder]`, the id of a `--plugin` manifest in the garden
- **THEN** `lsg lsp` loads no code for it and warns that `:recorder` is not a plugin this `lsg` ships
