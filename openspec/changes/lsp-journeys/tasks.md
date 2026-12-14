## 1. Journeys harness and first journey

- [ ] 1.1 Add the fixture `tests/fixtures/journeys-garden`, with a page with a file, an alias, a namespace parent with no file, a tag-only name and link-only names a journal links
- [ ] 1.2 Write `scripts/lsp/journeys.py`: sample names by kind from the garden's latest journals (reusing `index_garden`/`classify` from `scripts/lsp/replay.py`), copy the garden, write `init.lua` and the plan, run each journey in headless Neovim and tally the steps
- [ ] 1.3 Write `tests/journeys/link_existing_page.lua`: for each sampled link-only name, check completion offers it marked `linked, no file yet`, accept it, and go to definition at the file Logseq would create
- [ ] 1.4 Add `.mise/tasks/lsp/journeys`, defaulting to the fixture and taking any garden, with `--journals`, `--sample`, `--markdown` and `--check`
- [ ] 1.5 Run it on `tests/fixtures/journeys-garden` and on the encode garden

## 2. Docs

- [ ] 2.1 Write `docs/parity/journeys.md` with each journey's steps marked pass, fail or untested
- [ ] 2.2 Name the task in `lsg/Ref/Command Line`
- [ ] 2.3 Add an entry to the docs journal
