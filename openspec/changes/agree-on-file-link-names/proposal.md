## Why

On the encode garden, the language server and the publisher disagreed on four page names (#1009). Logseq 0.10.15's export settles three:

- `Ableton compiler README` and `terminology.md` exist in Logseq. `get-page-reference` ([`block.cljs` L37-L66](https://github.com/logseq/logseq/blob/0.10.15/deps/graph-parser/src/logseq/graph_parser/block.cljs#L37-L66)) names a page after the first label text of a Markdown link to a file. The publisher already did this; the language server did not.
- `../assets` does not exist in Logseq. It came from the publisher taking the folders of an asset path, such as `[[../assets/report.pdf]]`, as namespace parents. Logseq makes no page for an asset path, so it makes none for the folders either.
- A file link in a property value, such as `source-md:: [Report.md](../assets/Report.md)`, names no page in Logseq's export, so neither side counts it.

## What Changes

- The language server reads a Markdown link to a file in block text as a link to the page its label names.
- Neither side takes an asset path's folders as pages.
- `¯_(ツ)_`, the namespace parent of `[[¯\_(ツ)_/¯]]`, still differs; #1009 stays open for it.

## Capabilities

### New Capabilities

### Modified Capabilities

- `language-server`: file-link labels name pages.

## Impact

`index/occurrences.rs` and `title_spellings.rs`, with unit tests.
