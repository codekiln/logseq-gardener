## MODIFIED Requirements

### Requirement: Note directory pages win title collisions

When a file outside `pages/` and `journals/` derives the same page name as a document beneath them, the SDK SHALL keep the note-directory document, skip the other file, and report the skipped file's relative path with the path of the file that kept the name. When files outside `pages/` and `journals/` share a page name and no document beneath them has it, the SDK SHALL keep the file Logseq reads first, skip the others, and report each skipped file the same way. Logseq 0.10.15 reads files by path after journals and `contents.` files (`filter-files` in `deps/graph-parser/src/logseq/graph_parser.cljs`) and skips each later file whose page title it already holds, with the warning "The file … will be skipped because another file … has the same page title" (`parse-files-and-create-default-files-inner!` in `src/main/frontend/handler/repo.cljs`). Documents beneath `pages/` and `journals/` that share a name SHALL all stay, so publishing reports the collision.

The rule compares page names from files only. Pages that only links, tags or property values name, aliases, namespace parents without a file, and the pages Logseq creates in every graph have no file to skip, so they do not take part. A hidden page, by `:hidden` or `public:: false`, takes part like any other file, because Logseq still reads it. Names match in any letter case, through the lookup key.

#### Scenario: Same title in two folders

- **WHEN** the root holds `pages/PARAMETERS.md` and `mise-tasks/PARAMETERS.md`
- **THEN** the SDK returns `pages/PARAMETERS.md` and reports that `mise-tasks/PARAMETERS.md` was skipped because `pages/PARAMETERS.md` has its title

#### Scenario: Same title in two folders outside the note folders

- **WHEN** the root holds `mise-tasks/gitpa/ableton/README.md` and `mise-tasks/microfreak/README.md`, and no page in `pages/` is titled `README`
- **THEN** the SDK returns `mise-tasks/gitpa/ableton/README.md` and reports that `mise-tasks/microfreak/README.md` was skipped because `mise-tasks/gitpa/ableton/README.md` has its title

#### Scenario: Same title in a different letter case outside the note folders

- **WHEN** the root holds `mise-tasks/other.md` and `notes/Renamed.md` with `title:: other`
- **THEN** the SDK returns `mise-tasks/other.md` and skips `notes/Renamed.md`

#### Scenario: Same title twice in the note folders

- **WHEN** `pages/One.md` and `pages/Two.md` both set `title:: Shared`, and `tools/Shared.md` exists
- **THEN** the SDK returns both pages and skips `tools/Shared.md`
