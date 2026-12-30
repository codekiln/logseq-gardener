## ADDED Requirements

### Requirement: Spell a page without a file as the Logseq app's first load does

When files refer to a page that no file holds in several spellings, the SDK SHALL choose the file that spells it as the Logseq 0.10.15 app does when it first loads the garden. The app reads the files in Logseq's read order, parses each one against the database as it stood before the current batch, and saves the batch after every 100th file and after each whiteboard ([`parse-files-and-create-default-files-inner!`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/repo.cljs#L174-L246)). [`page-name->map`](https://github.com/logseq/logseq/blob/0.10.15/deps/graph-parser/src/logseq/graph_parser/block.cljs#L297-L306) keeps the spelling of a page an earlier batch saved, and within a batch the last file saved wins. So of the files that refer to the page, the one in the earliest batch SHALL spell it, and within that batch the one read last.

The batches SHALL count every file the app reads: each file beneath the garden whose extension is `md`, `markdown`, `org`, `edn` or `css`, leaving out names that start with `.`, symlinks, `logseq/bak`, `logseq/.recycle`, `logseq/version-files`, any path that starts with `node_modules` or holds `node_modules/` or `./`, and paths an entry of `:hidden` hides ([`get-files`](https://github.com/logseq/logseq/blob/0.10.15/deps/common/src/logseq/common/graph.cljs), [`remove-ignore-files`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/web/nfs.cljs#L25-L42) and `remove-hidden-files`). The app compares paths in Unicode normalization form C. `logseq/config.edn`, a whiteboard, an Org file and a file of only whitespace each take a place. Logseq's read order SHALL put the journals first, newest first, then the files whose path holds `contents.`, `.edn` or `custom.css`, then the other files by path ([`filter-files`](https://github.com/logseq/logseq/blob/0.10.15/deps/graph-parser/src/logseq/graph_parser.cljs#L133-L148)). The index SHALL list the files again when a file it holds is created or deleted.

This was checked in the Logseq 0.10.15 app with `mise run parity:menu` on a garden of `logseq/config.edn` and 150 pages, where each page `f<n>` writes `[[Pair <n>]]` and `[[pair <n-1>]]`: the `[[` menu showed `pair <n>` for every pair but `Pair 098`, whose two files fall in different batches.

The page cases: a page that only links, tags or page-valued property values name, and a namespace parent with no file, follow this rule, as the requirements "Offer pages that only references create" and "Spell a title's namespace parent as Logseq keeps it" say. A page with a file, and an alias, follow the same batches in the app, which [Issue #2062 · Logseq's first load spells a page with a file by 100-file batches](https://github.com/codekiln/logseq-gardener/issues/2062) tracks. A journal without a file takes the journal title format's title. A name in another letter case is the case this rule decides. A file under `:hidden` takes no place and refers to no page; a page hidden by `public:: false` is still read and takes its place. A property key's page is spelled in lower case by the file that writes the key, and a page Logseq creates in every graph keeps Logseq's spelling.

#### Scenario: Within a batch the last file spells the page

- **WHEN** `pages/f097.md` writes `[[Pair 097]]`, `pages/f098.md` writes `[[pair 097]]`, and both fall in the first batch
- **THEN** completion offers `pair 097`

#### Scenario: An earlier batch spells the page

- **WHEN** `logseq/config.edn` and 150 pages `pages/f000.md` to `pages/f149.md` are the garden's files, `pages/f098.md` writes `[[Pair 098]]` and `pages/f099.md` writes `[[pair 098]]`
- **THEN** completion offers `Pair 098`, since `pages/f098.md` is the 100th file read and ends the first batch

#### Scenario: A new file moves the boundary

- **WHEN** in that garden a file `pages/e.md` is created, which Logseq reads before the pages `f`
- **THEN** completion offers `Pair 097` and `pair 098`, and after the file is deleted, `pair 097` and `Pair 098` again

#### Scenario: A folder the app ignores takes no place

- **WHEN** the garden of the previous scenario also holds `node_modules/readme.md` and `pages/Mr./notes.md`
- **THEN** completion still offers `Pair 098`, since neither file takes a place in a batch

#### Scenario: A whiteboard ends a batch

- **WHEN** a journal and a later page in the read order refer to a page in two spellings, and a whiteboard `whiteboards/board.edn` is read between them
- **THEN** the journal's spelling wins

## MODIFIED Requirements

### Requirement: Offer pages that only references create

For a page link, a tag or a page-valued property value, the index SHALL also offer each name a link, tag or page-valued property value writes, and each namespace parent of such a name, when no file answers to it, in the spelling Logseq 0.10.15 keeps, or as the journal title for a date. It SHALL leave out a name only the occurrence being typed writes, and SHALL rank these names with the others.

The spelling Logseq keeps SHALL be that of the document that refers to the page and spells it on the Logseq app's first load, as the requirement "Spell a page without a file as the Logseq app's first load does" defines: the earliest batch, and within it the document read last. A document refers to the page when it writes the name, a longer name under it, or a property key whose page it is. A property key names its page in lower case, as Logseq's `extract-properties` lower-cases it ([block.cljs](https://github.com/logseq/logseq/blob/0.10.15/deps/graph-parser/src/logseq/graph_parser/block.cljs#L204-L238)). Within that document, the spelling SHALL follow the requirement "Spell a page without a file as the last block that names it does" in `garden-graph`. A page Logseq creates in every graph, such as `NOW`, SHALL keep Logseq's spelling.

A page with a file, and an alias, take their own titles and are outside this requirement. A file hidden by `:hidden` is not read, so it writes no name; `public:: false` changes what is published, not what the editor offers.

#### Scenario: A page only a link names

- **WHEN** `pages/Recipes.md` links `[[Fruit/Quince]]`, no file holds that page, and the typed text after `[[` is `Quin`
- **THEN** the candidates are `Fruit/Quince`, which inserts `Fruit/Quince]]`

#### Scenario: Beneath a typed namespace

- **WHEN** the typed text after `[[` is `Fruit/`
- **THEN** the candidates include `Fruit/Quince`

#### Scenario: A name only tags write

- **WHEN** blocks write only `#sweet` and `tags:: sweet`, and the typed text after `#` is `swe`
- **THEN** the candidates are `sweet`

#### Scenario: The tag being typed

- **WHEN** a buffer holds `- Cake #fru` with the cursor at its end, and nothing else writes `fru`
- **THEN** no candidate is `fru`

#### Scenario: The older journal, read later, spells the page

- **WHEN** `journals/2025_01_01.md` links `[[Gadget]]`, `journals/2026_01_01.md` links `[[gadget]]`, both are in one batch, and no file holds the page
- **THEN** the candidate reads `Gadget`

#### Scenario: A property key read last

- **WHEN** `pages/A.md` tags `#Author`, `pages/B.md` has the property `author:: [[Someone]]`, both are in one batch, and no file holds the page
- **THEN** the candidate reads `author`

#### Scenario: A property value names the page

- **WHEN** `pages/E.md` has `tags:: [[Pulley]]`, `pages/F.md` links `[[pulley]]`, both are in one batch, and no file holds the page
- **THEN** the candidate reads `pulley`

#### Scenario: One file writes two spellings

- **WHEN** a file's first block links `[[Lever]]`, its second block links `[[lever]]`, and no file holds the page
- **THEN** the candidate reads `lever`

#### Scenario: A namespace parent written by a longer name

- **WHEN** `journals/2025_01_01.md` links `[[zsh]]`, `journals/2026_01_01.md` links `[[Zsh/Init/File]]`, both are in one batch, and no file holds `zsh`
- **THEN** the candidate for `zsh` reads `zsh`, from the older journal, which Logseq reads last

#### Scenario: A page Logseq creates

- **WHEN** a file links `[[Now/Page]]` and no file holds `NOW`
- **THEN** the namespace parent reads `NOW`

### Requirement: Spell a title's namespace parent as Logseq keeps it

For a page link, a tag or a page-valued property value, the index SHALL offer each namespace parent of a page title that no file answers to in the spelling Logseq 0.10.15 keeps. Logseq's file parser makes a page for each namespace parent of a file's title ([`extract-pages-and-blocks`](https://github.com/logseq/logseq/blob/0.10.15/deps/graph-parser/src/logseq/graph_parser/extract.cljc#L194-L200)) and of each name the file's blocks write, and keeps the spelling of a page that already exists ([`page-name->map`](https://github.com/logseq/logseq/blob/0.10.15/deps/graph-parser/src/logseq/graph_parser/block.cljs#L297-L306)). So the spelling SHALL be that of the file that refers to the parent and spells it on the Logseq app's first load, as the requirement "Spell a page without a file as the Logseq app's first load does" defines. A file SHALL refer to the parent when its title sits under the parent, or when it writes the parent or a longer name under it as a link, a tag or a page-valued property value. In that file, Logseq saves the blocks' pages after the title's, so a name a block writes SHALL give the spelling ahead of the title, chosen among the file's blocks as the requirement "Offer pages that only references create" gives it. When an open buffer changes that spelling, completion SHALL offer the buffer's.

The other page cases follow from this rule or do not apply. A parent with a file keeps its file's title. An alias with a slash makes no namespace parent here, and an alias's own spelling is [Issue #1675](https://github.com/codekiln/logseq-gardener/issues/1675). A journal title has no namespace parent. A page hidden by `public:: false` still has a title whose parents Logseq makes, and a file under `:hidden` is not read, so it refers to no parent. The pages Logseq makes for property keys and in every graph have no namespace parents.

#### Scenario: A title read after a journal spells the parent

- **WHEN** `journals/2026_01_02.md` writes `[[Rulesync/Skill/B]]` and `pages/rulesync___Skill___A.md` exists, both in one batch, and a person types `[[rulesync/skill`
- **THEN** completion offers `rulesync/Skill`, not `Rulesync/Skill`

#### Scenario: A block wins over its file's title

- **WHEN** `pages/Foo___Bar.md` writes `[[foo/Baz]]` and no other file refers to `foo`
- **THEN** completion offers `foo`

#### Scenario: A later title wins over an earlier link

- **WHEN** `pages/aaa.md` writes `[[Zed/x]]` and `pages/zed___Y.md` exists, both in one batch
- **THEN** completion offers `zed`

#### Scenario: A later link wins over an earlier title

- **WHEN** `pages/abc___One.md` exists and `pages/bbb.md` writes `[[ABC/Two]]`, both in one batch
- **THEN** completion offers `ABC`

#### Scenario: Between two titles, the file Logseq reads last wins

- **WHEN** `pages/Mmm___One.md` and `pages/mmm___Two.md` exist in one batch
- **THEN** completion offers `mmm`

#### Scenario: A tag and a property value refer to the parent

- **WHEN** `pages/ccc.md` writes `#[[Tagged/x]]`, `pages/ddd.md` writes `tags:: [[Valued/x]]`, and `pages/tagged___Y.md` and `pages/valued___Y.md` exist, all in one batch
- **THEN** completion offers `tagged` and `valued`, from the titles Logseq reads last

#### Scenario: A parent with a file keeps its title

- **WHEN** `pages/kit.md` and `pages/Kit___Part.md` exist
- **THEN** completion offers `kit`

#### Scenario: An open buffer respells the parent

- **WHEN** in the garden of the first scenario `pages/rulesync___Skill___A.md` is open in a buffer that writes `[[RULESYNC/SKILL/C]]`
- **THEN** completion offers `RULESYNC/SKILL`, and after the buffer writes no link under the parent, `rulesync/Skill`
