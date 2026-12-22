## Context

The index already finds each link or image to an `assets/` file, with the file's path relative to the garden root, for the warning on a missing file. The server already answers `textDocument/documentLink` for YouTube timestamps, and Neovim 0.12's `gx` opens the target of a document link under the cursor.

## Goals / Non-Goals

**Goals:** `gx` opens a linked asset file from any working directory.

**Non-Goals:** links to files outside `assets/`, which Logseq resolves differently; opening a file that does not exist.

## Decisions

- Answer through the existing document link request, so every editor with `gx`-like behaviour gets it and the plugin needs no key.
- Reuse the index's asset links, which follow Logseq's reading of a destination: `../assets/a.png`, `assets/a.png` and `/assets/a.png` all name `assets/a.png`.
- Answer only when the file exists. A missing file already has a warning, and a link to nothing would make `gx` fail with a less helpful message.
- Build the target with the server's own path-to-URI function, so spaces and non-ASCII characters are percent-encoded as for every other `file:` URI the server sends.

## Risks / Trade-offs

- A page with many asset links answers one link for each, each with a file check on disk. The request runs once per document and `gx`, which is acceptable.

## Open Questions

None.
