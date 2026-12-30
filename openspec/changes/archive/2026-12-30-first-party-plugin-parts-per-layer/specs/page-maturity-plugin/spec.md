## ADDED Requirements

### Requirement: Complete and explain stages in the editor

When a garden turns on `page-maturity`, `lsg lsp` SHALL offer `seedling`, `budding` and `evergreen` as completion items for the value of `maturity::` in a page's first property block, after the server's own items for that value. Hover on a recognised `maturity::` value SHALL add a section that names the stage and repeats the description on the published label. The server SHALL decide which values count as a stage with the rule the site part uses, so the editor and the site agree on every value. A `maturity::` property outside a page's first property block SHALL get no item and no section. Completion and hover SHALL work the same on a page withheld by `public:: false` or excluded by namespace selection, and in a garden that hides `maturity` with `:block-hidden-properties`, because those settings decide only what gets published.

#### Scenario: Completion of a stage

- **WHEN** the cursor is after `maturity::` in a page's first property block and the editor asks for completion
- **THEN** the items include `seedling`, `budding` and `evergreen`

#### Scenario: Stage the garden already uses

- **WHEN** another page of the garden carries `maturity:: budding` and the editor asks for completion after `maturity::`
- **THEN** the items list `budding` once

#### Scenario: Hover on a stage in another letter case

- **WHEN** the editor asks for hover on `Budding` in `maturity:: Budding`
- **THEN** the hover's plugin section names Budding and describes a note that has been revised and clarified

#### Scenario: Private page

- **WHEN** a page with `public:: false` carries `maturity:: seedling` and the editor asks for hover on `seedling`
- **THEN** the hover holds the plugin's section for Seedling

#### Scenario: Hover on a stage written as a link

- **WHEN** the editor asks for hover on `[[Evergreen]]` in `maturity:: [[Evergreen]]`
- **THEN** the hover's plugin section names Evergreen and describes a reasonably complete note that may still change

#### Scenario: Property on a later block

- **WHEN** a block below the page's first property block carries `maturity:: budding` and the editor asks for completion or hover on its value
- **THEN** the answer holds no item or section from the plugin

#### Scenario: Plugin off

- **WHEN** the garden's `:lsg/plugins` does not hold `:page-maturity` and the editor asks for completion after `maturity::`
- **THEN** the items are the server's own and do not include a stage the garden does not already use

### Requirement: Hint where the site shows no label

When a garden turns on `page-maturity`, `lsg lsp` SHALL publish a diagnostic with Hint severity on a `maturity::` value in a page's first property block that the site part would not label: a value other than the three stages, or more than one value. The message SHALL say that the published page shows no stage label and name the three stages. The server SHALL publish no such hint for a recognised stage, for a page whose garden hides `maturity` with `:block-hidden-properties`, or when the plugin is off.

#### Scenario: Unknown stage

- **WHEN** a page's first property block carries `maturity:: ripe`
- **THEN** the server publishes a Hint on `ripe` that names `seedling`, `budding` and `evergreen`

#### Scenario: Two values

- **WHEN** a page's first property block carries `maturity:: seedling, budding`
- **THEN** the server publishes a Hint on the value

#### Scenario: Hidden property

- **WHEN** the garden lists `:maturity` in `:block-hidden-properties` and a page carries `maturity:: ripe`
- **THEN** the server publishes no hint for it

### Requirement: Stage on Neovim's top line

When a garden turns on `page-maturity`, the Neovim part SHALL add the page's stage, reading Seedling, Budding or Evergreen, after the page title on the top line that `lsg` draws, separated by ` · `, as `Notes/Rust · Budding`. The part SHALL get the stage from the server command `lsg.pageMaturity`, which answers with the stage of the page whose URI it receives, or with null when the page's `maturity::` value is not a recognised stage. The command SHALL ignore `public:: false`, namespace selection and `:block-hidden-properties`. The part SHALL ask again whenever `lsg` fetches the page title, so the top line shows a changed stage once the page is saved. The part SHALL show nothing on a page without a recognised stage, on a top line another plugin draws, on a journal, where `lsg` draws no top line, when the `winbar` option of `require("lsg").setup()` is off, or when the plugin is off.

#### Scenario: Page with a stage

- **WHEN** Neovim opens a page of a garden that turns on `page-maturity` and the page carries `maturity:: budding`
- **THEN** the top line shows the page title, ` · ` and Budding

#### Scenario: Value edited

- **WHEN** the person changes `maturity:: budding` to `maturity:: evergreen` on that page and saves it
- **THEN** the top line shows Evergreen

#### Scenario: Journal

- **WHEN** a journal page of a garden that turns on `page-maturity` carries `maturity:: seedling`
- **THEN** Neovim shows no stage, because `lsg` draws no top line on a journal

#### Scenario: Command for a page without a stage

- **WHEN** the client runs `lsg.pageMaturity` for a page with `maturity:: ripe`
- **THEN** the server answers null and the top line shows only the page title
