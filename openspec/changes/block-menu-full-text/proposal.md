## Why

A person who types `((` and a few words in Logseq finds a block by words on any of its lines, so a habit of searching for a word from a block's second line carries over to lsg only if lsg searches the same text. Logseq 0.10.15 indexes each block's whole content, every line of the block without the properties Logseq hides ([`search/db.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/search/db.cljs#L23-L35), [`remove-built-in-properties`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/util/property.cljs#L361-L377)). lsg matches the typed words against a block's first line only, so a block whose words sit on a later line never shows up, as [Issue #1347 · Search all of a block's text in the (( menu, as Logseq does](https://github.com/codekiln/logseq-gardener/issues/1347) reports.

Once the menu can offer a block for words the label doesn't show, the person needs to see the rest of the block. LazyVim's blink.cmp shows an item's documentation beside the menu by default, which also lets a person tell apart two blocks whose labels draw as the same line, as [Issue #1281 · Two blocks that differ only past about sixty columns draw as the same line in the (( menu](https://github.com/codekiln/logseq-gardener/issues/1281) reports.

## What Changes

- `((` completion matches the typed words against every line of a block, without the properties Logseq hides: its built-in hidden keys such as `id::` and `collapsed::`, the card scheduling keys and the keys in `:block-hidden-properties`. A block's children stay out of its text, and so does a heading line at the top level after it.
- Each block candidate carries the block's whole text, and the language server sends it as the completion item's Markdown documentation.
- The item's label stays the block's first line.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `garden-index`: the requirement "Block candidates" matches every line of a block and gives each candidate the block's whole text.
- `language-server`: the requirement "Answer completion requests" adds the documentation of a block item.

## Impact

- `crates/logseq-gardener-sdk/src/index/mod.rs` and `index/completion.rs`: each bullet keeps where its text ends and its whole searched text; block candidates match it and carry the block's lines.
- `crates/logseq-gardener-lsp/src/features/completion.rs`: block items carry `documentation`.
- `tests/nvim/block_completion.lua`: the report for #1281 becomes a check that the documentation window shows the selected block.
- The Block References and Embeds page of the Logseq-Desktop-in-Neovim audit, the How-To for editing a graph in Neovim and the Neovim Cheat Sheet.
