## Why

In Logseq, the `/` menu's upload command writes the link to an asset file. In Neovim the file's name is typed by hand, and asset names are long: Logseq adds a timestamp to each uploaded file, such as `image_1757433689552_0.png`. A wrong letter gives a `missing-asset` warning. `lsg lsp` already completes page names, tags, block references and properties. The epic [Issue #638 — Edit a Logseq garden in Neovim through a language server, lsg lsp](https://github.com/codekiln/logseq-gardener/issues/638) covers editing a garden in Neovim, and [Issue #718 — Complete the names of asset files after ](../assets/ in lsg lsp](https://github.com/codekiln/logseq-gardener/issues/718) scopes this completion.

## What Changes

- The completion context gains a kind for the destination of a link or an image that names the garden's `assets/` folder, read as Logseq reads it.
- The index lists the files beneath `assets/` and ranks them against the typed text.
- `lsg lsp` answers `textDocument/completion` with those files and adds `/` to its trigger characters.
- The docs page `lsg/How To/Edit a Garden in Neovim` shows the completion, and `mise run lsp:nvim-check` checks it.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `garden-index`: reads an asset destination as a completion context and lists asset file candidates.
- `language-server`: answers completion with asset files and advertises the trigger character `/`.

## Impact

- `CompletionKind` and `CandidateKind` in `crates/logseq-gardener-sdk/src/index/completion.rs` each gain `AssetFile`. Code that matches on either needs the new arm.
- The new module `crates/logseq-gardener-sdk/src/index/asset_files.rs` holds `GardenIndex::asset_files` and `asset_destination`.
- A completion request in an asset destination reads the `assets/` folder and its subfolders once.
- An editor asks for completion after every typed `/`. Outside an asset destination or an open `[[`, the server answers with an empty list from the text of one line.
- No new dependencies.
- codekiln's Neovim needs no configuration change: `blink.cmp` shows the items as it shows page names.

## Citations

- [My/Pref/Dev/AI/OpenSpec](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Pref___Dev___AI___OpenSpec.md)
- [My/Principle/Simplify/Prefer Standards and Defaults](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Simplify___Prefer%20Standards%20and%20Defaults.md)
- [My/Principle/Simplify/Avoid Cognitive Load](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Simplify___Avoid%20Cognitive%20Load.md)
