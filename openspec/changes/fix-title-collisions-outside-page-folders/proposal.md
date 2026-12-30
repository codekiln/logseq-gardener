## Why

`lsg publish --include-all` stops on logseq-encode-garden with `ambiguous selected title or route: README`, so `mise run parity:build` can't run on it ([Issue #2012 · lsg publish stops on README files outside the page folders, and its error names no file](https://github.com/codekiln/logseq-gardener/issues/2012)). Two tool folders each hold a `README.md`. Logseq 0.10.15 loads both, keeps the page from the file it reads first and skips the other with a warning, so the app shows one `README` page. The error also names no file, so the reader can't tell which pages collide.

## What Changes

- Among files outside `pages/` and `journals/` that share a page title, `lsg` keeps the file Logseq reads first and skips the rest, reporting each skipped file with the file that kept the title. A file beneath `pages/` or `journals/` still wins over any file outside them.
- The ambiguous-title error lists every file that shares the title.
- The language server resolves such a title to the file Logseq keeps.
- `lsg preview` no longer leaves out a title that only files outside `pages/` and `journals/` share; it serves the page Logseq keeps.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `markdown-garden-loading`: the title-collision rule covers two files outside the note folders.
- `local-static-publishing`: the ambiguous-title error names the files.
- `live-page-preview`: the collision example and scenario move to pages in `pages/`.
- `garden-index`: the language server's index keeps the same file as publishing when files outside the note folders share a title.

## Impact

`Garden::remove_shadowed_documents` in the SDK returns each removed file with the file that kept its title. `SelectError::Collision` and `SiteError::Collision` gain a `files` list. `lsg publish`, `lsg preview` and `lsg lookup` all use the shared rule. The language server's `GardenIndex` reads files outside the note folders too, and applies the same rule when it builds page names, so completion, hover, definition and references resolve `README` to the file Logseq keeps.
