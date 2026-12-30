## Why

The Logseq 0.10.15 app spells a page **that has a file** by how it first loads the garden, in batches of 100 files, and `lsg` still followed Logseq's export, which saves one file at a time. Checked in the app, a page titled `File Probe` whose name a later file in the same batch writes as `[[file probe]]` shows `file probe`, and the publisher titled it `File Probe` ([Issue #2062 · Logseq's first load spells a page with a file by 100-file batches](https://github.com/codekiln/logseq-gardener/issues/2062)). The change `model-first-load-batches` modelled the batches for pages without a file; this change applies the same model to titles and to alias names.

## What Changes

- The publisher titles a page as the app does: the page's own file saves its title, and the last file read after it in its batch that refers to the page saves its spelling over the title. When the page was saved by an earlier batch, those files write the earlier spelling. A file earlier in the batch, or in a later batch, leaves the title.
- An alias name that is no page's title takes the spelling of the first file in the app's spelling order, the rule `model-first-load-batches` gave other pages without a file, instead of the first file read.
- `lsg preview` prepares the garden again when an edit writes another page's title in a spelling that respells it.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `markdown-page-titles`: a page's title follows the app's batches, not only the page's own references.
- `garden-graph`: an alias name with no file takes the spelling of the app's first load.

## Impact

- `crates/logseq-gardener-sdk/src/title_spellings.rs`, `first_load.rs`, `garden.rs`, `site/mod.rs` and their tests.
- `.mise/tasks/parser/logseq-parser/graph.cljs`, which `mise run docs:parser-check` runs, loads files in the app's batches, so the check compares the SDK with what the app shows.
- The language server's index has no title spellings yet; [Issue #1675 · Completion spells a page's title or alias differently from Logseq when files write it in several cases](https://github.com/codekiln/logseq-gardener/issues/1675) gives it them, and should use this rule.

## Citations

- [My/Pref/Dev/Tool/logseq-gardener/Parity-With-Logseq](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Pref___Dev___Tool___logseq-gardener___Parity-With-Logseq.md)
- [My/AI/Rule/Fix-the-Class-Not-the-Instance](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___AI___Rule___Fix-the-Class-Not-the-Instance.md)
