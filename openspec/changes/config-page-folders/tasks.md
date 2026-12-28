## 1. Settings

- [x] 1.1 Add `NoteFolders` to the SDK with defaults, parsing of `:pages-directory` and `:journals-directory`, validation and diagnostics, and unit tests for each scenario of "Read the note folders from config.edn"
- [x] 1.2 Add `note_folders` to `GardenSettings` and a reader from the garden root

## 2. Readers

- [x] 2.1 Garden loader: use the configured folders for the required folder, the journal kind, the git filter and title collisions; test a garden with custom folders and a stray `journals/`
- [x] 2.2 Index: read, hold, refresh and classify by the configured folders; expose the folders for the server and preview
- [x] 2.3 `page_titles::page_title`: stop refusing page paths beneath `journals/`
- [x] 2.4 `git_dates`: ask git about the configured folders
- [x] 2.5 Page lookup and any other path-based classifier: use the configured folders

## 3. Creating notes

- [x] 3.1 `file_names::page_file_path` and `journal_file_path` take the folders; update callers
- [x] 3.2 `journal_date_of` reads dates only directly beneath the journals folder
- [x] 3.3 Language-server tests: `lsg.openJournal`, the create-journal code action and definition of a page without a file in a garden with custom folders

## 4. Watching

- [x] 4.1 Server watchers use the configured folders, and register again when a `config.edn` change moves them
- [x] 4.2 `lsg preview` watches the configured folders

## 5. Plugin

- [x] 5.1 `lua/lsg/title.lua` and `commands.lua` treat a buffer named by a date in the default file format as a journal in any folder

## 6. Docs and checks

- [x] 6.1 Update the Journals page of the Logseq-Desktop-in-Neovim audit and its Gaps table, and the journals lesson or How-To where a reader learns the settings
- [x] 6.2 Add today's journal entry in `logseq-gardener-docs/journals/`
- [x] 6.3 Try it with `mise run nvim:try` on a copy of a garden with custom folders
- [x] 6.4 `cargo test`, `mise run docs:check`, `openspec validate --strict`
