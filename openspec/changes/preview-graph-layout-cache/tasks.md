## 1. Cache folder

- [ ] 1.1 In `src/preview.rs`, find the layout cache folder (`$XDG_CACHE_HOME`, else `$HOME/.cache`, else on Windows `%LOCALAPPDATA%`, then `lsg/graph-layout`) and pass it as `SiteOptions::layout_cache`; pass `None` when none is found.
- [ ] 1.2 Unit-test the folder choice for each environment case.

## 2. Keep the folder small

- [ ] 2.1 In `cached_layout`, set a reused file's modification time to now.
- [ ] 2.2 After writing a new layout, remove the oldest `graph-layout-*.bin` files until 16 remain; name the partial file with the process id.
- [ ] 2.3 Unit-test the pruning and that a reused file survives it.
- [ ] 2.4 Document the limit on `SiteOptions::layout_cache`.

## 3. Preview tests

- [ ] 3.1 Point every `lsg preview` test at a cache folder inside its fixture with `XDG_CACHE_HOME`.
- [ ] 3.2 Test that the preview reads a kept layout after an edit that changes no link, and after it starts again, by overwriting the kept file and checking the answer follows it.

## 4. Measure and document

- [ ] 4.1 With `mise run build:release`, measure the first open of `/_graph/default.bin` on a copy of logseq-encode-garden: cold, after an edit with no new link, and after a restart.
- [ ] 4.2 Update the Links and Pages audit page's row and Gaps and plans table, the Features status, and the preview how-to, with the measurements.
- [ ] 4.3 Add a journal entry for today.
