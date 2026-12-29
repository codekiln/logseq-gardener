## 1. Parts in the SDK

- [ ] 1.1 Add a method to `FirstParty` in `crates/logseq-gardener-sdk/src/first_party.rs` that says which parts a plugin has (site, server, Neovim), with `page-maturity` having all three and the others only a site part
- [ ] 1.2 Move the rule that decides a recognised `maturity::` stage into one public SDK function that the site part and the server part both call, with unit tests for each value the page-maturity spec names

## 2. Server reads the key and runs server parts

- [ ] 2.1 Read `:lsg/plugins` in `lsg lsp` with `parse_first_party` when the server starts and whenever `logseq/config.edn` changes, from the buffer or from disk
- [ ] 2.2 On an entry the server cannot use, keep the other entries, turn on none when the value is not a vector, and send one `window/showMessage` warning with the publisher's error text per change of the file
- [ ] 2.3 Add hooks for server parts to semantic tokens, completion, hover and diagnostics that only append after the server's own results, in plugin id order
- [ ] 2.4 Send `lsg/plugins` after `initialized` and when the list of turned-on plugins with a Neovim part changes, followed by semantic token and inlay hint refresh requests
- [ ] 2.5 Add LSP integration tests for each scenario of "Server parts add to the server's answers", "Tell the editor which plugins are on" and "Keep the server running on an entry it cannot use", including the no-key scenario that compares answers with and without the key

## 3. page-maturity's server part

- [ ] 3.1 Offer the three stages as completion items for `maturity::` in a page's first property block
- [ ] 3.2 Add the hover section with the description the published label uses
- [ ] 3.3 Publish the Hint diagnostic on a value the site would not label, skipping a hidden `maturity` property
- [ ] 3.4 Add the `lsg.pageMaturity` command that answers a page's stage or null
- [ ] 3.5 Add LSP integration tests for every scenario of the page-maturity spec's server requirements

## 4. Neovim plugin

- [ ] 4.1 Handle `lsg/plugins` per `logseq_gardener` client in `lua/lsg/`, keeping each client's list and calling `attach` and `detach` on the modules in `lua/lsg/plugins/`
- [ ] 4.2 Write `lua/lsg/plugins/page_maturity.lua`, which adds the stage from `lsg.pageMaturity` after the title on `lsg`'s top line and leaves a top line another plugin set
- [ ] 4.3 Add the plugins section to `lua/lsg/health.lua`
- [ ] 4.4 Add headless Neovim tests for "Neovim turns parts on from the server", "Show turned-on plugins in checkhealth" and "Stage on Neovim's top line", including two gardens open at once

## 5. Docs and checks

- [ ] 5.1 Update `lsg/Ref/First-Party-Plugins` in `logseq-gardener-docs` to say that one entry turns on a plugin's parts in every layer, and list each plugin's parts
- [ ] 5.2 Describe the editor features where a reader learns `page-maturity` in Neovim, and update the matching row of `lsg/Ref/Logseq-Desktop-in-Neovim` if one covers page properties
- [ ] 5.3 Run `mise run lsp:perf` on a copy of the encode garden with `:page-maturity` on and record in the pull request whether completion and hover still meet their targets
- [ ] 5.4 Open an issue that plans a Neovim part for `podcast-episode`, which plays the recording from the timestamp under the cursor
- [ ] 5.5 Run `mise run ci`, `mise run docs:check` and `openspec validate first-party-plugin-parts-per-layer --strict`
