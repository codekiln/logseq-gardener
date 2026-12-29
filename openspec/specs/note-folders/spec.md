## Purpose

Define which folders hold a garden's pages and journals, read from `logseq/config.edn`, and how every capability that reads or creates notes uses them.

## Requirements

### Requirement: Read the note folders from config.edn

The SDK SHALL read the folder that holds a garden's pages from `:pages-directory` and the folder that holds its journals from `:journals-directory` in `logseq/config.edn`, as Logseq 0.10.15 does ([`state.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/state.cljs#L463-L475), [`config.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/config.cljs#L319-L329)). A missing key, a garden without `config.edn` and a config that does not parse SHALL give `pages` and `journals`. A value SHALL be a string naming a folder relative to the garden root, with `/` between nested folders and an optional trailing `/`. A value that is not a string, is empty, starts with `/`, holds `\`, or has a segment that is empty, `.`, `..` or starts with `.` SHALL give the default for that key and a diagnostic that names the key.

#### Scenario: Folders a config names
- **WHEN** `logseq/config.edn` holds `:pages-directory "notes"` and `:journals-directory "daily/"`
- **THEN** the garden's pages folder is `notes` and its journals folder is `daily`

#### Scenario: No folder keys
- **WHEN** `logseq/config.edn` names neither key, or the garden has no `logseq/config.edn`
- **THEN** the pages folder is `pages` and the journals folder is `journals`

#### Scenario: A value that is no folder
- **WHEN** `logseq/config.edn` holds `:journals-directory "../elsewhere"`
- **THEN** the journals folder is `journals` and reading the settings reports a diagnostic that names `:journals-directory`

### Requirement: Read notes from the configured folders

Wherever a requirement of another capability names `pages/` or `journals/` as the folder that holds a garden's pages or journals, the SDK, `lsg lsp`, `lsg preview` and the Neovim plugin SHALL use the configured pages folder and journals folder in their place. This SHALL cover the garden loader, its git filter and its note-directory rules, the index, page lookup, the language server's file watchers, the preview's watcher, and the Neovim plugin's checks that tell a page buffer from a journal buffer before the server answers. The preview SHALL watch the folders the config names when it starts. A file beneath the configured journals folder SHALL have the journal kind. A folder named `pages` or `journals` that the config does not name SHALL be read as any other folder of the garden is. An entry of `:hidden` SHALL hide files beneath the configured folders as it hides any other file. Two rules of Logseq 0.10.15 SHALL keep their fixed spelling because Logseq's parser does not read the settings: the parse order that reads files whose path holds `journals/` first ([`graph_parser.cljs`](https://github.com/logseq/logseq/blob/0.10.15/deps/graph-parser/src/logseq/graph_parser.cljs#L143)), and the `Contents` title of `pages/contents.md` ([`extract.cljc`](https://github.com/logseq/logseq/blob/0.10.15/deps/graph-parser/src/logseq/graph_parser/extract.cljc#L45)).

The settings decide only where files are, so they change the pages that have a file and the journals that have one. A page that only links, tags or a property value name, an alias, a namespace parent without a file, a name written in another letter case, and the pages Logseq makes for property keys and in every graph come from what files write, so the settings change them only through the files they read.

#### Scenario: A page with a file in the configured folder
- **WHEN** the config holds `:pages-directory "notes"` and the garden has `notes/Fruit.md`
- **THEN** the index, page lookup and completion know the page `Fruit`, with its file `notes/Fruit.md`

#### Scenario: A journal with a file in the configured folder
- **WHEN** the config holds `:journals-directory "daily"` and the garden has `daily/2026_01_02.md`
- **THEN** the document has the journal kind and the title `Jan 2nd, 2026`, and `[[Jan 2nd, 2026]]` leads to it

#### Scenario: The default folder when the config names another
- **WHEN** the config holds `:journals-directory "daily"` and the garden also has `journals/Notes.md`
- **THEN** the garden loader reads `journals/Notes.md` as the page `Notes`, and the index, which reads only the note folders, holds no document for it

#### Scenario: A hidden file in a configured folder
- **WHEN** the config holds `:pages-directory "notes"` and `:hidden ["/notes/private"]`, and the garden has `notes/private.md`
- **THEN** no capability reads `notes/private.md`

#### Scenario: The server watches the configured folders
- **WHEN** the config holds `:pages-directory "notes"` and a file appears beneath `notes/`
- **THEN** the language server indexes it

#### Scenario: The config changes the folders while the server runs
- **WHEN** `logseq/config.edn` changes `:journals-directory` from `journals` to `daily` while `lsg lsp` runs
- **THEN** the server reads the garden again from `daily/` and watches `daily/` for changes

### Requirement: Create notes in the configured folders

A new page's file SHALL be `<pages folder>/<file name>.md` and a new journal's file SHALL be `<journals folder>/<date in :journal/file-name-format>.md`, as Logseq 0.10.15 creates them ([creating today's journal](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/page.cljs#L832-L837), [`file/core.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/modules/file/core.cljs#L128-L136)). This SHALL hold for `file_names::page_file_path`, `file_names::journal_file_path`, the destination of a page or journal that has no file, `lsg.openJournal`, and the code action that creates a journal. A path SHALL name a journal's date only when it is a Markdown file directly beneath the journals folder.

#### Scenario: Today's journal in the configured folder
- **WHEN** the config holds `:journals-directory "daily"`, today is 4 January 2026 and the garden has no journal for it
- **THEN** `lsg.openJournal` for today answers the URI of `daily/2026_01_04.md`

#### Scenario: A journal without a file
- **WHEN** the config holds `:journals-directory "daily"` and a block links `[[Jan 4th, 2026]]`, which has no file
- **THEN** the link leads to the start of `daily/2026_01_04.md`, and the code action is titled `Create the journal Jan 4th, 2026` for that file

#### Scenario: A page without a file
- **WHEN** the config holds `:pages-directory "notes"` and a block links `[[Quince]]`, which has no file
- **THEN** the link leads to the start of `notes/Quince.md`
