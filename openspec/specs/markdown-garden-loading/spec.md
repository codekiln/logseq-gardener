## Purpose

Load Markdown garden sources while retaining document syntax, references, and original text.

## Requirements

### Requirement: Retained Markdown documents

The SDK SHALL load lowercase `.md` files beneath every visible folder of the garden root, as Logseq does, and retain each original UTF-8 source, relative path, directory kind, parsed block structure, and parser-extracted page and block references. A file beneath `journals/` SHALL have the journal kind; every other file SHALL have the page kind. It SHALL leave source files unchanged and SHALL use lsdoc revision `32e63ef095c711d6d9947257bf5fd07d540fa59d`.

#### Scenario: Source and relationships

- **WHEN** a note contains nested outlines, page links, UUID references, literal code, CRLF, and trailing whitespace
- **THEN** the SDK retains the exact source and returns the pinned parser's structure and reference sets, excluding reference-like literal code

#### Scenario: Markdown outside the note directories

- **WHEN** the root holds `pages/a.md`, `journals/2026_10_28.md`, `tools-docs/PARAMETERS.md` and `assets/report.md`
- **THEN** the SDK returns all four documents, `journals/2026_10_28.md` with the journal kind and the other three with the page kind, and `tools-docs/PARAMETERS.md` derives the title `PARAMETERS`

### Requirement: Deterministic note traversal

The SDK SHALL recurse through the garden root and return documents sorted by relative path. It SHALL skip every path with a segment that starts with `.`, every path with a `node_modules` segment, and every path beneath `logseq/bak/`, `logseq/.recycle/` or `logseq/version-files/`. Missing `pages/` or `journals/` directories SHALL be allowed when the other exists. A root without either directory SHALL produce an error. Ordinary non-Markdown files SHALL be ignored.

#### Scenario: Mixed garden

- **WHEN** the root has nested pages, journals, hidden directories, `node_modules/`, `logseq/bak/`, and ordinary non-Markdown files
- **THEN** only visible Markdown files outside the skipped paths are returned in relative-path order on repeated loads

#### Scenario: Empty note directory

- **WHEN** the root contains an empty `pages/` directory and no journals
- **THEN** loading succeeds with no documents

#### Scenario: Invalid root

- **WHEN** the root is a file, missing, or lacks both note directories
- **THEN** loading fails with a path-bearing error

### Requirement: Visible load failures

The SDK SHALL reject visible symlinks and special files beneath `pages/` and `journals/`, and SHALL stop with a path-bearing error on unreadable files or invalid UTF-8. It SHALL skip symlinks and special files elsewhere in the root without following them. It SHALL NOT return a partial garden after a failure.

#### Scenario: Symlink input

- **WHEN** a root, note directory, or visible entry beneath a note directory is a symlink
- **THEN** loading fails without intentionally following the symlink

#### Scenario: Symlink outside the note directories

- **WHEN** a visible entry in another folder of the root is a symlink
- **THEN** loading succeeds and returns no document for it

#### Scenario: Invalid note encoding

- **WHEN** a Markdown file is not valid UTF-8
- **THEN** loading fails and identifies the file

### Requirement: Logseq hidden files

The SDK SHALL skip every Markdown file that an entry of `:hidden` in `logseq/config.edn` hides, using Logseq's rule: with a leading `/` added to the relative path and to the entry when either lacks one, the path starts with the entry. The rule SHALL apply beneath every folder, including `pages/` and `journals/`.

#### Scenario: Root file hidden

- **WHEN** `:hidden` holds `"README.md"` and `"../CLAUDE.md"`, and the root holds `README.md`, `CLAUDE.md` and `pages/README.md`
- **THEN** the SDK skips `README.md` and returns `CLAUDE.md` and `pages/README.md`

#### Scenario: Folder hidden

- **WHEN** `:hidden` holds `"worktrees"` and the root holds `worktrees/one/pages/a.md`
- **THEN** the SDK returns no document beneath `worktrees/`

### Requirement: Git-ignored files outside the note directories

When the garden root is inside a git work tree, the SDK SHALL skip Markdown files outside `pages/` and `journals/` that git ignores, so a local build loads what a fresh checkout holds. Files beneath `pages/` and `journals/` SHALL load whether or not git ignores or tracks them. When the root is not inside a git work tree, or `git` cannot run, no git filter SHALL apply.

#### Scenario: Ignored tool folder

- **WHEN** `.gitignore` lists `tools` and the root holds `tools/README.md`, `notes/kept.md` and an untracked `pages/draft.md`
- **THEN** the SDK returns `notes/kept.md` and `pages/draft.md` and skips `tools/README.md`

#### Scenario: No git repository

- **WHEN** the root is not inside a git work tree and holds `tools/README.md`
- **THEN** the SDK returns `tools/README.md`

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

### Requirement: Keep each block id on the block Logseq reads first

When more than one block of a loaded garden gives the same block UUID through `id::`, `custom-id::` or `custom_id::`, the block that Logseq's file parser reads first SHALL keep its id properties, and every other block with that UUID SHALL lose its `id`, `custom-id` and `custom_id` properties and keep the rest. The SDK SHALL read the files in Logseq's order: files whose path holds `journals/`, from the last path to the first, then files whose path holds `contents.`, `.edn` or `custom.css`, then every other file by path; and within a file, its blocks in source order. A UUID SHALL match in any letter case. An id that is not a UUID SHALL stay on every block that gives it.

#### Scenario: Two pages give a block the same id

- **WHEN** `pages/json___5.md` and `pages/json___jsonc.md` each hold a block with `id:: 67c822b0-3271-41da-a14f-4f023a1f4556`
- **THEN** the block in `pages/json___5.md` keeps the id, the block in `pages/json___jsonc.md` has no `id` property, and a block embed of the id shows the block in `pages/json___5.md`

#### Scenario: A journal and a page give a block the same id

- **WHEN** `journals/2025_03_05.md`, `journals/2025_03_06.md` and `pages/a.md` each hold a block with the same id
- **THEN** the block in `journals/2025_03_06.md` keeps the id, and the other two blocks have no `id` property

#### Scenario: Two blocks of one page give the same id

- **WHEN** a page holds a block with `id::` and a later block with the same UUID in `custom_id::` and the property `kind:: note`
- **THEN** the first block keeps the id, and the later block keeps only the property `kind`

### Requirement: Keep only the property names Logseq accepts

A loaded document SHALL hold each block property and page property whose name Logseq's graph parser accepts, and no other. A name SHALL count as accepted when its first EDN token reads as a keyword name, any text after that token is EDN whitespace, it holds none of `"`, `|`, `^`, `(`, `)`, `{` and `}`, and it does not start with `#`. A block whose properties are all rejected SHALL keep its place in the outline.

#### Scenario: Code at the start of a block

- **WHEN** a page holds the block `` - `status:: [[Done]]` marks a finished task. ``
- **THEN** the loaded block has no property, and the garden graph has no node named `` `status ``

#### Scenario: Rejected and accepted names in one block

- **WHEN** a block holds the lines `` `owner:: [[AWS]]` `` and `kind:: [[Term]]` as its properties
- **THEN** the loaded block has the property `kind` only

### Requirement: Report the property names Logseq rejects

For each properties block of a loaded document, the SDK SHALL report the property names that Logseq's graph parser rejects, as Logseq writes them in its "Invalid property names" warning: lower-cased, with spaces and underscores turned into hyphens. Each name SHALL appear once, in the order the block first gives it. A properties block whose names Logseq all accepts SHALL report none.

#### Scenario: Code at the start of a block

- **WHEN** a page holds the block `` - `Logseq_Entity:: [[Asset]]` names the type. ``
- **THEN** the SDK reports the name `` `logseq-entity `` for the block's properties

#### Scenario: A name given twice

- **WHEN** a block holds the property lines `` `owner:: [[AWS]]` ``, `kind:: note` and `` `OWNER:: y ``
- **THEN** the SDK reports the name `` `owner `` once and leaves out `kind`
