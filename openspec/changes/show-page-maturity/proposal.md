## Why

A digital garden mixes rough notes with finished ones, and a reader of a published `lsg` site cannot tell which is which. Maggie Appleton's growth stages, Seedling, Budding and Evergreen, give authors a small shared vocabulary for how much tending a page has had, as [Issue #1178 · Support opt-in Seedling, Budding, and Evergreen page maturity](https://github.com/codekiln/logseq-gardener/issues/1178) asks. Authors can already write a page property in Logseq or LazyVim, so a published label needs no new editing tool.

## What Changes

- Add a first-party plugin, `page-maturity`, that a garden turns on with `:lsg/plugins [:page-maturity]` in `logseq/config.edn`.
- When the plugin is on, a published page whose `maturity::` property is `seedling`, `budding` or `evergreen` shows the stage as a label right under the page title, with a short description of what the stage means.
- A page with no `maturity::` property, an unrecognised value or a hidden `maturity` property shows no label, and the build still succeeds.
- A garden that leaves the plugin off publishes the same site as before.
- Document the property, an example and the source of the stages on the First-Party Plugins reference page.

## Capabilities

### New Capabilities

- `page-maturity-plugin`: the opt-in plugin that reads `maturity::` and shows a Seedling, Budding or Evergreen label on published pages.

### Modified Capabilities

- `first-party-plugins`: the list of plugins shipped inside `lsg` gains `page-maturity`.

## Impact

- `crates/logseq-gardener-sdk/src/first_party.rs` gains the plugin and its entries.
- New module and stylesheet under `crates/logseq-gardener-sdk/plugins/page-maturity/`.
- Plugin budget rows, a synthetic fixture garden and publisher tests.
- `logseq-gardener-docs/pages/lsg___Ref___First-Party Plugins.md` gains a section.
- No change to the language server or the Neovim plugin. Logseq itself ignores `:lsg/plugins`, and `maturity::` is an ordinary property to Logseq.

## Citations

- [My/Principle/Simplify/Prefer Standards and Defaults](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Simplify___Prefer%20Standards%20and%20Defaults.md): the stage is an ordinary Logseq page property, so an author sets it in the editor they already use.
- [My/Principle/Favor Readers Over Writers](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Favor%20Readers%20Over%20Writers.md): the label tells a reader how finished a note is, and its description explains a stage to a reader who has never met the word.
- [My/Principle/Dispel Ambiguity](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Dispel%20Ambiguity.md): the plugin shows no label for a value it does not recognise, so a reader never sees a guessed stage.
