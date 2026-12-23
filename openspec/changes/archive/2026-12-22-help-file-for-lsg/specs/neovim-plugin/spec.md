## ADDED Requirements

### Requirement: Find the plugin's help with `:help lsg`

The plugin SHALL ship `doc/lsg.txt`, a Vim help file. `:help lsg` SHALL open its introduction, which SHALL name `:Lsg tutorial` as the way to open the LazyVim Logseq book and give the documentation site's address. The file SHALL hold a tag for each `:Lsg` subcommand, written `:Lsg-<name>`; for each key the plugin sets with its defaults, written `lsg-<key>` with the key as the book writes it, such as `lsg-\jj` and `lsg-<Space>uX`; for the name of each entry of the `keys` option, written `lsg-keys.<name>`; and for each option of `require("lsg").setup()`, written `lsg-option-<name>`.

The file SHALL be generated: the plugin's defaults and its `:Lsg` subcommands decide which entries the file holds, and the docs graph gives their text. A key's text SHALL come from its page under `lsg/Keymap`, a subcommand's from the `:Lsg` command table of `lsg/How-To/Edit-a-Logseq-Graph-in-Neovim`, and an option's from that page's list of options. `mise run nvim:help` SHALL write the file, and `mise run docs:check` SHALL fail when the file differs from what `mise run nvim:help` writes, when a key, subcommand or option has no text in the docs graph, and when a tag of the file does not open with `:help` after `:helptags`. This requirement describes help text and decides nothing about which pages `lsg` knows, so the Logseq parity cases do not apply.

#### Scenario: Open the help

- **WHEN** a user with the plugin installed runs `:help lsg`
- **THEN** a help window opens on the file's introduction, which names `:Lsg tutorial` and the documentation site

#### Scenario: Look up a key

- **WHEN** a user runs `:help lsg-\jj`
- **THEN** the help window shows `\jj`, the text of the key's page `lsg/Keymap/Backslash-jj`, and the key's name in the `keys` option, `journal_today`

#### Scenario: Look up a subcommand and an option

- **WHEN** a user runs `:help :Lsg-tutorial`, then `:help lsg-option-fold`
- **THEN** the first opens the entry for `:Lsg tutorial` and the second the entry for the `fold` option, each with its text from the How-To

#### Scenario: A new key without a key page

- **WHEN** a change adds a key to the plugin's defaults and no page under `lsg/Keymap` describes it
- **THEN** `mise run docs:check` fails and names the key

#### Scenario: The help file is out of date

- **WHEN** a key page's text changes and `doc/lsg.txt` does not
- **THEN** `mise run docs:check` fails and says to run `mise run nvim:help`
