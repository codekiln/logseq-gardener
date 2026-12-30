## Why

Logseq 0.10.15 makes a page for each namespace parent of a page title, and when no file holds that parent, its `[[` menu shows the spelling of the first file it reads that refers to the parent. `lsg` spelled such a parent from the title that sorts first instead, so completion offered `Rulesync/Skill` where Logseq shows `rulesync/Skill`, and the publisher titled the parent's generated page the same way. [Issue #1676 · A namespace parent with no file takes a different spelling from Logseq's](https://github.com/codekiln/logseq-gardener/issues/1676) lists the pages that differ on codekiln's encode garden. The design's Context gives Logseq's source.

## What Changes

- Completion spells a namespace parent of a title that has no file as Logseq does: the first file in Logseq's read order that refers to the parent spells it. A file refers to the parent when its own title sits under the parent, or when it writes the parent or a longer name under it in a link, a tag or a page-valued property value. In that file a name a block writes wins over the title.
- The `{{namespace}}` hover and the namespace picker list such a parent in the same spelling.
- The publisher titles a generated namespace page by the same rule, reading the files it publishes, and its folder with readable URLs follows the title. The Hierarchy section shows the same spelling.
- An advanced query reads `:block/original-name` of a page no file holds in the spelling Logseq keeps. It used to read the lower-cased name.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `garden-index`: completion offers a title's namespace parent without a file in Logseq's spelling.
- `language-server`: the `{{namespace}}` hover lists such a parent in Logseq's spelling.
- `published-namespace-hierarchy`: a generated namespace page takes Logseq's spelling, not the one that sorts first.
- `garden-advanced-queries`: a page without a file has its kept spelling as its original name.

## Impact

- `crates/logseq-gardener-sdk/src/index/`: the index records which documents have titles under each parent, counts them when it spells a name, and respells a cached parent when an open buffer changes its spelling.
- `crates/logseq-gardener-sdk/src/reference_only.rs` and `publication.rs`: `parent_spellings` gives the publisher's generated namespace pages their titles.
- `crates/logseq-gardener-sdk/src/index/datalog.rs`: advanced queries name a page without a file by its kept spelling.
- `crates/logseq-gardener-sdk/src/namespaces.rs` and `site/hierarchy.rs`: the Hierarchy section's rows take the generated pages' titles.

## Citations

- [My/Pref/Dev/Tool/logseq-gardener/Parity-With-Logseq](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Pref___Dev___Tool___logseq-gardener___Parity-With-Logseq.md)
- [Logseq/Concept/Logical-Page](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/Logseq___Concept___Logical-Page.md)
