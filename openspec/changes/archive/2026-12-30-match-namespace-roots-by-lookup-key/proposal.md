## Why

`lsg publish --include Live` leaves out a page that the Logseq app titles `live/set/track/commentary`, because namespace selection compares names letter for letter. The Logseq app still shows that page under `Live/Set/Track`: its namespace tree finds pages by lower-cased name. Since [PR #2079 · title a page with a file as Logseq's first load does](https://github.com/codekiln/logseq-gardener/pull/2079), a page takes the lower-case spelling whenever a file read after it in the same batch writes its name that way, which `tags::` often does. [Issue #2080 · Namespace selection drops a page whose title Logseq spells in lower case](https://github.com/codekiln/logseq-gardener/issues/2080) reports it.

## What Changes

- `--include` and `--exclude` match a page by its lower-cased, NFC-normalized name, as Logseq's namespace tree does. `--include Live` selects `live/set/track/commentary`, and `--exclude my/private` withholds `My/Private/Note`.
- Spaces at the ends of a segment still count, as in Logseq, so `Obsidian /Q` stays outside `Obsidian`.
- The "Case distinction" scenario of `publishing-namespace-selection` now expects the candidate to be selected.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `publishing-namespace-selection`: included and excluded roots match by lookup key instead of exact letter case.

## Impact

- `crates/logseq-gardener-sdk/src/publishing.rs`: `NamespaceSelection` keeps each root's lookup key and compares it with the candidate's.
- The docs pages that say selection is case-sensitive: `lsg/Ref/Selection-and-Visibility`, `lsg/How-To/Publish-Selected-Namespaces` and `lsg/Tutorial/Publish-Part-of-a-Public-Garden`.

## Citations

- [My/Pref/Dev/Tool/logseq-gardener/Parity-With-Logseq](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Pref___Dev___Tool___logseq-gardener___Parity-With-Logseq.md)
- [Logseq/Concept/Logical-Page](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/Logseq___Concept___Logical-Page.md)
