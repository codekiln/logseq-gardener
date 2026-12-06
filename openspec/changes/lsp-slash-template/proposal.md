## Why

In Logseq, `/Template` lists the garden's templates, the blocks that write `template:: name`, and choosing one copies the template's blocks into the page with today's date and the page's name filled in. In Neovim, `lsg lsp` completes Logseq's other `/` commands but offers no templates, so a person coming from Logseq copies a template's blocks by hand and fixes the dates. [Issue #971 — Insert a template with Logseq's /Template command in lsg lsp](https://github.com/codekiln/logseq-gardener/issues/971) scopes this change.

## What Changes

- `textDocument/completion` after a `/` offers one item for each template, such as `Template: Weekly`, after `Underline`, where Logseq lists `Template`, when the server has the buffer's text. The items are sorted by name, one per name in any case.
- A chosen item removes the typed `/…` and writes the template's blocks: in place of a block that holds nothing else, as the first children of a block with children, and after the block otherwise.
- The copy holds the template block and its children, or only the children when the block writes `template-including-parent:: false`. It leaves out the `template::`, `template-including-parent::` and `id::` lines, and replaces `<% today %>`, `<% yesterday %>`, `<% tomorrow %>`, `<% time %>` and `<% current page %>`.
- `lsg/How To/Edit a Garden in Neovim` and the `lsg lsp` help text describe the items.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `language-server`: completion of a template after a `/`.

## Impact

- `crates/logseq-gardener-sdk/src/index/templates.rs`: finding the garden's templates and the lines a template writes.
- `crates/logseq-gardener-sdk/src/index/slash_commands.rs`: the template items and where their blocks go.
- No new dependencies, and no change in codekiln's Neovim configuration.

## Citations

- [My/Pref/Dev/AI/OpenSpec](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Pref___Dev___AI___OpenSpec.md)
- [`commands-map` in Logseq 0.10.15's `commands.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/commands.cljs#L218-L240)
- [`insert-template!` in Logseq 0.10.15's `editor.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/editor.cljs#L2125-L2195)
- [`resolve-dynamic-template!` in Logseq 0.10.15's `template.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/template.cljs#L25-L46)
