## Why

`lsg publish` spelled a page without a file, such as a page that only links name or a namespace parent with no file, from the published files alone. The Logseq 0.10.15 app spells it from every file it loads, so when a publication leaves out files that write the name, such as the journals `lsg publish` leaves out by default, the publisher's title differs from the app's. Published with `--include-all` and without `--journals`, a large garden got 12 such titles, such as `via` where the app shows `Via` ([Issue #2081 · lsg publish titles some namespace and reference-only pages differently from the Logseq app](https://github.com/codekiln/logseq-gardener/issues/2081)).

## What Changes

- A reference-only page takes the spelling of the file that spells it on the app's first load among every file the app loads, published or not. Which reference-only pages exist still depends only on the published files.
- A generated namespace page takes its spelling the same way: every file the app loads counts, by a title under the prefix or by a name its blocks write.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `reference-only-pages`: the spelling of a reference-only page comes from every file the app loads.
- `published-namespace-hierarchy`: the spelling of a generated namespace destination comes from every file the app loads.

## Impact

- `crates/logseq-gardener-sdk/src/reference_only.rs`: `find` takes the files the app loads, besides the published ones.
- `crates/logseq-gardener-sdk/src/publication.rs`: passes every garden file to `find` and `parent_spellings`.
- The language server's index already spells from every file, so completion is unchanged.

## Citations

- [My/Pref/Dev/Tool/logseq-gardener/Parity-With-Logseq](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Pref___Dev___Tool___logseq-gardener___Parity-With-Logseq.md)
- [My/AI/Rule/Fix-the-Class-Not-the-Instance](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___AI___Rule___Fix-the-Class-Not-the-Instance.md)
