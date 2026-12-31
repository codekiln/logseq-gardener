## ADDED Requirements

### Requirement: Load the garden's own site plugins

The live view SHALL load the site plugins that the top-level `:lsg/live-plugins` key in the garden's `logseq/config.edn` lists, in addition to the first-party plugins `:lsg/plugins` turns on, and SHALL give each the same host, files and page metadata that `lsg publish --plugin` gives it on a published site, plus the live view's host functions. The key's value SHALL be a vector of strings, each a manifest path relative to the garden's folder that uses `/`, contains no `..`, is not absolute, passes through no symlink and names a regular file. The live view SHALL refuse a listed manifest that has a `build` section. When the key or a listed manifest can't be used, the live view SHALL fail the preparation with a reason that names `logseq/config.edn` or the manifest, show it in each browser as it shows any preparation failure, and try again after `config.edn` or a page changes on disk. A garden without the key SHALL get only the first-party plugins. `lsg publish` and `lsg preview` SHALL ignore the key.

#### Scenario: A Clear button empties a block

- **WHEN** `config.edn` holds `:lsg/live-plugins ["plugins/scratch-clear/lsg-plugin.json"]`, that manifest names a module that adds a Clear button to each `Scratch:` block, and the person clicks Clear on the block `Scratch: buy pears` in the live view
- **THEN** the block in the Neovim buffer becomes `Scratch:`

#### Scenario: A path outside the garden

- **WHEN** `:lsg/live-plugins` lists `../plugins/x/lsg-plugin.json`
- **THEN** each browser shows that the garden can't be prepared, with a reason that names `:lsg/live-plugins` and the entry, and no plugin from the key loads

#### Scenario: A manifest with a build step

- **WHEN** a listed manifest has a `build` section
- **THEN** each browser shows a reason that names the manifest and says the live view runs no build step

#### Scenario: The fix shows after a save

- **WHEN** the person fixes the entry or the manifest it names and saves `config.edn`
- **THEN** the view prepares the garden again and each browser shows its page with the listed plugins loaded

#### Scenario: Publishing ignores the key

- **WHEN** a garden with `:lsg/live-plugins` is published with `lsg publish` and no `--plugin`
- **THEN** the site loads none of the listed plugins
