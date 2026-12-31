## ADDED Requirements

### Requirement: Send a page's new plugin metadata with its update

When the page metadata a page's head gives its plugins differs from the metadata the browser last received for that page, the live view SHALL send the new page metadata in the same update as the change. The browser SHALL replace the page metadata before it tells plugins about the change, so the next `onPageAdopted` call of a plugin that listens only for adoption carries the new metadata, and SHALL load a plugin whose entry the new metadata adds. The first update for a page the view had not drawn SHALL carry the page metadata. An update whose page metadata did not change SHALL carry none.

#### Scenario: A chapter added while the person types

- **WHEN** the browser shows an episode page with `:podcast-episode` turned on and the person adds a chapter heading in Neovim
- **THEN** the update carries the page metadata with the new chapter, and the plugin's next `onPageAdopted` call lists it

#### Scenario: A keystroke that leaves the metadata alone

- **WHEN** the browser shows a page with `maturity:: budding` and the person types a letter in a block
- **THEN** the update carries no page metadata, and the plugin is called again with the stage `budding`

#### Scenario: A recording typed on an episode page

- **WHEN** the browser shows an episode page with no recording, with `:podcast-episode` turned on, and the person types a recording embed in Neovim
- **THEN** the host loads the `podcast-episode` plugin, which is called with the page's metadata, before a save
