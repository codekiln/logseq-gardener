## Context

Logseq 0.10.15's desktop app builds a graph from `get-files` in [`deps/common/src/logseq/common/graph.cljs`](https://github.com/logseq/logseq/blob/0.10.15/deps/common/src/logseq/common/graph.cljs). It reads every file beneath the graph folder with an allowed extension, Markdown included, and leaves out dot-paths, `node_modules`, `logseq/bak`, `logseq/.recycle` and `logseq/version-files`. Before it parses, `load-new-repo-to-db!` in [`src/main/frontend/handler/repo.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/repo.cljs) removes the files that `:hidden` names, matching each entry as a prefix of the path from the graph root. So the app has a page for a Markdown file in any folder, and its `[[` menu offers that page. The export the parity check reads agrees with the app here: these are app pages, not export-only ones.

On logseq-encode-garden at `a5340a7eb`, `mise run parity:pages` against a fresh Logseq 0.10.15 export reported two pages missing from `lsg lsp` completion:

- `README`, from `mise-tasks/microfreak/README.md` and `mise-tasks/gitpa/ableton/README.md`. The garden's `:hidden` entry `"README.md"` hides only the README at the root, because Logseq matches entries as path prefixes.
- `AI__Coding__Tool__Plugin__Report__26__Agentic_Coding_Plugin_Systems_and_Cross_Provider_Portability`, from a Markdown report under `assets/`.

`lsg publish` already reads these files: its loader walks the whole garden, filtered by `git ls-files` so a file that a fresh checkout would not hold stays out, as [Issue #252](https://github.com/codekiln/logseq-gardener/issues/252) decided. The index walked only the note folders.

## Goals / Non-Goals

**Goals:**

- The index holds the same Markdown files that the publisher reads, so completion, hover, definition, references and the namespace hover know the same pages as the site and the Logseq app.
- A Markdown file created, changed or deleted outside the note folders reaches the index and the preview without a restart, in the folders that held such a file when the watcher started.

**Non-Goals:**

- Watch every subfolder of the garden for a new folder of Markdown files. The server's own watcher on macOS compares modification times, so watching the whole tree would cost a scan of folders such as `node_modules` every two seconds. A client that watches `**/*.md` already reports new folders.

## Decisions

- **Share the loader's file list.** `garden::outside_note_files` runs the loader's walk with the note folders left out, so the index, the publisher and the preview apply one rule for git, `:hidden`, dot-paths and Logseq's own folders. Writing a second walk in the index would let the two drift.
- **Keep the note-folder page when titles collide.** The publisher already drops an outside file whose title a note-folder file has, so the index does the same instead of making the name ambiguous. The dropped file stays in the index and its links still count, because it may stop colliding when the other file is renamed.
- **List again on an unknown file.** Whether git ignores a new file decides whether the index holds it, so an event for a Markdown file outside the note folders that the index does not hold runs the listing again. One `git ls-files` per batch of events keeps this cheap.
- **Watch `**/*.md` from the client.** The client already watches the garden root to match the note-folder patterns, so one pattern for every folder adds no work for it.

## Risks / Trade-offs

- [Two outside files share a title, such as two `README.md` files] → Logseq gives the page to one of the files. The index makes the name ambiguous, so completion offers the page and go to definition offers both files. The preview leaves the page out, as it already does for any shared title.
- [A new folder of Markdown files appears beneath a folder that held none] → The server's own watcher misses it until the server starts again. Clients that register watchers report it.
- [A garden outside git] → The listing walks the whole garden, as the publisher already does.
