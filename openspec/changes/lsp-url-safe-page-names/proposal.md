## Why

codekiln wants a page's name, its file name and its published URL to be the same string, so the address of a page can be typed from its name on a phone. A space becomes `%20` in the URL, and `#`, `?` or `:` become `%` escapes in the file name too. Most page files in codekiln's encode garden have a space or a `%` in the name. Renaming them by hand with `<leader>cr` means working out each new name, and nothing in the editor shows which names break the rule. Logseq accepts spaces and `%` escapes in page names, and most gardens use them, so `lsg lsp` gives the warning only in a garden whose `logseq/config.edn` sets `:lsg/url-safe-page-names true`. A pre-commit check in codekiln's dotfiles would catch new names only; the language server can show the problem on the page that is open and offer the new name through the rename it already has.

## What Changes

- A person turns the check on for a garden by adding `:lsg/url-safe-page-names true` to its `logseq/config.edn`. Without the key, `lsg lsp` behaves as before.
- With the key on, `lsg lsp` reports a warning on a page whose name has white space or a character Logseq writes as a `%` escape in the file name. The warning sits on the page's `title::` value, or on its first line when it has none.
- A quick fix on the warning, `Rename page to <name>`, suggests a name: white space becomes a hyphen, `?`, `"` and `:` are dropped, and `#` after a note letter `A` to `G` becomes `-sharp`. It applies the workspace edit of `textDocument/rename`, with the rename's refusals and merges. A name the rule cannot suggest gets no quick fix.
- `lsg/How To/Edit a Garden in Neovim` shows the key, the warning and `<leader>ca` fixing it.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `language-server`: a warning for page names that are not URL-safe, and a quick fix that renames the page.

## Impact

- `crates/logseq-gardener-sdk/src/garden_settings.rs`: the `:lsg/url-safe-page-names` key.
- `crates/logseq-gardener-sdk/src/url_safe_names.rs`, a new module: whether a page name is URL-safe, what makes it unsafe, and the suggested name.
- `crates/logseq-gardener-sdk/src/index/problems.rs`: the new problem kind.
- `crates/logseq-gardener-lsp/src/features/code_actions.rs`: the quick fix, built on `features/rename.rs`.
- `crates/logseq-gardener-lsp/src/features/diagnostics.rs`: publish the warning for open documents only.
- `src/help.rs`: `lsg lsp` help lists the key.
- `logseq-gardener-docs/pages/lsg___How To___Edit a Garden in Neovim.md`: turning the check on and fixing a name.
- `tests/lsp_url_safe_page_names.rs`: end-to-end tests.
- No new dependencies.

## Citations

- [My/Principle/Referential-Transparency](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Referential-Transparency.md)
- [My/Pref/Logseq/Namespaces/Should-be/Slugified](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Pref___Logseq___Namespaces___Should-be___Slugified.md)
- [My/Pref/Dev/AI/OpenSpec](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Pref___Dev___AI___OpenSpec.md)
- [Issue #957 · Warn about page names that aren't valid URL paths, and offer a rename to the hyphenated name](https://github.com/codekiln/logseq-gardener/issues/957)
