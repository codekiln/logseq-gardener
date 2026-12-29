## Why

Logseq treats every Markdown file in a graph's folder as a page, not just the files in its pages and journals folders. A README in a tooling folder, or a report saved beside a PDF in the assets folder, is a page in Logseq and in the site `lsg publish` builds. The language server knows only the pages and journals folders, so in Neovim completion leaves those pages out, and go to definition and references can't find them. The parity check on logseq-encode-garden reports exactly two such pages missing. One option was to record them as pages only Logseq's export has. Logseq's own source rules that out: the desktop app reads the same files. So the index reads the same files that publishing reads. The design's Context gives the evidence.

## What Changes

- `GardenIndex` holds each Markdown file outside the note folders that `lsg publish` reads: every visible, not `:hidden` file a fresh checkout of the garden's git repository would hold, or every one when the garden is not in git.
- When an outside file has the same title as a file in a note folder, the note-folder file keeps the title, as `lsg publish` already does.
- `lsg lsp` asks the client to watch `**/*.md`. Its own watcher, and the watcher `lsg preview` uses, also watch the root and each folder that holds such a file.
- The SDK exposes `garden::outside_note_files`, which the index and the preview share with the loader.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `garden-index`: the index reads Markdown files outside the note folders too.
- `language-server`: the watchers cover Markdown files anywhere in the garden.
- `note-folders`: the scenario that said the index reads only the note folders now says it reads a file outside them as a page.
- `live-page-preview`: the preview also watches the folders that hold outside Markdown files.

## Impact

- `crates/logseq-gardener-sdk/src/garden.rs`, `crates/logseq-gardener-sdk/src/index/mod.rs`
- `crates/logseq-gardener-lsp/src/features/watch.rs`, `crates/logseq-gardener-lsp/src/server.rs`
- `src/preview.rs`
- Each client that registers file watchers now gets `**/*.md` instead of one pattern per note folder.

## Citations

- [My/Pref/Dev/Tool/logseq-gardener/Parity-With-Logseq](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Pref___Dev___Tool___logseq-gardener___Parity-With-Logseq.md)
- [My/Principle/Dispel Ambiguity](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Dispel%20Ambiguity.md)
