## Why

Logseq lets a graph keep its journals and pages in folders other than `journals/` and `pages/`: `:journals-directory` and `:pages-directory` in `logseq/config.edn` name them, and Logseq 0.10.15 creates every new journal and page there ([`config.edn` template](https://github.com/logseq/logseq/blob/0.10.15/src/resources/templates/config.edn#L137-L143), [`state.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/state.cljs#L463-L475)). `lsg` always reads `journals/` and `pages/`, so in such a graph Neovim finds neither, and `\jj` creates journals in a folder Logseq never writes to. The design's Context lists every part of `lsg` that names the folders and what Logseq does in each.

## What Changes

- `lsg` reads `:pages-directory` and `:journals-directory` from `logseq/config.edn`, defaulting to `pages` and `journals`, and reports a value it cannot use as a folder.
- The garden loader, the index, page lookup and the language server's watchers read the configured folders, and a file beneath the configured journals folder is a journal.
- New journals and pages, from `\jj`, `gd` on a page without a file and the code action that creates a journal, go in the configured folders.
- The live preview watches the configured folders.
- A file beneath `journals/` takes its title from its file name when the journals folder has another name, as any other page does.

## Capabilities

### New Capabilities
- `note-folders`: which folders hold a garden's pages and journals, read from `logseq/config.edn`, and how every capability that reads or creates notes uses them.

### Modified Capabilities
- `markdown-page-titles`: a page beneath `journals/` gets a title when the journals folder has another name.

## Impact

- `logseq-gardener-sdk`: `garden_settings`, `garden`, `index`, `file_names`, `page_titles`, `git_dates`, `page_lookup`.
- `logseq-gardener-lsp`: file watchers, and re-registering them when `config.edn` changes the folders.
- `lsg preview`: its watcher.
- `lua/lsg`: the title the plugin shows before the server answers.
- Docs: the Journals page of the Logseq-Desktop-in-Neovim audit and the journals lesson of the book.
