## MODIFIED Requirements

### Requirement: Load a garden into an index

The SDK SHALL provide `index::GardenIndex::load`, which reads the settings from `logseq/config.edn`, every Markdown file beneath `pages/` and `journals/` of a garden root, and each Markdown file elsewhere in the garden that `garden::outside_note_files` lists. That function SHALL list the files outside the note folders that the garden loader reads: every `.md` file outside Logseq's `logseq/bak`, `logseq/.recycle` and `logseq/version-files` folders that a fresh checkout of the garden's git repository would hold, tracked or untracked and not ignored, or every such file when the garden is not in a git work tree. Logseq 0.10.15 reads every Markdown file beneath the graph folder except these paths ([`get-files` in `graph.cljs`](https://github.com/logseq/logseq/blob/0.10.15/deps/common/src/logseq/common/graph.cljs) and [`remove-hidden-files` in `repo.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/repo.cljs)), so its desktop app has a page for each one. When a file outside the note folders has the same title as a file in them, the file in the note folder SHALL keep the title and the other file SHALL give no page, as the garden loader's `remove_shadowed_documents` decides for publishing. When files outside the note folders share a title and no file in them has it, the file Logseq reads first SHALL keep the title and the others SHALL give no page, as `remove_shadowed_documents` also decides. Logseq 0.10.15 skips each later file whose page title it already holds (`parse-files-and-create-default-files-inner!` in `src/main/frontend/handler/repo.cljs`). `GardenIndex::refresh_outside` SHALL list those files again and read each one that joined or left the list, and `refresh_folder` SHALL do so for a folder outside the note folders. The index SHALL skip a file or folder whose name starts with a dot, a `node_modules` folder, a path that an entry of `:hidden` hides, a symlink, and a file that holds only whitespace. It SHALL accept a callback that receives the number of files read so far and the total. The index module SHALL use no Language Server Protocol type.

#### Scenario: Load the fixture garden

- **WHEN** a caller loads `tests/fixtures/lsp-garden`
- **THEN** the index holds one document for each page and journal file, keyed by its path relative to the root, with the page title that the triple-lowbar file name gives

#### Scenario: Hidden paths stay out

- **WHEN** the garden holds `pages/.trash/old.md` and a file that `:hidden` names
- **THEN** the index holds no document for either path

#### Scenario: A Markdown file outside the note folders

- **WHEN** the garden holds `README.md` at its root and `assets/Report.md`, and a page links `[[README]]`
- **THEN** `page_id("README")` is the document `README.md`, `page_id("Report")` is the document `assets/Report.md`, and the `[[` completion offers `README`

#### Scenario: A file in a note folder keeps its title

- **WHEN** the garden holds `pages/Fruit.md` and `docs/Fruit.md`
- **THEN** `page_id("fruit")` is the document `pages/Fruit.md`

#### Scenario: Two files outside the note folders share a title

- **WHEN** the garden holds `tools/a/README.md` and `tools/b/README.md`, and no file in a note folder is titled `README`
- **THEN** `page_id("README")` is the document `tools/a/README.md`, and after `tools/a/README.md` is deleted and the index refreshes the files outside the note folders, it is the document `tools/b/README.md`

#### Scenario: Files Logseq or a fresh checkout leaves out

- **WHEN** the garden holds `node_modules/tool/Tool.md`, `logseq/bak/pages/Old.md`, and `ignored/Ignored.md` in a git repository whose `.gitignore` names `ignored/`
- **THEN** the index holds no document for any of them

#### Scenario: A new file outside the note folders

- **WHEN** `docs/Later.md` appears in the garden after it was loaded, and a caller asks the index to refresh the files outside the note folders
- **THEN** the index holds the document `docs/Later.md`, as a fresh load does

Files outside the note folders add pages that have a file. Pages that only links, tags or a property value name, aliases, namespace parents without a file, names in another letter case, journals, and the pages Logseq makes for property keys and in every graph come from what files write; the index reads what those files write too, and resolves those names by the rules it already has.
