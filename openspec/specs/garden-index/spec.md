## Purpose

Define the SDK's in-memory index of a garden's documents, the links and properties each document writes, and the queries that resolve them.
## Requirements
### Requirement: Filename format setting

`GardenSettings` SHALL read `:file/name-format` from `logseq/config.edn` into a `filename_format` field. The value `:triple-lowbar` SHALL give the triple-lowbar format. An absent key, or any other value, SHALL give the legacy format, as in Logseq.

#### Scenario: A garden that sets triple-lowbar

- **WHEN** `logseq/config.edn` holds `:file/name-format :triple-lowbar`
- **THEN** `GardenSettings::read` reports the triple-lowbar format

#### Scenario: A garden without the key

- **WHEN** `logseq/config.edn` has no `:file/name-format` key
- **THEN** `GardenSettings::read` reports the legacy format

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

### Requirement: Record what each document writes

For each document the index SHALL keep the source text, the parse, the start of every line, the title, the journal date of a journal, the alias keys, and a list of occurrences sorted by position. An occurrence SHALL record its kind, the range of the whole syntax, the range of the name inside it, and its target. Ranges SHALL be offsets into the document's UTF-8 source. The kinds SHALL be: a page link `[[Page]]`, including one used as a link label target; a tag `#tag` or `#[[multi word]]`; a block reference `((uuid))`; a page embed `{{embed [[Page]]}}`; a block embed `{{embed ((uuid))}}`; a property key; a page name written bare in an `alias::`, `aliases::` or `tags::` value; and the value of an `id::` property. A page link or tag inside any property value SHALL be recorded as a page link or tag. The target SHALL be the page name as written, the block id in lower case, or the property key in lower case.

The index SHALL also keep, per document, each property line with its key, value, their ranges and the start of the block it belongs to, and each block that writes a valid `id::`, `custom-id::` or `custom_id::` with the id, the range of the value and the start of the block.

#### Scenario: A tab-indented child block

- **WHEN** a document holds `\t- See [[Fruit/Apple]] and #[[multi word]]` as a child block
- **THEN** its occurrences include a page link whose name range covers `Fruit/Apple` and a tag whose name range covers `multi word`, at the offsets where the source writes them

#### Scenario: Comma-separated tags

- **WHEN** a document starts with `tags:: [[Fruit]], recipes`
- **THEN** its occurrences include the property key `tags`, a page link to `Fruit` and a property value name `recipes`

#### Scenario: Text inside code

- **WHEN** a block holds `[[Not A Link]]` inside inline code or a fenced code block
- **THEN** the document has no occurrence for it

### Requirement: Find what is at a position

`GardenIndex::occurrence_at` SHALL take a document path and a UTF-8 offset and return the occurrence whose whole range contains the offset, or none.

#### Scenario: Cursor inside a block reference

- **WHEN** a caller asks for the offset of the fourth character of `((66f1a2b0-0000-4000-8000-000000000001))`
- **THEN** the index returns a block reference occurrence whose target is that id

#### Scenario: Cursor on plain text

- **WHEN** a caller asks for an offset inside ordinary words
- **THEN** the index returns none

### Requirement: Resolve pages and blocks

`GardenIndex::page_id` SHALL resolve a page name as Logseq does: by title, then by alias, then by the journal date the name spells in any format Logseq accepts, ignoring letter case. The result SHALL be the one document the name leads to; a journal date that has no file; a name that has no file; or an ambiguous name when several documents answer to it. `GardenIndex::occurrences_of_page` SHALL return every occurrence in the garden that resolves to a given result, with its document.

`GardenIndex::block` SHALL resolve a block id to the document and block start of the block Logseq keeps when several blocks write the id: the block in the file Logseq reads earliest. `GardenIndex::block_id_sites` SHALL return every block that writes the id, in that order. `GardenIndex::occurrences_of_block` SHALL return every block reference and block embed of the id, with its document.

#### Scenario: An alias

- **WHEN** `pages/Fruit___Apple.md` starts with `alias:: Malus` and another page links `[[malus]]`
- **THEN** `page_id("malus")` is the document `pages/Fruit___Apple.md`, and `occurrences_of_page` for that document includes the `[[malus]]` link

#### Scenario: A journal link in another format

- **WHEN** the garden holds `journals/2026_01_02.md` and a page links `[[Jan 2nd, 2026]]`
- **THEN** `page_id("Jan 2nd, 2026")` is the document `journals/2026_01_02.md`

#### Scenario: A page with no file

- **WHEN** no file is titled `Not Yet Written`
- **THEN** `page_id("Not Yet Written")` reports a name with no file

#### Scenario: A duplicated block id

- **WHEN** a journal and a page both write `id:: 66f1a2b0-0000-4000-8000-000000000002`
- **THEN** `block` returns the journal's block, and `block_id_sites` lists the journal's block and then the page's block

### Requirement: Stay equal to a fresh load

The index SHALL provide operations to set the text of an editor buffer for a path, to close that buffer, to read one path again from disk, and to reload the settings and every file. While a buffer is open for a path, the buffer's text SHALL define that document and a change on disk SHALL leave it as it is. Closing the buffer SHALL read the file again. A path whose file is gone, or holds only whitespace, SHALL have no document. Reloading SHALL keep open buffers. After any sequence of these operations with no buffer open, the index SHALL equal the index a fresh load of the same files gives, including name resolution, namespaces, block id order and property counts.

#### Scenario: Add, edit, rename and delete

- **WHEN** files are added, edited, renamed and deleted on disk and each changed path is read again
- **THEN** the index equals a fresh load of the garden

#### Scenario: An open buffer wins

- **WHEN** a buffer for `pages/Fruit.md` holds text that differs from the file, and the file then changes on disk
- **THEN** the document's source is the buffer's text until the buffer closes, and the file's text afterwards

#### Scenario: A changed alias

- **WHEN** a buffer adds `alias:: Pomme` to a page
- **THEN** `page_id("pomme")` is that page's document, and no other document was parsed again

### Requirement: Property counts

The index SHALL count, across the garden, how many property lines write each property key, and how many write each value of each key. Keys SHALL be compared in lower case.

#### Scenario: Count a key

- **WHEN** three blocks in the garden write `type::` and two of them write `type:: recipe`
- **THEN** the count for `type` is three and the count for the value `recipe` of `type` is two

### Requirement: File name of a page title

`file_names::page_file_name` SHALL return the file name Logseq gives a page title, without folder and extension, for each value of `:file/name-format`. Both formats SHALL drop one slash from each end of the title and apply Unicode NFC.

Under `:triple-lowbar` the function SHALL write `%25` for the `%` of any `%` followed by two hexadecimal digits; percent-escape each of `: * ? " < > | # \`; write `%2E` for a leading dot; append the namespace separator to a title that is a Windows reserved name in upper case (`CON`, `PRN`, `AUX`, `NUL`, `COM1` to `COM9`, `LPT1` to `LPT9`) and to a title that ends in a dot; write `%5F` for each underscore of `___`, `_/` and `/_`; and write `___` for each `/`.

Under the legacy format the function SHALL percent-escape each of `: * ? " < > | # \ %` and `/`.

`file_names::page_file_path` SHALL return `pages/<file name>.md` relative to the garden root, and none for a title that gives an empty file name. `file_names::journal_file_path` SHALL return `journals/<date>.md` with the date in `:journal/file-name-format`. `file_names::title_needs_property` SHALL report a title whose file name `page_titles::page_title` reads back as another title.

#### Scenario: A namespace page

- **WHEN** a caller asks for the file name of `Fruit/Apple`
- **THEN** the result is `Fruit___Apple` under `:triple-lowbar` and `Fruit%2FApple` under the legacy format

#### Scenario: Underscores beside a separator

- **WHEN** a caller asks for the `:triple-lowbar` file name of `a__/bbb/ccc`
- **THEN** the result is `a_%5F___bbb___ccc`

#### Scenario: A percent sign

- **WHEN** a caller asks for the `:triple-lowbar` file names of `100% sure` and `a%20b`
- **THEN** the results are `100% sure` and `a%2520b`

#### Scenario: A leading dot

- **WHEN** a caller asks for the `:triple-lowbar` file name of `.NET`
- **THEN** the result is `%2ENET`

#### Scenario: A Windows reserved name

- **WHEN** a caller asks for the `:triple-lowbar` file names of `CON` and `con`
- **THEN** the results are `CON___` and `con`

#### Scenario: The file name reads back as the title

- **WHEN** a page file is named with `page_file_name` under `:triple-lowbar` for a title that holds `/`, `_`, `%`, `?`, `#`, a leading dot or a Windows reserved name
- **THEN** `page_titles::page_title` returns the title, and `title_needs_property` is false

#### Scenario: A legacy title with a dot

- **WHEN** a caller asks about the title `Node.js` under the legacy format
- **THEN** the file name is `Node.js`, `page_title` reads it back as `Node/js`, and `title_needs_property` is true

#### Scenario: A journal file

- **WHEN** `:journal/file-name-format` is `yyyy-MM-dd` and a caller asks for the journal file of 4 January 2026
- **THEN** the result is `journals/2026-01-04.md`

### Requirement: Where a target leads

`GardenIndex::destinations` SHALL return, for a target, the places an editor opens: each with a path relative to the garden root, a source range, and whether the index holds a document at the path.

A page name SHALL resolve as `GardenIndex::page_id` resolves it. A name one document answers to SHALL lead to the start of that document. A name several documents answer to SHALL lead to the start of each. A name no document answers to SHALL lead to the start of the file `GardenIndex::new_page_path` names: `journals/<date in :journal/file-name-format>.md` for a name that spells a journal date, and `pages/<file name>.md` otherwise, by `file_names::page_file_name` under the garden's `:file/name-format`.

A block id SHALL lead to the first line of the block `GardenIndex::block` returns, from the block's dash to the end of the line. A block id that no block writes, and a property key, SHALL lead nowhere.

`GardenIndex::definition_at` SHALL return the occurrence at an offset of a document together with its destinations, and none when no occurrence is there.

#### Scenario: An alias

- **WHEN** `pages/Fruit___Apple.md` starts with `alias:: Malus` and a caller asks where the page name `MALUS` leads
- **THEN** the one destination is the start of `pages/Fruit___Apple.md`, and the index holds that document

#### Scenario: A page without a file

- **WHEN** the garden uses `:triple-lowbar`, no file is titled `Fruit/Quince`, and a caller asks where that name leads
- **THEN** the one destination is the start of `pages/Fruit___Quince.md`, and the index holds no document there

#### Scenario: A journal without a file

- **WHEN** `:journal/file-name-format` is `yyyy-MM-dd`, no journal exists for 4 January 2026, and a caller asks where `Jan 4th, 2026` leads
- **THEN** the one destination is the start of `journals/2026-01-04.md`

#### Scenario: A name several pages share

- **WHEN** `pages/A.md` and `pages/B.md` both declare `alias:: shared` and a caller asks where `Shared` leads
- **THEN** the destinations are the starts of `pages/A.md` and `pages/B.md`

#### Scenario: A block

- **WHEN** a journal block `- Ate an [[fruit/apple]]` writes an `id::` and a caller asks where that id leads
- **THEN** the one destination is the range of the line `- Ate an [[fruit/apple]]` in the journal

#### Scenario: A block that is gone

- **WHEN** a caller asks where an id that no block writes leads
- **THEN** the list of destinations is empty

### Requirement: Places that name a page, a block or a property key

`GardenIndex::page_references` SHALL return every occurrence `occurrences_of_page` returns for a page, each with its document, with whether it writes the page's title, one of its aliases or a journal date in another format, and with whether it is a name in the page's own leading `alias::` property.

`GardenIndex::occurrences_of_property` SHALL return the key occurrence of every line that writes a property key, ignoring letter case, with its document.

`GardenIndex::subject_at` SHALL return what the occurrence at an offset of a document names: a page as `page_id` resolves it, a block id or a property key. At an offset inside no occurrence it SHALL return the page of the document itself. It SHALL return none for a path the index holds no document for.

`GardenIndex::references` SHALL return the path and source range of every place that names a subject, in path order and then source order: for a page, the occurrences of `page_references` that are no declaration; for a block, its block references and block embeds; for a property key, the occurrences of `occurrences_of_property`. When the caller asks for the declaration, the list SHALL start with the start of the page's file followed by the names in the page's own `alias::` property, or with the `id::` value of the block `GardenIndex::block` returns. A page without a file and a property key SHALL have no declaration.

#### Scenario: A page named by its title and by an alias

- **WHEN** `pages/Fruit___Apple.md` starts with `alias:: Malus`, a journal links `[[fruit/apple]]`, `pages/Fruit.md` links `[[Fruit/Apple]]` and `pages/Notes.md` links `[[malus]]`
- **THEN** `page_references` for the apple page marks the two title links as the title, `[[malus]]` as an alias, and `Malus` in the page's own `alias::` as an alias and a declaration

#### Scenario: References from a link

- **WHEN** a caller asks for the subject at an offset inside `[[malus]]` and then for its references without the declaration
- **THEN** the subject is the document `pages/Fruit___Apple.md`, and the references are the ranges of `[[fruit/apple]]`, `[[Fruit/Apple]]` and `[[malus]]`

#### Scenario: References from ordinary text

- **WHEN** a caller asks for the subject at an offset inside the words of a block of `pages/Fruit___Apple.md`
- **THEN** the subject is the document `pages/Fruit___Apple.md`

#### Scenario: A page with its declaration

- **WHEN** a caller asks for the references of the apple page with the declaration
- **THEN** the list starts with offset 0 of `pages/Fruit___Apple.md` and the range of `Malus` in its `alias::` property, followed by the links

#### Scenario: A page without a file

- **WHEN** only `pages/Notes.md` names `#[[Not Yet Written]]` and a caller asks for that page's references with the declaration
- **THEN** the list holds the range of `#[[Not Yet Written]]` alone

#### Scenario: A block with its declaration

- **WHEN** a journal block writes an `id::`, `pages/Notes.md` embeds the block, and a caller asks for the block's references with the declaration
- **THEN** the list holds the range of the `id::` value in the journal and then the range of the embed

#### Scenario: A property key

- **WHEN** three lines in the garden write `type::` and a caller asks for the references of the property key `type`
- **THEN** the list holds the range of each `type` key

### Requirement: Summaries of a page and a block

`GardenIndex::page_summary` SHALL describe the page a name leads to: its title; its file, or the file `new_page_path` names when it has none, and which of the two applies; the names in its `alias::` property as written; the first five lines after its leading properties that are neither blank nor a property Logseq hides, as written; and the number of places `references` lists for the page without the declaration. For a name several documents answer to it SHALL return the title and path of each.

`GardenIndex::block_summary` SHALL describe the block `GardenIndex::block` returns for an id: the path and title of its page; the first line of each parent block, from the outermost in, without indentation and dash; the block's own lines without indentation and dash, leaving out the properties Logseq hides, cut to five lines followed by `…` when the block has more; and the number of block references and block embeds of the id. For an id that no block writes it SHALL say so.

`GardenIndex::summary_at` SHALL return the range of the occurrence at an offset of a document with the summary of the page or block it names, and none in ordinary text and on a property key.

`Summary::markdown` SHALL render a summary as Markdown. A page SHALL show its title in bold, a line `Aliases: …` when it has aliases, a sentence that names the file go to definition opens when the page has no file, the reference count, and its first lines below a horizontal rule. A block SHALL show its page title in bold followed by its parents, joined with `›`, then its text, then the reference count.

#### Scenario: A page with an alias

- **WHEN** `pages/Fruit___Apple.md` starts with `alias:: Malus`, three places link to it, and a caller asks for the summary of `malus`
- **THEN** the summary has the title `Fruit/Apple`, the alias `Malus`, the page's first lines and a reference count of 3

#### Scenario: A page without a file

- **WHEN** no file is titled `Fruit/Quince` and nothing links to it
- **THEN** the Markdown of its summary is `**Fruit/Quince**`, the sentence ``This page has no file. Go to definition opens `pages/Fruit___Quince.md`.`` and `No references`, each as its own paragraph

#### Scenario: A block beneath parents

- **WHEN** a block with an `id::` sits beneath `- Middle`, which sits beneath `- Top`, and has seven lines besides its `id::` line
- **THEN** its summary lists the parents `Top` and `Middle`, and its text is the first five lines followed by `…`, without the `id::` line

#### Scenario: A property Logseq shows

- **WHEN** a block writes `id::` and `type:: meal`
- **THEN** its summary text keeps `type:: meal` and leaves out the `id::` line

#### Scenario: A block that is gone

- **WHEN** a caller asks for the summary of an id that no block writes
- **THEN** the Markdown is `No block has this id.`

### Requirement: List the problems in a document

The index SHALL list the problems in one document. Each problem SHALL carry the source range it marks, a severity, a message, and the other places involved as a document path with a source range. The index SHALL report:

- a block reference or block embed whose id no block in the garden writes, as an error on the whole reference;
- an `id::` value that more than one block in the garden writes, as an error on the value at each of those blocks, with every other block that writes the id as a related location;
- a page embed whose page has no file, as a warning on the whole embed.

The list SHALL be in source order. A path the index holds no document for SHALL give an empty list.

#### Scenario: A reference to a block that is gone

- **WHEN** a page holds `((66f1a2b0-0000-4000-8000-00000000dead))` and no block writes that id
- **THEN** the page's problems hold one error whose range is the reference and whose message names the id

#### Scenario: An id written by two blocks

- **WHEN** a journal and a page each hold a block with `id:: 66f1a2b0-0000-4000-8000-000000000003`
- **THEN** each document's problems hold one error on its `id::` value, and each error's related location is the value in the other document

#### Scenario: An embed of a page without a file

- **WHEN** a page holds `{{embed [[Fruit/Quince]]}}` and no file gives a page that name or alias
- **THEN** the page's problems hold one warning whose range is the embed

#### Scenario: An embed of a page through its alias

- **WHEN** a page holds `{{embed [[Pyrus]]}}` and another page writes `alias:: Pyrus`
- **THEN** the embed is no problem

### Requirement: Pages without a file are no problem outside an embed

A page link, a tag or a property value that names a page without a file SHALL NOT appear among a document's problems. Text between `((` and `))` that is no block id SHALL NOT appear either.

#### Scenario: A link to a page that has no file yet

- **WHEN** a page holds `[[Fruit/Quince]]`, `#quince` and `tags:: Quince`, and no file gives a page any of those names
- **THEN** the page's problems are empty

### Requirement: Problems follow the current index

The problems of a document SHALL reflect the texts the index holds when the query runs, including editor buffers.

#### Scenario: The missing block appears in another document

- **WHEN** a page refers to an id no block writes, and an editor buffer of another page then adds a block with that id
- **THEN** the first page's problems no longer hold the error

#### Scenario: One of two blocks drops a shared id

- **WHEN** two documents write the same id and one of them changes its id
- **THEN** neither document's problems hold the duplicate error

### Requirement: Completion context from the text around the cursor

The SDK SHALL read a document's text and a UTF-8 offset and report what is being typed at the offset, using only the text of the offset's line and the lines above it. The context SHALL name its kind, the text typed so far, and the range of source that a chosen candidate replaces. The kinds are:

- a page link, when a `[[` before the offset on the same line has no `]]` between it and the offset; this includes `{{embed [[` and `#[[`;
- a block reference, when a `((` before the offset on the same line has no `))` between it and the offset; this includes `{{embed ((`;
- a tag, when a `#` at the start of the line or after a space, a tab or `(` is followed by text without a space up to the offset;
- a property value, when the line holds `key::` followed by a space before the offset;
- a property key, when the offset follows only the line's indentation and the characters of a property key, on a line where Logseq reads properties: before the page's first bullet, or beneath a bullet with only property lines between them;
- an asset file, when the text between the last `](` before the offset on the same line and the offset holds no white space, no `)` and no `://`, and starts with any run of `.` and `/` followed by `assets/`.

When more than one kind applies, an asset file SHALL win, then an open `[[` or `((`, the later of the two when both are open. The replaced range SHALL start after the opening `[[`, `((` or `#`, after `assets/`, or at the start of the key or value. It SHALL extend past the offset over the rest of the name and a closing `]]` or `))` when the closing pair follows on the same line with no bracket of its kind between. For a property key it SHALL extend over the rest of the key, the `::` and the spaces after it. For an asset file it SHALL extend over the rest of the destination, up to white space or `)`, and over a `)` that follows directly. The SDK SHALL report no context elsewhere.

#### Scenario: A half-typed page link

- **WHEN** the text is `- See [[Fru` and the offset is at its end
- **THEN** the context is a page link, the typed text is `Fru`, and the replaced range is `Fru`

#### Scenario: A closing pair after the cursor

- **WHEN** the text is `- See [[Fru]] today` and the offset is after `Fru`
- **THEN** the replaced range is `Fru]]`

#### Scenario: A tag

- **WHEN** the text is `- Cake #swe` and the offset is at its end
- **THEN** the context is a tag and the typed text is `swe`

#### Scenario: A block embed

- **WHEN** the text is `- {{embed ((pear))}}` and the offset is after `pear`
- **THEN** the context is a block reference, the typed text is `pear`, and the replaced range is `pear))`

#### Scenario: A property key and a property value

- **WHEN** the line beneath a bullet is `  ty` with the offset at its end, and another line is `  type:: rec` with the offset at its end
- **THEN** the contexts are a property key with the typed text `ty` and a value of the property `type` with the typed text `rec`

#### Scenario: An asset destination

- **WHEN** the text is `- ![photo](../assets/pho` and the offset is at its end
- **THEN** the context is an asset file, the typed text is `pho`, and the replaced range is `pho`

#### Scenario: A closing parenthesis after the cursor

- **WHEN** the text is `- See [paper](assets/paper.pdf) today` and the offset is after `pap`
- **THEN** the context is an asset file, the typed text is `pap`, and the replaced range is `paper.pdf)`

#### Scenario: A destination outside assets

- **WHEN** the text is `- [site](https://example.com/assets/` or `- [note](../pages/` and the offset is at its end
- **THEN** there is no context

#### Scenario: Prose

- **WHEN** the text is `- An apple is red` and the offset is at its end
- **THEN** there is no context

### Requirement: Page name candidates

For a page link or a tag, the index SHALL search every page name Logseq 0.10.15's `[[` menu searches: the title of every page and journal, every alias as its page writes it, every namespace parent of a title, including a parent that has no file, every name that only links, tags and property values write, the pages Logseq makes for property keys and the pages it creates in every graph. A journal's title is its date in the garden's `:journal/page-title-format`. Blank typed text SHALL offer no names, as Logseq's menu shows none. The index SHALL leave out the page being edited, as Logseq's `get-matched-pages` does.

The index SHALL find names with the shared page search, the port of Logseq's `page-search`, and SHALL order them as Logseq's [`[[` menu](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/editor.cljs#L105-L148) does. When a found name equals the typed text, compared without regard to letter case and with one leading and one trailing `/` removed, it SHALL order all found names by length and then by name. Otherwise it SHALL put the names that start with the typed text, without regard to letter case, before the others, and order each group by length and then by name. An alias candidate SHALL name the page it belongs to and SHALL insert the alias.

When no found name equals the typed text, Logseq's menu also lists the typed text as a row: first, or second when the first found name starts with the typed text. The row shows the page that has that name, and reads "New page" only when no page has it ([`item-render`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/editor.cljs#L150-L167)). When the typed text, without the spaces at its ends and without regard to letter case, is a name the index searches, the index SHALL offer that page in the row's place, unless it is the page being edited or the journal offered for the typed date. Otherwise it SHALL leave out the row. This offers a page that the search misses, such as `19/9/4`, whose search text is `1994`, and `)`, whose search text is empty, since the search drops spaces, brackets, slashes, underscores and parentheses. Every kind of page the index searches gets the row the same way, since the row looks the name up among those names: a page with a file, a name that only links, tags or property values write, an alias, a namespace parent without a file, a journal, a name in another letter case, a page marked `public:: false`, and the pages Logseq makes for property keys and in every graph. A file under `:hidden` gives no name, so it gets no row.

When the typed text spells a date in a format Logseq accepts, the index SHALL also offer that date's journal title, whether or not the journal has a file. When the caller gives today's date and the typed text holds at least three characters that start `today`, `tomorrow` or `yesterday`, without regard to letter case, the index SHALL offer the journal title of that day ahead of every other name, whether or not the journal has a file, and SHALL say which day the candidate is for.

A candidate's inserted text SHALL be the name followed by `]]` for a page link. For a tag it SHALL be the name when Logseq reads `#name` as that one tag, and `[[name]]` otherwise.

The index SHALL search a page marked `public:: false`, because Logseq's menu offers it even though the published site leaves it out. The index SHALL NOT read a file in a folder listed under `:hidden` in `logseq/config.edn`, so a name from that file is searched only when another page writes it.

#### Scenario: Every kind of page

- **WHEN** the typed text after `[[` is `fru`, `pom`, `tool`, `swe`, `cat`, `jan`, `col`, `wait` and `conte` in the fixture garden
- **THEN** the candidates include the page with a file `Fruit/Apple`, written in another letter case, the alias `Pomme`, the namespace parent without a file `Tools`, the name `sweet` that only a `tags::` value writes, the name `Category` that only a link in a property value writes, the journal with a file `Jan 2nd, 2026`, the property key page `colour`, and the pages Logseq creates in every graph `WAIT` and `Contents`. A journal without a file and a name that only a block's link writes have scenarios of their own: "A journal by another date format" and "A name that only a link writes".

#### Scenario: A title and an alias

- **WHEN** the typed text after `[[` is `pom` in the fixture garden
- **THEN** the candidates include `Pomme`, an alias of `Fruit/Apple`, which inserts `Pomme]]`

#### Scenario: An exact name puts the shortest names first

- **WHEN** the typed text after `[[` is `log` and the garden has the pages `Blog`, `Log` and `Logbook`
- **THEN** the candidates are `Log`, `Blog` and `Logbook`, in that order

#### Scenario: Names that start with the typed text

- **WHEN** the typed text after `[[` is `lo` and the garden has the pages `Blog`, `Log` and `Logbook`
- **THEN** the candidates are `Log`, `Logbook` and `Blog`, in that order

#### Scenario: A page the search leaves out

- **WHEN** a block writes `[[)]]` and the typed text after `[[` is `)`
- **THEN** the only candidate is `)`

#### Scenario: Typed text that names no page

- **WHEN** the typed text after `[[` is `19/9/5` and no page has that name
- **THEN** no candidate is `19/9/5`

#### Scenario: An alias in another letter case

- **WHEN** the typed text after `[[` is `mise file task` and the garden has a page `mise/Task/File` with the alias `mise File Tasks` and a link to `mise file task runner`
- **THEN** the first candidate is `mise File Tasks`

#### Scenario: A namespace and a slash

- **WHEN** the typed text after `[[` is `Fruit/` in the fixture garden
- **THEN** the candidates start with `Fruit`, `Fruit/Pear` and `Fruit/Apple`

#### Scenario: Nothing typed

- **WHEN** the typed text after `[[` is empty
- **THEN** there are no candidates

#### Scenario: A name that only a link writes

- **WHEN** a page writes `[[Brand Old Thing]]` and the typed text after `[[` is `Brand` in another block of the same buffer
- **THEN** the candidates include `Brand Old Thing`

#### Scenario: The page being edited

- **WHEN** the typed text after `[[` is `Recipes` in the page `Recipes`
- **THEN** no candidate is `Recipes`

#### Scenario: A journal by another date format

- **WHEN** the typed text after `[[` is `2026-01-04` and the journal title format is `MMM do, yyyy`
- **THEN** the candidates include `Jan 4th, 2026`

#### Scenario: A tag with a space

- **WHEN** the typed text after `#` is `mul` and the garden has a page `multi word`
- **THEN** the candidate `multi word` inserts `[[multi word]]`

#### Scenario: A journal by the word for its day

- **WHEN** today is 2026-01-03, the typed text after `[[` is `tom` and the journal title format is `MMM do, yyyy`
- **THEN** the first candidate is `Jan 4th, 2026`, for tomorrow, and it inserts `Jan 4th, 2026]]`

#### Scenario: A page named like the word

- **WHEN** today is 2026-01-03, the typed text after `[[` is `today` and the garden has a page `Today`
- **THEN** the candidates start with `Jan 3rd, 2026` and then `Today`

#### Scenario: Two characters of a word

- **WHEN** today is 2026-01-03 and the typed text after `[[` is `to`
- **THEN** no candidate is for a day

#### Scenario: No date for today

- **WHEN** the caller gives no date and the typed text after `[[` is `today`
- **THEN** no candidate is for a day

### Requirement: Block candidates

For a block reference, the index SHALL offer each block id that a block writes, with the text of the block Logseq gives the id and the title of its page. When the typed text holds at least three characters, it SHALL also offer each block that writes no id, with its first line and the title of its page. The index SHALL leave out the block that holds the cursor and each of its parent blocks, with an id or without one, as Logseq 0.10.15's `get-matched-blocks` does ([editor.cljs#L1655-L1668](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/editor.cljs#L1655-L1668)), so a block never refers to itself or to a block that holds it. A candidate's label SHALL be the block's first line.

A block SHALL match when its text holds every word of the typed text, without regard to letter case. A block's text SHALL be every line of the block up to the next bullet or a heading line at the top level, which Logseq reads as a block of its own, without its children, its indentation, its dash and the property lines whose key Logseq 0.10.15 hides: its hidden built-in keys such as `id`, `collapsed` and `heading`, the card scheduling keys and the keys in `:block-hidden-properties`. Logseq's `((` menu searches the same text: `block->index` indexes a block's content after `remove-built-in-properties` takes those keys out ([`search/db.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/search/db.cljs#L23-L35), [`property.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/util/property.cljs#L361-L377)). Each candidate SHALL carry the block's text as lines. A candidate SHALL insert the id followed by `))`.

The page cases of [Logseq parity](https://github.com/codekiln/logseq-gardener/blob/main/.claude/rules/logseq-parity.md) do not apply: the requirement decides which blocks match, and each candidate names the page of the file that holds the block.

#### Scenario: A block by its text

- **WHEN** the typed text after `((` is `pear ripens`
- **THEN** the candidate is the block `A pear ripens after picking.` on the page `Fruit/Pear`, and it inserts that block's id and `))`

#### Scenario: Words on a later line of the block

- **WHEN** the typed text after `((` is `blue roof` and the block `- Meeting notes` has the line `We chose the blue roof.` under it
- **THEN** the candidate's label is `Meeting notes`, and its text is `Meeting notes` and `We chose the blue roof.`

#### Scenario: A child's words

- **WHEN** the typed text after `((` is `child roof` and only a child of `Meeting notes` holds `child`
- **THEN** the candidate is the child and not `Meeting notes`

#### Scenario: Properties Logseq shows and hides

- **WHEN** a block writes `colour:: red`, `id::`, `card-last-score::` and `secret::`, and `:block-hidden-properties` lists `secret`
- **THEN** typing `colour red` after `((` offers the block, and typing words of the id, `card` or `secret` with the block's own words offers nothing

#### Scenario: A block without an id

- **WHEN** the typed text after `((` is `cool cellar` and the block `Keeps for months in a cool cellar.` writes no id
- **THEN** a candidate offers that block with a new id, inserts the new id and `))`, and carries the edit that writes the id on the block

#### Scenario: The block being typed

- **WHEN** the typed text after `((` is `apart pear` in the block `- See ((apart pear`
- **THEN** no candidate is the block `See ((apart pear`

#### Scenario: The parent blocks of the block being typed

- **WHEN** the typed text after `((` is `roof plan` in a block under `Roof plan parent`, which writes an id and sits under `Roof plan outline`, which also writes one, and `Roof plan sibling` and its child `Roof plan nephew` sit beside `Roof plan parent`
- **THEN** the candidates are `Roof plan sibling` and `Roof plan nephew`, and none is the block being typed, `Roof plan parent` or `Roof plan outline`

#### Scenario: Short typed text

- **WHEN** the typed text after `((` is `co`
- **THEN** every candidate is a block that already writes an id

### Requirement: Property candidates

For a property key, the index SHALL offer the keys written in the garden and SHALL leave out Logseq's card scheduling properties and the keys in `:block-hidden-properties`. It SHALL rank keys as Logseq 0.10.15's menu after `::` does, through [`property-search`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/search.cljs#L191-L202) and [`fuzzy-search`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/search.cljs#L79-L90). When the typed text is blank once spaces, brackets, slashes, underscores and parentheses are dropped, it SHALL offer every key in sorted order. Otherwise it SHALL score each key with Logseq's fuzzy score, comparing both texts in lower case, NFKC and with accents removed, SHALL leave out a key that scores zero, and SHALL order the rest by score, the highest first, with equal scores in sorted order. Sorted order compares UTF-16 code units, as Logseq's `sort` does. The number of lines that write a key does not change its place. A key candidate SHALL insert the key, `::` and a space.

For a property value, the index SHALL offer the values already written for that key, as Logseq 0.10.15's menu after `key::` does, and SHALL rank them the way it ranks keys, as [`property-value-search`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/search.cljs#L204-L215) does. That menu, [`property-value-search`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/editor.cljs#L269-L294), lists only what [`get-property-values`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/db/model.cljs#L1407-L1443) returns for the key, and it treats `tags` and `alias` like any other key. A check of the app on 2026-12-19 showed the same.

The ranking decides only the order. Which pages a value can name, and so the page cases of a link-only page, a tag-only page, an alias, a namespace parent, a journal, a letter-case variant, a hidden page and a built-in page, follow from the values written, as the paragraphs below say.

For `tags`, `alias`, `aliases` and a key in `comma_separated_properties`, whose values Logseq reads as page names separated by commas, the index SHALL complete the name after the last comma. It SHALL offer a written value that names one page or none as its whole text, and a value that names several pages as one candidate for each name: `[[name]]` when the value writes `[[name]]`, `#name` when it writes `#name`, and the bare name otherwise, as `get-property-values` does. When values write the same name in different letter case, such as `Fruit` and `fruit`, the index SHALL offer each one as written, as `get-property-values` lists each distinct value.

The index offers a name after a key only when a value of that key writes it, whatever kind of page the name belongs to. A journal's title, a namespace name such as `Fruit/Apple`, an alias and a page marked `public:: false` are offered when a value writes them. The namespace parent `Fruit`, which has no file, and a journal with no file are offered only when a value writes them too. The index reads no file under a folder listed in `:hidden`, so it offers no value written there.

#### Scenario: Keys without hidden ones

- **WHEN** a garden writes `type::`, `card-last-score::` and a key listed in `:block-hidden-properties`
- **THEN** the key candidates include `type` and leave out the other two

#### Scenario: Values of a key

- **WHEN** the typed text after `type::` is `rec` and a block writes `type:: recipe`
- **THEN** the candidates include `recipe`

#### Scenario: A higher score ranks above a key that starts with the typed text

- **WHEN** a garden writes `typewriter-model::` and `subtype::`, and the typed key is `ty`
- **THEN** the key candidates are `subtype`, then `typewriter-model`

#### Scenario: Equal scores keep sorted order whatever the number of uses

- **WHEN** three blocks write `kind:: book`, one block writes `kind:: blog`, and the typed text after `kind::` is `b`
- **THEN** the candidates are `blog`, then `book`

#### Scenario: Blank typed text lists every value in sorted order

- **WHEN** three blocks write `kind:: book`, one block writes `kind:: blog`, and the typed text after `kind::` is blank
- **THEN** the candidates are `blog`, then `book`

#### Scenario: Accents do not stop a match

- **WHEN** a block writes `place:: Café Ana` and the typed text after `place::` is `cafe`
- **THEN** the candidates are `Café Ana`

#### Scenario: The tags already written

- **WHEN** blocks write `tags:: alpha, [[beta gamma]]` and `tags:: delta`, and the typed text after `tags::` is blank
- **THEN** the candidates are `[[beta gamma]]`, `alpha` and `delta`

#### Scenario: Pages that are not tags stay out of the menu after `tags::`

- **WHEN** the garden has a page file `Zeta`, a link-only page `Zebra`, a tag-only page `Zulu`, a property key page `color`, the built-in page `TODO` and `color:: red`, and no `tags::` value names any of them
- **THEN** the candidates after `tags:: z`, `tags:: col`, `tags:: tod` and `tags:: red` hold none of those names

#### Scenario: The aliases already written

- **WHEN** a page writes `alias:: Uno Alias` and the typed text after `alias::` is `uno`
- **THEN** the candidates are `Uno Alias`

#### Scenario: A name after a comma

- **WHEN** a block writes `tags:: fruit` and the typed text is `tags:: sweet, Fru`
- **THEN** the candidates are `fruit`, and the replaced range is `Fru`

#### Scenario: Every page after `#` or `[[` in a value

- **WHEN** the garden has a page file `Zeta` that no `tags::` value writes, and the typed text is `tags:: [[Ze` or `tags:: #Ze`
- **THEN** the candidates are page name candidates and include `Zeta`

### Requirement: A limit on candidates

The candidate query SHALL take a limit, return at most that many candidates in ranked order, and say whether it left any out. A list of page names SHALL always be reported as partial, because a date candidate appears only once the typed text spells a date.

#### Scenario: More matches than the limit

- **WHEN** 150 pages match the typed text and the limit is 100
- **THEN** the query returns the 100 best and reports that the list is partial

### Requirement: What a rename at a position is about

`GardenIndex::rename_target_at(path, offset)` SHALL return the subject of a rename, the source range of the name and the current name. On a page link, tag, page embed or page name in a property value the subject SHALL be the page the name leads to, following an alias to its page, the range SHALL be the written name, and the name SHALL be the page's title, or the name as written for a page with no file. On the key of a `key::` line the subject SHALL be the property key in lower case, the range SHALL be the key and the name SHALL be the key as written. Anywhere else in a document the subject SHALL be the document's own page, with the range of its leading `title::` value when the offset is in it and an empty range at the offset otherwise. It SHALL return a refusal for a path the index holds no document for, a document with no title, a block reference, a block id, a property key with a built-in meaning, a name several files answer to and a journal date with no file.

#### Scenario: An alias leads to its page

- **WHEN** `pages/Fruit___Apple.md` declares `alias:: Malus` and a caller asks at `[[malus]]` in another page
- **THEN** the subject is the page of `pages/Fruit___Apple.md`, the range holds `malus` and the name is `Fruit/Apple`

#### Scenario: Ordinary text names the document's own page

- **WHEN** a caller asks at an offset inside ordinary words of a page titled `Shown`
- **THEN** the subject is that page, the range is empty at the offset and the name is `Shown`

#### Scenario: A block reference

- **WHEN** a caller asks at a `((uuid))`
- **THEN** the answer is a refusal

#### Scenario: A property key

- **WHEN** a caller asks at an offset inside `Type` of a line `Type:: book`
- **THEN** the subject is the property key `type`, the range holds `Type` and the name is `Type`

#### Scenario: A built-in property key

- **WHEN** a caller asks at an offset inside `tags` of a line `tags:: fruit`
- **THEN** the answer is a refusal that names `tags`

### Requirement: Plan the rename of a page

`GardenIndex::rename_page(page, new_name)` SHALL return a `RenamePlan` and SHALL change no file. The plan SHALL list, per file in path order, the text replacements with their source ranges in source order and the file renames to apply after them. It SHALL use no Language Server Protocol type.

The plan SHALL replace every page link, tag, page embed and page name in a property value that names the page by its title, in any letter case and Unicode normalization form, with the new name as typed and trimmed. It SHALL keep a name written with one of the page's aliases and a journal date written in a format other than the journal's title. It SHALL replace `#old` with `#new` when `#new` reads back as one tag of that name and with `#[[new]]` otherwise, keep the brackets of `#[[old]]`, and write `[[new]]` for a bare name in a property value when the new name holds a comma. Text outside the replaced ranges SHALL stay as written.

#### Scenario: Every way of naming the page

- **WHEN** a page `Fruit` with `alias:: Produce` is renamed to `Sweet Food` and another page writes `[[Fruit]]`, `[[fruit]]`, `#Fruit`, `#[[FRUIT]]`, `{{embed [[Fruit]]}}`, `[label]([[Fruit]])`, `tags:: fruit`, `[[Produce]]`, `[[Fruity]]` and `[[Fruit]]` inside inline code
- **THEN** the first seven become `[[Sweet Food]]`, `[[Sweet Food]]`, `#[[Sweet Food]]`, `#[[Sweet Food]]`, `{{embed [[Sweet Food]]}}`, `[label]([[Sweet Food]])` and `tags:: Sweet Food`, and the last three stay as written

#### Scenario: A tag with no file

- **WHEN** the name `todo`, which no file answers to, is renamed to `task`
- **THEN** `#todo` becomes `#task`, `#[[todo]]` becomes `#[[task]]`, `tags:: todo` becomes `tags:: task`, and the plan renames no file

### Requirement: Namespace children follow a rename

The plan SHALL rename every page whose title starts with the old title and a `/`, replacing that start with the new name and keeping the rest of the title, together with the names that lead to those pages and the names with that start that no file answers to. It SHALL rename a page whose title holds `[[old]]` or `[[old/x]]`, as Logseq's `rename-nested-pages` does. A page whose title only starts with the same letters, such as `workshop` beside `work`, SHALL stay.

#### Scenario: Children, their links and a child with no file

- **WHEN** `work` is renamed to `Job` in a garden with the pages `work/Log`, `work/Log/2026`, `workshop` and `sub/work___Plan.md`, and a page writes `[[Work/log]]`, `#work/Log/2026` and `[[work/unwritten]]`
- **THEN** the pages become `Job/Log`, `Job/Log/2026` and `Job/Plan`, the names become `[[Job/log]]`, `#Job/Log/2026` and `[[Job/unwritten]]`, and `workshop` stays

### Requirement: File names and titles after a rename

The plan SHALL rename each renamed page's file to the name `file_names::page_file_name` gives its new title under the garden's `:file/name-format`, in the folder the file is in. It SHALL keep a journal's file name. It SHALL write the new title to the `title::` line of the page's leading properties when the page has one, and SHALL add a `title::` line at the top of the file when the page has none and either the page is a journal or `file_names::title_needs_property` reports the new title. When the old and the new path are equal after lowercasing and Unicode NFC, the plan SHALL rename the file to a temporary name that starts with a dot, in the same folder, and from there to the new path. The plan SHALL replace the string of `:default-home {:page "…"}` in `logseq/config.edn` when it names a renamed page.

#### Scenario: A title the legacy file name cannot carry

- **WHEN** `logseq/config.edn` sets no `:file/name-format` and the page of `pages/Node.md` is renamed to `Node.js`
- **THEN** the file becomes `pages/Node.js.md` and its text starts with `title:: Node.js` and an empty line

#### Scenario: A journal

- **WHEN** the journal of `journals/2026_01_02.md`, titled `Jan 2nd, 2026`, is renamed to `Bake Day` and a page writes `[[Jan 2nd, 2026]]` and `[[2026-01-02]]`
- **THEN** the plan renames no file, the journal's text starts with `title:: Bake Day`, the first link becomes `[[Bake Day]]` and the second stays

#### Scenario: A change of letter case only

- **WHEN** the page of `pages/Foo.md` is renamed to `foo`
- **THEN** the plan renames `pages/Foo.md` to a `pages/.lsg-rename-<n>.tmp` that does not exist and then that file to `pages/foo.md`

#### Scenario: The home page

- **WHEN** `logseq/config.edn` holds `:default-home {:page "home/Start"}` and the page `Home` is renamed to `Base`
- **THEN** the plan replaces the string with `"Base/Start"`

### Requirement: Refused renames

`GardenIndex::rename_page` SHALL return a `RenameRefusal` whose text states the reason, and no plan, when the new name is empty after trimming or holds a line break; when the new title of the page belongs to another page by an alias, or to several pages; when the new title of a namespace child or of a page whose title holds a link belongs to another page by title or alias; when a new title spells a journal date; when a name that only references carry would become an alias of a page; when several files answer to the old name; when the old name is a journal date with no file; when the title of a page that gets a new title, or of a page a merge deletes, is written outside a `title::` line; when a new title gives an empty file name; and when a file exists at a new path. A new name equal to the page's title SHALL give an empty plan. A new name that only references carry, or that is one of the page's own aliases, SHALL be accepted.

#### Scenario: The new name belongs to another page by an alias

- **WHEN** page `A` is renamed to `bee` in a garden where `pages/B.md` declares `alias:: Bee`
- **THEN** the answer is a refusal that names `pages/B.md`

#### Scenario: An empty name

- **WHEN** a page is renamed to a name of spaces, or to `/`
- **THEN** the answer is a refusal

#### Scenario: A name only references carry

- **WHEN** page `A` is renamed to `Ghost`, which a link names and no file answers to
- **THEN** the answer is a plan

### Requirement: Keys with a built-in meaning

`property_names::logseq_property_key` SHALL return a property key as Logseq stores it: trimmed, in lower case, with each space and `_` replaced by `-`. `property_names::is_built_in_property` SHALL be true for a key whose stored form is in Logseq's `editable-built-in-properties` or `hidden-built-in-properties`, is one of the six card scheduling keys, or starts with `logseq.`, and false for every other key.

#### Scenario: Built-in keys in any spelling

- **WHEN** a caller asks about `id`, `Title`, `alias`, `tags`, `collapsed`, `custom_id`, `Created_At`, `card-last-score` and `logseq.order-list-type`
- **THEN** each answer is true

#### Scenario: A person's own keys

- **WHEN** a caller asks about `type`, `status`, `due-date` and `identity`
- **THEN** each answer is false

### Requirement: Plan the rename of a property key

`GardenIndex::rename_property(key, new_key)` SHALL return a `RenamePlan` and SHALL change no file. The plan SHALL hold, per file in path order, one replacement for each `key::` line the index records whose key equals `key` as `logseq_property_key` compares them, in a page's leading properties and in block properties, with the range of the key and the new key as typed. The new key SHALL be trimmed of surrounding white space and of one `::` at its end. A line that already spells the new key SHALL get no replacement. The plan SHALL rename no file and SHALL leave values and all other text as written. A key no line writes SHALL give an empty plan.

When blocks other than the ones that write the old key already write the new key, the rename SHALL be planned as for an unused key.

#### Scenario: Page properties and block properties in several files

- **WHEN** `pages/A.md` starts with `Type:: book`, a block of `pages/B.md` writes `type:: film` after a tab, a journal block writes `TYPE:: note`, and `type` is renamed to `kind`
- **THEN** the plan replaces `Type`, `type` and `TYPE` with `kind` in the three files, and each file's text is otherwise as written

#### Scenario: Underscores count as hyphens

- **WHEN** lines write `due_date::`, `Due-Date::` and `duedate::`, and `due-date` is renamed to `deadline`
- **THEN** the first two keys become `deadline` and `duedate::` stays

#### Scenario: A change of letter case only

- **WHEN** lines write `Type::` and `type::`, and `type` is renamed to `Type`
- **THEN** the plan replaces the key of the `type::` line alone

#### Scenario: The new key is in use on other blocks

- **WHEN** one block writes `type:: book`, another writes `kind:: film`, and `type` is renamed to `kind`
- **THEN** the plan replaces `type` with `kind` and leaves the other block as written

#### Scenario: The key is named in a value and in text

- **WHEN** a block writes `type:: type` and its text holds `type:: in code` inside inline code, and `type` is renamed to `kind`
- **THEN** the line becomes `kind:: type` and the block's text stays

### Requirement: Refused renames of a property key

`GardenIndex::rename_property` SHALL return a `RenameRefusal` whose text states the reason, and no plan, when `is_built_in_property` is true for the old or the new key; when the new key is empty after trimming, holds white space or a colon, or is rejected by `property_names::valid_property_name`; and when a block writes both the old and the new key, in which case the refusal SHALL name the file and the line of the first such block.

#### Scenario: A built-in key

- **WHEN** `collapsed` is renamed to `folded`, or `type` is renamed to `Tags` or to `custom_id`
- **THEN** each answer is a refusal that names the built-in key

#### Scenario: A key Logseq would not read

- **WHEN** `type` is renamed to an empty name, to `my key`, to `a:b`, to `#kind` or to `kind(x)`
- **THEN** each answer is a refusal

#### Scenario: A block writes both keys

- **WHEN** a block that starts on line 3 of `pages/A.md` writes `type:: book` and `kind:: novel`, and `type` is renamed to `kind`
- **THEN** the answer is a refusal that names `pages/A.md` and line 3

### Requirement: Block tree of a document

The index SHALL list the blocks of one document as a tree in source order. Each block SHALL carry its range from the bullet to its last line that is not blank, the end of its children, its first line without indentation and dash, its heading level and whether it writes `collapsed:: true`. A block's children SHALL be the blocks whose bullets the parser nests under it. The page properties before the first bullet SHALL be reported as a separate range.

#### Scenario: A nested outline

- **WHEN** a document holds `- Setup\n\t- Install\n\t\t- Fetch\n- Use\n`
- **THEN** the tree holds `Setup` with the child `Install`, which has the child `Fetch`, and then `Use`, and the range of `Setup` ends at the end of the line `Fetch`

#### Scenario: A line that looks like a bullet inside a code block

- **WHEN** a block holds a fenced code block whose lines include `- not a block`
- **THEN** the tree has no block named `not a block`, and the code block's lines fall inside the range of the block that holds them

#### Scenario: A heading and a collapsed block

- **WHEN** a document holds `- ## Plan\n  collapsed:: true\n\t- Step\n`
- **THEN** the block `## Plan` has heading level 2 and is collapsed

#### Scenario: Page properties

- **WHEN** a document starts with `alias:: A\ntags:: B\n\n- First\n`
- **THEN** the page properties range covers the two property lines and the tree's first block is `First`

### Requirement: Search pages by name

For typed text, the index SHALL rank the pages and journals that have a file by title and alias, in the same groups and order as page name candidates. Each match SHALL name its page, its file and the alias that matched, if any, and a page SHALL appear once, under its best-ranked name. Empty typed text SHALL list the pages in title order. The caller SHALL set the most matches returned.

#### Scenario: A match by alias

- **WHEN** the typed text is `pomme` in the LSP fixture garden
- **THEN** the first match is `Fruit/Apple` in `pages/Fruit___Apple.md`, matched by the alias `Pomme`

#### Scenario: A journal

- **WHEN** the typed text is `jan 2` and the journal title format is `MMM do, yyyy`
- **THEN** the matches include `Jan 2nd, 2026` in `journals/2026_01_02.md`

### Requirement: New block ids

A new block id SHALL be a lower-case hyphenated UUID whose first eight hex digits are the current Unix time in seconds and whose other digits are random, the form Logseq's `new-block-id` gives. Two ids made by one index SHALL differ.

#### Scenario: The form of a new id

- **WHEN** the index makes a new id at Unix time 1764673200
- **THEN** the id starts with `692ec6b0-` and matches `^[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}$`

### Requirement: Where a new id goes

The edit that writes a new id SHALL insert one line, `id:: <id>`, indented with the block's own indentation and two spaces. It SHALL go after the last property line that directly follows the block's first line, or after the first line when none follows, and SHALL leave every other character of the file as written.

#### Scenario: A block with properties

- **WHEN** a new id is written on `- Cake\n  type:: recipe\n  serves:: 8\n\t- Step\n`
- **THEN** the text becomes `- Cake\n  type:: recipe\n  serves:: 8\n  id:: <id>\n\t- Step\n`

#### Scenario: A nested block without properties

- **WHEN** a new id is written on the block `\t\t- Store apart` followed by `\t\t\tmore text`
- **THEN** the line `\t\t  id:: <id>` follows `\t\t- Store apart`, before `\t\t\tmore text`

### Requirement: A new id on a block without a title line

When the block's first line opens a fenced code block, a quote (`>`), a table (`|`) or an Org block (`#+`), the edit SHALL insert `id:: <id>` after the bullet's dash and move the first line to a new line with the block's indentation and two spaces, as Logseq does for a block without a title line.

#### Scenario: A block that opens with a quote

- **WHEN** a new id is written on `- > A quote\n  second line\n`
- **THEN** the text becomes `- id:: <id>\n  > A quote\n  second line\n`

#### Scenario: A block that opens with a fenced code block

- **WHEN** a new id is written on a block whose bullet line holds the opening code fence and whose next lines hold the code and the closing fence
- **THEN** `id:: <id>` is on the bullet's line, the opening fence starts the next line, and the lines between the fences are unchanged

### Requirement: Check a block before writing its id

Before it writes a new id, the index SHALL check that a bullet still starts at the block's offset, that its first line is the one the candidate offered, and that it writes no id. It SHALL refuse the write otherwise, naming the file.

#### Scenario: The block changed

- **WHEN** the block's first line is edited after the candidate was offered and before the id is written
- **THEN** the write is refused and the file is unchanged

### Requirement: Where a date's journal is

The index SHALL give the title of a date's journal in the garden's `:journal/page-title-format`, and the place the journal is: the start of the file that answers to that title, or of the file Logseq would create, `journals/<date in :journal/file-name-format>.md`, with whether the index holds a document there.

#### Scenario: A journal with a file

- **WHEN** the garden holds `journals/2026_01_02.md` and the date is 2026-01-02
- **THEN** the place is the start of `journals/2026_01_02.md`, and the document exists

#### Scenario: A journal without a file

- **WHEN** the garden holds no journal for 2026-01-03
- **THEN** the place is the start of `journals/2026_01_03.md`, and the document does not exist

### Requirement: Hints for block references

For a range of one document, the index SHALL list each block reference and block embed that ends inside the range, in source order, with the offset after its last character, the id it writes and the hint text of the block Logseq gives that id. A reference to an id that no block writes, or to a block without text, SHALL be left out. A document the index does not hold SHALL give an empty list.

#### Scenario: A reference and an embed

- **WHEN** a document holds `- See ((66f1a2b0-0000-4000-8000-000000000001))` and `- {{embed ((66f1a2b0-0000-4000-8000-000000000002))}}`, and the blocks with those ids read `Red and round` and `Ate an [[fruit/apple]]`
- **THEN** the list holds `Red and round` at the offset after `))` and `Ate an [[fruit/apple]]` at the offset after `}}`

#### Scenario: A range

- **WHEN** the range ends one character before the end of a reference
- **THEN** the list leaves that reference out

#### Scenario: A reference without a block

- **WHEN** a document holds `((66f1a2b0-0000-4000-8000-00000000dead))` and no block writes that id
- **THEN** the list holds no hint for it

### Requirement: Hint text of a block

The hint text of a block SHALL be its first line that holds text, without indentation, the dash and the properties Logseq hides, with a heading's leading `#` marks removed. A line longer than 60 characters SHALL be cut after 60 characters and end with `…`.

#### Scenario: A heading

- **WHEN** the referenced block reads `## Plan for é`
- **THEN** the hint text is `Plan for é`

#### Scenario: A long line

- **WHEN** the referenced block's first line holds 150 characters
- **THEN** the hint text is its first 60 characters followed by `…`

### Requirement: Reference to the block at an offset

For an offset of one document, the index SHALL give the reference to the block that holds it: the last bullet whose line starts at or before the offset. For a block that writes an id, the reference SHALL hold that id and no edit. For a block that writes none, it SHALL hold a new block id and the line that writes it, placed as the requirements "Where a new id goes" and "A new id on a block without a title line" say. The reference SHALL give the texts `((id))` and `{{embed ((id))}}`.

#### Scenario: A block that writes an id

- **WHEN** a document holds `- Red and round` followed by `  id:: 66f1a2b0-0000-4000-8000-000000000001`, and the offset is in either line
- **THEN** the reference holds that id, no edit, and the text `((66f1a2b0-0000-4000-8000-000000000001))`

#### Scenario: A block without an id

- **WHEN** a document holds `- Cake`, `  serves:: 8` and a child bullet, and the offset is in `Cake`
- **THEN** the reference holds a new id and an edit that inserts `  id:: <id>` after `  serves:: 8`

#### Scenario: A later line of a nested block

- **WHEN** the offset is in the second line of the block `\t- Step one`
- **THEN** the edit inserts `\t  id:: <id>` after the line `\t- Step one`

### Requirement: Offsets without a block reference

The index SHALL refuse, with the reason, an offset before the document's first bullet, a path it holds no document for, a block whose id Logseq keeps on another block that writes the same id, and a block whose `id::` line holds no UUID.

#### Scenario: The page properties

- **WHEN** the offset is in the page properties above the first bullet
- **THEN** the index answers that the offset is in no block

#### Scenario: An id another block keeps

- **WHEN** two blocks write one id and the offset is in the block Logseq reads second
- **THEN** the index refuses and names the id

### Requirement: Pages without a file in a range

For a range of one document, the index SHALL list the pages without a file that the range names, in source order: for each, the name as written, the file Logseq would create and whether the page is a journal. A page link, tag, page embed or page name in a property value SHALL name a page when it touches the range, also at the range's ends.

#### Scenario: A link, a tag, an embed and a property value

- **WHEN** a document holds `tags:: [[Fruit]], sweet`, `[[Fruit/Quince]]`, `#[[Not Yet]]` and `{{embed [[Plum]]}}`, the page `Fruit` has a file, the others have none, and the range is the whole document
- **THEN** the list holds `sweet` with `pages/sweet.md`, `Fruit/Quince` with `pages/Fruit___Quince.md`, `Not Yet` with `pages/Not Yet.md` and `Plum` with `pages/Plum.md`

#### Scenario: A cursor after the link

- **WHEN** the range is empty and sits right after the last bracket of `#[[Not Yet]]`
- **THEN** the list holds `Not Yet`

### Requirement: Journals and repeated names among pages without a file

In the list of pages without a file, a name that spells a date SHALL be a journal under its title in `:journal/page-title-format`, with the file of that day's journal. A page named several times, also in different letter case, SHALL be listed once, under the name written first.

#### Scenario: A date

- **WHEN** the range holds `[[2026-01-04]]`, no journal of that day has a file and the title format is `MMM do, yyyy`
- **THEN** the list holds the journal `Jan 4th, 2026` with `journals/2026_01_04.md`

#### Scenario: The same page in another letter case

- **WHEN** the range holds `[[Fruit/Quince]]` and then `[[fruit/quince]]`
- **THEN** the list holds one entry, named `Fruit/Quince`

### Requirement: Pages left out of the list

The index SHALL leave out a page that has a file, a name that several files answer to, a name that makes no file name, and a page for which the index holds a document at the file Logseq would create. An empty file and an empty buffer are no document.

#### Scenario: A file with another title

- **WHEN** `pages/Kept.md` holds `title:: Other` and the range holds `[[Kept]]`
- **THEN** the list is empty

#### Scenario: A buffer with one empty bullet

- **WHEN** an unsaved buffer at `pages/Plum.md` holds `-` and the range holds `{{embed [[Plum]]}}`
- **THEN** the page `Plum` has the file `pages/Plum.md` and the list is empty

#### Scenario: An empty buffer

- **WHEN** an unsaved buffer at `pages/Plum.md` is empty and the range holds `{{embed [[Plum]]}}`
- **THEN** the list holds `Plum`

### Requirement: Plan for turning a block into a page

For a range of one document, the index SHALL plan the change that turns a block into a page: the page's name, the file Logseq would create, whether the page is a journal, the text of the new file and the edits to the document. The range SHALL pick the block whose own lines hold both of its ends. The name SHALL be the block's first line after its heading marks, task marker and priority.

#### Scenario: A block with properties

- **WHEN** a document holds `- Apple cake` with the lines `collapsed:: true` and `type:: recipe` and nested blocks, and the range is a cursor in `Apple cake`
- **THEN** the plan names `Apple cake` with `pages/Apple cake.md`

#### Scenario: A cursor on a property line

- **WHEN** the range is a cursor in `type:: recipe` of the same block
- **THEN** the plan is the same

#### Scenario: A heading with a task marker and a priority

- **WHEN** the block's first line is `- ## TODO [#A] Pear tart`
- **THEN** the plan names `Pear tart` and the first line becomes `- ## TODO [#A] [[Pear tart]]`

### Requirement: The new file's text and the edits of the plan

The new file's text SHALL be the nested blocks with the indentation of the first nested block taken off every line, without a line break at its end. The edits SHALL write the first line's text as a link to the page, remove the block's `collapsed::` line and remove the nested blocks, and SHALL leave the block's other properties.

#### Scenario: Nested blocks under a collapsed block

- **WHEN** `- Apple cake` holds `collapsed:: true`, `type:: recipe` and the nested blocks `- Peel the apples`, with `- with a knife` under it, and `- Bake`
- **THEN** the new file holds `- Peel the apples`, `- with a knife` one level under it and `- Bake`, and the document after the edits holds `- [[Apple cake]]` with `type:: recipe` and no nested block

#### Scenario: Nested blocks indented with spaces

- **WHEN** the block `- Spaces` holds `- one` indented by two spaces and `- two` indented by four
- **THEN** the new file holds `- one` and `- two` indented by two spaces

### Requirement: A first line that is one page link

When the block's first line is one page link after its heading marks, task marker and priority, the plan SHALL name the page inside the link and leave the first line as it is. A name that spells a date SHALL give a journal under its title in `:journal/page-title-format`, with the file of that day's journal.

#### Scenario: A link

- **WHEN** the block `- [[Quince Jam]]` has the nested block `- Stir` and the page `Quince Jam` has no file
- **THEN** the plan names `Quince Jam`, the new file holds `- Stir`, and the only edit removes the nested block

#### Scenario: A date

- **WHEN** the block `- 2026-01-04` has a nested block, no journal of that day has a file and the title format is `MMM do, yyyy`
- **THEN** the plan names the journal `Jan 4th, 2026` with `journals/2026_01_04.md`, and the first line becomes `- [[2026-01-04]]`

### Requirement: Record links to asset files

For each document, the index SHALL record every link and image whose destination names a file in the garden's `assets/` folder, in source order, with the source range of the whole link or image and the file's path relative to the garden root. A link in a page property SHALL count, and a link written in code SHALL NOT.

#### Scenario: The ways Logseq reads an asset

- **WHEN** a page holds `![photo](../assets/photo.png)`, `[paper](assets/Papers/paper.pdf)` and `![s](/assets/s.png)`
- **THEN** the page's asset links name `assets/photo.png`, `assets/Papers/paper.pdf` and `assets/s.png`

#### Scenario: A link in a page property

- **WHEN** a page's first line is `cover:: ![c](../assets/cover.png)`
- **THEN** the page's asset links hold that image with `assets/cover.png`

#### Scenario: A link in code

- **WHEN** a page holds an image to `../assets/code.png` inside a code span and another inside a fenced code block
- **THEN** the page has no asset links

### Requirement: Read a destination as Logseq reads an asset

A destination SHALL name a file in `assets/` when it holds no `://` and starts with any run of `.` and `/` followed by `assets/` and a file name. Percent escapes in the destination SHALL be decoded when they spell UTF-8. A destination with a `..` segment after `assets/` SHALL name no file.

#### Scenario: Destinations that name no asset file

- **WHEN** a page holds `[site](https://example.com/assets/a.png)`, `[note](../pages/Note.md)`, `[up](../assets/../logseq/config.edn)` and `[folder](../assets/)`
- **THEN** the page has no asset links

#### Scenario: A percent escape

- **WHEN** a page holds `[a b](../assets/a%20b.png)`
- **THEN** the page's asset link names `assets/a b.png`

### Requirement: A link to a missing asset file is a problem

Among a document's problems, the index SHALL report each recorded asset link whose file does not exist beneath the garden root, as a warning on the whole link or image, with the code `missing-asset` and a message that names the file's path relative to the garden root. The index SHALL ask the file system when the problems are listed, so a file that was created or deleted since the document was read counts as it is on disk.

#### Scenario: An image whose file is gone

- **WHEN** a page holds `![photo](../assets/photo.png)` and `![kept](../assets/kept.png)`, and `assets/` holds only `kept.png`
- **THEN** the page's problems hold one warning whose range is `![photo](../assets/photo.png)` and whose message is `The asset file assets/photo.png does not exist`

#### Scenario: The file appears

- **WHEN** a page's problems hold a warning for `assets/photo.png`, and a file is then written at that path
- **THEN** the page's problems, listed again from the same index, hold no warning for it

### Requirement: List the files beneath the assets folder

The index SHALL list every file beneath the garden's `assets/` folder as its path from that folder, with `/` between the names, in alphabetical order. It SHALL read the folder each time it is asked. It SHALL read a folder that a symlink supplies, and SHALL read a folder once when a symlink leads back to it. It SHALL leave out a file whose name starts with a dot and a file whose name ends in `.dvc`. A garden without the folder SHALL have no asset files.

#### Scenario: Files, subfolders and left-out files

- **WHEN** `assets/` holds `photo.png`, `Papers/paper one.pdf`, `.remote/music/take.mp3`, `big.wav.dvc` and `.gitignore`
- **THEN** the asset files are `.remote/music/take.mp3`, `Papers/paper one.pdf` and `photo.png`

#### Scenario: A file written after the index was loaded

- **WHEN** another program writes `assets/new.png` after the index was loaded
- **THEN** the next listing holds `new.png`

#### Scenario: A symlink that leads back

- **WHEN** `assets/again` is a symlink to `assets/` and `assets/music` is a symlink to a folder that holds `take.mp3`
- **THEN** the asset files hold `music/take.mp3` and each file of `assets/` once

### Requirement: Asset file candidates

For an asset file context, the index SHALL offer the asset files whose path matches the typed text without regard to letter case, after decoding the percent escapes of the typed text when they spell UTF-8. A path equal to the typed text SHALL come first, then the paths that start with it, then the other fuzzy matches by score, and equal ranks SHALL be in alphabetical order. Empty typed text SHALL match every file. The list SHALL be cut at the limit and reported as partial when it was cut.

#### Scenario: A start comes before another match

- **WHEN** `assets/` holds `photo.png`, `photo.png.bak` and `Trip/photo.png`, and the typed text is `PHOTO.png`
- **THEN** the candidates are `photo.png`, `photo.png.bak` and `Trip/photo.png`, in that order

#### Scenario: A cut list

- **WHEN** eight asset files match and the limit is three
- **THEN** the list holds three candidates and is partial

### Requirement: Write an asset file as a link destination

Each asset file candidate's label SHALL be the path as it is on disk. Its inserted text SHALL be the path with each white space character, `(`, `)` and `%` written as percent escapes, followed by `)`. Its filter text SHALL be the inserted text without that `)`.

#### Scenario: A name with a space

- **WHEN** `assets/` holds `Papers/paper one (v2) 100%.pdf` and the typed text is `Papers/paper%20o`
- **THEN** the candidate's label is `Papers/paper one (v2) 100%.pdf`, and it inserts `Papers/paper%20one%20%28v2%29%20100%25.pdf)`, a destination that names that file

### Requirement: A rename to the title of another page merges the two pages

When the new name, trimmed, is the title of one other page in any letter case, and neither page is a journal, `GardenIndex::rename_page` SHALL return a plan that merges the renamed page into that page, as Logseq's `merge-pages!` does. The plan SHALL replace every name that names the renamed page by its title with the other page's title as that page writes it. It SHALL add one replacement at the end of the other page's file that holds the renamed page's leading properties other than `title::` as the properties of one block, followed by the renamed page's blocks with their names replaced. That replacement SHALL start with a line break when the other page's last line has none, SHALL leave an empty line after an other page that holds only properties, and SHALL end with a line break only when the other page's text ends with one. The plan SHALL mark the renamed page's file for deletion, with no replacement and no rename, and SHALL list the merge in `RenamePlan::merges`. A renamed page with no text to add SHALL add no replacement to the other page.

Namespace children of the renamed page SHALL keep their titles, file names and the names that lead to them. A page whose title holds `[[old]]` SHALL follow the rename. `:default-home {:page "…"}` in `logseq/config.edn` SHALL get the other page's title when it names the renamed page.

A name that no file answers to SHALL be renamed to the title of a page by its references alone, with no file deleted.

#### Scenario: A page with properties, a link to itself and a namespace child

- **WHEN** page `Fruit`, whose file holds `title:: Fruit`, `alias:: Produce`, `tags:: [[Food]], fruit` and a block `- Grows on trees. See [[Fruit]].` with the nested block `- [[Fruit/Apple]]`, is renamed to `crop` in a garden where `pages/Crop.md` holds `- A crop is grown, like [[fruit]].`
- **THEN** `pages/Crop.md` holds `- A crop is grown, like [[Crop]].`, then `- alias:: Produce` with `tags:: [[Food]], Crop` as its second line, then `- Grows on trees. See [[Crop]].` with `- [[Fruit/Apple]]` nested, the plan deletes `pages/Fruit.md`, and the page `Fruit/Apple` keeps its name

#### Scenario: The end of the page that gets the blocks

- **WHEN** a page that holds `- a` is merged into pages whose text is `- b` with a line break, `- b` without one, and `alias:: En` with a line break
- **THEN** the pages hold `- b`, `- a` and a line break; `- b` and `- a` without a line break at the end; and `alias:: En`, an empty line, `- a` and a line break

#### Scenario: A name with no file

- **WHEN** the name `ghost`, which a page writes as `[[ghost]]`, `#Ghost` and `[[ghost/child]]`, is renamed to `spirit` in a garden with the page `Spirit`
- **THEN** the names become `[[Spirit]]`, `#Spirit` and `[[ghost/child]]`, and the plan deletes no file

#### Scenario: A journal

- **WHEN** a journal is renamed to the title of a page
- **THEN** the answer is a refusal that names the page's file

### Requirement: Plan for adding nested blocks to a page that has a file

When one page or journal with a file, other than the block's own document, answers to the name in a block's first line, by its title or an alias in any letter case, the plan for turning the block into a page SHALL name that page by its title and file and carry the edit that adds the nested blocks to the end of that file. The link SHALL keep the name as the first line writes it. The plan for a page without a file SHALL carry no such edit.

#### Scenario: A title

- **WHEN** the block `- Fruit` has the nested blocks `- Grows on trees`, with `- and bushes` under it, and `pages/Fruit.md` holds `type:: [[Category]]`, an empty line and `- A fruit`
- **THEN** the plan names `Fruit` with `pages/Fruit.md`, the file after the edit holds `- Grows on trees` and `- and bushes` one level under it after `- A fruit`, and the first line becomes `- [[Fruit]]`

#### Scenario: An alias

- **WHEN** the block `- TODO agrume` has a nested block and `pages/Citrus.md` holds `alias:: Agrume`
- **THEN** the plan names `Citrus` with `pages/Citrus.md`, and the first line becomes `- TODO [[agrume]]`

#### Scenario: A journal with a file

- **WHEN** the block `- [[2026-01-04]]` has a nested block, `journals/2026_01_04.md` exists and the title format is `MMM do, yyyy`
- **THEN** the plan names the journal `Jan 4th, 2026` with `journals/2026_01_04.md`, and the only edit to the block's document removes the nested block

#### Scenario: A buffer at the page's path

- **WHEN** an unsaved buffer at `pages/Apple cake.md` holds `- text` and the range is a cursor in `Apple cake`, a block with nested blocks
- **THEN** the plan carries an edit at the end of that buffer's text

### Requirement: Where the nested blocks go in a page that has a file

The edit to the page's file SHALL insert the nested blocks at the end of the file, with the first of them at the top level, after a line break when the file's last line has none and after an empty line when the file holds only properties. The file SHALL keep or lack the line break at its end as before. An empty bullet at the top level that ends the file SHALL give its place to the nested blocks.

#### Scenario: A page that ends with an empty bullet

- **WHEN** `pages/Empty.md` holds `- Kept` and then `-`, and the block `- Empty` has the nested block `- First block`
- **THEN** the file after the edit holds `- Kept` and then `- First block`

#### Scenario: A page that holds only properties

- **WHEN** `pages/Bare.md` holds `type:: [[Category]]` and the block `- Bare` has the nested block `- After the properties`
- **THEN** the file after the edit holds `type:: [[Category]]`, an empty line and `- After the properties`

#### Scenario: A page without a line break at its end

- **WHEN** `pages/No line break.md` holds `- Last` with no line break after it and the block `- No line break` has the nested block `- At the end`
- **THEN** the file after the edit holds `- Last`, a line break and `- At the end` with no line break after it

### Requirement: Blocks without a plan

The index SHALL plan nothing for a block without nested blocks, for a range that reaches outside the block's own lines, for a first line that holds no text or other markup than one page link, for a name that several files answer to, that leads to the block's own document or that makes no file name, when a document of another name is at the file Logseq would create, and when a nested line with text is indented less than the first nested block.

#### Scenario: No nested blocks

- **WHEN** the range is a cursor in a block that has no nested block
- **THEN** there is no plan

#### Scenario: The block's own page

- **WHEN** the block `- Notes` in `pages/Notes.md` has a nested block
- **THEN** there is no plan

#### Scenario: A name that two pages answer to

- **WHEN** `pages/One.md` and `pages/Two.md` both hold `alias:: Twin` and the block `- Twin` has a nested block
- **THEN** there is no plan

#### Scenario: A tag in the first line

- **WHEN** the block `- Read #later` has a nested block
- **THEN** there is no plan

#### Scenario: A selection that reaches into the nested blocks

- **WHEN** the range starts in `Apple cake` and ends in `Peel the apples`
- **THEN** there is no plan

#### Scenario: A nested line indented less than the first

- **WHEN** the block `- Odd` holds `- deeper first` indented by four spaces and then `- then shallower` indented by two
- **THEN** there is no plan

### Requirement: Read the task settings

The garden settings SHALL read `:preferred-workflow` from `logseq/config.edn` as Logseq does: a name that holds `now` or `NOW` and a missing key are the workflow that starts with `LATER`, and any other name is the workflow that starts with `TODO`. The settings SHALL read time tracking as on unless `:feature/enable-timetracking?` is `false`, and SHALL read clock lines as writing seconds unless `:logbook/settings` sets `:with-second-support?` to `false` or `nil`.

#### Scenario: A garden without the keys

- **WHEN** `logseq/config.edn` sets neither key
- **THEN** the workflow starts with `LATER`, time tracking is on and clock lines write seconds

#### Scenario: A garden that sets both keys

- **WHEN** `logseq/config.edn` holds `:preferred-workflow :todo` and `:feature/enable-timetracking? false`
- **THEN** the workflow starts with `TODO` and time tracking is off

#### Scenario: A garden that writes minutes

- **WHEN** `logseq/config.edn` holds `:logbook/settings {:with-second-support? false}`
- **THEN** clock lines write no seconds

### Requirement: Plan a block's next task state

For an offset in a block, the index SHALL plan one replacement in the block's first line that writes the marker after the one the block has: `TODO` to `DOING`, `LATER` to `NOW`, `DOING` and `NOW` to `DONE`, and `DONE` to no marker. A block without a marker, and one with another of Logseq's marker words, SHALL get the first marker of the garden's workflow. While time tracking is on, the plan SHALL also hold the block's logbook edit after the marker's replacement. The plan SHALL follow an open buffer's text.

#### Scenario: The cycle that starts with TODO

- **WHEN** the workflow starts with `TODO`, time tracking is off and the plan is applied four times to `- Pear tart`, from an offset in its property line
- **THEN** the line reads `- TODO Pear tart`, `- DOING Pear tart`, `- DONE Pear tart` and `- Pear tart`

#### Scenario: The cycle that starts with LATER

- **WHEN** the workflow starts with `LATER` and time tracking is off
- **THEN** `- Pear tart` gets `LATER`, `- LATER Pear tart` gets `NOW` and `- NOW Pear tart` gets `DONE`

#### Scenario: A marker outside the cycle

- **WHEN** the workflow starts with `TODO` and the block reads `- WAITING`
- **THEN** the plan replaces `WAITING` with `TODO`

### Requirement: Where the task marker goes

A marker SHALL be one of Logseq's marker words at the start of the first line's text, followed by white space or the end of the line. The replacement SHALL cover the marker and one white space after it, and a new marker SHALL be followed by one space when text follows it. In a heading block the marker SHALL go after the `#` marks.

#### Scenario: A heading block

- **WHEN** the block reads `- ## 🍎 Café plans` and the workflow starts with `TODO`
- **THEN** the plan inserts `TODO ` before `🍎`

#### Scenario: A word that starts with a marker

- **WHEN** the block reads `- TODOs for the week`
- **THEN** the block has no marker

### Requirement: Positions without a next task state

The index SHALL refuse, with the reason, an offset before the first block, and a block whose first line is empty, is a property, or opens a code block, a quote, a table or an Org block.

#### Scenario: A garden that tracks time

- **WHEN** time tracking is on and the workflow starts with `TODO`
- **THEN** `- Pear tart` gets `TODO`, `- TODO Pear tart` gets `DOING` and `- DONE Pear tart` loses its marker

#### Scenario: Blocks without text to mark

- **WHEN** the offset is in the page properties, in an empty bullet, in a block that opens with a code block or in a block that opens with a quote
- **THEN** each plan is refused

### Requirement: Plan the next task states of a range

For a range of one document, the index SHALL plan a block's next task state for each block that has a line of its own between the first and the last line of the range, in the order of the document. A block's own lines SHALL end before its first nested block. A range that ends at the start of a line SHALL end on the line before. The plan's title SHALL be the step's title for one step, and `Move <count> blocks to their next task state` for more.

#### Scenario: Blocks with different markers

- **WHEN** the workflow starts with `TODO`, time tracking is off and the range runs from the line of `- TODO Plan` over its nested blocks `- DOING Sow`, `- DONE Reap` and `- Rest` to the start of the next line
- **THEN** the plan holds four steps that write `DOING`, `DONE`, no marker and `TODO`, and its title is `Move 4 blocks to their next task state`

#### Scenario: A range inside a property line

- **WHEN** the range starts and ends in the property line of `- Pear tart`, which has nested blocks
- **THEN** the plan holds one step, for `- Pear tart`

#### Scenario: A range over nested blocks alone

- **WHEN** the range covers the lines of two nested blocks and no line of their parent
- **THEN** the plan holds a step for each nested block and none for the parent

### Requirement: Plan a click on a task's checkbox

For an offset in a block, the index SHALL plan what a click on the block's checkbox writes in Logseq 0.10.15, whose `check` and `uncheck` functions in [`src/main/frontend/handler/editor.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/editor.cljs#L708-L731) and `block-checkbox` in [`src/main/frontend/components/block.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/block.cljs#L1829-L1848) define it. A block whose marker is `TODO`, `LATER`, `DOING`, `NOW`, `IN-PROGRESS`, `WAIT` or `WAITING` SHALL get `DONE`, unless its date repeats, as the requirement "Move a repeating task forward when its checkbox is clicked" says. A `DONE` block SHALL get the first marker of the garden's workflow, `LATER` or `TODO`. The marker SHALL be replaced where the next task state replaces it. While time tracking is on, the step from `DOING` or `NOW` to `DONE` SHALL also close the block's open `CLOCK:` line, and no other step SHALL write a clock line. The index SHALL refuse, with the reason, a block without a marker and a `CANCELED` or `CANCELLED` block, which have no checkbox in Logseq, and the positions the next task state refuses.

#### Scenario: Check and uncheck a TODO

- **WHEN** the workflow starts with `TODO`, time tracking is off and the plan is applied twice to `- TODO Pear tart`
- **THEN** the line reads `- DONE Pear tart` and then `- TODO Pear tart`

#### Scenario: Every open marker

- **WHEN** the block's marker is `TODO`, `LATER`, `DOING`, `NOW`, `IN-PROGRESS`, `WAIT` or `WAITING`
- **THEN** the plan writes `DONE`

#### Scenario: A DONE task in a garden that starts with LATER

- **WHEN** the workflow starts with `LATER` and the block reads `- DONE Pear tart`
- **THEN** the plan writes `LATER`

#### Scenario: A started task

- **WHEN** time tracking is on and the block reads `- DOING Pear tart` with an open `CLOCK:` line in its logbook
- **THEN** the plan writes `DONE` and closes the clock line

#### Scenario: Blocks without a checkbox

- **WHEN** the block reads `- Ideas`, `- CANCELED Pie` or `- CANCELLED Cake`
- **THEN** the plan is refused with a reason that says the block is no task with a checkbox

### Requirement: Plan a click on the checkboxes of a range

For a range, the index SHALL take the blocks that the next task states of a range take, and plan a checkbox click for each block that has a checkbox. When any of them is open, the plan SHALL hold a step for each open block only, each writing `DONE` or, for a repeating task, moving it forward; otherwise it SHALL hold a step for each `DONE` block. Logseq has no checkbox for a selection, so the range follows the common rule of a checklist: mark the unfinished tasks done, and open the tasks again only when all are done. The plan's title SHALL be the step's title for one step, and `Mark <count> blocks as <marker>` for more, where a repeating task's step counts as `DONE`. A range without a checkbox SHALL be refused.

#### Scenario: A range with open and finished tasks

- **WHEN** the workflow starts with `TODO` and the range holds `- TODO Plan`, `- DONE Sow`, `- Rest` and `- LATER Reap`
- **THEN** the plan holds two steps that write `DONE` on `Plan` and `Reap`, and its title is `Mark 2 blocks as DONE`

#### Scenario: A range of finished tasks

- **WHEN** the workflow starts with `TODO` and every task of the range is `DONE`
- **THEN** each task gets `TODO`

#### Scenario: A range without a checkbox

- **WHEN** the range holds only `- CANCELED Pie` and `- Ideas`
- **THEN** the plan is refused

#### Scenario: A range with a repeating task

- **WHEN** the workflow starts with `TODO` and the range holds `- TODO Sow` with `DEADLINE: <2026-12-04 Fri +1w>`, and `- TODO Reap`
- **THEN** the plan moves `Sow` forward, writes `DONE` on `Reap`, and its title is `Mark 2 blocks as DONE`

### Requirement: Blocks a range leaves as they are

The plan of a range SHALL leave out a block that the index refuses a position in. The index SHALL refuse a range in which no block changes, because no block in the range holds text to mark.

#### Scenario: An empty bullet among tasks

- **WHEN** the range covers `- DOING Sow`, an empty bullet and `- DONE Reap` and time tracking is off
- **THEN** the plan holds two steps

#### Scenario: A garden that tracks time

- **WHEN** time tracking is on and the range covers `- TODO Sow`, `- DONE Reap` and `- Ideas`
- **THEN** the plan holds three steps, and the step for `- TODO Sow` writes a logbook

#### Scenario: A range without a block that changes

- **WHEN** the range covers the page properties alone
- **THEN** the index refuses the range with a reason that says no block in the range holds text to mark

### Requirement: Plan a block's priority

For an offset in a block and a priority `A`, `B` or `C`, the index SHALL plan one replacement in the block's first line that writes `[#A]`, `[#B]` or `[#C]` after the `#` marks of a heading block and after a task marker and the white space after it. An `[#A]`, `[#B]` or `[#C]` there, with one white space after it, SHALL be replaced; otherwise the priority and a space SHALL be inserted. A marker at the end of the line SHALL get a space and the priority after it. The plan SHALL refuse a block that already has the priority, and the blocks `lsg.cycleTask` refuses.

#### Scenario: A task block without a priority

- **WHEN** the plan for `A` is applied to `- ## TODO Pear tart`
- **THEN** the line reads `- ## TODO [#A] Pear tart`

#### Scenario: A block with another priority

- **WHEN** the plan for `C` is applied to `- [#A] Pear tart`
- **THEN** the line reads `- [#C] Pear tart`

#### Scenario: A block that has the priority

- **WHEN** the index plans `B` for `- DOING [#B] Pear tart`
- **THEN** the plan is refused because the block has that priority

### Requirement: Plan the priority of every block of a range

For a range and a priority, the index SHALL plan one replacement for every block that has a line of its own between the range's first and last line, as for the next task state of a range, and SHALL leave out the blocks the plan for one block refuses. A range in which no block changes SHALL be refused.

#### Scenario: Three blocks

- **WHEN** the index plans `A` for a range over `- Ideas`, `- [#A] Jam` and `- TODO [#B] Tart`
- **THEN** the plan writes `- [#A] Ideas` and `- TODO [#A] Tart` and leaves `- [#A] Jam` as it is

### Requirement: Evaluate the query at an offset

The index SHALL find the `{{query …}}` macro whose braces hold an offset, or that ends at the offset, on the offset's line, with the macro name read in any letter case, and SHALL evaluate its text with the shared simple query evaluator over every document of the garden. Pages SHALL be keyed by the page a name leads to, so a page without a file can be named. The answer SHALL list the first line of each matching block, from its bullet to the end of the line, or the start of each matching page's file, in the evaluator's order. It SHALL leave out the query's own block and any block whose parent block also matches. A query that does not parse SHALL answer with the parse error.

#### Scenario: A query for a page

- **WHEN** the index evaluates `{{query [[Fruit/Pear]]}}` in the fixture garden
- **THEN** the answer holds `- [[Fruit/Pear]]` in `pages/Fruit.md` and leaves out its nested block `also called [[Pyrus]]`

#### Scenario: An offset outside a query

- **WHEN** the offset is on `{{embed [[z]]}}` or before the query's first brace
- **THEN** the index finds no query

### Requirement: Read changed documents before a query

The index SHALL keep the references a query reads between queries. Before a query it SHALL read again each document marked as changed since the last query, and SHALL read every document again when a marked document's title or aliases changed or every document was marked.

#### Scenario: An edited buffer

- **WHEN** a buffer of `pages/Fruit.md` changes `[[Fruit/Pear]]` to `[[Fruit/Quince]]` and the query runs again
- **THEN** the answer leaves out that line and holds `also called [[Pyrus]]`

#### Scenario: A changed alias

- **WHEN** a buffer of `pages/Fruit___Pear.md` changes `alias:: Pyrus` to `alias:: Perry` and the query runs again
- **THEN** the answer leaves out `Used [[Pyrus]] from the market` in `journals/2026_01_02.md`

### Requirement: Evaluate the query block at an offset

The index SHALL find the `#+BEGIN_QUERY` block that holds an offset, from the start of the line that holds `#+BEGIN_QUERY` to the end of `#+END_QUERY`, in any letter case, where the line holds only a bullet or indentation before `#+BEGIN_QUERY`. It SHALL read the map between the two lines. A simple `:query` SHALL be evaluated as a `{{query …}}` is, keeping blocks whose parent block matches when the map sets `:remove-block-children? false`. A Datalog `:query` SHALL run over every page with a file and every page a block names that has no file, and over the blocks of each page with a file, as `garden-advanced-queries` defines, with its `:inputs` and `:result-transform` and without its `:view`, with the query's block as its own block and the query's page as `:query-page`. A query over pages SHALL answer with the start of each page's file, and a query over blocks with each block's first line, from its bullet to the line's end.

#### Scenario: A simple query in a map

- **WHEN** the index evaluates `{:query [[Fruit/Pear]]}` in a query block of the fixture garden
- **THEN** the answer is the same as for `{{query [[Fruit/Pear]]}}`

#### Scenario: Children kept

- **WHEN** the map also sets `:remove-block-children? false`
- **THEN** the answer also holds `also called [[Pyrus]]` in `pages/Fruit.md`

#### Scenario: A Datalog query over pages

- **WHEN** the map's `:query` matches pages whose `type` property holds `Category`, and the map has a `:view`
- **THEN** the answer is the start of `pages/Fruit.md` and of `pages/Recipes.md`

#### Scenario: A Datalog query over blocks

- **WHEN** the map's `:query` is `[:find (pull ?b [*]) :where [?b :block/marker "TODO"]]` and `pages/Work.md` holds `- TODO Write`
- **THEN** the answer holds the first line of `- TODO Write` in `pages/Work.md`

#### Scenario: A block without its end line

- **WHEN** the document has `#+BEGIN_QUERY` and no `#+END_QUERY`
- **THEN** the index finds no query block

### Requirement: Write a task's logbook while the garden tracks time

While time tracking is on, the step from `TODO` to `DOING` or from `LATER` to `NOW` SHALL add `CLOCK: [<time>]` to the block's `:LOGBOOK:` drawer: before the drawer's `:END:` line when the block's own lines hold the drawer, and otherwise as a new drawer after the block's first line and the property, `SCHEDULED:` and `DEADLINE:` lines that follow it, indented two spaces past the bullet. The step from `DOING` or `NOW` to `DONE` SHALL replace the drawer's last line, when it reads `CLOCK: [<start>]`, with `CLOCK: [<start>]--[<time>] =>  <duration>`. The time SHALL be the time the caller gives, written as `2026-12-03 Thu 15:20:11`, and the duration `HH:MM:SS`; without seconds they SHALL be `2026-12-03 Thu 15:20` and `HH:MM`.

#### Scenario: A task that starts

- **WHEN** at 15:20:11 on 2026-12-03, `- TODO Sow` with the property `id:: 1` and a `SCHEDULED:` line moves to `DOING`, and `- LATER Reap` with a logbook that holds a closed line moves to `NOW`
- **THEN** `- DOING Sow` gets a drawer after the `SCHEDULED:` line that holds `CLOCK: [2026-12-03 Thu 15:20:11]`, and the logbook of `- NOW Reap` gets that line before its `:END:`

#### Scenario: A task that ends

- **WHEN** a task whose logbook ends with `CLOCK: [2026-12-02 Wed 23:50:00]` moves to `DONE` at 01:15:09 on 2026-12-03
- **THEN** that line reads `CLOCK: [2026-12-02 Wed 23:50:00]--[2026-12-03 Thu 01:15:09] =>  01:25:09`

#### Scenario: A task that ends without an open line

- **WHEN** a task with no logbook, or a logbook whose last line is closed, moves to `DONE`
- **THEN** the plan changes the marker alone

### Requirement: Clock summary of a task

While the garden tracks time, for a range of one document the index SHALL list, in source order, each block whose marker is `TODO`, `LATER` or `DONE` and whose first line ends inside the range, with the offset at the end of that line, the total of the durations after `=>` on the finished `CLOCK:` lines of its `:LOGBOOK:` drawer, and those lines, newest first, at most 10. A duration SHALL read as hours and minutes, or hours, minutes and seconds. The total SHALL read `45s` under a minute, and otherwise as days, hours and minutes with each part that is not zero, such as `1h20m` or `1d1h3m`. A block whose lines add up to no time SHALL be left out.

#### Scenario: A finished task

- **WHEN** a block reads `- DONE Sow` and its logbook holds `CLOCK: [2026-12-02 Wed 10:00:00]--[2026-12-02 Wed 10:30:00] =>  00:30:00` and `CLOCK: [2026-12-03 Thu 08:00]--[2026-12-03 Thu 08:50] =>  00:50`
- **THEN** the list holds `1h20m` at the end of `- DONE Sow`, with the `08:00` line before the `10:00` line

#### Scenario: Under a minute

- **WHEN** a `LATER` block's logbook holds one finished line of `00:00:45` and one open line
- **THEN** the list holds `45s` for it

#### Scenario: A running task

- **WHEN** a `DOING` or `NOW` block's logbook holds a finished line
- **THEN** the list leaves the block out

#### Scenario: A garden that tracks no time

- **WHEN** `logseq/config.edn` sets `:feature/enable-timetracking? false`
- **THEN** the list is empty

### Requirement: Planning date candidates

The completion context SHALL be a planning date where the text before the cursor, after its indentation, is `SCHEDULED: <` or `DEADLINE: <` and a typed text with no white space, `<` or `>`, on a line that does not start with `- `. The replaced range SHALL hold the typed text, the rest of the date, a weekday name after it, and the `>` when nothing else stands before it; when a time or a repeater follows the weekday, the range SHALL end with the weekday. The candidates SHALL be the 14 days from today, each written `yyyy-MM-dd EEE`, kept when the date or the weekday starts with the typed text, or the one day that `today`, `tomorrow` or `yesterday` names when the typed text starts it with three or more characters. A typed `yyyy-MM-dd` SHALL come first with its weekday. Each candidate SHALL insert its text and, when the range holds the `>`, a `>`.

#### Scenario: An empty date

- **WHEN** today is 2026-12-03 and a line under a block reads `  SCHEDULED: <` with the cursor at its end
- **THEN** the candidates are `2026-12-03 Thu` for today, `2026-12-04 Fri` for tomorrow, and the days to `2026-12-16 Wed`, each inserting the date and `>`

#### Scenario: A weekday

- **WHEN** today is 2026-12-03 and the typed text is `fr`
- **THEN** the candidates are `2026-12-04 Fri` and `2026-12-11 Fri`

#### Scenario: A typed date

- **WHEN** the typed text is `2026-12-25`
- **THEN** the first candidate is `2026-12-25 Fri`

#### Scenario: A time and a repeater

- **WHEN** a line reads `  SCHEDULED: <2026-12-04 Fri 10:00 .+1d>` with the cursor after `2026-12`
- **THEN** the replaced range is `2026-12-04 Fri` and a candidate inserts no `>`

#### Scenario: A bullet

- **WHEN** a line reads `- SCHEDULED: <` with the cursor at its end
- **THEN** there is no completion context

### Requirement: A planning date with another weekday is a problem

The problems of a document SHALL include a warning with the code `wrong-weekday` for each planning date whose weekday names another day than its date. A planning date SHALL be the `<…>` after `SCHEDULED: ` or `DEADLINE: ` at the start of a line that does not start with `- `, outside a fenced code block, including one whose opening fence follows a bullet's `- `, holding a `yyyy-MM-dd` date and a weekday made of letters. A weekday that differs from the date's own only in case SHALL be no problem. The problem's range SHALL be the weekday, and its message SHALL name the date, the date's weekday and the written weekday.

#### Scenario: A weekday that names another day

- **WHEN** a page holds `- TODO Sow` and `  SCHEDULED: <2026-12-04 Mon 10:00>`
- **THEN** its problems hold one warning `wrong-weekday` on `Mon` with the message `2026-12-04 is a Fri, and the text says Mon`

#### Scenario: Dates that are no problem

- **WHEN** a page holds `  DEADLINE: <2026-12-05 Sat>`, `  SCHEDULED: <2026-12-04 fri>`, `  SCHEDULED: <2026-12-04>`, `- SCHEDULED: <2026-12-04 Mon>`, or `  SCHEDULED: <2026-12-04 Mon>` inside a fenced code block that opens on the line `- ```
- **THEN** none of them is a problem

### Requirement: The journal of a planning date

For an offset of a document, the index SHALL give the planning date there and the journal of its date, as the requirement "Where a date's journal is" gives it. A planning date SHALL be the `<…>` after `SCHEDULED: ` or `DEADLINE: ` at the start of a line that does not start with `- `, outside a fenced code block, whose text starts with a `yyyy-MM-dd` date. The offset SHALL count when it is from `<` through `>` or just after `>`. Its range SHALL run from `<` through `>`.

#### Scenario: A date with a time and a repeater

- **WHEN** a page holds `  SCHEDULED: <2026-12-04 Fri 10:00 .+1w>` and the offset is at `<`, inside the date, at `>` or just after it
- **THEN** the index gives the range `<2026-12-04 Fri 10:00 .+1w>` and the journal of 2026-12-04

#### Scenario: No planning date

- **WHEN** the offset is before `<`, in `<soon>` after `DEADLINE: `, or in the block's first line
- **THEN** the index gives nothing

### Requirement: Planning dates in a journal's references

The references of a journal, with a file or without one, SHALL include each planning date whose `yyyy-MM-dd` date is the journal's day, as the requirement "The journal of a planning date" reads planning dates, whatever the task's state. Each range SHALL run from `<` through `>`. The list SHALL stay in path and then source order. A page that is no journal SHALL get no planning dates.

#### Scenario: A journal with a file

- **WHEN** `journals/2026_12_04.md` exists and a page holds `  SCHEDULED: <2026-12-04 Fri 10:00 .+1d>` under a TODO task, `  DEADLINE: <2026-12-04 Fri>` under a DONE task, `  SCHEDULED: <2026-12-05 Sat>`, and `SCHEDULED: <2026-12-04 Fri>` inside a fenced code block
- **THEN** the references of the journal are `<2026-12-04 Fri 10:00 .+1d>` and `<2026-12-04 Fri>`

#### Scenario: A journal without a file

- **WHEN** no file answers to `Dec 5th, 2026` and the garden holds `[[Dec 5th, 2026]]` and `  SCHEDULED: <2026-12-05 Sat>`
- **THEN** the references of `Dec 5th, 2026` are both, in source order

### Requirement: The subject at a planning date

At an offset inside no occurrence and in a planning date, as the requirement "The journal of a planning date" reads one, `GardenIndex::subject_at` SHALL return the page that `page_id` gives for the journal title of the planning date's day, in place of the document's own page.

#### Scenario: A journal with a file and one without

- **WHEN** `journals/2026_12_04.md` exists and `pages/Tasks.md` holds `  SCHEDULED: <2026-12-04 Fri 10:00 .+1d>` and `  DEADLINE: <2026-12-05 Sat>`, and a caller asks for the subject at `<`, inside or just after `>` of the first date, and inside the second
- **THEN** the subject is the document `journals/2026_12_04.md` for the first, and `page_id("Dec 5th, 2026")` for the second

#### Scenario: Not a planning date

- **WHEN** the caller asks at `SCHEDULED`, or inside `<2026-12-04 Fri>` in the block text `- Not planned <2026-12-04 Fri>`
- **THEN** the subject is the document `pages/Tasks.md`

### Requirement: The summary at a planning date

At an offset inside no occurrence and in a planning date, as the requirement "The journal of a planning date" reads one, `GardenIndex::summary_at` SHALL return the planning date's range from `<` through `>` with the summary `page_summary` gives for the journal title of the planning date's day.

#### Scenario: A journal with a file and one without

- **WHEN** `journals/2026_12_04.md` holds `- A Friday.`, `pages/Notes.md` holds `[[Dec 4th, 2026]]`, and `pages/Tasks.md` holds `  SCHEDULED: <2026-12-04 Fri 10:00 .+1d>` and `  DEADLINE: <2026-12-05 Sat>`, and a caller asks for the summary at `<`, inside or just after `>` of the first date, and inside the second
- **THEN** the first answer covers `<2026-12-04 Fri 10:00 .+1d>` and its Markdown is `**Dec 4th, 2026**`, `2 references` and `- A Friday.` below a horizontal rule, and the second covers `<2026-12-05 Sat>` and names `journals/2026_12_05.md` as the file go to definition opens

#### Scenario: Not a planning date

- **WHEN** the caller asks at `SCHEDULED`, or inside `<2026-12-04 Fri>` in the block text `- Not planned <2026-12-04 Fri>`
- **THEN** there is no summary

### Requirement: The places in one document that name a subject

`GardenIndex::highlights` SHALL return, in source order, the ranges of the document at a path that `references` with the declaration would list for what the offset names: the page, block or property key of the occurrence there, or the journal of a planning date there. The start of a page's file SHALL be left out. A name in the page's own `alias::` property and the `id::` value of the block Logseq gives the id SHALL be marked as declarations. In plain text, in a planning date's keyword, and for a path the index does not hold, the list SHALL be empty.

#### Scenario: Pages, blocks, keys and a journal

- **WHEN** `pages/Notes.md` writes `alias:: [[Notebook]]`, `[[Fruit/Apple]]`, `[[malus]]` for an alias of `Fruit/Apple`, `#[[fruit/apple]]`, a block reference and a block embed of a block in another file, `[[Notebook]]`, two `type::` lines, `SCHEDULED: <2026-01-02 Fri>` and `[[Jan 2nd, 2026]]`, and a caller asks at each
- **THEN** the three names of `Fruit/Apple` are listed together; at the `[[Notebook]]` in the text the one in `alias::` comes first as a declaration; the reference and the embed are listed together; both `type` keys are listed; and the planning date and the journal link are listed together from either one

#### Scenario: The block's own document

- **WHEN** the caller asks at the `id::` value of a block in its own file, and no other place in that file names it
- **THEN** the list holds that value, marked as the declaration

#### Scenario: Plain text

- **WHEN** the caller asks in plain text or at `SCHEDULED`
- **THEN** the list is empty

### Requirement: The Logseq syntax of one document

`IndexedDocument::syntax_tokens` SHALL return, in source order, one token for each occurrence and each planning date of the document, with its kind: `Page` for a page link, a page embed and a page name in a property value; `Tag` for a tag; `Block` for a block reference and a block embed; `PropertyKey` for a property key; and `PlanningDate` for the `<…>` date of a `SCHEDULED:` or `DEADLINE:` line. A token that starts inside the one before it SHALL be left out, so no two tokens overlap.

#### Scenario: Every kind in one page

- **WHEN** `pages/Notes.md` writes `alias:: Notebook`, `tags:: [[Fruit]], food`, `[[Fruit/Apple]]`, `#red`, `[label]([[Pear]])`, a block reference, a block embed, `{{embed [[Pear]]}}`, an `id::` line and `SCHEDULED: <2026-01-02 Fri>`
- **THEN** the tokens are, in that order, each key and page name of the two property lines, the link, the tag, the labelled link as `Page`, the reference and the embed as `Block`, the page embed as `Page`, the `id::` line as `HiddenProperty`, and the planning date

#### Scenario: Code

- **WHEN** the page writes `[[code]]` inside backticks
- **THEN** no token marks it

### Requirement: Task markers and priorities among the syntax tokens

`IndexedDocument::syntax_tokens` SHALL also return a `TaskMarker` token for the task marker that starts a block's first line, after the bullet and a heading's `#` marks, and a `Priority` token for the `[#A]`, `[#B]` or `[#C]` that follows the marker and its white space, or that starts the first line of a block without a marker. A marker or a priority elsewhere in the block SHALL get no token.

#### Scenario: A task with a priority

- **WHEN** `pages/Notes.md` writes `- TODO [#A] Pick [[Pear]]`
- **THEN** the tokens are `TODO` as `TaskMarker`, `[#A]` as `Priority` and `[[Pear]]` as `Page`

#### Scenario: A heading task and a priority without a marker

- **WHEN** the page writes `- ## DONE Pick` and `- [#C] Wash`
- **THEN** `DONE` is a `TaskMarker` and `[#C]` is a `Priority`

#### Scenario: Words that are no marker

- **WHEN** the page writes `- TODOS later` and `- Pick TODO now`
- **THEN** no token marks `TODOS` or `TODO`

### Requirement: The first line of a finished task among the syntax tokens

On the first line of a block whose task marker is `DONE`, `CANCELED` or `CANCELLED`, `IndexedDocument::syntax_tokens` SHALL mark every token as finished and SHALL add a finished `Text` token for each stretch of text between them, from the marker to the line's last character that is not white space. Tokens elsewhere SHALL NOT be finished.

#### Scenario: A finished task with a link

- **WHEN** `pages/Notes.md` writes `- DONE [#A] Pick [[Pear]]` and a `SCHEDULED:` line below it
- **THEN** `DONE`, `[#A]`, ` Pick ` as `Text` and `[[Pear]]` are finished tokens, and the date is not finished

#### Scenario: A task that is not finished

- **WHEN** the page writes `- TODO Eat [[Pear]]`
- **THEN** no token on that line is finished, and the line has no `Text` token

### Requirement: Highlights among the syntax tokens

`IndexedDocument::syntax_tokens` SHALL add `Highlight` tokens that cover each `^^text^^` or `==text==` the parser reads as a highlight, delimiters included, between the other tokens inside it. A highlight inside inline code or a code block SHALL add no token.

#### Scenario: A highlight that holds a link

- **WHEN** `pages/Notes.md` writes `- ^^ripe [[Pear]] now^^ ==soon==`
- **THEN** the tokens are `^^ripe ` as `Highlight`, `[[Pear]]` as `Page`, ` now^^` as `Highlight` and `==soon==` as `Highlight`

#### Scenario: Delimiters that Logseq does not read

- **WHEN** the page writes `^^ no^^` and `` `==code==` ``
- **THEN** neither adds a token

### Requirement: Macros among the syntax tokens

`IndexedDocument::syntax_tokens` SHALL add a `Macro` token for the opening braces and name of each macro the parser reads, such as `{{query` or `{{{renderer`, and one for its closing braces. The `Page` or `Block` token of an embed SHALL cover only the link inside it. A macro inside inline code or a code block SHALL add no token.

#### Scenario: A query and a page embed

- **WHEN** `pages/Notes.md` writes `- {{query (task TODO)}} and {{embed [[Pear]]}}`
- **THEN** the tokens are `{{query` and `}}` as `Macro`, then `{{embed` as `Macro`, `[[Pear]]` as `Page` and `}}` as `Macro`

#### Scenario: Three braces and code

- **WHEN** the page writes ``- {{{Renderer :todo}}} `{{video x}}` ``
- **THEN** `{{{Renderer` and `}}}` are `Macro` tokens, and the macro inside inline code adds none

### Requirement: Hidden properties among the syntax tokens

`IndexedDocument::syntax_tokens` SHALL mark each property line whose key, in lower case, is one Logseq 0.10.15 hides from the reader, such as `id`, `custom-id`, `collapsed`, `heading`, `background-color`, `created-at` or `done`, as one `HiddenProperty` token from the key to the end of the value, and SHALL leave out every other token inside that range.

#### Scenario: Hidden and shown properties

- **WHEN** a block of `pages/Notes.md` writes `collapsed:: true`, `Heading:: 2`, `background-color:: [[red]]` and `colour:: [[red]]`
- **THEN** each of the first three lines is one `HiddenProperty` token, and `colour` is a `PropertyKey` token followed by `[[red]]` as `Page`

#### Scenario: A hidden property with no value

- **WHEN** a block writes `created-at::`
- **THEN** `created-at::` is one `HiddenProperty` token

### Requirement: Garden-hidden properties among the syntax tokens

`IndexedDocument::syntax_tokens_hiding` SHALL return the tokens `syntax_tokens` returns, and SHALL also mark each property line whose key, in lower case, is one of the given keys as one `HiddenProperty` token from the key to the end of the value, leaving out every other token inside that range. `syntax_tokens` SHALL return what `syntax_tokens_hiding` returns with no keys.

#### Scenario: A key the garden hides

- **WHEN** a block of `pages/Notes.md` writes `Secret:: [[Pear]]` and `colour:: [[red]]`, and `syntax_tokens_hiding` is given `secret`
- **THEN** `Secret:: [[Pear]]` is one `HiddenProperty` token, and `colour` is a `PropertyKey` token followed by `[[red]]` as `Page`

#### Scenario: No keys given

- **WHEN** the same page's tokens come from `syntax_tokens`
- **THEN** `Secret` is a `PropertyKey` token followed by `[[Pear]]` as `Page`

### Requirement: Block delimiters among the syntax tokens

`IndexedDocument::syntax_tokens` SHALL add a `BlockDelimiter` token for `#+BEGIN_` and the name after it, in any case, on the opening line of each block the parser reads, and one for `#+END_` and the name on its closing line. The options after the opening name and any text after the closing name SHALL stay outside the tokens. A Markdown quote, `> text`, SHALL add no `BlockDelimiter` token.

#### Scenario: A query and a code block

- **WHEN** `pages/Notes.md` writes `- #+BEGIN_QUERY`, `  {:query [[Pear]]}`, `  #+END_QUERY`, `- #+begin_src python`, `  x = 1` and `  #+end_src` on lines of their own
- **THEN** `#+BEGIN_QUERY`, `#+END_QUERY`, `#+begin_src` and `#+end_src` are `BlockDelimiter` tokens, and `python` has no token

#### Scenario: A query after property lines

- **WHEN** a block's first line is `-`, and the lines under it are `  query-table:: false`, `  #+BEGIN_QUERY`, `  {:query [[Pear]]}` and `  #+END_QUERY`
- **THEN** `#+BEGIN_QUERY` and `#+END_QUERY` are `BlockDelimiter` tokens

#### Scenario: A quote inside a note

- **WHEN** the page writes a `#+BEGIN_NOTE` block that holds a `#+BEGIN_QUOTE` block, then `- > md quote`
- **THEN** the tokens are `#+BEGIN_NOTE`, `#+BEGIN_QUOTE`, `#+END_QUOTE` and `#+END_NOTE` in that order, and the Markdown quote has none

### Requirement: Drawer lines among the syntax tokens

`IndexedDocument::syntax_tokens` SHALL add one `Drawer` token for each line of each drawer the parser reads, from the `:NAME:` line through `:END:`, that holds more than white space. Each token SHALL run from the line's first character that is not white space to its last, and SHALL take the place of the tokens inside that line. A `:NAME:` line with no `:END:` after it SHALL add no `Drawer` token.

#### Scenario: A logbook under a finished task

- **WHEN** `pages/Notes.md` writes `- DONE Pick [[Pear]]`, then `  :LOGBOOK:`, a `  CLOCK: …` line and `  :END:`
- **THEN** `:LOGBOOK:`, the `CLOCK:` line and `:END:` are `Drawer` tokens, and `[[Pear]]` on the first line keeps its `Page` token

#### Scenario: A link inside a drawer

- **WHEN** a nested block writes `:notes:`, `see [[Pear]]`, a blank line and `:END:` under its first line
- **THEN** `:notes:`, `see [[Pear]]` and `:END:` are `Drawer` tokens, the blank line has none, and `[[Pear]]` has no `Page` token of its own

#### Scenario: A drawer that is never closed

- **WHEN** a block's first line is `:LOGBOOK:` and no `:END:` line follows
- **THEN** the block adds no `Drawer` token

### Requirement: Read the garden's comma-separated property keys

`GardenSettings` SHALL read the keywords of `:property/separated-by-commas` in `logseq/config.edn`, in lower case, into `comma_separated_properties`, and SHALL use an empty list when the key is missing or its value is not a collection of keywords.

#### Scenario: A set of keywords

- **WHEN** `logseq/config.edn` writes `:property/separated-by-commas #{:Authors :type}`
- **THEN** `comma_separated_properties` holds `authors` and `type`

### Requirement: Page names in the values of the garden's comma-separated keys

The index SHALL read the value of a property whose key, in lower case, is in `comma_separated_properties` as it reads a `tags::` value: each bare name of the plain text, split on ASCII or full-width commas, SHALL be a page occurrence, and a value in double quotes SHALL give none. Completion in such a value SHALL complete one page name of the list, as in `tags::`. The value of a key outside that list and outside `alias`, `aliases` and `tags` SHALL give no bare page name.

#### Scenario: A key the garden lists

- **WHEN** the garden's setting lists `authors` and a block writes `Authors:: Ann Lee, [[Bo Chen]]` and `editor:: Cy Day`
- **THEN** `Ann Lee` is a page occurrence of the property value kind, `[[Bo Chen]]` is a page link, and `Cy Day` is no occurrence

#### Scenario: Completing a name after a comma

- **WHEN** the garden's setting lists `authors` and the typed text is `authors:: Ann Lee, Fru`
- **THEN** the completion completes one page name, with `Fru` as the typed text

### Requirement: Query matches read the garden's comma-separated keys

When the index evaluates a `{{query …}}` or a `#+BEGIN_QUERY` block, a block SHALL refer to each page named in the value of a property whose key, in lower case, is in `comma_separated_properties`, read as a `tags::` value is read. After `logseq/config.edn` changes those keys, the next query SHALL use the new keys.

#### Scenario: A name under a listed key

- **WHEN** the garden's setting lists `authors`, `pages/Notes.md` writes `authors:: Ann Lee, Bo Chen` under a block, and the index evaluates `{{query [[Ann Lee]]}}`
- **THEN** the answer holds the block in `pages/Notes.md`

#### Scenario: The key added after the server started

- **WHEN** `logseq/config.edn` first lists no keys, the query answers without `pages/Notes.md`, and the file then adds `authors` to `:property/separated-by-commas`
- **THEN** the next answer holds the block in `pages/Notes.md`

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

### Requirement: List the pages Logseq makes for property keys

The garden index SHALL list a page for each property key a property line writes, named in lower case with each `_` written as `-`, as Logseq names it. It SHALL leave out Logseq 0.10.15's built-in property keys, such as `id`, `alias`, `tags`, `title`, `icon` and `collapsed`, the keys `:property-pages/excludelist` names, and keys whose page a file, alias or link already answers to. The list SHALL be empty when `:property-pages/enabled?` is false.

#### Scenario: A property key with no page
- **WHEN** a block writes `Due_Date:: today` and no file, alias or link names `due-date`
- **THEN** the list holds `due-date`

#### Scenario: A built-in or excluded key
- **WHEN** a block writes `icon:: x` and `rating:: 5`, and `logseq/config.edn` sets `:property-pages/excludelist [:rating]`
- **THEN** the list holds neither `icon` nor `rating`

### Requirement: Plan a click on a task's marker switch

For an offset in a block, the index SHALL plan what a click on the block's marker switch writes in Logseq 0.10.15, whose `marker-switch` in [`src/main/frontend/components/block.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/block.cljs#L1861-L1877) defines it. A `TODO` block SHALL get `DOING`, a `DOING` block `TODO`, a `LATER` block `NOW` and a `NOW` block `LATER`, whichever workflow the garden uses. The marker SHALL be replaced where the next task state replaces it. While time tracking is on, the steps to `DOING` and `NOW` SHALL open a `CLOCK:` line and the steps to `TODO` and `LATER` SHALL close the block's open one, as Logseq's [`with-marker-time`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/editor.cljs#L256-L284) does. The index SHALL refuse, with the reason, a block with any other marker or none, which has no switch in Logseq, and the positions the next task state refuses.

#### Scenario: Start a TODO and put it back

- **WHEN** time tracking is off and the plan is applied twice to `- TODO Pear tart`
- **THEN** the line reads `- DOING Pear tart` and then `- TODO Pear tart`

#### Scenario: LATER and NOW in a garden that starts with TODO

- **WHEN** the workflow starts with `TODO` and the block reads `- NOW Pear tart`
- **THEN** the plan writes `LATER`

#### Scenario: Put a started task back

- **WHEN** time tracking is on and the block reads `- DOING Pear tart` with an open `CLOCK:` line in its logbook
- **THEN** the plan writes `TODO` and closes the clock line

#### Scenario: Blocks without a switch

- **WHEN** the block reads `- Ideas`, `- DONE Pie`, `- WAITING Cake` or `- CANCELED Tea`
- **THEN** the plan is refused with a reason that names `TODO`, `DOING`, `LATER` and `NOW`

### Requirement: Plan a click on the marker switches of a range

For a range, the index SHALL take the blocks that the next task states of a range take, and plan a switch click for each block that has a switch. When any of them is `DOING` or `NOW`, the plan SHALL hold a step for each of those blocks only, each writing `TODO` or `LATER`; otherwise it SHALL hold a step for each `TODO` and `LATER` block. Logseq has no switch for a selection, so the range follows the rule of a click on the checkboxes of a range: settle the started tasks first. The plan's title SHALL be the step's title for one step, and `Mark <count> blocks as <marker>` for more, naming the first step's marker. A range without a switch SHALL be refused.

#### Scenario: A range with started and waiting tasks

- **WHEN** the range holds `- TODO Plan`, `- DOING Sow`, `- DONE Rest` and `- NOW Reap`
- **THEN** the plan holds two steps, `TODO` on `Sow` and `LATER` on `Reap`, and its title is `Mark 2 blocks as TODO`

#### Scenario: A range with no started task

- **WHEN** the range holds `- TODO Plan` and `- LATER Reap`
- **THEN** `Plan` gets `DOING` and `Reap` gets `NOW`

#### Scenario: A range without a switch

- **WHEN** the range holds only `- DONE Pie` and `- Ideas`
- **THEN** the plan is refused

#### Scenario: Pages that the plan does not decide

- **WHEN** a person reads this requirement for the page cases of `.rulesync/rules/logseq-parity.md`
- **THEN** none applies: the plan rewrites a marker in a block of an open page and decides no page that `lsg` knows, offers, shows or publishes

### Requirement: Move a repeating task forward when its checkbox is clicked

When a click on a block's checkbox would write `DONE` and the block's own `SCHEDULED:` or `DEADLINE:` date has a repeater, the index SHALL plan what Logseq 0.10.15's [`check`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/editor.cljs#L708-L718) and [`update-timestamps-content!`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/editor.cljs#L676-L706) write in place of `DONE`. A repeating date is `<yyyy-MM-dd>`, optionally its weekday and a time `HH:MM`, and a repeater: `+`, `.+` or `++`, a count of one or more, and `h`, `d`, `w`, `m` or `y`. The index SHALL read the first `SCHEDULED:` and the first `DEADLINE:` line among the block's own lines, and SHALL plan:

- each repeating date replaced with its next date, as [`next-timestamp-text`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/repeated.cljs#L84-L108) gives it: `+` adds one step; `.+` adds steps until the date is after the time the caller gives; `++` keeps a date after that time and otherwise adds one step. A month step SHALL keep the day of the month, or take the month's last day when it is shorter. The date SHALL be written as `yyyy-MM-dd EEE`, then the time when it has one, then the repeater;
- `TODO` for `DOING` and `LATER` for `NOW`, with every other marker kept;
- the block's open `CLOCK:` line closed, as the step from `DOING` to `DONE` closes it, whether or not time tracking is on;
- the line `* State "DONE" from "<marker>" [<time>]` added to the block's logbook where the time-tracking requirement adds a `CLOCK:` line, with the marker the block had and the time written as `2026-12-28 Mon 10:30`.

The step's title SHALL read `Mark as DONE and repeat on <date>`, with the date and weekday of the first repeating date, as it reads after the edit. A block whose dates have no repeater, or whose brackets hold other text, SHALL get `DONE` as before. A click on a `DONE` block, `lsg.cycleTask` and the `/done` command SHALL leave the date as it is, as Logseq's `uncheck`, `cycle-todo!` and `/DONE` do.

#### Scenario: A daily task done late

- **WHEN** at 10:30 on 2026-12-28 the checkbox of `- TODO Water plants` with `SCHEDULED: <2026-12-04 Fri .+1d>` is clicked
- **THEN** the block reads `- TODO Water plants`, the date reads `<2026-12-29 Tue .+1d>`, the logbook holds `* State "DONE" from "TODO" [2026-12-28 Mon 10:30]`, and the title is `Mark as DONE and repeat on 2026-12-29 Tue`

#### Scenario: A started task with both dates

- **WHEN** at 10:30 on 2026-12-28 the checkbox of `- DOING Review` is clicked, with `SCHEDULED: <2026-12-21 Mon 09:00 +1w>`, `DEADLINE: <2026-12-25 Fri ++1w>` and an open `CLOCK:` line from 10:00
- **THEN** the block reads `- TODO Review`, the dates read `<2026-12-28 Mon 09:00 +1w>` and `<2027-01-01 Fri ++1w>`, the clock line closes with `00:30:00`, and the logbook ends with `* State "DONE" from "DOING" [2026-12-28 Mon 10:30]`

#### Scenario: A monthly date on the last day

- **WHEN** a task with `SCHEDULED: <2026-01-31 Sat +1m>` is checked
- **THEN** the date reads `<2026-02-28 Sat +1m>`

#### Scenario: A date that does not repeat

- **WHEN** the checkbox of `- TODO Pie` with `SCHEDULED: <2026-12-04 Fri>` is clicked, or a child block holds the repeating date
- **THEN** the plan writes `DONE`

#### Scenario: Pages that the plan does not decide

- **WHEN** a person reads this requirement for the page cases of `.rulesync/rules/logseq-parity.md`
- **THEN** none applies: the plan rewrites a task's marker, dates and logbook in an open page and decides no page that `lsg` knows, offers, shows or publishes

### Requirement: List the blocks scheduled or due in the coming days

The index SHALL list, for a day, the blocks that Logseq 0.10.15 shows in the "SCHEDULED AND DEADLINE" list on that day's journal ([`model.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/db/model.cljs#L1285-L1318)). A block SHALL be listed when it has a `SCHEDULED: <…>` or `DEADLINE: <…>` date `d` such that `d` is no later than the day plus the garden's future days, and `d` is the day or later or the block is repeated. A block is repeated when any of its planning dates has a repeater: `+`, `++` or `.+`, a number and one of `h`, `d`, `w`, `m` or `y`, with an optional org-habit limit after a `/`, such as `.+2d/3d`. A block keeps one `SCHEDULED:` and one `DEADLINE:` date, the last one written of each, as Logseq does ([`block.cljs`](https://github.com/logseq/logseq/blob/0.10.15/deps/graph-parser/src/logseq/graph_parser/block.cljs#L254-L271)). A block whose marker is `DONE`, `CANCELED` or `CANCELLED` SHALL NOT be listed; a block with any other marker, or none, SHALL be. Each listed block SHALL appear once, with its file, the place of its bullet's `-`, its first line's text after the bullet and each of its planning dates as written. Blocks SHALL come in path order and then source order.

The garden's future days SHALL be `:scheduled/future-days` from `logseq/config.edn` when it is an integer, and 7 otherwise ([`state.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/state.cljs#L526-L529)).

#### Scenario: Tasks in the coming week

- **WHEN** the day is 2026-12-28 and pages hold `- TODO Pay rent` with `SCHEDULED: <2026-12-28 Mon>`, `- LATER Call` with `DEADLINE: <2027-01-04 Mon>`, and `- TODO Far` with `SCHEDULED: <2027-01-05 Tue>`
- **THEN** the list holds `TODO Pay rent` and `LATER Call`, and not `TODO Far`

#### Scenario: Finished and past tasks

- **WHEN** the day is 2026-12-28 and pages hold `- DONE Paid` and `- CANCELED Trip` scheduled on 2026-12-29, and `- TODO Late` scheduled on 2026-12-27
- **THEN** the list is empty

#### Scenario: A repeating task whose date has passed

- **WHEN** the day is 2026-12-28 and a page holds `- TODO Water plants` with `SCHEDULED: <2026-12-20 Sun .+1d>`
- **THEN** the list holds `TODO Water plants`

#### Scenario: A block without a marker and a block with both dates

- **WHEN** the day is 2026-12-28 and a page holds `- Dentist` with `SCHEDULED: <2026-12-30 Wed>`, and `- NOW Draft` with both `SCHEDULED: <2026-12-29 Tue>` and `DEADLINE: <2026-12-31 Thu>`
- **THEN** the list holds `Dentist` once and `NOW Draft` once, with both of its dates

#### Scenario: A block with two SCHEDULED lines

- **WHEN** the day is 2026-12-28 and a page holds `- TODO Moved` with `SCHEDULED: <2026-12-29 Tue>` and then `SCHEDULED: <2027-03-01 Mon>`
- **THEN** the list leaves out `TODO Moved`

#### Scenario: A habit's repeater

- **WHEN** the day is 2026-12-28 and a page holds `- TODO Habit` with `SCHEDULED: <2026-12-01 Tue .+2d/3d>`
- **THEN** the list holds `TODO Habit`

#### Scenario: A garden that looks further ahead

- **WHEN** `logseq/config.edn` sets `:scheduled/future-days 14` and a task is scheduled 10 days after the day
- **THEN** the list holds the task

#### Scenario: A date inside a code block

- **WHEN** a fenced code block holds `SCHEDULED: <2026-12-29 Tue>`
- **THEN** the list leaves the code out

### Requirement: List the NOW and NEXT tasks of a day

Logseq 0.10.15 shows, below today's journal, each map under `:default-queries {:journals [...]}` in the graph's `logseq/config.edn`, in order, and adds no queries of its own when the key is missing ([`page.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/page.cljs#L211-L226), [`state.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/state.cljs#L335-L345)). It leaves out a query whose result is empty ([`query.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/query.cljs#L188)). The `logseq/config.edn` Logseq writes into a new graph holds two, NOW and NEXT ([`config.edn`](https://github.com/logseq/logseq/blob/0.10.15/src/resources/templates/config.edn#L206-L241)).

The index SHALL answer, for a day, with each journal default query of the garden in config order, each with its title and its outcome: the blocks or pages it matches, the values it finds, or the reason `lsg` can't run it. A garden with no `logseq/config.edn` SHALL get the two queries of Logseq's template; a config with no `:default-queries`, or none under `:journals`, SHALL get none. The title SHALL be the `:title` string, or the text of a `:title` element, as written, emoji included.

A query SHALL run this way, with the day as today:

- A simple query, a `:query` string or list, SHALL run with the evaluator `{{query}}` uses, leaving out a block whose parent matches unless the map sets `:remove-block-children? false`.
- A Datalog `:query` in the subset SHALL run as a `#+BEGIN_QUERY` block's does, over pages or blocks, with no own block and no query page. Logseq's NOW and NEXT run this way.
- Any other query SHALL give the reason it can't run: the query form `lsg` doesn't support yet, or the read error.

Each listed block SHALL appear once, with its file, the place of its bullet's `-` and its first line's text after the bullet. Each value a query finds, as the Datalog requirement on values and aggregates says, SHALL appear as its text, with no file.

The queries are about blocks and the pages a query matches, not about which page a name names, so the page cases of the Logseq parity rule apply only through the evaluators, whose own requirements cover them.

#### Scenario: Tasks in progress over the last two weeks

- **WHEN** the garden has no `logseq/config.edn`, the day is 2026-12-28 and `journals/2026_12_28.md` holds `- NOW Draft`, `journals/2026_12_14.md` holds `- DOING [#B] Review`, `journals/2026_12_13.md` holds `- NOW Old`, and `pages/Work.md` holds `- NOW Elsewhere`
- **THEN** the query titled `🔨 NOW` holds `DOING [#B] Review` and then `NOW Draft`, and leaves out `NOW Old` and `NOW Elsewhere`

#### Scenario: Tasks to do in the coming week

- **WHEN** the garden's config holds Logseq's template queries, the day is 2026-12-28 and `journals/2026_12_29.md` holds `- TODO Buy milk` and `- DONE Paid`, `journals/2027_01_03.md` holds `- LATER Call`, `journals/2027_01_04.md` holds `- TODO Too far`, and `journals/2026_12_28.md` holds `- TODO Today`
- **THEN** the query titled `📅 NEXT` holds `TODO Buy milk` and `LATER Call` only

#### Scenario: A task inside another task

- **WHEN** the day is 2026-12-28 and `journals/2026_12_28.md` holds `- NOW Parent` with the child `- NOW Child`, and `- Notes` with the child `- NOW Under notes`
- **THEN** NOW holds `NOW Parent` and `NOW Under notes`, and leaves out `NOW Child`

#### Scenario: A heading task and a word that is not a marker

- **WHEN** the day is 2026-12-28 and `journals/2026_12_28.md` holds `- ## NOW Plan` and `- NOWHERE to go`
- **THEN** NOW holds `## NOW Plan` and leaves out `NOWHERE to go`

#### Scenario: A graph's own simple query

- **WHEN** the config's `:default-queries` holds `{:journals [{:title "Waiting" :query (task WAITING)}]}` and `pages/Work.md` holds `- WAITING Reply`
- **THEN** the index answers with one query titled `Waiting` that holds `WAITING Reply`, and with no NOW or NEXT

#### Scenario: A Datalog query over blocks that is not the template's

- **WHEN** the config's `:default-queries` holds a map titled `Doing` whose `:query` is `[:find (pull ?b [*]) :where [?b :block/marker "DOING"]]` and `pages/Work.md` holds `- DOING Review`
- **THEN** the index answers with a query titled `Doing` that holds `DOING Review`

#### Scenario: A query lsg can't run yet

- **WHEN** the config's `:default-queries` holds a map titled `Open` whose `:query` reads `:block/uuid`
- **THEN** the index answers with a query titled `Open` whose outcome is a reason that names `:block/uuid`

#### Scenario: A default query with not

- **WHEN** the config's `:default-queries` holds a map titled `Open` whose `:query` is `[:find (pull ?b [*]) :where [?b :block/marker ?m] (not [(contains? #{"DONE" "CANCELED"} ?m)])]` and `pages/Work.md` holds `- TODO Write` and `- DONE Paid`
- **THEN** the index answers with a query titled `Open` that holds `TODO Write` only

#### Scenario: A default query over planning dates, tags and namespaces

- **WHEN** the day is 2026-12-28, the config's `:default-queries` holds a map titled `Next` whose `:query` is Logseq's guide example `[:find (pull ?b [*]) :in $ ?start ?next :where (or [?b :block/scheduled ?d] [?b :block/deadline ?d]) [(> ?d ?start)] [(< ?d ?next)]]` with `:inputs [:today :+7d]`, a map titled `Books` whose `:query` calls `(page-tags ?p #{"book"})`, and a map titled `Hypotheses` whose `:query` calls `(namespace ?p "project/hypothesis")`; `pages/Work.md` holds `- TODO Write` with `SCHEDULED: <2026-12-30 Wed>` and `- TODO Plan` with `SCHEDULED: <2027-02-01 Mon>`; `pages/Dune.md` starts with `tags:: [[Book]], sci-fi`; and `pages/project___hypothesis___memory.md` is titled `Project/Hypothesis/Memory`, with no file for `Book` or `Project/Hypothesis`
- **THEN** `Next` holds `TODO Write` only, `Books` holds `Dune`, and `Hypotheses` holds `Project/Hypothesis/Memory`

#### Scenario: A default query that counts

- **WHEN** the config's `:default-queries` holds a map titled `Open tasks` whose `:query` is `[:find (count ?b) :where [?b :block/marker "TODO"]]` and the garden holds two TODO blocks
- **THEN** the index answers with a query titled `Open tasks` whose outcome is the value `2`

#### Scenario: A config without default queries

- **WHEN** `logseq/config.edn` holds `{:journal/page-title-format "yyyy-MM-dd"}` and today's journal holds `- NOW Draft`
- **THEN** the index answers with no queries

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
