## 1. Server

- [ ] 1.1 Read `:property-pages/enabled?` into `GardenSettings::property_pages`, with a test in `garden_settings.rs`
- [ ] 1.2 Answer a property target with the key's page in `GardenIndex::destinations` and `GardenIndex::summary_at`, with tests in `index/tests.rs`
- [ ] 1.3 End-to-end tests for definition and hover on a property key in `tests/lsp_*.rs`

## 2. Docs and checks

- [ ] 2.1 Mention property keys in `lsg/How To/Edit a Garden in Neovim` and the `lsg lsp` help text
- [ ] 2.2 Check `gd` and `K` in headless Neovim with codekiln's configuration, and measure the requests on the encode garden
