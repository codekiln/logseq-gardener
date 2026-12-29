## MODIFIED Requirements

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
- **THEN** the garden loader and the index read `journals/Notes.md` as the page `Notes`, as they read a Markdown file in any other folder

#### Scenario: A hidden file in a configured folder

- **WHEN** the config holds `:pages-directory "notes"` and `:hidden ["/notes/private"]`, and the garden has `notes/private.md`
- **THEN** no capability reads `notes/private.md`

#### Scenario: The server watches the configured folders

- **WHEN** the config holds `:pages-directory "notes"` and a file appears beneath `notes/`
- **THEN** the language server indexes it

#### Scenario: The config changes the folders while the server runs

- **WHEN** `logseq/config.edn` changes `:journals-directory` from `journals` to `daily` while `lsg lsp` runs
- **THEN** the server reads the garden again from `daily/` and watches `daily/` for changes
