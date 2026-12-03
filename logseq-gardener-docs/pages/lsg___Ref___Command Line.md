tags:: [[Diataxis/Reference]]
see-also:: [[lsg/How To/Look Up a Page File]], [[lsg/How To/Edit a Garden in Neovim]], [[lsg/Ref/Language Server/Performance]], [[lsg/Ref/Publish Options]]

- # Command Line Reference
	- ## Overview
		- `lsg` has four commands, `lookup`, `lsp`, `publish` and `version`, and embedded help for each of them.
		- Help works offline with closed standard input, without a pager or prompts. `--no-input` makes that default explicit.
	- ## Commands
		- ### help
			- `lsg`, `lsg help`, `lsg --help` and `lsg -h` show the same root help document.
		- ### lookup
			- `lsg lookup NAME --graph PATH --filename-format legacy|triple-lowbar` prints the source file of the page that `NAME` names, so an editor or agent can open it. [[lsg/How To/Look Up a Page File]] shows how to use it, and Lookup matching below gives its rules.
			- `lsg lookup help`, `lsg lookup --help` and `lsg lookup -h` show its documentation.
		- ### lsp
			- `lsg lsp` serves the Language Server Protocol (LSP) for a garden on standard input and output. An editor starts it; [[lsg/How To/Edit a Garden in Neovim]] gives the Neovim configuration. Language server below describes what it reads and answers.
			- `lsg lsp help`, `lsg lsp --help` and `lsg lsp -h` show its documentation without starting a server.
		- ### publish
			- `lsg publish` generates a static site from selected namespaces of a garden. [[lsg/Ref/Publish Options]] lists its options and its JSON report, and [[lsg/How To/Publish Selected Namespaces]] walks through a first site.
			- `lsg publish help`, `lsg publish --help` and `lsg publish -h` show its documentation without garden arguments.
		- ### version
			- `lsg version` identifies the build. `lsg version help`, `lsg version --help` and `lsg version -h` show its documentation.
			- `lsg --version` and `lsg -V` report the same version as `lsg version`.
	- ## Help navigation
		- These forms work after `lsg`, `lsg lookup`, `lsg lsp`, `lsg publish` and `lsg version`:
			- | Form | Shows |
			  | --- | --- |
			  | `help --format json` | the help document as JSON, with the immediate `child_commands` |
			  | `help outline` | the ordered heading identifiers |
			  | `help outline --level 2` | the headings of one level |
			  | `help outline --max-level 2` | the headings of that level and every shallower level |
			  | `help section behavior` | the direct content of one section |
			  | `help section behavior --recursive` | one section with its descendants |
			  | `--programmatic` | the document with guidance for scripts and agents added |
		- Levels range from 1 through 6, and `--level` and `--max-level` are mutually exclusive. An unknown section or option is an error.
		- Publishing help names the pages of this site that hold more detail, each by its title and URL, such as `lsg/Ref/Static Search Data (https://codekiln.github.io/logseq-gardener/lsg/Ref/Static%20Search%20Data/)`. Help prints these URLs and never fetches them. Offline, find the same title in the `docs` graph of a release archive, which [[lsg/Ref/Release Archives]] describes.
		- Help navigation follows the [codekiln-help standard](https://github.com/codekiln/clilint/blob/200e92a5d76420e8c47fd9e623da704b355dbc7d/docs/codekiln-help.md).
	- ## JSON format 1
		- `--format json` selects JSON output. Every successful JSON response includes `format_version: 1` and `command_path`, an array relative to `lsg`.
		- ### Help
			- Help also includes `programmatic` and `child_commands`. Each child has a `name`, and the list holds product commands such as `version`. Help is available at each command path.
			- Outlines contain ordered `headings`, each with `level`, `title` and `section`. Section responses contain `sections` with those fields plus `content`. Full help includes all sections.
			- Recursive section retrieval follows document order and includes descendants until the next heading at the same or a shallower level. Section identifiers are stable and can be copied directly from outlines.
		- ### Version
			- `lsg version --format json` returns `program: "lsg"`, the Cargo package `version`, `sdk_version` for the linked SDK, and `command_path: ["version"]`.
		- ### Lookup
			- `lsg lookup --format json` returns `command_path: ["lookup"]`, `query`, `diagnostic_count` and `pages`. Each page has `title`, `path`, `relative_path`, `kind` (`page` or `journal`) and `matched_by` (`title`, `alias` or `journal-date`).
		- ### Publish
			- [[lsg/Ref/Publish Options]] lists the fields of `lsg publish --format json`.
		- ### Compatibility
			- Fields can be added within format 1, so a consumer should ignore fields it does not know. Removing a field or changing its meaning requires a new format version.
	- ## Lookup matching
		- `NAME` matches a page title, a leading `alias::` name, or a journal date written in the garden's journal title format, `yyyy-MM-dd`, `yyyy_MM_dd` or `MMM do, yyyy`.
		- Matching ignores letter case and surrounding spaces, the way Logseq resolves a page reference.
		- Every page counts, including pages marked `public:: false`, because the command reads your own files rather than a published site.
		- Each printed path is joined to `--graph` as you spelled it, one path per line. When several pages share the name, every path prints in source-path order and stderr says how many matched.
		- No match exits 1 with empty stdout. Files whose title or journal date cannot be read are left out and listed on stderr.
		- Each call reads and parses the whole garden. On the 8,569-page encode garden that takes about 0.8 s and 263 MB of memory on an Apple silicon Mac.
	- ## Language server
		- `lsg lsp` takes no options. The garden root is the nearest folder, at or above the workspace folder or root URI the editor sends, that holds `logseq/config.edn`. When there is none, the server answers `initialize` with an error that names the folder, and exits with status 1 when the editor closes the connection.
		- The server reads `:file/name-format`, the journal formats and `:hidden` from `logseq/config.edn`, then every Markdown file beneath `pages/` and `journals/`, skipping names that start with a dot, `node_modules`, symlinks and `:hidden` entries. It reports the reading as work done progress. Markdown files in other folders are left out.
		- The server asks for incremental text synchronization. The text of an open buffer takes the place of its file until the buffer closes.
		- For changes made outside the editor, the server registers `workspace/didChangeWatchedFiles` for `pages/**/*.md`, `journals/**/*.md`, `logseq/config.edn` and `assets/**` when the editor supports dynamic registration, and watches those folders itself otherwise: through the operating system's file events on Linux and Windows, and by comparing modification times every two seconds on macOS. A change to `logseq/config.edn` reads the whole garden again. A file created or deleted beneath `assets/` updates the `missing-asset` diagnostics; the server's own watcher follows `assets/` when the folder exists as the server starts.
		- Positions use `utf-8` when the editor lists it in `general.positionEncodings`, and `utf-16` otherwise.
		- The server advertises no formatting and writes no file. A rename and a code action answer with an edit that the editor applies.
		- [[lsg/Ref/Language Server/Performance]] records the time to load the encode garden and the response time of each request, and `mise run lsp:perf <garden>` measures them again.
		- ### Navigation
			- | Request | Answer |
			  | --- | --- |
			  | `textDocument/definition` | The start of the page's file for a page link, tag, page embed or page name in a property value, and the first line of the block for a block reference, block embed or `id::` value. `null` in ordinary text |
			  | `textDocument/references` | Every range that names the page or block under the cursor. On a `{{query …}}`, the first line of each block the simple query matches, or the start of each page's file for a query that returns pages. On a `#+BEGIN_QUERY` block whose `:query` is in the simple query language, the same; `:remove-block-children? false` keeps a block whose parent block also matches. On a Datalog `:query` over pages, the start of each page's file the query and its `:result-transform` leave, in place of a `:view`. In ordinary text, every range that names the page of the document |
			  | `textDocument/hover` | Markdown: a page's title, aliases, reference count and first five lines, or a block's first five lines below its page title and parent blocks. `null` in ordinary text and on a property key |
			  | `textDocument/inlayHint` | One hint after each block reference and block embed that ends in the requested range, with `paddingLeft`. The label is the first line of the referenced block that holds text, a heading without its `#` marks, shortened to 60 characters with `…`. A reference to an id that no block writes, or to a block without text, gets no hint |
			- After a change to a buffer or a file, the server compares the inlay hints of each open document with the hints it had. When a document's hints changed and the editor did not just change that document's text, the server sends `workspace/inlayHint/refresh`, once for the change. It sends the request only to an editor that announces `workspace.inlayHint.refreshSupport`.
			- A name resolves as Logseq resolves it: by title, then by alias, then by the journal date it spells in any format Logseq accepts, ignoring letter case. A name that several pages answer to gives one definition location for each page.
			- A page that has no file gets the location `pages/<file name>.md`, where the file name follows Logseq's rules for the garden's `:file/name-format`: `Fruit/Quince` gives `Fruit___Quince` under `:triple-lowbar` and `Fruit%2FQuince` under the legacy format. A journal that has no file gets `journals/<date>.md` with the date in `:journal/file-name-format`. The server creates neither file.
			- References count a page's aliases as the page. With `includeDeclaration`, the list starts with the start of the page's file and each name in its own `alias::` property, or with the `id::` value of the block. A page without a file has no declaration. On a property key, references list every line that writes the key.
		- ### Outline
			- | Request | Answer |
			  | --- | --- |
			  | `textDocument/foldingRange` | One range per block that spans more than one line, from the bullet's line to the block's last line that is not blank, children included, with the block's first line as `collapsedText`. One range for page properties before the first bullet that span more than one line. A block that writes `collapsed:: true` has the kind `region`; other ranges have no kind |
			  | `textDocument/documentSymbol` | The block outline as nested `DocumentSymbol`s. The name is the block's first line without its dash, a heading without its `#` marks, or `(empty block)`. The kind is `Namespace` for a heading and `String` otherwise. The range covers the block and its children; the selection range is the first line |
			  | `workspace/symbol` | At most 100 pages and journals that have a file, matched by title or alias in the order of page name completion, or in title order for an empty query. The kind is `File` for a page and `Event` for a journal; `containerName` holds the alias that matched; the location is the start of the file |
		- ### Code actions
			- The server answers `textDocument/codeAction` and advertises the kinds `refactor` and `refactor.extract`. For each page without a file that the requested range names, it answers with one action titled `Create the page <name>`, or `Create the journal <title>` for a name that spells a date. A page link, tag, page embed or page name in a property value names a page when it touches the range, also at the range's ends. A page that several of them name gets one action.
			- The action's `edit` holds two `documentChanges`: a `create` of the file Logseq would create, with `ignoreIfExists`, and a text edit with a null version that inserts `-`, one empty bullet, at the start of that file. Logseq reads no page from an empty file.
			- The server answers with no action when the editor does not list `create` in `workspace.workspaceEdit.resourceOperations`, when the request's `only` list leaves out `refactor`, and for a page whose path already holds a file with text or a document of the index.
			- For a block with nested blocks, the server answers with one action of the kind `refactor.extract`, titled `Turn into the page <name>`, or `Turn into the journal <title>`. The range picks the block whose own lines hold both of its ends. The name is the block's first line after its heading marks, task marker and priority, or the name inside a first line that is one page link.
			- That action's `edit` holds three `documentChanges`: the `create` of the new page's file, a text edit that inserts the nested blocks at the start of that file with the indentation of the first nested block taken off every line, and a text edit to the requested document. The last one writes the first line's text as `[[<name>]]`, removes the block's `collapsed::` line and removes the nested blocks.
			- When one other page or journal with a file answers to the name, by its title or an alias, the action is titled `Add to the page <title>`, or `Add to the journal <title>`, and its `edit` holds two `documentChanges`: a text edit with a null version that inserts the nested blocks at the end of that page's file, and the text edit to the requested document. The inserted text starts after a line break when the file's last line has none and after an empty line when the file holds only properties, and it takes the place of an empty bullet that ends the file.
			- The server answers with no such action for a block without nested blocks, for a first line that holds a tag, a block reference, a macro, emphasis, code or a second link, for a name that several files answer to or that leads to the requested document, for a nested line indented less than the first nested block, and when the request's `only` list holds neither `refactor` nor `refactor.extract`.
		- ### Completion
			- The server answers `textDocument/completion` and advertises the trigger characters `[`, `#`, `(`, `:` and `/`. It reads the text of the cursor's line to decide what is being typed:
			- | Text before the cursor | Items | Text an item inserts |
			  | --- | --- | --- |
			  | `[[`, also in `{{embed [[` and `#[[` | Page titles, aliases, namespace pages and journal titles | The name and `]]` |
			  | `#` | The same names | The name, or `[[name]]` when Logseq would end the tag before the end of the name |
			  | `((`, also in `{{embed ((` | Blocks that write an `id::`, matched by every word typed, and after three typed characters blocks that write none, except the block being typed in | The block's id, or a new id, and `))` |
			  | The start of a property line | Property keys written in the garden | The key, `::` and a space |
			  | `key::` | Values written for that key; page names for `tags::`, `alias::` and `aliases::` | The value |
			  | `](` and a destination that names the `assets/` folder, such as `](../assets/` | The files beneath `assets/`, by their path from that folder | The path and `)` |
			- Page names are ordered with an exact match ahead of names that start with the typed text, and those ahead of other fuzzy matches. After a `/`, the pages one level beneath the typed namespace come before the rest. Typed text that spells a date in a format Logseq accepts, such as `2026-01-04`, offers that day's journal title in `:journal/page-title-format`, whether or not the journal has a file. Typed text of three or more characters that starts `today`, `tomorrow` or `yesterday`, in any letter case, offers the journal title of that day by the local date of the computer the server runs on, ahead of every other name. The item's `detail` is the word, and its `filterText` is the typed text.
			- An alias item names its page in `labelDetails.description` and inserts the alias. A block item shows the block's text and names its page.
			- A block without an id gets a new one in the form Logseq's `new-block-id` gives: a UUID whose first eight hex digits are the Unix time in seconds. The line `id:: <id>`, indented with the block's indentation and two spaces, goes after the property lines that follow the block's first line, or after the first line. In the buffer being completed the item writes it with `additionalTextEdits`; for another file the item carries the command `lsg.writeBlockId`.
			- The server lists `lsg.writeBlockId` in `executeCommandProvider`. Its one argument holds `path`, `blockStart`, `firstLine` and `id`. The server answers `workspace/executeCommand` with `null` and sends `workspace/applyEdit` with the id line, carrying the buffer's version when the file is open. It answers with an error and a `window/showMessage` warning when no bullet starts at `blockStart`, its first line is no longer `firstLine`, or the block already writes an id.
			- The server also lists `lsg.openJournal` in `executeCommandProvider`. Its one argument is `today`, `tomorrow`, `yesterday` or a date in a format Logseq accepts; without an argument it is `today`. The server answers `workspace/executeCommand` with `uri`, the journal's file or the file Logseq would create for it, `title`, the date in `:journal/page-title-format`, and `exists`, whether the garden holds the file. When the editor supports `window/showDocument`, the server also sends that request with the `uri` and `takeFocus: true`. It answers with an error for an argument that names no day, and creates no file.
			- The server also lists `lsg.blockReference` in `executeCommandProvider`. Its one argument holds `textDocument` and `position`, as a text document position does. The server answers `workspace/executeCommand` with `id`, `reference`, which is `((id))`, `embed`, which is `{{embed ((id))}}`, and `wroteId`, for the block that holds the position: the last bullet that starts at or before it. A block that writes an id answers with that id. A block that writes none gets a new id, and the server sends `workspace/applyEdit` with the id line, as `lsg.writeBlockId` does. It answers with an error and a `window/showMessage` warning for a position before the first block, for a block whose id Logseq keeps on another block that writes the same id, and for a block whose `id::` value is not a UUID.
			- The server also lists `lsg.cycleTask` in `executeCommandProvider`. Its one argument holds `textDocument` and either `position` or `range`. For the block that holds the position, the server sends `workspace/applyEdit` with one edit to the block's first line that writes the next task marker of Logseq's "Toggle TODO": no marker to `TODO`, `TODO` to `DOING`, `DOING` to `DONE`, and `DONE` to no marker. `LATER` goes to `NOW` and `NOW` to `DONE`, and a block without a marker gets `LATER` unless `:preferred-workflow` in `logseq/config.edn` names a workflow without `now`. The marker goes after the `#` marks of a heading block. The server answers `workspace/executeCommand` with `from` and `to`, the markers before and after or `null` for none, and `title`, such as `Mark as DOING` or `Remove the DONE marker`, which is also the edit's label. It answers with an error and a `window/showMessage` warning for a position before the first block and for a block whose first line is empty, a property, or the start of a code block, a quote, a table or an Org block. Unless `config.edn` sets `:feature/enable-timetracking? false`, the edit also writes the block's logbook as Logseq does: the step from `TODO` to `DOING` or `LATER` to `NOW` adds `CLOCK: [2026-12-03 Thu 15:20:11]` before the `:END:` of the block's `:LOGBOOK:` drawer, or a new drawer after the block's properties, `SCHEDULED:` and `DEADLINE:` lines, and the step from `DOING` or `NOW` to `DONE` turns the drawer's last line, when it is an open clock line, into `CLOCK: [start]--[end] =>  00:24:49`. The times are the computer's local time, and leave out the seconds when `:logbook/settings` sets `:with-second-support? false`. With a `range`, the server takes every block that has a line of its own between the first and the last line of the range, where a range that ends at the start of a line ends on the line before. It sends one `workspace/applyEdit` with one edit for each block that changes, labelled `Move 3 blocks to their next task state` for three blocks, and answers with `steps`, a list of `from`, `to` and `title` for each of those blocks, and with `title`. It leaves a block that a position is refused for as it is, and answers with an error and a warning when no block of the range changes.
			- The server also lists `lsg.setPriority` in `executeCommandProvider`. Its one argument holds `textDocument`, either `position` or `range`, and `priority`, one of `A`, `B` and `C`. For the block that holds the position, or every block that has a line of its own in the range, the server sends one `workspace/applyEdit` that writes `[#A]`, `[#B]` or `[#C]` into the block's first line as Logseq's `/A`, `/B` and `/C` commands do: after the `#` marks of a heading block and after a task marker, in place of a priority written there. The edit's label and the answer's `title` read `Set priority A`, or `Set priority A on 3 blocks` for a range of three blocks that change. For a position the server answers with `from`, the priority the block had or `null`, `to` and `title`; for a range it answers with `steps`, a list of those for each block that changes, and `title`. It leaves a block that has the priority already as it is, and those a position is refused for. It answers with an error and a `window/showMessage` warning when no block changes, and with an error for another letter.
			- Property key items leave out Logseq's card scheduling properties and the keys in `:block-hidden-properties`.
			- A destination names the `assets/` folder as Logseq reads it: it holds no `://` and starts with any run of `.` and `/` followed by `assets/`. White space or `)` ends a destination. The server reads the folder and its subfolders for each request, following symlinks, so a file written a moment ago is offered. It leaves out files whose name starts with a dot and files whose name ends in `.dvc`. A path equal to the typed text comes first, then the paths that start with it, then the other fuzzy matches, without regard to letter case; percent escapes in the typed text are decoded first. The item's `label` is the path as it is on disk, its `detail` is `asset file`, and its `filterText` and inserted text write a space, `(`, `)` and `%` as percent escapes.
			- Each item's `textEdit` replaces the typed text and a closing `]]`, `))` or `)` that already follows the cursor. `filterText` holds the text the typed characters match and `sortText` holds the server's order.
			- One answer holds at most 100 items. `isIncomplete` is `true` for every list of page names and for any list the limit cut, so the editor asks again as you type.
		- ### Rename
			- | Request | Answer |
			  | --- | --- |
			  | `textDocument/prepareRename` | The range of the page name under the cursor and, as `placeholder`, the title of the page it leads to. On the key of a `key::` line, the range of the key and the key as written. In ordinary text, an empty range at the cursor and the title of the document's page. An error on a block reference, a property key with a built-in meaning, a name several files answer to and a journal date with no file |
			  | `textDocument/rename` | One `WorkspaceEdit`. An error with code `-32803` and the reason when the rename is refused |
			- #### A page or a tag
			- The edit rewrites every page link, tag, page embed and page name in a property value that names the page by its title, in any letter case, with the new name as typed. A name written with an alias of the page, or as a journal date in another format, stays as written. `#old` becomes `#new` when the new name reads as a tag without brackets and `#[[new name]]` otherwise.
			- Namespace children follow the page: renaming `Fruit` to `Crop` renames `Fruit/Apple` to `Crop/Apple` in titles, links and file names. A page whose title holds `[[Fruit]]` follows too.
			- Each page file gets the name Logseq's rules give the new title for the garden's `:file/name-format`, in the folder the file is in. A journal keeps its file name and gets the new title in a `title::` property. A page keeps a `title::` property it has, with the new title, and gets one when its file name cannot carry the title, such as `Node.js` under the legacy format. `:default-home {:page "…"}` in `logseq/config.edn` follows the rename.
			- `documentChanges` lists each file's text edits ahead of its `RenameFile` operation, under the file's current name. The edits to an open buffer carry the buffer's version; other edits carry `null`. A rename that changes only letter case renames the file twice, to `.lsg-rename-<n>.tmp` in the same folder and from there to the new name, because a file system that ignores letter case treats both names as one file.
			- A new name that is the title of another page, in any letter case, merges the two pages as Logseq's `merge-pages!` does. Every name that names the renamed page by its title gets the other page's title as that page writes it. One text edit at the end of the other page's file adds the renamed page's leading properties other than `title::` as the properties of one block, then its blocks. A `DeleteFile` operation with `ignoreIfNotExists` deletes the renamed page's file. Namespace children keep their names. A name that no file answers to merges by its references alone. A journal takes no part in a merge. When the rename request names the renamed page's own document and the editor supports `window/showDocument`, the server sends that request with the other page's `uri` and `takeFocus: true` once the renamed page's file is gone and the editor has closed its document or reported the deleted file, within 60 seconds of the answer.
			- The server refuses a new name that is empty, holds a line break, belongs to another page by an alias, or spells a journal date, and a rename whose new file path already exists. A new name equal to the title gives an empty edit.
			- A rename that gives a file a new name needs `workspace.workspaceEdit.resourceOperations` with `rename` in the editor's capabilities; the answer is an error that says so otherwise. A rename that merges two pages needs `delete` there. An editor that advertises neither resource operations nor `documentChanges` gets the text edits of a rename without file renames as `changes`.
			- #### A property key
			- A rename on the key of a `key::` line replaces that key on every `key::` line of every page and journal, in a page's leading properties and in block properties, with the new key as typed. Spaces around the new key and one `::` at its end are dropped. Values and all other text stay as written, and the edit renames no file, so every editor that applies text edits can apply it.
			- Keys match as Logseq stores them: in any letter case, with `_` counting as `-`. Renaming `due-date` also rewrites `Due_Date::`. A rename to another spelling of the same key, such as `type` to `Type`, rewrites the lines that differ.
			- Blocks that already write the new key keep their lines, so the two keys become one.
			- The server refuses, with the same error code:
				- a key with a built-in meaning in Logseq as the old or the new key: `title`, `alias`, `aliases`, `tags`, `icon`, `template`, `template-including-parent`, `public`, `filters`, `exclude-from-graph-view`, `macro`, `filetags`, `id`, `custom-id`, `collapsed`, `heading`, `background-color`, `created-at`, `updated-at`, `last-modified-at`, `query-table`, `query-properties`, `query-sort-by`, `query-sort-desc`, `ls-type`, `hl-type`, `hl-page`, `hl-stamp`, `hl-color`, `todo`, `doing`, `now`, `later`, `done`, the six `card-*` scheduling keys and every key that starts with `logseq.`;
				- a new key that is empty, holds a space or a colon, holds `"`, `|`, `^`, a bracket or a brace, or starts with `#`, which Logseq would not read as a property key;
				- a rename when one block writes both the old and the new key. Logseq reads one value for a key on a block, so one of the two values would disappear. The error names the file and the line where the block starts.
			- The rename covers `key::` lines. A `(property key value)` query, a `query-properties::` value, `:block-hidden-properties` and other settings in `logseq/config.edn`, and keys written in YAML front matter keep the old name.
			- Page renames and property key renames are separate. Renaming a page leaves a property key of the same name as written, and renaming a key leaves the page of that name and the links to it as written.
		- ### Diagnostics
			- The server sends `textDocument/publishDiagnostics` for a document when the editor opens it, and again whenever an edit or a file change alters the list. For a file that is not open, it sends the list when the file changes on disk and has a problem, and keeps that list current until it is empty. Closing a document or deleting its file clears its diagnostics.
			- | Code | Severity | Reported for |
			  | --- | --- | --- |
			  | `missing-block` | Error | A `((uuid))` or `{{embed ((uuid))}}` whose id no block in the garden has |
			  | `duplicate-block-id` | Error | An `id::` value that more than one block writes, on each of those blocks |
			  | `missing-embedded-page` | Warning | A `{{embed [[page]]}}` whose page has no file |
			  | `missing-asset` | Warning | A link or an image whose destination names a file in `assets/` that does not exist |
			- A destination names a file in `assets/` as Logseq reads it: it holds no `://` and starts with any run of `.` and `/` followed by `assets/`, so `../assets/a.png`, `assets/a.png` and `/assets/a.png` name the same file. Percent escapes such as `%20` are decoded. The server asks the file system whether the file exists each time it computes a document's diagnostics.
			- Every diagnostic has the source `lsg`. A `duplicate-block-id` lists the other blocks in `relatedInformation` when the editor supports it, and names their files and lines in the message otherwise.
			- A page link, a tag or a property value that names a page without a file gets no diagnostic. In Logseq, linking a page is how you create it.
		- ### Requests
			- | Request | Parameters | Result |
			  | --- | --- | --- |
			  | `lsg/status` | none | `root`, `filenameFormat` (`triple-lowbar` or `legacy`), `journalTitleFormat`, `journalFileNameFormat`, `positionEncoding`, `fileWatching` (`client`, `server` or `none`), `documents`, `pages`, `journals`, `openDocuments` and `loadMilliseconds` |
			  | `lsg/occurrence` | `textDocument` and `position` | `null` when nothing is at the position, otherwise `kind`, `range`, `nameRange`, `target` and `resolved` |
			- `kind` is `pageLink`, `tag`, `blockReference`, `pageEmbed`, `blockEmbed`, `propertyKey`, `propertyValue` or `blockId`. `range` covers the whole syntax, such as `[[Page]]`, and `nameRange` the name inside it.
			- `target` has a `type` of `page` with the `name` as written, `block` with the `id`, or `property` with the `key`.
			- `resolved` has a `type` of `document` with the page's `uri` and `title`; `journalWithoutFile` with the `date`; `pageWithoutFile` with the `name`; `ambiguous` with the `uris` of the pages that share the name; `block` with the `uri` and `range` of the block's first line; `blockNotFound`; or `property` with the `count` of lines that write the key.
			- A block id that several blocks write resolves to the block Logseq keeps: the one in the file Logseq reads first.
	- ## Streams and exit codes
		- | Code | Meaning |
		  | --- | --- |
		  | 0 | Success, including early termination when a downstream pipe closes |
		  | 1 | Generation failed, a lookup matched no page or could not read the garden, output could not be written, or an `lsg lsp` session ended without `shutdown` |
		  | 2 | Invalid arguments, an unknown command, or an unknown section |
		- Successful results go to stdout and diagnostics go to stderr. `lsg lsp` writes only LSP messages to stdout. Invalid invocations leave stdout empty, including with `--format json`, and an error writes no JSON document.
		- Output contains no terminal control sequences and never depends on a TTY.
		- Help and version never read stdin, garden files, configuration files or network resources.
		- Paths in arguments accept the operating system's native form. Paths in JSON output are display strings.
