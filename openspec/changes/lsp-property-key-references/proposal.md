## Why

In Logseq 0.10.15 a block that writes `status:: done` refers to the page `status`: `extract-properties` in [`block.cljs`](https://github.com/logseq/logseq/blob/0.10.15/deps/graph-parser/src/logseq/graph_parser/block.cljs#L203-L237) adds the pages of the block's property keys to its page references, leaving out built-in keys, `:property-pages/excludelist` and every key when `:property-pages/enabled?` is off. So the page `status` lists those blocks under Linked References. In `lsg lsp`, references on `[[status]]` find none of them, and the hover says the page has no references ([Issue #1025](https://github.com/codekiln/logseq-gardener/issues/1025)).

## What Changes

- References on a page Logseq makes for a property key include the key of each line that writes it. Hover counts them.
- Rename does not change: renaming a page leaves `key::` lines alone.
- The publisher half of #1025, publishing the key's page with its Linked References, is a separate change.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `language-server`: references on a property key's page.

## Impact

- `crates/logseq-gardener-sdk/src/index/references.rs` and `written_names.rs` (`property_key_page`, `property_keys_of`). A test, `lsg/Ref/Command Line` and the docs journal.

## Citations

- [Logseq 0.10.15 `block.cljs`](https://github.com/logseq/logseq/blob/0.10.15/deps/graph-parser/src/logseq/graph_parser/block.cljs#L134-L237)
- [Logseq/Concept/Logical-Page](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/Logseq___Concept___Logical-Page.md)
- [My/Pref/Dev/AI/OpenSpec](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Pref___Dev___AI___OpenSpec.md)
