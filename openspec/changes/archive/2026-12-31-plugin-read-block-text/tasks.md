## 1. Host

- [x] 1.1 Add `text(block)` to the live module in `crates/logseq-gardener-lsp/src/features/live/host.mjs`: settle `stale` for an older name without a `uuid`, resolve a `uuid` to its current line, read `GET /_lsg/live/block`, and settle `{ found: true, content, block }` or `{ found: false, reason }`
- [x] 1.2 Expose `text` on the host object in `crates/logseq-gardener-sdk/src/site/host.mjs` only when the live module loaded, and keep the published host within its size budget

## 2. Tests

- [x] 2.1 In `mise run live:plugin-browser-test`, read a block with links, a block reference and a property line, change `TODO` to `DONE`, write it back with `host.edit`, and check the buffer holds every other character unchanged
- [x] 2.2 Check that a read returns unsaved text, that an older name without a `uuid` settles `stale` without a request, and that a moved block with an `id::` reads at its new line
- [x] 2.3 In `mise run plugins:browser-test`, check the published host has no `text`

## 3. Docs

- [x] 3.1 Describe `text` in lsg/Ref/Plugin-Host-API and drop the note that a plugin can't read a block yet
- [x] 3.2 Change the How To Add a Site Plugin example to read a block, change part of it and write it back
- [x] 3.3 Add a journal entry under `logseq-gardener-docs/.journal-entries/`
