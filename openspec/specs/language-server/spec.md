## Purpose

Define the `lsg lsp` command: its startup and shutdown, document synchronization, file watching, position encodings, status requests, go to definition, find references, hover, diagnostics, completion, rename, documented Neovim setup and the task that measures its response times.
## Requirements
### Requirement: Serve over standard input and output

`lsg lsp` SHALL serve the Language Server Protocol over standard input and output until the client ends the session. It SHALL write nothing but protocol messages to standard output. After `shutdown` and then `exit` it SHALL exit with status 0. When the client closes the connection without `shutdown`, it SHALL exit with status 1. `lsg lsp help`, `lsg lsp --help` and `lsg lsp -h` SHALL print the command's documentation, and `lsg help` SHALL list `lsp` among its commands.

#### Scenario: A full session

- **WHEN** a client sends `initialize`, `initialized`, `shutdown` and `exit`
- **THEN** each request gets a response and the process exits with status 0

#### Scenario: Help

- **WHEN** a caller runs `lsg lsp help`
- **THEN** the output describes the command, its usage, its behavior, its permissions and an example, and the command starts no server

### Requirement: Find the garden root

The server SHALL take the client's first workspace folder, or its root URI when there is no workspace folder, and use the nearest directory at or above it that holds `logseq/config.edn` as the garden root. When there is none, it SHALL answer `initialize` with an error whose message names the folder and `logseq/config.edn`, and SHALL exit with status 1 when the client closes the connection.

#### Scenario: Started from a folder inside a garden

- **WHEN** the client's root URI is the garden's `pages/` folder
- **THEN** the server uses the folder that holds `logseq/config.edn`

#### Scenario: Started outside a garden

- **WHEN** no directory at or above the client's root holds `logseq/config.edn`
- **THEN** the `initialize` response is an error that names the folder, and the process exits with status 1

### Requirement: Load the garden with progress

The server SHALL answer `initialize` before it reads any page, and SHALL load the garden index when it receives `initialized`. When the client supports work done progress, the server SHALL create a progress token and report the start, the share of files read, and the end of loading with `$/progress`. A request that arrives while the garden loads SHALL get its answer after loading ends.

#### Scenario: Progress on start

- **WHEN** a client that supports work done progress starts the server on the fixture garden
- **THEN** it receives a `window/workDoneProgress/create` request, then `$/progress` notifications that begin and end

#### Scenario: A request during loading

- **WHEN** a client sends `lsg/status` right after `initialized`
- **THEN** the response reports the loaded garden's document count

### Requirement: Advertised capabilities

The `initialize` response SHALL advertise incremental text document synchronization with open and close notifications, the negotiated position encoding, and the definition, references, hover, folding range, document symbol, workspace symbol, document formatting and range formatting providers. It SHALL advertise no on-type formatting.

#### Scenario: Read the capabilities

- **WHEN** a client reads the `initialize` response
- **THEN** `textDocumentSync` asks for incremental changes, `definitionProvider`, `referencesProvider`, `hoverProvider`, `foldingRangeProvider`, `documentSymbolProvider`, `workspaceSymbolProvider`, `documentFormattingProvider` and `documentRangeFormattingProvider` are true, and no on-type formatting provider is present

### Requirement: Position encoding

The server SHALL use `utf-8` positions when the client lists `utf-8` among its position encodings, and `utf-16` positions otherwise. Every position it reads or writes SHALL use the negotiated encoding.

#### Scenario: A client that offers UTF-8

- **WHEN** the client lists `utf-8` in `general.positionEncodings`
- **THEN** the response's `positionEncoding` is `utf-8`

#### Scenario: A line with non-ASCII text under UTF-16

- **WHEN** a client that offers only UTF-16 asks what is at the position of a link that follows `é` and an emoji on its line
- **THEN** the server finds the link, and the range it returns counts the emoji as two units

### Requirement: Open buffers ahead of disk

For a Markdown document beneath the garden's `pages/` or `journals/`, the server SHALL index the text the client sends in `textDocument/didOpen`, apply each `textDocument/didChange` to that text and index the result, and on `textDocument/didClose` index the file on disk again. A document outside those folders SHALL change nothing.

#### Scenario: An unsaved edit

- **WHEN** a client opens a page and changes a link to name another page, without saving
- **THEN** `lsg/occurrence` at that position reports the new name

#### Scenario: Close without saving

- **WHEN** the client then closes the document
- **THEN** `lsg/occurrence` at that position reports the name the file holds

### Requirement: Changes made outside the editor

A shared server SHALL watch the garden's files itself and register no watcher with any editor. When the server serves alone and the client supports dynamic registration of `workspace/didChangeWatchedFiles`, the server SHALL register watchers for `**/*.md` and `logseq/config.edn` beneath the garden root, since Logseq reads Markdown files from every folder, and SHALL index each reported path the index holds. Otherwise the server SHALL watch the note folders itself, and the garden root and each other folder that holds a Markdown file the index holds without their subfolders, and SHALL notice a change within five seconds. A created or changed Markdown file SHALL be indexed from disk unless a buffer is open for it, and a deleted one SHALL leave the index. A reported Markdown file outside the note folders that the index does not hold SHALL make the server list the files outside the note folders again, so a new file joins the index when a fresh checkout would hold it. A reported path in a folder or file whose name starts with a dot SHALL change nothing. A change to `logseq/config.edn` SHALL reload the settings and rebuild the index.

#### Scenario: The client reports a new file

- **WHEN** a server serving alone has registered its watchers, a file appears beneath `pages/` and the client sends `workspace/didChangeWatchedFiles` for it
- **THEN** `lsg/status` reports one more document

#### Scenario: The server watches by itself

- **WHEN** the client does not support dynamic registration and a file beneath `pages/` changes on disk
- **THEN** the index reflects the change within five seconds

#### Scenario: A shared server watches by itself

- **WHEN** a client that supports dynamic registration is served by a shared server
- **THEN** the server sends it no `client/registerCapability` request for watched files, and a file that changes beneath `pages/` is indexed within five seconds

#### Scenario: A README appears at the root

- **WHEN** `README.md` appears at the garden root, reported by the client or noticed by the server's own watcher
- **THEN** `lsg/status` reports one more document, and `[[README]]` leads to `README.md`

#### Scenario: The filename format changes

- **WHEN** `logseq/config.edn` changes from `:file/name-format :triple-lowbar` to no such key
- **THEN** `lsg/status` reports the legacy format, and page names resolve by the legacy rules

### Requirement: Status requests

The server SHALL answer `lsg/status` with the garden root, the filename format, the journal title and file name formats, the position encoding, whether the client or the server watches files, the number of documents, pages, journals and open buffers, the time the last load took in milliseconds, the server's process id, whether the server is shared, and `sessions`, the number of editors it serves. The position encoding and the open buffers SHALL be those of the session that asks. The server SHALL answer `lsg/occurrence`, given a text document and a position, with null when nothing is there, and otherwise with the occurrence's kind, its range, its name range, its target, and what the target resolves to: a document's URI and title, a block's document URI and range, or a statement that the page or block has no file or is ambiguous.

#### Scenario: Ask what a link points at

- **WHEN** a client sends `lsg/occurrence` for a position inside `[[Malus]]`, an alias of the page `Fruit/Apple`
- **THEN** the result's kind is a page link and its resolution names the URI of `pages/Fruit___Apple.md` and the title `Fruit/Apple`

#### Scenario: Ask how many editors share the server

- **WHEN** two sessions share a server and one sends `lsg/status`
- **THEN** the answer says the server is shared and serves 2 sessions

### Requirement: Documented Neovim setup

The docs graph SHALL hold the page `lsg/How-To/Edit-a-Logseq-Graph-in-Neovim`, which SHALL begin with the lazy.nvim spec that installs the Neovim plugin, then give the plugin's default keys and options, a setup for Neovim without lazy.nvim, and LazyVim's keys that follow a link, list references and show a hover. `lsg/Ref/Command-Line` SHALL link to the page. In this spec, the documented configuration is the plugin with its default options. `mise run lsp:nvim-check` SHALL run `nvim --headless --clean` with the checkout added to `runtimepath` and `require("lsg").setup()` against a copy of the fixture garden, and fail unless the client attaches to a page buffer, answers `lsg/status`, and `vim.lsp.buf.definition()` opens the file a fixture link leads to, for a page with a file and for a page without one. `mise run ci` SHALL run the task, with Neovim pinned in `mise.toml`.

#### Scenario: Run the documented configuration

- **WHEN** a contributor runs `mise run lsp:nvim-check`
- **THEN** headless Neovim attaches a client named `logseq_gardener` to a fixture page and the task exits with status 0

#### Scenario: The plugin changes

- **WHEN** a change to the plugin stops the client from attaching
- **THEN** `mise run ci` fails at the Neovim check

#### Scenario: Follow a link in Neovim

- **WHEN** the task calls `vim.lsp.buf.definition()` with the cursor on `[[Malus]]` and then on `[[Fruit/Quince]]` in `pages/Recipes.md`
- **THEN** Neovim's current buffer becomes `pages/Fruit___Apple.md` and then `pages/Fruit___Quince.md`, and the copy of the garden holds no `pages/Fruit___Quince.md`

### Requirement: Go to definition

The server SHALL answer `textDocument/definition` from `GardenIndex::definition_at`. On a page link, tag, page embed or page name in a property value it SHALL return the location of the page's file at line 0, character 0, following aliases, namespace names and journal dates in any format Logseq accepts. On a block reference, block embed or `id::` value it SHALL return the location of the block's first line. For a page or journal without a file it SHALL return a location in the file Logseq would create, at line 0, character 0, and SHALL create no file. For a name several pages answer to it SHALL return one location per page. On a property key it SHALL return the location of the key's page, named as Logseq names it, unless `:property-pages/enabled?` is neither `true` nor `nil`. It SHALL return null in ordinary text and an empty list for a block id that no block writes and for a property key when property pages are off.

#### Scenario: Each kind of page link

- **WHEN** a client asks for the definition of `[[Fruit/Apple]]`, `[[fruit/apple]]`, the alias `[[Malus]]`, `#recipes`, `#[[multi word]]`, `[the pear page]([[Fruit/Pear]])`, `{{embed [[Fruit/Pear]]}}`, the bare name `Malus` in `alias::` and `[[Fruit]]` in `tags::` of the fixture garden
- **THEN** each answer is one location at the start of the file of the page the name leads to

#### Scenario: A journal date in another format

- **WHEN** the garden titles journals `MMM do, yyyy` and a client asks for the definition of `[[2026-01-03]]`
- **THEN** the answer is the start of `journals/2026_01_03.md`

#### Scenario: A page without a file

- **WHEN** a client asks for the definition of `[[Fruit/Quince]]`, which has no file, in a garden that uses `:triple-lowbar`
- **THEN** the answer is line 0, character 0 of `pages/Fruit___Quince.md`, and that file does not exist afterwards

#### Scenario: The legacy format and a journal file format of the garden's own

- **WHEN** `logseq/config.edn` holds only `:journal/file-name-format "yyyy-MM-dd"` and a client asks for the definitions of `[[Fruit/Quince]]`, `[[What is 50%?]]` and `[[Jan 4th, 2026]]`
- **THEN** the answers name `pages/Fruit%2FQuince.md`, `pages/What is 50%25%3F.md` and `journals/2026-01-04.md`

#### Scenario: A block reference and a block embed

- **WHEN** a client asks for the definition of `((66f1a2b0-0000-4000-8000-000000000004))` or of `{{embed ((66f1a2b0-0000-4000-8000-000000000002))}}`, with `utf-8` or `utf-16` positions
- **THEN** the answer is the range of the first line of the block that writes the id, from its dash to the end of the line

#### Scenario: A property key

- **WHEN** a client asks for the definition of `serves` in `serves:: 8` of the fixture garden, and of `Due_Date` in a page that writes `Due_Date:: soon`
- **THEN** the answers are line 0, character 0 of `pages/serves.md` and of `pages/due-date.md`, and neither file exists afterwards

#### Scenario: A property key with property pages off

- **WHEN** `logseq/config.edn` holds `:property-pages/enabled? false` and a client asks for the definition of `serves`
- **THEN** the answer is an empty list

#### Scenario: Ordinary text

- **WHEN** a client asks for the definition at a position inside ordinary words
- **THEN** the answer is null

### Requirement: Find references

The server SHALL answer `textDocument/references` from `GardenIndex::subject_at` and `GardenIndex::references`, passing the request's `includeDeclaration`. On a link, tag, embed or page name in a property value the locations SHALL be every range that names the same page by its title or one of its aliases. On a block reference, block embed or `id::` value they SHALL be every block reference and block embed of the block. In ordinary text they SHALL be every range that names the page of the document. On a property key they SHALL be every line that writes the key. The text of an open buffer SHALL count as the text of its file.

#### Scenario: From a link that writes an alias

- **WHEN** a client asks for the references of `[[Malus]]`, an alias of `Fruit/Apple`, without the declaration
- **THEN** the locations are the ranges of `[[fruit/apple]]`, both `[[Fruit/Apple]]` links and `[[Malus]]`

#### Scenario: With the declaration

- **WHEN** the same request sets `includeDeclaration`
- **THEN** the list starts with the start of `pages/Fruit___Apple.md` and the names `Malus` and `[[Pomme]]` of its `alias::` property

#### Scenario: From ordinary text

- **WHEN** a client asks for references at a position inside the words of a block of `pages/Fruit___Pear.md`
- **THEN** the locations are the ranges that name `Fruit/Pear` or its alias `Pyrus`, including the labelled link and the page embed in `pages/Recipes.md`

#### Scenario: A block

- **WHEN** a client asks for the references of an `id::` value with the declaration
- **THEN** the list starts with the range of that value and continues with the block embed that names the id

#### Scenario: An unsaved edit

- **WHEN** an open buffer gains a link `[[Pomme]]` and a client asks for the references of `Fruit/Apple`
- **THEN** the list holds one more location than before the edit

### Requirement: Hover

The server SHALL answer `textDocument/hover` from `GardenIndex::summary_at` with Markdown content and the range of the occurrence under the pointer. On a property key it SHALL show the summary of the key's page, with the key's range, unless `:property-pages/enabled?` is neither `true` nor `nil`. It SHALL answer null in ordinary text and on a property key when property pages are off.

#### Scenario: A block embed

- **WHEN** a client hovers `{{embed ((66f1a2b0-0000-4000-8000-000000000002))}}` in the fixture garden
- **THEN** the content kind is `markdown`, the value starts with `**Fruit/Apple** › Keeps for months in a cool cellar.`, continues with the block's text `Store apart from [[Fruit/Pear]].` and ends with `1 reference`, and the range covers the whole embed

#### Scenario: A page link

- **WHEN** a client hovers `[[Malus]]`
- **THEN** the value shows `**Fruit/Apple**`, `Aliases: Malus, Pomme`, `4 references` and the page's first lines

#### Scenario: A page without a file

- **WHEN** a client hovers `[[Fruit/Quince]]`
- **THEN** the value names `pages/Fruit___Quince.md` as the file go to definition opens

#### Scenario: A block that is gone

- **WHEN** a client hovers a block reference whose id no block writes
- **THEN** the value is `No block has this id.`

#### Scenario: A property key

- **WHEN** a client hovers `serves` in `serves:: 8`
- **THEN** the value starts with `**serves**`, names `pages/serves.md` as the file go to definition opens, and the range covers `serves`

#### Scenario: A property key with property pages off

- **WHEN** `logseq/config.edn` holds `:property-pages/enabled? false` and a client hovers `serves`
- **THEN** the answer is null

### Requirement: Hover shows a block's children

On a block reference or a block embed, the hover SHALL list the blocks under the referenced block after the block's text and before the reference count, as Logseq 0.10.15's block reference preview shows them ([block.cljs#L929-L940](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/block.cljs#L929-L940) renders `db/get-block-and-children` through `blocks-container`). Each block SHALL appear as a Markdown list item holding its first line without its dash, indented two spaces for each level below the referenced block, in document order. The children of a block with `collapsed:: true`, the referenced block included, SHALL be left out, as Logseq's preview hides them. After 10 blocks the list SHALL stop and say how many more blocks there are, as `1 more block` or `N more blocks`. A block with no children SHALL show no list.

The requirement concerns the blocks inside one page, so the page cases of the Logseq parity rule, such as aliases, journals and pages without a file, do not apply.

#### Scenario: A block with nested children

- **WHEN** a client hovers a reference to `Plan`, whose children are `Buy`, with a child `apples`, and `Cook`
- **THEN** the value shows `Plan`, then the list `- Buy`, `  - apples`, `- Cook`, then the reference count

#### Scenario: A collapsed child

- **WHEN** a client hovers a reference to a block one of whose children has `collapsed:: true`
- **THEN** the list shows the collapsed child and none of its children

#### Scenario: A collapsed block

- **WHEN** a client hovers a reference to a block that has `collapsed:: true`
- **THEN** the value shows no list of children

#### Scenario: A long list of children

- **WHEN** a client hovers a reference to a block with 13 children
- **THEN** the list shows the first 10 and then `3 more blocks`

### Requirement: Publish diagnostics for open documents

The server SHALL send `textDocument/publishDiagnostics` for a document of the garden when the client opens it, with one diagnostic for each problem the index lists for that document, or an empty list when there are none. After each change to an open document, the server SHALL send the document's diagnostics again when they differ from the list it last sent. Each diagnostic SHALL carry the problem's range in the negotiated position encoding, severity 1 for an error and 2 for a warning, the source `lsg`, a code that names the kind of problem, and the problem's message.

#### Scenario: Open a page with a broken block reference

- **WHEN** a client opens `pages/Recipes.md` of the fixture garden
- **THEN** it receives diagnostics for that document with one error whose range is `((66f1a2b0-0000-4000-8000-00000000dead))` and whose code is `missing-block`

#### Scenario: Fix the reference in the buffer

- **WHEN** the client then changes the reference to the id of a block that exists
- **THEN** it receives an empty list of diagnostics for that document

#### Scenario: Open a page whose links name pages without a file

- **WHEN** a client opens a page that holds only links, tags and property values naming pages without a file
- **THEN** it receives an empty list of diagnostics for that document

#### Scenario: A document opened while the garden loads

- **WHEN** a client opens a document right after `initialized`
- **THEN** it receives that document's diagnostics after loading ends

### Requirement: Keep published diagnostics current

After every change to the index, the server SHALL compute again the problems of each open document and of each document it has published a non-empty list for, and SHALL send the new list for each document whose list changed. A change to the index is an edit to an open document, a document closing, a file that changed on disk, or a reload of the garden.

#### Scenario: A fix made in another file

- **WHEN** an open page shows an error for a block id that no block writes, and the client edits another open document to add a block with that id
- **THEN** the client receives an empty list of diagnostics for the first page

#### Scenario: A block id removed in another file

- **WHEN** an open page refers to a block of another document, and that document's buffer drops the block's `id::`
- **THEN** the client receives an error for the reference in the first page

#### Scenario: One of two blocks drops a shared id

- **WHEN** two open documents each show an error for the id they share, and the client changes the id in one of them
- **THEN** the client receives an empty list of diagnostics for both documents

### Requirement: Diagnostics for files changed outside the editor

When a file that is not open changes on disk, the server SHALL send that document's diagnostics when the list is non-empty or differs from the list it last sent for the document. When a file the server has published diagnostics for is deleted, the server SHALL send an empty list for it.

#### Scenario: Another program writes a broken reference

- **WHEN** a program outside the editor writes a block reference to a missing block into a page that is not open, and the server learns of the change
- **THEN** the client receives an error for that page

#### Scenario: The file is deleted

- **WHEN** that page's file is then deleted
- **THEN** the client receives an empty list of diagnostics for it

### Requirement: Clear diagnostics on close

When the client closes a document the server has published a non-empty list for, the server SHALL send an empty list for it. The server SHALL publish for that document again when the client opens it again or its file changes on disk.

#### Scenario: Close a page with an error

- **WHEN** the client closes a page that shows an error
- **THEN** it receives an empty list of diagnostics for that page

### Requirement: Related locations

When the client's capabilities set `textDocument.publishDiagnostics.relatedInformation`, a diagnostic for a problem with related locations SHALL list each one in `relatedInformation` with its URI and range. Otherwise the diagnostic SHALL carry no `relatedInformation`, and its message SHALL name each related location by its path in the garden and its line number.

#### Scenario: A client that supports related information

- **WHEN** such a client opens a document whose `id::` another document also writes
- **THEN** the error's `relatedInformation` holds the other document's URI and the range of its `id::` value

#### Scenario: A client without related information

- **WHEN** a client that does not set the capability opens the same document
- **THEN** the error has no `relatedInformation` and its message holds the other document's path and line number

### Requirement: Advertise completion

The `initialize` response SHALL advertise a completion provider with the trigger characters `[`, `#`, `(`, `:`, `/` and `<`.

#### Scenario: Read the capabilities

- **WHEN** a client reads the `initialize` response
- **THEN** `completionProvider.triggerCharacters` is `[`, `#`, `(`, `:`, `/` and `<`

### Requirement: Answer completion requests

For `textDocument/completion` the server SHALL read the open buffer's current text, or the indexed file's text when the document is not open, find the completion context at the position, and answer with the index's candidates for it on the local date of the computer the server runs on. It SHALL answer with an empty list where there is no context and for a document it has no text for.

Each item SHALL carry:

- a `label`: the page name, alias, block text, property key or property value;
- a `textEdit` whose range is the context's replaced range in the negotiated position encoding and whose text is the candidate's inserted text;
- a `filterText` that is the typed text, the text from the start of the context's replaced range to the cursor, so that a client that ranks or filters the items again finds every item an equal match and keeps the order of `sortText`;
- a `sortText` that orders the items by rank;
- a `kind`, a description naming the page for an alias and for a block, and the `detail` `today`, `tomorrow` or `yesterday` for a journal offered for that day.
- for a block, a Markdown `documentation` holding every line of the block without its indentation, its dash and the properties Logseq hides, which a client such as LazyVim's blink.cmp shows beside the menu for the selected item, as Logseq's `((` menu shows each block whole ([`editor.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/editor.cljs#L178-L205)).

The server SHALL return at most 100 items for one request and SHALL set `isIncomplete` to true on every answer with items, so that a client asks again after each keystroke instead of filtering a kept list against an old `filterText`.

#### Scenario: A page link with an auto-inserted closing pair

- **WHEN** a buffer holds `- [[Fru]]` with the cursor after `Fru` and the client asks for completion
- **THEN** the item `Fruit/Apple` has a text edit that replaces `Fru]]` with `Fruit/Apple]]`, and its `filterText` is `Fru`

#### Scenario: Each trigger

- **WHEN** a client asks for completion after `[[`, `#`, `((`, at a property key and after `key::`
- **THEN** the answers hold page names, page names, blocks, property keys and property values

#### Scenario: An alias item

- **WHEN** a client asks for completion after `[[Pom`
- **THEN** the item `Pomme` names `Fruit/Apple` in its description, inserts `Pomme]]` and has the `filterText` `Pom`

#### Scenario: A buffer the garden has no file for

- **WHEN** a client opens a new, empty buffer under `pages/`, types `[[Fru` and asks for completion
- **THEN** the answer holds `Fruit/Apple`

#### Scenario: Prose

- **WHEN** a client asks for completion at the end of `- An apple is red`
- **THEN** the answer holds no items

#### Scenario: Today's journal

- **WHEN** a client asks for completion after `[[today`
- **THEN** the first item's label is the title of the local date's journal, its `detail` is `today`, its `filterText` is `today` and it inserts the title and `]]`

#### Scenario: Every answer is incomplete

- **WHEN** a client asks for completion after `[[Fru`, after `((apart pear` and after `- <`
- **THEN** each answer sets `isIncomplete` to true, and the block item's `filterText` is `apart pear`

#### Scenario: LazyVim keeps the server's order

- **WHEN** `mise run nvim:lazyvim-check` types `- [[mise file task`, `- #[[mise file task`, `tags:: [[mise file task` and `- ((executable file task` one character at a time in a headless LazyVim, on the LSP fixture garden with a page `mise/Task/File` whose alias is `mise File Tasks`, and reads blink.cmp's menu
- **THEN** the menu lists the server's items in the order of their `sortText`, and after `[[`, `#[[` and `tags::` the first item is `mise File Tasks`

#### Scenario: A time budget for each keystroke

- **WHEN** `mise run lsp:typing` types after `[[`, `#[[`, `#`, `tags::` and `((` in an unsaved page of the encode garden at the commit CI pins, one character at a time, and times the completion request after each keystroke
- **THEN** the task fails when the 95th percentile of page name requests is over 20 ms or one is over 50 ms, or when the 95th percentile of block requests is over 50 ms or one is over 100 ms

#### Scenario: A time budget for the first keystrokes in a new page

- **WHEN** `mise run lsp:typing` opens a new, empty page with no file in the encode garden at the commit CI pins and types `- [[mise file task` into it from its first character, with the brackets an editor adds, and times each keystroke's change and the completion request after it
- **THEN** the task fails when one of those keystrokes takes over 50 ms, and the completion requests count toward the page name budgets of the scenario above

#### Scenario: A block item's documentation

- **WHEN** a client asks for completion after `((blue roof` and the block `- Meeting notes` has the line `We chose the blue roof.` under it
- **THEN** the item's label is `Meeting notes`, and its documentation is Markdown that reads `Meeting notes` and `We chose the blue roof.` on two lines

#### Scenario: Two blocks that look the same in the menu

- **WHEN** `mise run nvim:lazyvim-check` types `See ((` and the words two blocks share in their first sixty characters, and selects each block in blink.cmp's menu without writing its text into the line
- **THEN** blink.cmp's documentation window shows the selected block's whole text, which tells the two blocks apart

### Requirement: Shut down while other messages arrive

After the server answers `shutdown`, it SHALL wait for `exit` and then exit with status 0. Until `exit` arrives it SHALL ignore responses and notifications, such as the client's answer to the server's `client/registerCapability` request, and SHALL answer a request with the `InvalidRequest` error. When the client closes the connection after `shutdown` without `exit`, the server SHALL exit with status 1.

#### Scenario: Shutdown right after initialized

- **WHEN** a client that watches files sends `initialized`, then `shutdown`, then its answer to the server's `client/registerCapability` request, then `exit`
- **THEN** the server exits with status 0

#### Scenario: A request after shutdown

- **WHEN** a client sends `shutdown` and then `lsg/status`
- **THEN** the server answers `lsg/status` with the `InvalidRequest` error, and exits with status 0 after `exit`

### Requirement: Prepare rename

The server SHALL advertise `renameProvider` with `prepareProvider` true. It SHALL answer `textDocument/prepareRename` from `GardenIndex::rename_target_at` with the range and, as `placeholder`, the current name. It SHALL answer null for a document the garden does not hold, and with an error that states the reason for a refusal.

#### Scenario: A link, an alias and ordinary text

- **WHEN** a client prepares a rename at `[[Fruit]]`, at `[[Produce]]`, an alias of `Fruit`, and inside ordinary words of the page `Fruit/Apple`
- **THEN** the answers are the range of `Fruit` with the placeholder `Fruit`, the range of `Produce` with the placeholder `Fruit`, and an empty range at the cursor with the placeholder `Fruit/Apple`

#### Scenario: A block reference

- **WHEN** a client prepares a rename at a `((uuid))`
- **THEN** the answer is an error

#### Scenario: A property key

- **WHEN** a client prepares a rename at the key of a line `Type:: book`, and at the key of a line `tags:: fruit`
- **THEN** the first answer is the range of `Type` with the placeholder `Type`, and the second is an error that names `tags`

### Requirement: Rename a page

The server SHALL answer `textDocument/rename` for a page with one `WorkspaceEdit` built from `GardenIndex::rename_page`. In `documentChanges` each file's `TextDocumentEdit` SHALL come ahead of that file's `RenameFile` operations and SHALL name the file by its current URI. The edit of an open buffer SHALL carry the version the client last sent for it; other edits SHALL carry a null version. The text of an open buffer SHALL count as the text of its file, including `logseq/config.edn`. Applying the edit SHALL leave every file and all text outside the replaced ranges as they were, including tab indentation. The server SHALL write no file.

#### Scenario: A page with aliases, tags, property references and namespace children

- **WHEN** a client renames `Fruit` to `Sweet Produce` in a copy of `tests/fixtures/lsp-rename-garden/before`, with `utf-8` or `utf-16` positions, and applies the edit
- **THEN** every file of the copy equals the file of the same name in `tests/fixtures/lsp-rename-garden/after`

#### Scenario: An unsaved buffer

- **WHEN** a client opens a page, adds `[[fruit]]` in a change with version 5 and renames at that link
- **THEN** the edit for that page carries version 5 and replaces the range of `fruit` in the buffer's text

#### Scenario: A change of letter case only

- **WHEN** a client renames `Fruit` to `FRUIT` and applies the edit on a file system that ignores letter case
- **THEN** the folder lists `FRUIT.md`, `FRUIT___Apple.md` and `FRUIT___Apple___Cox.md`

### Requirement: Refuse a rename with an error

The server SHALL answer a refused rename with an error response of code `-32803` whose message states the reason, and with no edit.

#### Scenario: The new name belongs to another page by an alias

- **WHEN** a client renames `Fruitcake` to `malus` in a garden where `pages/Fruit___Apple.md` declares `alias:: Malus`
- **THEN** the answer is an error that names `pages/Fruit___Apple.md`, and the garden's files are unchanged

### Requirement: Resource operations of the client

The server SHALL answer a rename whose plan renames a file with an error that names `workspace.workspaceEdit.resourceOperations` when the client does not list `rename` there. It SHALL write `documentChanges` for a client that advertises `workspace.workspaceEdit.documentChanges` or lists any resource operation, and `changes` otherwise.

#### Scenario: A client that renames no files

- **WHEN** a client that lists no `rename` resource operation renames a page with a file, and then a name that no file answers to
- **THEN** the first answer is an error that names the capability, and the second is an edit with text edits only

#### Scenario: A client that lists resource operations only

- **WHEN** a client advertises `resourceOperations` with `rename` and no `documentChanges`, as Neovim does, and renames a page with a file
- **THEN** the answer holds `documentChanges` with text edits and file renames

### Requirement: Neovim renames a page

`mise run lsp:nvim-check` SHALL rename a page of its copy of the fixture garden with `vim.lsp.buf.rename`, to a new name and then to that name in another letter case, and SHALL fail unless the page files have the expected names and the links in other files hold the new name after `:wall`.

#### Scenario: The check renames a page

- **WHEN** a developer runs `mise run lsp:nvim-check`
- **THEN** the output reports the page files after each rename and the task exits with status 0

### Requirement: Rename a property key

The server SHALL answer `textDocument/rename` on a property key with one `WorkspaceEdit` built from `GardenIndex::rename_property`. The edit SHALL hold text edits alone, so it SHALL be answered for a client that lists no `rename` resource operation. The edit of an open buffer SHALL carry the version the client last sent for it; other edits SHALL carry a null version. The text of an open buffer SHALL count as the text of its file. Applying the edit SHALL leave every value and all text outside the replaced keys as they were, including tab indentation. The server SHALL answer a refused rename with an error response of code `-32803` whose message states the reason, and with no edit.

#### Scenario: A key in page properties and block properties across files

- **WHEN** a client renames `type` to `kind` at a `type::` line in a copy of `tests/fixtures/lsp-rename-property-garden/before`, with `utf-8` or `utf-16` positions, and applies the edit
- **THEN** every file of the copy equals the file of the same name in `tests/fixtures/lsp-rename-property-garden/after`

#### Scenario: A built-in key

- **WHEN** a client renames at a `collapsed::` line, or renames `type` to `tags`
- **THEN** each answer is an error that names the built-in key, and the garden's files are unchanged

#### Scenario: A client that renames no files

- **WHEN** a client that advertises an empty `workspace.workspaceEdit` renames `type` to `kind`
- **THEN** the answer holds the text edits as `changes`

#### Scenario: An unsaved buffer

- **WHEN** a client opens a page, adds a `type::` line in a change with version 5 and renames `type` to `kind`
- **THEN** the edit for that page carries version 5 and replaces the key of the added line

### Requirement: Measure the server on a garden

`mise run lsp:perf <garden>` SHALL build the release binary, start `lsg lsp` on the garden and report: the time to load the garden; the median and 95th percentile response times of completion, definition, hover and references; the time from a `textDocument/didChange` to the answer to the next request; and the time, text edit count and file rename count of renaming the most-linked pages and the most-written property key. It SHALL state for each of the targets of [Issue #638 — Edit a Logseq garden in Neovim through a language server, lsg lsp](https://github.com/codekiln/logseq-gardener/issues/638) whether the measurement meets it. It SHALL change no file of the garden. With `--record` it SHALL write the results to the docs page `lsg/Ref/Language-Server/Performance`. `mise run ci` SHALL NOT run the task.

#### Scenario: Measure the fixture garden

- **WHEN** a developer runs `mise run lsp:perf tests/fixtures/lsp-garden`
- **THEN** the output lists each measurement with its target, the task exits with status 0, and `git status` shows no change in the fixture

### Requirement: Fold the outline in Neovim

The page `lsg/How-To/Edit-a-Logseq-Graph-in-Neovim` SHALL say that the plugin folds a page's outline by block and closes the blocks Logseq shows collapsed when a page opens, and how to turn that off. `mise run lsp:nvim-check` SHALL fail unless, with the plugin's defaults, closing the fold at a block's bullet hides that block's children and leaves the next top-level block visible.

#### Scenario: Fold a block in Neovim

- **WHEN** the task opens `pages/Recipes.md` with the plugin's defaults and closes the fold on the line `- Apple cake #[[multi word]] #sweet`
- **THEN** the lines of that block's children are inside the closed fold and the line `- Pear tart` is not

### Requirement: Folding ranges

For `textDocument/foldingRange` the server SHALL answer, from the open buffer's text or the indexed file, one range per block whose range spans more than one line, from the bullet's line to the block's last line that is not blank, and one range for page properties that span more than one line. Each range SHALL carry the block's first line as its collapsed text. A document the server has no text for SHALL get an empty list.

#### Scenario: A block with children

- **WHEN** a client asks for folding ranges of `pages/Recipes.md` in the LSP fixture garden
- **THEN** one range starts at the line `- Apple cake #[[multi word]] #sweet` and ends at the line before `- Pear tart`, with the collapsed text `Apple cake #[[multi word]] #sweet`

#### Scenario: A one-line block

- **WHEN** a document holds `- One\n- Two\n`
- **THEN** the answer holds no range

#### Scenario: An unsaved edit

- **WHEN** a client adds a child under a one-line block in its buffer without saving and asks for folding ranges
- **THEN** the answer holds a range for that block

### Requirement: Collapsed blocks as regions

The folding range of a block that writes `collapsed:: true` SHALL have the kind `region`, and so SHALL the folding range of each drawer, so a client can close what Logseq shows collapsed. Other folding ranges SHALL have no kind.

#### Scenario: A block Logseq shows collapsed

- **WHEN** a document holds `- Plan\n  collapsed:: true\n\t- Step\n- Open\n\t- Child\n`
- **THEN** the range at `- Plan` has the kind `region` and the range at `- Open` has no kind

#### Scenario: A drawer Logseq shows folded

- **WHEN** a document holds a block with a `:LOGBOOK:` drawer
- **THEN** the drawer's range has the kind `region` and the block's range has no kind

### Requirement: Document symbols

For `textDocument/documentSymbol` the server SHALL answer with the document's block tree as nested document symbols. A symbol's name SHALL be the block's first line with a heading's leading `#` marks removed, or `(empty block)` for a block with no text; its range SHALL be the block with its children; its selection range SHALL be the first line. A heading block SHALL have the kind `Namespace` and another block the kind `String`.

#### Scenario: The outline of a page

- **WHEN** a client asks for the document symbols of `pages/Recipes.md`
- **THEN** the top-level symbols are `Apple cake #[[multi word]] #sweet`, `Pear tart` and `Ideas`, and `Peel four [[Malus]] from the cellar.` is a child of the first

#### Scenario: A heading

- **WHEN** a document holds `- ## Plan\n\t- Step\n`
- **THEN** the symbol `Plan` has the kind `Namespace` and the child `Step` has the kind `String`

### Requirement: Workspace symbols

For `workspace/symbol` the server SHALL answer with at most 100 of the index's page search matches for the query, in rank order. Each symbol's name SHALL be the page title, its container name the alias that matched, if any, its kind `File` for a page and `Event` for a journal, and its location the start of the page's file.

#### Scenario: Search by alias

- **WHEN** a client sends `workspace/symbol` with the query `pomme`
- **THEN** the first symbol is `Fruit/Apple` with the container name `Pomme`, located at line 0 of `pages/Fruit___Apple.md`

### Requirement: Write a new block id from completion

When the server offers a block that writes no id, the item's text edit SHALL cover the text typed after `((` up to the cursor and write it back unchanged, so a client that previews the selected item in the line, as blink.cmp does, writes no id there. The item SHALL carry no `additionalTextEdits` and SHALL carry the command `lsg.writeBlockId` with the block's file, the block's offset, its first line, the new id, and a `reference` that names the document being completed, the offset after `((` and the typed text. This matches Logseq 0.10.15, which writes a block's `id::` only when a person chooses the block (`block-on-chosen-handler` in `src/main/frontend/handler/editor.cljs`).

#### Scenario: The item leaves the typed text

- **WHEN** a client completes `((cool` in `- See ((cool))` in `pages/Recipes.md`
- **THEN** the item for `Keeps for months in a cool cellar.` has a text edit that writes `cool` over `cool`, no `additionalTextEdits`, and the command `lsg.writeBlockId`

#### Scenario: A block in the same buffer

- **WHEN** a client completes `((cool` in `pages/Fruit___Apple.md` and picks `Keeps for months in a cool cellar.`
- **THEN** the item carries the command `lsg.writeBlockId` with a new id and no `additionalTextEdits`

### Requirement: Run the block id command

The `initialize` response SHALL list `lsg.writeBlockId` in `executeCommandProvider.commands`. For `workspace/executeCommand` with that command, the server SHALL send `workspace/applyEdit` with the id line, carrying the buffer's version when the file is open and `null` otherwise. When the argument holds a `reference`, the server SHALL also replace the typed text after `((` and the text after the cursor that completion replaced, such as the rest of the name and `))`, with the new id and `))`, and SHALL send the id line and the reference in one `workspace/applyEdit` labelled `Reference the block`. When the index refuses the id line, or the document no longer holds `((` and the typed text at the reference's offset, the server SHALL answer with an error, show the reason with `window/showMessage`, and send no edit.

#### Scenario: A closed file

- **WHEN** a client runs the command of the item for `Keeps for months in a cool cellar.` after completing `((cool` in `- See ((cool))` in `pages/Recipes.md`, and `pages/Fruit___Apple.md` is not open
- **THEN** the server sends one workspace edit that inserts the id line in `pages/Fruit___Apple.md` with version `null` and turns the line in `pages/Recipes.md` into `- See ((<id>))`

#### Scenario: The cursor inside the name

- **WHEN** the person accepts the item with the cursor in `- See ((coo|l))`
- **THEN** the line becomes `- See ((<id>))`, with no text of the name after the reference

#### Scenario: The same buffer

- **WHEN** a client runs the command of the item for that block after completing `((cool` at the end of `pages/Fruit___Apple.md`
- **THEN** one edit of `pages/Fruit___Apple.md` inserts `  id:: <id>` under the block and turns the last line into `- See ((<id>))`

#### Scenario: An open, unsaved buffer

- **WHEN** the file is open with unsaved edits above the block
- **THEN** the edit's range follows the buffer's text and carries the buffer's version

#### Scenario: The block changed

- **WHEN** the block's first line no longer matches the command's
- **THEN** the server answers with an error, shows the reason, and sends no edit

#### Scenario: The typed text changed

- **WHEN** the person replaced `((cool))` before the command ran
- **THEN** the server answers with an error, shows the reason, and sends no edit

### Requirement: Neovim writes a block id

`mise run lsp:nvim-check` SHALL complete `((` in a fixture page with the documented configuration, pick a block without an id in another file, apply the item's text edit, run its command, and fail unless that file gains the `id::` line and the buffer holds the reference.

#### Scenario: The check writes an id

- **WHEN** the task picks `Keeps for months in a cool cellar.` from `pages/Recipes.md`
- **THEN** `pages/Fruit___Apple.md` holds an `id::` line under that block, and the reference in `pages/Recipes.md` names the same id

### Requirement: Answer the journal command

The `initialize` response SHALL list `lsg.openJournal` in `executeCommandProvider.commands`. For `workspace/executeCommand` with that command, the server SHALL answer with the journal's `uri`, which is its file or the file Logseq would create, its `title` and whether the file `exists`. It SHALL create no file.

#### Scenario: A journal with a file

- **WHEN** a client runs `lsg.openJournal` with `2026-01-02` in the fixture garden
- **THEN** the answer holds the URI of `journals/2026_01_02.md`, the title `Jan 2nd, 2026` and `exists` true

#### Scenario: A journal without a file

- **WHEN** a client runs `lsg.openJournal` with `Jan 4th, 2026`
- **THEN** the answer holds the URI of `journals/2026_01_04.md` and `exists` false, and the garden holds no such file afterwards

### Requirement: Name the day of the journal command

`lsg.openJournal` SHALL read one optional string argument: `today`, `tomorrow` or `yesterday` in any letter case, by the local date, or a date in a format Logseq accepts. Without an argument the day SHALL be today. The server SHALL answer with an error for an argument that names no day.

#### Scenario: The words for a day

- **WHEN** a client runs `lsg.openJournal` with no argument, with `yesterday` and with `tomorrow`
- **THEN** the three answers name three days in a row, and the answer without an argument equals the answer for `today`

#### Scenario: An argument that names no day

- **WHEN** a client runs `lsg.openJournal` with `someday`
- **THEN** the server answers with an error and sends no `window/showDocument`

### Requirement: Show the journal in the editor

When the client supports `window/showDocument`, the server SHALL send that request for `lsg.openJournal` with the journal's `uri` and `takeFocus` set. For a client without that support it SHALL send no such request.

#### Scenario: A client that shows documents

- **WHEN** a client that supports `window/showDocument` runs `lsg.openJournal` with `2026-01-02`
- **THEN** the server sends `window/showDocument` with the URI of `journals/2026_01_02.md` and `takeFocus` true

#### Scenario: A client that shows no documents

- **WHEN** the client's capabilities leave out `window.showDocument.support`
- **THEN** the server answers with the `uri` and sends no `window/showDocument`

### Requirement: Neovim opens a day's journal

The page `lsg/How-To/Edit-a-Logseq-Graph-in-Neovim` SHALL give `:Lsg journal` and its keys. `mise run lsp:nvim-check` SHALL run `:Lsg journal` with the plugin and fail unless Neovim shows the journal of a date with a file, of a date without one, of today and of tomorrow, and creates no file.

#### Scenario: The check opens journals

- **WHEN** the task runs `:Lsg journal 2026-01-04` in the fixture garden
- **THEN** the current buffer is `journals/2026_01_04.md`, and the garden holds no such file

### Requirement: Inlay hints after block references

The `initialize` response SHALL advertise `inlayHintProvider`. For `textDocument/inlayHint` the server SHALL answer, from the index's hints for block references in the requested range, one hint per block reference and block embed: its position is the end of the reference, its label is the hint text and `paddingLeft` is true. The hints SHALL follow unsaved edits of the document and of the document that holds the referenced block. A document the server does not hold SHALL get an empty list.

#### Scenario: Read the capability

- **WHEN** a client reads the `initialize` response
- **THEN** `inlayHintProvider` is true

#### Scenario: A block reference

- **WHEN** a client asks for the inlay hints of `pages/Fruit___Pear.md` in the LSP fixture garden
- **THEN** the answer holds one hint, at the end of `((66f1a2b0-0000-4000-8000-000000000001))` on the line `- Compare with ((66f1a2b0-0000-4000-8000-000000000001)).`, with the label `An apple is red or green.`

#### Scenario: A block embed and a reference without a block

- **WHEN** a client asks for the inlay hints of `pages/Recipes.md`
- **THEN** the answer holds one hint, after `{{embed ((66f1a2b0-0000-4000-8000-000000000002))}}`, with the label `Store apart from [[Fruit/Pear]].`, and none for `((66f1a2b0-0000-4000-8000-00000000dead))`

#### Scenario: A requested range

- **WHEN** a client asks for the inlay hints of the lines before the reference in `pages/Fruit___Pear.md`
- **THEN** the answer is an empty list

#### Scenario: The referenced block changes in an unsaved buffer

- **WHEN** a client changes `An apple is red or green.` to `## An apple is gold.` in its buffer of `pages/Fruit___Apple.md` without saving and asks for the inlay hints of `pages/Fruit___Pear.md`
- **THEN** the label is `An apple is gold.`

### Requirement: Neovim shows a block reference's text

The page `lsg/How-To/Edit-a-Logseq-Graph-in-Neovim` SHALL say that the plugin shows a referenced block's text in place of the reference, with the reference's id on the cursor's line, and how to turn that off. `mise run lsp:nvim-check` SHALL fail unless, with the plugin's defaults, Neovim holds the hint of the referenced block's first line for the block embed in `pages/Recipes.md`.

#### Scenario: A hint in Neovim

- **WHEN** the task opens `pages/Recipes.md` with the plugin's defaults
- **THEN** `vim.lsp.inlay_hint.get()` holds one hint, on the line of `{{embed ((66f1a2b0-0000-4000-8000-000000000002))}}`, with the label `Store apart from [[Fruit/Pear]].`

### Requirement: Copy a reference to the block at a position

The `initialize` response SHALL list `lsg.blockReference` in `executeCommandProvider.commands`. The command's one argument SHALL hold `textDocument` and either `position` or `range`. For `workspace/executeCommand` with a position, the server SHALL answer, from the index's reference to the block at that position, with `id`, `reference` as `((id))`, `embed` as `{{embed ((id))}}` and `wroteId`.

With a range, the server SHALL take every block that has a line of its own in the range, in the order of the page, as Logseq 0.10.15's "Copy block refs" and "Copy block embeds" take the blocks of a selection ([`copy-block-refs` and `copy-block-embeds` in `editor.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/editor.cljs#L1016-L1064)). It SHALL answer with `ids`, the id of each block; `reference`, one `- ((id))` line for each block, indented with a tab for each level below the first and joined by a blank line; `embed`, one `{{embed ((id))}}` line for each block, joined by a blank line; and `wroteIds`, the number of id lines it wrote. It SHALL count levels as Logseq does: a block before the selection's first top-level block counts from the first block's level, which drops to the level of any shallower block among them, and every other block keeps its own depth. The command copies references to blocks and decides no page that lsg knows, offers, shows or publishes, so the page cases of the Logseq parity rule do not apply.

#### Scenario: Read the capability

- **WHEN** a client reads the `initialize` response
- **THEN** `executeCommandProvider.commands` holds `lsg.blockReference`

#### Scenario: A block that writes an id

- **WHEN** a client runs `lsg.blockReference` at `An apple is red or green.` in `pages/Fruit___Apple.md` of the LSP fixture garden
- **THEN** the answer holds the `reference` `((66f1a2b0-0000-4000-8000-000000000001))`, `wroteId` is false and the server sends no `workspace/applyEdit`

#### Scenario: A range of blocks

- **WHEN** a client runs `lsg.blockReference` on a range from `- An apple` to the `id::` line of `Store apart from [[Fruit/Pear]].` in `pages/Fruit___Apple.md`
- **THEN** the answer's `reference` is `- ((<red>))`, a blank line, `- ((<new>))`, a blank line and a tab before `- ((<store>))`, its `embed` holds the three embeds joined the same way, and one edit writes the new id under `- Keeps for months in a cool cellar.`

### Requirement: Write the id of a referenced block without one

For a block that writes no id, the server SHALL send `workspace/applyEdit` with the id line before it answers `lsg.blockReference`, carrying the buffer's version when the document is open, and `wroteId` SHALL be true. For a range, the server SHALL write the id line of every block of the range that has none in one `workspace/applyEdit`. The command SHALL follow unsaved edits of the document.

#### Scenario: A block without an id in an open buffer

- **WHEN** a client has `pages/Fruit___Apple.md` open at version 7 and runs the command at `Keeps for months in a cool cellar.`
- **THEN** the server sends `workspace/applyEdit` for version 7 that inserts `  id:: <id>` on the line after the block's first line, and answers with `((<id>))` and `wroteId` true

#### Scenario: The same block again

- **WHEN** the buffer holds the new id line and the client runs the command on that block again
- **THEN** the answer holds the same id, `wroteId` is false and the server sends no second edit

#### Scenario: A nested block in a file that is not open

- **WHEN** a client that uses UTF-16 positions runs the command after the `🍎` of `Café 🍎 notes` in `pages/Recipes.md`
- **THEN** the edit carries no version and inserts `\t  id:: <id>` after that block's line

### Requirement: Positions without a block reference

For a position or range the index refuses, a document outside the garden or a missing argument, the server SHALL answer `lsg.blockReference` with an error and send no `workspace/applyEdit`. For a position or range the index refuses, it SHALL also send a `window/showMessage` warning that holds the reason.

#### Scenario: The page properties

- **WHEN** a client runs the command on the `alias::` line at the top of `pages/Fruit___Apple.md`
- **THEN** the answer is an error, and a `window/showMessage` warning says that the cursor is in no block

#### Scenario: A range in the page properties

- **WHEN** a client runs the command on a range from `alias::` to `tags::` in `pages/Fruit___Apple.md`
- **THEN** the answer is an error that says the range holds no block, and the server sends no edit

### Requirement: Neovim copies a block reference

The page `lsg/How-To/Edit-a-Logseq-Graph-in-Neovim` SHALL give `:Lsg ref` and `:Lsg embed` and their keys, which run `lsg.blockReference` at the cursor, or on the lines of a visual selection or a line range, and put the reference, or the embed, in the unnamed register and the system clipboard. For a range, the unnamed register SHALL hold the references as whole lines and the embeds as characters. `mise run lsp:nvim-check` SHALL run them with the plugin and fail unless `:Lsg ref` copies a reference, the buffer gains the id line, a second run copies the same reference, `:Lsg embed` copies the embed, and `\yr` on a visual selection of two blocks copies both references as whole lines and writes the missing id.

#### Scenario: A block without an id in Neovim

- **WHEN** the task runs `:Lsg ref` on `- Pear tart` in `pages/Recipes.md`
- **THEN** the unnamed register holds `((<id>))` and the buffer holds `  id:: <id>` after `  type:: recipe`

#### Scenario: A visual selection in Neovim

- **WHEN** the task selects `- Pear tart` and its child `- {{embed [[Fruit/Pear]]}}` with `V` and types `\yr`
- **THEN** the unnamed register holds `- ((<tart>))`, a blank line and a tab before `- ((<new>))`, linewise, and the child gains `id:: <new>`

### Requirement: Offer to create the file of a page

The `initialize` response SHALL hold `codeActionProvider` with the kind `refactor`. For `textDocument/codeAction`, the server SHALL answer with one action of the kind `refactor` for each page the index lists as without a file in the requested range, titled `Create the page <name>`, or `Create the journal <title>` for a journal. The request SHALL follow unsaved edits of the document.

#### Scenario: Read the capability

- **WHEN** a client reads the `initialize` response
- **THEN** `codeActionProvider.codeActionKinds` holds `refactor`

#### Scenario: A link to a page without a file

- **WHEN** a client asks for code actions with the cursor in `[[Fruit/Quince]]` in `pages/Recipes.md` of the LSP fixture garden
- **THEN** the answer holds one action, titled `Create the page Fruit/Quince`

#### Scenario: A link to a page with a file

- **WHEN** a client asks with the cursor in `[[Malus]]` in `pages/Recipes.md`
- **THEN** the answer is empty

#### Scenario: A whole page

- **WHEN** a client asks for the whole of `pages/Recipes.md`
- **THEN** the answer holds the actions for `Category`, `sweet` and `Fruit/Quince`, in that order

#### Scenario: A date typed in an unsaved buffer

- **WHEN** a client that uses UTF-16 positions types `[[2026-01-04]]` after `🍎` in an open buffer and asks with the cursor in the date
- **THEN** the answer holds one action, titled `Create the journal Jan 4th, 2026`, for `journals/2026_01_04.md`

### Requirement: The action's edit creates the file with one empty bullet

Each action SHALL carry a workspace edit with two document changes in this order: a `create` of the file Logseq would create, with `ignoreIfExists` true and `overwrite` false, and a text edit with a null version that inserts `-` at the start of that file. For a journal of today or a later day in a garden whose `:default-templates {:journals "<name>"}` names a template, the text edit SHALL insert the blocks `lsg.openJournal` writes for that journal in place of `-`. The server SHALL write no file.

#### Scenario: Apply the edit

- **WHEN** a client applies the edit of `Create the page Fruit/Quince` and reports the new file
- **THEN** `pages/Fruit___Quince.md` holds `-`, and a second request on the same link answers with no action

#### Scenario: An empty file at the path

- **WHEN** `pages/Fruit___Quince.md` exists and is empty, and a client applies the edit
- **THEN** the file holds `-`

#### Scenario: A later day's journal in a garden with a journal template

- **GIVEN** the setting names `Daily`, whose child block writes `\t- Notes for <% current page %>`
- **WHEN** a client applies the edit of `Create the journal Jan 4th, 2999`
- **THEN** `journals/2999_01_04.md` holds `- Notes for [[Jan 4th, 2999]]` and the template's other blocks

#### Scenario: An earlier day's journal in a garden with a journal template

- **GIVEN** the setting names `Daily`
- **WHEN** a client applies the edit of `Create the journal Jan 4th, 2026`
- **THEN** `journals/2026_01_04.md` holds `-`

### Requirement: Requests that get no action

The server SHALL answer `textDocument/codeAction` with no action that creates a file for a client that does not list `create` in `workspace.workspaceEdit.resourceOperations`, and with no action of a kind that the request's `only` list leaves out. It SHALL answer with an empty list for a document outside the garden, and with no action for a page when a file that holds text is at the path Logseq would create.

#### Scenario: An editor that creates no files

- **WHEN** a client that lists only `rename` and `delete` asks for the whole of `pages/Recipes.md`
- **THEN** the answer is empty

#### Scenario: A request for quick fixes

- **WHEN** a client asks with `only` set to `quickfix`
- **THEN** the answer is empty, and with `only` set to `refactor` it holds the actions

#### Scenario: A file the server has not read

- **WHEN** another program writes text to `pages/Fruit___Quince.md` and the client asks before it reports the change
- **THEN** the answer on `[[Fruit/Quince]]` is empty

### Requirement: Neovim creates the file of a linked page

The page `lsg/How-To/Edit-a-Logseq-Graph-in-Neovim` SHALL say how to open the code action menu on a link to a page without a file and that `:wall` writes the new file. `mise run lsp:nvim-check` SHALL run `vim.lsp.buf.code_action` with the documented configuration and fail unless the new file's buffer holds `-`, the cursor's buffer stays the same, `:wall` writes the file and the server then offers no action on the link.

#### Scenario: A link in Neovim

- **WHEN** the task applies the code action on `[[Fruit/Quince]]` in `pages/Recipes.md` and runs `:wall`
- **THEN** `pages/Fruit___Quince.md` holds `-` and the current buffer is still `pages/Recipes.md`

### Requirement: Offer to turn a block into a page

The `initialize` response SHALL list `refactor.extract` among `codeActionProvider.codeActionKinds`. For `textDocument/codeAction`, when the index plans turning the block at the requested range into a page, the server SHALL answer with one action of the kind `refactor.extract`, titled `Turn into the page <name>`, or `Turn into the journal <title>` for a journal, after the actions that create a page's file. The request SHALL follow unsaved edits of the document.

#### Scenario: Read the capability

- **WHEN** a client reads the `initialize` response
- **THEN** `codeActionProvider.codeActionKinds` holds `refactor` and `refactor.extract`

#### Scenario: A block with nested blocks

- **WHEN** a client asks for code actions with the cursor in `Pear tart` in `pages/Recipes.md` of the LSP fixture garden
- **THEN** the answer holds one action, titled `Turn into the page Pear tart`, of the kind `refactor.extract`

#### Scenario: A cursor on the block's property line

- **WHEN** a client asks with the cursor in `type:: recipe` under `- Pear tart`
- **THEN** the answer holds the same action

#### Scenario: Blocks that offer nothing

- **WHEN** a client asks with the cursor in `Apple cake`, whose first line holds tags, in a block without nested blocks, and in a nested block of `- Pear tart`
- **THEN** each answer is empty

#### Scenario: A block that is one link to a page without a file

- **WHEN** an unsaved buffer holds `- [[Fruit/Quince]]` with a nested block and a client asks with the cursor in the link
- **THEN** the answer holds `Create the page Fruit/Quince` and then `Turn into the page Fruit/Quince`

### Requirement: The action's edit moves the nested blocks to the new page

The action SHALL carry a workspace edit with three document changes in this order: a `create` of the file Logseq would create, with `ignoreIfExists` true and `overwrite` false; a text edit with a null version that inserts the new file's text at the start of that file; and a text edit with a null version that applies the plan's edits to the requested document, in the position encoding the client negotiated. The server SHALL write no file.

#### Scenario: Apply the edit

- **WHEN** a client applies the edit of `Turn into the page Pear tart` and reports both files
- **THEN** `pages/Pear tart.md` holds `- {{embed [[Fruit/Pear]]}}` and `- First made on [[Jan 2nd, 2026]], again on [[2026-01-03]].`, `pages/Recipes.md` holds `- [[Pear tart]]` with `type:: recipe` and then `- Ideas`, and a second request on the block answers with no action

#### Scenario: A collapsed block typed in an unsaved buffer

- **WHEN** a client that uses UTF-16 positions types `- TODO 🍎 Café plans` with `collapsed:: true` and nested blocks in an open buffer and asks with the cursor in `Café plans`
- **THEN** the action is titled `Turn into the page 🍎 Café plans`, and its edits to the buffer replace `🍎 Café plans` with `[[🍎 Café plans]]`, remove the `collapsed:: true` line and remove the nested blocks, with ranges in UTF-16 positions

### Requirement: Requests that turn no block into a page

The server SHALL answer with no action that turns a block into a page for a client that does not list `create` in `workspace.workspaceEdit.resourceOperations`, for a request whose `only` list holds neither `refactor.extract` nor a kind above it, and when a file that holds text is at the path Logseq would create. An `only` entry SHALL take a kind when it names that kind or a kind above it, so `refactor` takes `refactor.extract`, and `refactor.extract` takes no action of the kind `refactor`.

#### Scenario: The only list

- **WHEN** a client asks on `Pear tart` with `only` set to `refactor`, and then to `refactor.extract`
- **THEN** each answer holds `Turn into the page Pear tart`, and with `only` set to `quickfix`, `refactor.inline` or `refactor.extract.function` the answer is empty

#### Scenario: An editor that creates no files

- **WHEN** a client that lists only `rename` and `delete` asks on `Pear tart`
- **THEN** the answer is empty

#### Scenario: A file the server has not read

- **WHEN** another program writes text to `pages/Pear tart.md` and the client asks before it reports the change
- **THEN** the answer on `Pear tart` is empty

### Requirement: Neovim turns a block into a page

The page `lsg/How-To/Edit-a-Logseq-Graph-in-Neovim` SHALL say how to open the code action menu on a block with nested blocks, what the action changes and that `:wall` writes both files. `mise run lsp:nvim-check` SHALL run `vim.lsp.buf.code_action` with the documented configuration on `- Pear tart` and fail unless the new file's buffer holds the nested blocks, the block's line reads `- [[Pear tart]]`, the nested blocks are gone from the page and `:wall` writes the new file.

#### Scenario: A block in Neovim

- **WHEN** the task applies the code action on `- Pear tart` in `pages/Recipes.md` and runs `:wall`
- **THEN** `pages/Pear tart.md` holds the two nested blocks at the top level and the line in `pages/Recipes.md` reads `- [[Pear tart]]`

### Requirement: Ask the client to fetch inlay hints again

After each change to the index, the server SHALL compare the inlay hints of every open document with the hints that document had after the change before. When the hints of an open document differ, and the change was no `textDocument/didOpen` or `textDocument/didChange` of that document, the server SHALL send one `workspace/inlayHint/refresh` request. The server SHALL send the request only to a client whose `initialize` request announces `workspace.inlayHint.refreshSupport`.

#### Scenario: The referenced block changes in another buffer

- **WHEN** a client has `pages/Fruit___Pear.md` and `pages/Fruit___Apple.md` of the LSP fixture garden open and changes `An apple is red or green.` to `An apple is gold.` in `pages/Fruit___Apple.md`
- **THEN** the server sends one `workspace/inlayHint/refresh`, and the inlay hint of `pages/Fruit___Pear.md` has the label `An apple is gold.`

#### Scenario: An edit that changes no hint

- **WHEN** the client then changes `Keeps for months in a cool cellar.`, a block that no open document references
- **THEN** the server sends no request

#### Scenario: A buffer closes without saving

- **WHEN** the client closes `pages/Fruit___Apple.md` with the unsaved change to the referenced block
- **THEN** the server sends one `workspace/inlayHint/refresh`, and the label is `An apple is red or green.` again

#### Scenario: An edit of the document that shows the hint

- **WHEN** a client with only `pages/Fruit___Pear.md` open adds a block embed to it
- **THEN** the server sends no request

#### Scenario: The referenced block changes on disk

- **WHEN** a client has `pages/Fruit___Pear.md` open, `pages/Fruit___Apple.md` changes on disk so that the referenced block reads `An apple is gold.`, and the client reports the change
- **THEN** the server sends one `workspace/inlayHint/refresh`

#### Scenario: A client without refresh support

- **WHEN** a client that does not announce `workspace.inlayHint.refreshSupport` changes the referenced block in another buffer
- **THEN** the server sends no request, and a request for the inlay hints of `pages/Fruit___Pear.md` gets the new label

### Requirement: Neovim shows a referenced block's new text

`mise run lsp:nvim-check` SHALL change the referenced block of the block embed in `pages/Recipes.md` in a buffer of `pages/Fruit___Apple.md`, and fail unless Neovim then holds the hint of the block's new first line for `pages/Recipes.md`.

#### Scenario: A hint follows a change in another buffer

- **WHEN** the task changes `Store apart from [[Fruit/Pear]].` to `Store in the dark.` in its buffer of `pages/Fruit___Apple.md`
- **THEN** `vim.lsp.inlay_hint.get()` for `pages/Recipes.md` holds one hint with the label `Store in the dark.`

### Requirement: Watch the assets folder

When the client supports dynamic registration of `workspace/didChangeWatchedFiles`, the server SHALL also register a watcher for `assets/**` beneath the garden root. Otherwise the server SHALL also watch the garden's `assets/` folder itself when the folder exists as the server starts.

#### Scenario: Read the registered watchers

- **WHEN** a client that supports dynamic registration reads the server's `client/registerCapability` request
- **THEN** the watchers hold the patterns `**/*.md`, `logseq/config.edn` and `assets/**`

### Requirement: Keep the warnings about asset files current

When a path beneath `assets/` is created, changed or deleted, the server SHALL compute again the problems of each open document and of each document it has published a non-empty list for, and SHALL send the new list for each document whose list changed.

#### Scenario: A missing asset file in an open page

- **WHEN** a client opens a page that holds `![photo](../assets/photo.png)` and `assets/photo.png` does not exist
- **THEN** it receives one diagnostic for the page with that image as its range, severity 2, the code `missing-asset` and the message `The asset file assets/photo.png does not exist`

#### Scenario: The file appears

- **WHEN** an open page shows a warning for `assets/photo.png`, another program writes that file and the client sends `workspace/didChangeWatchedFiles` for it
- **THEN** the client receives an empty list of diagnostics for the page

#### Scenario: A linked file is deleted

- **WHEN** an open page holds `![kept](../assets/kept.png)` without a warning, another program deletes that file and the client sends `workspace/didChangeWatchedFiles` for it
- **THEN** the client receives a warning for that image

#### Scenario: A linked file changes

- **WHEN** another program writes new contents to an asset file that an open page links to
- **THEN** the server sends no diagnostics

#### Scenario: The server watches by itself

- **WHEN** the client does not support dynamic registration, an open page shows a warning for `assets/photo.png` and another program writes that file
- **THEN** the client receives an empty list of diagnostics for the page within five seconds

### Requirement: Show the asset warning in the documented Neovim setup

The page `lsg/How-To/Edit-a-Logseq-Graph-in-Neovim` SHALL list the warning for a link to an asset file that does not exist among the problems the server marks. `mise run lsp:nvim-check` SHALL add an image whose file is missing to a fixture page with the documented configuration, and SHALL fail unless Neovim holds a warning with the code `missing-asset` on that line and the warning goes away after the file is written.

#### Scenario: Run the Neovim check

- **WHEN** a developer runs `mise run lsp:nvim-check`
- **THEN** the task prints the warning's message and that it went away when the file appeared

### Requirement: Answer completion in a link to an asset file

For `textDocument/completion` in an asset file context, the server SHALL answer with the index's asset file candidates, read from `assets/` for that request. Each item SHALL carry the path as its `label`, the kind `File`, the `detail` `asset file`, the typed text as `filterText`, and a `textEdit` that replaces the context's range with the candidate's inserted text. The limit, `sortText` and `isIncomplete` SHALL be those of every completion answer.

#### Scenario: The files after the folder

- **WHEN** `assets/` holds `photo.png`, `Papers/paper one.pdf`, `Papers/paper one.pdf.dvc` and `.gitignore`, and a client asks for completion at the end of `- ![photo](../assets/`
- **THEN** the items are `Papers/paper one.pdf` and `photo.png`, and `isIncomplete` is true

#### Scenario: A chosen file closes the link

- **WHEN** a buffer holds `- ![photo](../assets/pho` with the cursor at its end and the client applies the text edit of the item `photo.png`
- **THEN** the line is `- ![photo](../assets/photo.png)`

#### Scenario: A closing parenthesis and a name with a space

- **WHEN** a buffer holds `- See [paper](assets/paper.pdf) today` with the cursor after `pap` and the client applies the text edit of the item `Papers/paper one.pdf`
- **THEN** the line is `- See [paper](assets/Papers/paper%20one.pdf) today`

#### Scenario: A file written after the server started

- **WHEN** another program writes `assets/chart.svg` and a client then asks for completion at the end of `- ![chart](../assets/ch`
- **THEN** the items hold `chart.svg`

#### Scenario: Another destination

- **WHEN** a client asks for completion at the end of `- [site](https://example.com/assets/` and of `- [note](../pages/`
- **THEN** both answers are empty

### Requirement: Show asset file completion in the documented Neovim setup

The page `lsg/How-To/Edit-a-Logseq-Graph-in-Neovim` SHALL list `](../assets/` among the texts that open the completion menu. `mise run lsp:nvim-check` SHALL ask for completion after `- ![photo](../assets/pho` in a fixture page with the documented configuration, and SHALL fail unless the first item is a file of the garden's `assets/` folder and its text edit completes the link.

#### Scenario: Run the Neovim check

- **WHEN** a developer runs `mise run lsp:nvim-check`
- **THEN** the task prints the completed link

### Requirement: A rename that merges two pages deletes the renamed page's file

For a plan that merges two pages, the `WorkspaceEdit` SHALL hold one `DeleteFile` operation for the renamed page's file, with `ignoreIfNotExists` true, and no text edit for that file. The text edit that adds the blocks to the other page SHALL carry the version of an open buffer of that page, and SHALL count positions in that buffer's text. The server SHALL answer with an error that names `workspace.workspaceEdit.resourceOperations` and `delete` when the plan deletes a file and the client does not list `delete` there.

#### Scenario: Merge a page into an open page

- **WHEN** a client opens `pages/Fruitcake.md` in a copy of `tests/fixtures/lsp-rename-garden/before`, renames `Fruit` to `fruitcake` with `utf-8` or `utf-16` positions and applies the edit
- **THEN** the edit holds one `delete` of `pages/Fruit.md` and no file rename, the edit of `pages/Fruitcake.md` carries version 1, `pages/Fruitcake.md` ends with the blocks of `Fruit` after a block that holds `alias:: Produce, [[Obst]]` and `tags:: [[Food]]`, `pages/Recipes.md` writes `[[Fruitcake]]` and `#Fruitcake`, and `pages/Fruit___Apple.md` keeps its file name

#### Scenario: A client that deletes no files

- **WHEN** a client that lists `create` and `rename` and no `delete` resource operation renames `Fruit` to `Fruitcake`, and then the name `Food`, which no file answers to, to `fruitcake`
- **THEN** the first answer is an error that names `delete`, the second is an edit with text edits only, and the garden's files are unchanged

### Requirement: Neovim merges two pages

`mise run lsp:nvim-check` SHALL rename the page of `pages/multi word.md` in its copy of the fixture garden to `pear tart` with `vim.lsp.buf.rename`, and SHALL fail unless `pages/multi word.md` is gone, the window shows `pages/Pear tart.md` and, after `:wall`, `pages/Pear tart.md` holds the block of `multi word` and `pages/Recipes.md` writes `#[[Pear tart]]`.

#### Scenario: The check merges two pages

- **WHEN** a developer runs `mise run lsp:nvim-check`
- **THEN** the output reports the merge and the page it showed, and the task exits with status 0

### Requirement: Show the page that received the blocks after a merge

When the server answers `textDocument/rename` with a merge, the request names the document of the renamed page, and the client supports `window/showDocument`, the server SHALL send `window/showDocument` with the `uri` of the page that received the blocks and `takeFocus` set. A rename that merges nothing, a merge asked for from another document and a client without `window/showDocument` support SHALL get no such request.

#### Scenario: The editor deletes the file and closes the document

- **WHEN** a client opens `pages/Fruit.md` in a copy of `tests/fixtures/lsp-rename-garden/before`, renames the page to `fruitcake` from that document, applies the edit and closes the document
- **THEN** the server sends one `window/showDocument` with the URI of `pages/Fruitcake.md` and `takeFocus` true

#### Scenario: A rename that shows no page

- **WHEN** a client merges `Fruit` into `Fruitcake` from a link in `pages/Recipes.md`, or renames the page of `pages/Fruit.md` to `Produce Aisle` from that document, or merges from that document without `window.showDocument.support`
- **THEN** the server sends no `window/showDocument`

### Requirement: Show the merged page once the renamed page's file is gone

The server SHALL send the `window/showDocument` of a merge once, when the renamed page's file no longer exists and the client closes that page's document or reports the file as deleted, within 60 seconds of the answer to the rename.

#### Scenario: The request waits for the deleted file

- **WHEN** a client renames the page of `pages/Fruit.md` to `fruitcake` from that document, applies the edit, closes the document and then reports `pages/Fruit.md` as deleted
- **THEN** the server sends no `window/showDocument` before the edit is applied, one after the document closes, and none for the report of the deleted file

#### Scenario: The editor closes the document before it deletes the file

- **WHEN** a client renames the page of `pages/Fruit.md` to `Fruitcake` from that document, closes the document, applies the edit and reports `pages/Fruit.md` as deleted
- **THEN** the server sends no `window/showDocument` when the document closes, and one with the URI of `pages/Fruitcake.md` after the report

### Requirement: Offer to add nested blocks to a page that has a file

For `textDocument/codeAction`, when the index plans adding the nested blocks of the block at the requested range to a page that has a file, the server SHALL answer with one action of the kind `refactor.extract`, titled `Add to the page <title>`, or `Add to the journal <title>` for a journal. The `only` list of the request SHALL take the action as it takes any action of that kind.

#### Scenario: A block that is one link to a page with a file

- **WHEN** a client asks for code actions with the cursor in `[[Fruit/Pear]]` in `pages/Fruit.md` of the LSP fixture garden, a block with the nested block `- also called [[Pyrus]]`
- **THEN** the answer holds one action, titled `Add to the page Fruit/Pear`, of the kind `refactor.extract`, whose edit inserts `- also called [[Pyrus]]` and a line break at the end of `pages/Fruit___Pear.md` and removes the nested block from `pages/Fruit.md`

#### Scenario: A block that names its own page

- **WHEN** an open buffer of `pages/Fruit.md` holds `- Fruit` with a nested block and a client asks with the cursor in `Fruit`
- **THEN** the answer is empty

#### Scenario: The only list

- **WHEN** a client asks on the same block with `only` set to `refactor`, and then to `refactor.extract`
- **THEN** each answer holds `Add to the page Fruit/Pear`

### Requirement: The action's edit adds the nested blocks to the page's file

The action SHALL carry a workspace edit with two document changes in this order: a text edit with a null version that applies the plan's edit to the page's file, and a text edit with a null version that applies the plan's edits to the requested document, both in the position encoding the client negotiated. The request SHALL follow unsaved edits of both documents. The server SHALL write no file.

#### Scenario: Apply the edit

- **WHEN** a client applies the edit of `Add to the page Fruit/Pear` and reports both files
- **THEN** `pages/Fruit___Pear.md` holds its earlier text and then `- also called [[Pyrus]]`, `pages/Fruit.md` holds `- [[Fruit/Pear]]` and then `- #recipes that use fruit are on [[Recipes]].`, and a second request on the block answers with no action

#### Scenario: Unsaved edits of both documents

- **WHEN** a client that uses UTF-16 positions types `- TODO fruit` with `collapsed:: true` and the nested block `- 🍎 Café` in an open buffer of `pages/Recipes.md`, types `- 🍐 unsaved` with no line break after it at the end of an open buffer of `pages/Fruit.md`, and asks with the cursor in `fruit`
- **THEN** the action is titled `Add to the page Fruit`, its first change inserts a line break and `- 🍎 Café` after `- 🍐 unsaved` with a range in UTF-16 positions, and its second change holds three edits, the first of which writes `[[fruit]]`

### Requirement: Neovim adds nested blocks to a page that has a file

The page `lsg/How-To/Edit-a-Logseq-Graph-in-Neovim` SHALL say that the code action menu offers `Add to the page <title>` on a block named after a page that has a file, and where the nested blocks go. `mise run lsp:nvim-check` SHALL run `vim.lsp.buf.code_action` with the documented configuration on `- [[Fruit/Pear]]` in `pages/Fruit.md` and check the result.

#### Scenario: Run the check

- **WHEN** a contributor runs `mise run lsp:nvim-check`
- **THEN** the task fails unless the buffer of `pages/Fruit___Pear.md` ends with the nested block, the nested block is gone from `pages/Fruit.md` and `:wall` writes the nested block to `pages/Fruit___Pear.md`

### Requirement: Move a block to its next task state

The `initialize` response SHALL list `lsg.cycleTask` in `executeCommandProvider.commands`. The command's one argument SHALL hold `textDocument` and either `position` or `range`. For `workspace/executeCommand` with a `position`, the server SHALL send `workspace/applyEdit` with the index's replacement for the block at that position, labelled with the title, and SHALL answer with `from`, `to` and `title`. The title SHALL be `Mark as <marker>`, or `Remove the DONE marker`.

#### Scenario: Read the capability

- **WHEN** a client reads the `initialize` response
- **THEN** `executeCommandProvider.commands` holds `lsg.cycleTask`

#### Scenario: A block in a file that is not open

- **WHEN** a client runs `lsg.cycleTask` on `- Pear tart` in `pages/Recipes.md` of a copy of the LSP fixture garden that sets `:preferred-workflow :todo` and `:feature/enable-timetracking? false`, applies the edit and reports the file, four times
- **THEN** the answers hold the titles `Mark as TODO`, `Mark as DOING`, `Mark as DONE` and `Remove the DONE marker`, each edit has a null version, and the file ends as it began

### Requirement: The task edit follows the open buffer

The edit of `lsg.cycleTask` SHALL carry the buffer's version when the document is open, SHALL follow unsaved edits of the document and SHALL use the position encoding the client negotiated.

#### Scenario: A heading block typed in an unsaved buffer

- **WHEN** a client that uses UTF-16 positions types `- ## 🍎 Café plans` in an open buffer of `pages/Recipes.md` at version 4 and runs the command with the cursor in `Café plans`
- **THEN** the edit carries version 4 and inserts `TODO ` at character 6 of that line

### Requirement: Refuse a task step with a reason

For a position the index refuses, a document outside the garden or a missing argument, the server SHALL answer `lsg.cycleTask` with an error and send no `workspace/applyEdit`. For a position the index refuses, it SHALL also send a `window/showMessage` warning that holds the reason.

#### Scenario: A garden that tracks time

- **WHEN** a client runs the command on `- TODO Pear tart` in a garden that leaves time tracking on
- **THEN** the server sends an edit that writes `DOING` and a logbook, and sends no warning

#### Scenario: The page properties

- **WHEN** a client runs the command with the cursor in the page properties of `pages/Recipes.md`
- **THEN** the server answers with an error and sends a warning that says the cursor is in no block

### Requirement: Neovim moves a block to its next task state

The page `lsg/How-To/Edit-a-Logseq-Graph-in-Neovim` SHALL give `:Lsg task` and its key, which run `lsg.cycleTask` at the cursor, and SHALL say which markers the cycle writes, which clock lines it writes, and when the server changes nothing. `mise run lsp:nvim-check` SHALL run `:Lsg task` with the plugin on `- Ideas` in the fixture garden, which tracks time, and fail unless the line reads `- LATER Ideas`, a second run writes `- NOW Ideas` with a logbook that holds an open clock line, and a third run writes `- DONE Ideas` and closes that line.

#### Scenario: Run the check

- **WHEN** a contributor runs `mise run lsp:nvim-check`
- **THEN** the output reports that `:Lsg task` wrote `- LATER Ideas`, then `NOW` with an open clock line, then `DONE` with the closed line, and the task exits with status 0

### Requirement: Move every block of a range to its next task state

For `lsg.cycleTask` with a `range`, the server SHALL send one `workspace/applyEdit` that holds the index's replacements for each block of the range that changes, labelled with the plan's title. The edit SHALL carry the buffer's version when the document is open and SHALL use the position encoding the client negotiated. The server SHALL answer with `steps`, which holds `from`, `to` and `title` for each of those blocks, and with `title`.

#### Scenario: A range in an unsaved buffer

- **WHEN** a client that uses UTF-16 positions types `- TODO Plan 🍎` with the nested blocks `- DOING Sow`, an empty bullet, `- DONE Reap` and `- Rest` in an open buffer of `pages/Recipes.md` at version 2 of a garden without time tracking, and runs the command with a range from that line to the start of the line after `- Rest`
- **THEN** the server sends one edit request that carries version 2, holds four replacements and is labelled `Move 4 blocks to their next task state`, and the answer holds four steps

#### Scenario: A range in a file that is not open

- **WHEN** a client runs the command with a range inside the property line of `- Pear tart` in a garden whose workflow starts with `TODO`
- **THEN** the edit has a null version and writes `TODO ` before `Pear tart`, and the answer's title is `Mark as TODO`

### Requirement: Check or uncheck a task

The `initialize` response SHALL list `lsg.toggleTaskDone` in `executeCommandProvider.commands`. The command SHALL take the argument `lsg.cycleTask` takes, SHALL send its edit as `lsg.cycleTask` does, with the index's plan for a click on a task's checkbox in place of the next task state, and SHALL answer as `lsg.cycleTask` does. For a position or a range the index refuses, the server SHALL answer with an error, send no `workspace/applyEdit` and send a `window/showMessage` warning that holds the reason.

#### Scenario: Read the capability

- **WHEN** a client reads the `initialize` response
- **THEN** `executeCommandProvider.commands` holds `lsg.toggleTaskDone`

#### Scenario: A TODO in a file that is not open

- **WHEN** a client runs `lsg.toggleTaskDone` twice on `- TODO Pear tart` in `pages/Recipes.md` of a garden that starts tasks with `TODO`, applying each edit
- **THEN** the answers hold the titles `Mark as DONE` and `Mark as TODO`, and the file ends as it began

#### Scenario: A range in an unsaved buffer

- **WHEN** a client that uses UTF-16 positions types `- TODO Plan 🍎` with the nested blocks `- DONE Sow`, `- Rest` and `- LATER Reap` in an open buffer at version 2, and runs the command on a range over them
- **THEN** the server sends one edit that carries version 2, holds two replacements and is labelled `Mark 2 blocks as DONE`

#### Scenario: A CANCELED task

- **WHEN** a client runs the command on `- CANCELED Pie`
- **THEN** the server answers with an error and sends a warning that says the block is no task with a checkbox

### Requirement: Say which blocks of a range stay as they are

For a range the index refuses, the server SHALL answer with an error, send a `window/showMessage` warning that holds the reason and send no `workspace/applyEdit`. An argument with neither `position` nor `range` SHALL get an error.

#### Scenario: A garden that tracks time

- **WHEN** a client runs the command on a range that covers `- TODO Sow`, `- DOING Reap` with an open clock line, and `- Ideas` in a garden that leaves time tracking on
- **THEN** the answer holds three steps, the edit holds five replacements, and the server sends no warning

#### Scenario: A range without a block that changes

- **WHEN** a client runs the command on a range that covers the page properties of `pages/Recipes.md`
- **THEN** the server answers with an error that says no block in the range holds text to mark, and sends no edit

### Requirement: Neovim moves the blocks of a range

`:Lsg task` SHALL take a line range and run `lsg.cycleTask` with a range from the start of its first line to the start of the line after its last, and the plugin's task key SHALL do the same in visual mode. `mise run lsp:nvim-check` SHALL run `:Lsg task` on a range of three lines of the fixture garden, which tracks time, and fail unless each line reads as the scenario says.

#### Scenario: The three lines

- **WHEN** the check runs `:Lsg task` on the lines of `- Ideas`, a `DONE` block and a `LATER` block
- **THEN** the first line reads `- LATER Ideas`, the `DONE` block has no marker and the `LATER` block stays as it is

#### Scenario: Run the check

- **WHEN** a contributor runs `mise run lsp:nvim-check`
- **THEN** the output reports that `:Lsg task` with a range wrote `LATER` on `- Ideas` and took `DONE` from the block under it, and the task exits with status 0

### Requirement: Set a block's priority

The `initialize` response SHALL list `lsg.setPriority` in `executeCommandProvider.commands`. The command's one argument SHALL hold `textDocument`, `position` or `range`, and `priority`, one of `A`, `B` and `C`. The server SHALL send one `workspace/applyEdit` with the index's replacements, labelled with the title, carrying the buffer's version when the document is open and using the negotiated position encoding. For a position it SHALL answer with `from`, `to` and `title`, and for a range with `steps` and `title`. The title SHALL be `Set priority A`, or `Set priority A on 3 blocks` for three blocks.

#### Scenario: Read the capability

- **WHEN** a client reads the `initialize` response
- **THEN** `executeCommandProvider.commands` holds `lsg.setPriority`

#### Scenario: A block in a file that is not open

- **WHEN** a client runs `lsg.setPriority` with `B` and then `A` on `- Pear tart` in `pages/Recipes.md` and applies each edit
- **THEN** the line reads `- [#B] Pear tart` and then `- [#A] Pear tart`, and each edit has a null version

#### Scenario: A range in an open buffer

- **WHEN** a client that uses UTF-16 positions opens `pages/Recipes.md` at version 3 with `- TODO 🍎 Ideas` and runs the command with `C` on a range over that block and the two under it
- **THEN** one edit with version 3 writes `[#C] ` after `TODO ` and before the text of the two nested blocks, and the answer's title is `Set priority C on 3 blocks`

### Requirement: Refuse a priority with a reason

For a position or range the index refuses, the server SHALL answer `lsg.setPriority` with an error, send no `workspace/applyEdit`, and send a `window/showMessage` warning that holds the reason. For a document outside the garden, a missing argument or a priority other than `A`, `B` and `C`, it SHALL answer with an error and send no edit.

#### Scenario: The priority is set already

- **WHEN** a client runs the command with `A` on `- [#A] Pear tart`
- **THEN** the server answers with an error, sends a warning that says the block has priority A and sends no edit

#### Scenario: Another letter

- **WHEN** a client runs the command with `D`
- **THEN** the server answers with an error that names `A`, `B` and `C`

### Requirement: Neovim sets a block's priority

The page `lsg/How-To/Edit-a-Logseq-Graph-in-Neovim` SHALL give `:Lsg priority` and its keys, which take the letter and an optional line range and run `lsg.setPriority`. `mise run lsp:nvim-check` SHALL run `:Lsg priority` with the plugin and fail unless `- Ideas` reads `- [#B] Ideas` after `:Lsg priority B`, and a range of three lines gets `[#A]` on each block after `:Lsg priority A`.

#### Scenario: Run the check

- **WHEN** a contributor runs `mise run lsp:nvim-check`
- **THEN** the output reports what `:Lsg priority` wrote, and the task exits with status 0

### Requirement: Set a block's heading

The `initialize` response SHALL list `lsg.setHeading` in `executeCommandProvider.commands`. The command's one argument SHALL hold `textDocument`, `position` or `range`, and `heading`, one of `1` to `6`, `auto` and `none`. The server SHALL set the heading of the block at the position, or of every block that has a line of its own in the range, as Logseq 0.10.15's heading menu does in a Markdown page ([`set-heading-aux!` in `editor.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/editor.cljs#L3822-L3862), [the menu for a selection in `content.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/content.cljs#L32-L40)):

- It SHALL read a block's heading from its `heading::` property first, then from the `#` marks that start its text.
- A level SHALL write that many `#` marks and a space after the bullet, in place of any marks there, and remove a `heading::` line.
- `auto` SHALL write `heading:: true` after the block's other property lines, or in place of its `heading::` line, and remove the marks.
- `none` SHALL remove the marks and the `heading::` line.

The server SHALL send one `workspace/applyEdit` with all the edits, labelled with the title, carrying the buffer's version when the document is open and using the negotiated position encoding. For a position it SHALL answer with `from`, `to` and `title`, and for a range with `steps`, one of those for each block that changes, and `title`. The title SHALL be `Set heading 2`, `Set auto heading` or `Remove heading`, followed by ` on 3 blocks` for a range of three blocks that change. A block that has the heading already, and a block whose first line holds no text for a level, such as a code fence, SHALL stay as they are. The command decides no page that lsg knows, offers, shows or publishes, so the page cases of the Logseq parity rule do not apply.

#### Scenario: Read the capability

- **WHEN** a client reads the `initialize` response
- **THEN** `executeCommandProvider.commands` holds `lsg.setHeading`

#### Scenario: A level, then auto, then none

- **WHEN** a client runs `lsg.setHeading` with `2`, then `auto`, then `none` on `- Pear tart` in `pages/Recipes.md` and applies each edit
- **THEN** the block reads `- ## Pear tart`, then `- Pear tart` with `heading:: true` after `type:: recipe`, then `- Pear tart` with no `heading::` line

#### Scenario: A range in an open buffer

- **WHEN** a client opens `pages/Recipes.md` and runs the command with `3` on a range over `- Ideas` and the block under it
- **THEN** one edit with two changes writes `### ` in each block, and the answer's title is `Set heading 3 on 2 blocks`

### Requirement: Refuse a heading with a reason

For a position or range the index refuses, the server SHALL answer `lsg.setHeading` with an error, send no `workspace/applyEdit`, and send a `window/showMessage` warning that holds the reason. For a document outside the garden, a missing argument or a heading other than `1` to `6`, `auto` and `none`, it SHALL answer with an error and send no edit.

#### Scenario: No heading to remove

- **WHEN** a client runs the command with `none` on `- Ideas`, which has no heading
- **THEN** the server answers with an error, sends a warning that says the block has no heading and sends no edit

#### Scenario: Another heading

- **WHEN** a client runs the command with `7`
- **THEN** the server answers with an error that names heading 1 to 6, auto and none

### Requirement: Neovim sets a block's heading

The page `lsg/How-To/Edit-a-Logseq-Graph-in-Neovim` SHALL give `:Lsg heading` and its key, which take the heading and an optional line range and run `lsg.setHeading`. `mise run lsp:nvim-check` SHALL fail unless `:Lsg heading 2` turns `- Ideas` into `- ## Ideas`, and `3\H` on a visual selection of two blocks writes `### ` in each.

#### Scenario: Run the check

- **WHEN** a contributor runs `mise run lsp:nvim-check`
- **THEN** the output reports what `:Lsg heading 2` and the visual `3\H` wrote, and the task exits with status 0

### Requirement: Find references on a query

`textDocument/references` at a position inside a `{{query …}}` macro SHALL answer with the locations of the index's query matches, in the negotiated position encoding, in place of page references. For a query that does not parse, the server SHALL answer with an error and send a `window/showMessage` warning that holds the parse error.

#### Scenario: A query for blocks

- **WHEN** a client asks for references on `{{query (task TODO)}}` in the fixture garden
- **THEN** the answer is the line `- TODO buy more [[fruit/apple]]` of `journals/2026_01_02.md`

#### Scenario: A query for pages

- **WHEN** a client asks for references on `{{query (page-property type [[Category]])}}`
- **THEN** the answer is the start of `pages/Fruit.md` and of `pages/Recipes.md`

#### Scenario: A query that does not parse

- **WHEN** a client asks for references on `{{query (and [[Fruit/Pear]]}}`
- **THEN** the server answers with an error whose message starts with `lsg lsp could not run the query`

#### Scenario: An empty query

- **WHEN** a client asks for references on `{{query }}`
- **THEN** the answer is an empty list

### Requirement: Find references on a query block

`textDocument/references` at a position inside a `#+BEGIN_QUERY` block SHALL answer with the locations of the index's matches for the block, in the negotiated position encoding, in place of page references. When the query finds values instead of blocks or pages, the server SHALL answer with no locations and send a `window/showMessage` info message that holds its values, one per line. For a map that does not read, or a Datalog query the index cannot run, the server SHALL answer with an error and send a `window/showMessage` warning that holds the reason.

#### Scenario: On the bullet of a query block

- **WHEN** a client asks for references on the bullet of a block whose map is `{:title "Pears" :query [[Fruit/Pear]]}`
- **THEN** the answer is the same as for `{{query [[Fruit/Pear]]}}`

#### Scenario: A Datalog query over blocks

- **WHEN** a client asks for references on a block whose `:query` is `[:find (pull ?b [*]) :where [?b :block/marker "TODO"]]` and another page holds `- TODO Write`
- **THEN** the answer holds the location of the line `- TODO Write`

#### Scenario: A Datalog query with a rule

- **WHEN** a client asks for references on a block whose `:query` is `[:find (pull ?b [*]) :where (task ?b #{"TODO"})]` and another page holds `- TODO Write`
- **THEN** the answer holds the location of the line `- TODO Write`

#### Scenario: A Datalog query that counts

- **WHEN** a client asks for references on a block whose `:query` is `[:find (count ?b) :in $ ?current-page :where [?p :block/name ?current-page] [?b :block/page ?p]]` with `:inputs [:current-page]`, on a page of three blocks
- **THEN** the answer holds no locations, and the server sends an info message that holds `3`

#### Scenario: A Datalog query the index can't run

- **WHEN** a client asks for references on a block whose `:query` reads `:block/uuid`
- **THEN** the server answers with an error whose message names `:block/uuid`

#### Scenario: A map that does not read

- **WHEN** a client asks for references on a block whose map is `{:query (and [[Fruit/Pear]]}`
- **THEN** the server answers with an error whose message starts with `lsg lsp could not run the query`

### Requirement: Clock lines at the computer's local time

`lsg.cycleTask` SHALL give the index the computer's local date and time of day for a step's clock line, and SHALL fall back to UTC when the operating system gives no local time. The server SHALL send the logbook replacements in the same `workspace/applyEdit` as the marker's.

#### Scenario: A task in a closed file goes through the cycle

- **WHEN** a client runs the command four times on `- Pear tart` in a garden that tracks time and whose workflow starts with `TODO`, applying each edit to the file
- **THEN** the file holds `- Pear tart`, then `  type:: recipe`, `  :LOGBOOK:`, a closed clock line whose times read as the local time and whose duration starts with `00:00:`, and `  :END:`

#### Scenario: A garden that writes minutes

- **WHEN** `logseq/config.edn` sets `:logbook/settings {:with-second-support? false}` and a client runs the command on `- TODO Pear tart`
- **THEN** the new clock line's time reads `yyyy-MM-dd EEE HH:mm`

### Requirement: Inlay hints for the time a task ran

For `textDocument/inlayHint` the server SHALL also answer one hint for each clock summary the index gives for the requested range: its position is the end of the block's first line, its label is the total, its tooltip is the summary's `CLOCK:` lines joined by line breaks, and `paddingLeft` is true. The hints SHALL be in source order, and a block reference's hint SHALL come before a summary at the same position. The summaries SHALL follow unsaved edits of the document.

#### Scenario: A finished task

- **WHEN** a page reads `- DONE Prune the pear tree ((66f1a2b0-0000-4000-8000-000000000001))` with finished lines of 30 and 50 minutes, then `- DOING Rake leaves` with a finished line of 10 minutes and an open line
- **THEN** the answer holds the hint `An apple is red or green.` and then the hint `1h20m`, both at the end of the first line, and no hint for `- DOING Rake leaves`

#### Scenario: The task is done in an unsaved buffer

- **WHEN** the client changes `- DOING Rake` to `- DONE Rake` in its buffer without saving
- **THEN** the labels are `An apple is red or green.`, `1h20m` and `10m`

#### Scenario: A garden that tracks no time

- **WHEN** `logseq/config.edn` sets `:feature/enable-timetracking? false`
- **THEN** the answer holds only the block reference's hint

### Requirement: Answer completion of a planning date

For `textDocument/completion` in a planning date context, the server SHALL answer with the index's planning date candidates by the local date of the computer it runs on. Each item SHALL carry the date and weekday as its `label`, the kind `Event`, the `detail` `today`, `tomorrow` or `yesterday` for that day, the typed text as `filterText`, and a `textEdit` that replaces the context's range with the candidate's inserted text. `isIncomplete` SHALL be true.

#### Scenario: The days from today

- **WHEN** a buffer holds `- TODO Sow the beans` and `  SCHEDULED: <` with the cursor at its end, and the client asks for completion
- **THEN** the answer holds 14 items of the kind `Event`, the first marked `today` and the second `tomorrow`, and each inserts its date and `>`

#### Scenario: A typed date and a paired `>`

- **WHEN** a buffer holds a line indented by a tab that reads `DEADLINE: <2026-12-25>` with the cursor before the `>` and the client applies the text edit of the item `2026-12-25 Fri`
- **THEN** the line reads `DEADLINE: <2026-12-25 Fri>` after its tab

#### Scenario: A time and a repeater stay

- **WHEN** a buffer holds `  SCHEDULED: <2026-12-24 Mon 10:00 .+1w>` with the cursor after `2026-12-24` and the client applies the text edit of the item `2026-12-24 Thu`
- **THEN** the line is `  SCHEDULED: <2026-12-24 Thu 10:00 .+1w>`

### Requirement: Offer the date's weekday as a quick fix

The `initialize` response SHALL list `quickfix` among `codeActionProvider.codeActionKinds`. For `textDocument/codeAction`, for each `wrong-weekday` problem whose range touches the requested range, the server SHALL answer with one preferred action of the kind `quickfix`, titled `Write the weekday <day>`, whose workspace edit replaces the weekday with the date's own, ahead of the other actions. The request SHALL follow unsaved edits of the document. The quick fix SHALL need no `create` resource operation from the client.

#### Scenario: Fix a weekday

- **WHEN** a client that lists no `create` operation asks for code actions with the cursor in `Mon` of `  SCHEDULED: <2026-12-04 Mon 10:00 .+1w>` and applies the action
- **THEN** the answer holds one action, `Write the weekday Fri`, of the kind `quickfix`, and the line reads `  SCHEDULED: <2026-12-04 Fri 10:00 .+1w>`

#### Scenario: Another kind or place

- **WHEN** the client asks on `Mon` with `only` set to `refactor`, or with the cursor in `Sow` on the block's first line
- **THEN** the answer is empty

### Requirement: Go to definition on a planning date

When no link, tag, embed, block reference or property value is at the position, the server SHALL answer `textDocument/definition` on a planning date, as the index reads one, with one location at line 0, character 0 of the journal of its date: the journal's file, or the file Logseq would create for it. It SHALL create no file. The keyword before the date SHALL lead nowhere.

#### Scenario: A journal with a file and one without

- **WHEN** the garden holds `journals/2026_12_04.md` and a client asks for the definition of `<2026-12-04 Fri 10:00 .+1w>` after `SCHEDULED: `, or of `<2026-12-09 Wed>` after `DEADLINE: `
- **THEN** the answers are the start of `journals/2026_12_04.md` and of `journals/2026_12_09.md`, and `journals/2026_12_09.md` does not exist afterwards

#### Scenario: Not a planning date

- **WHEN** a client asks on `SCHEDULED` itself, or on `<2026-12-04 Fri>` in the block text `- Note SCHEDULED: <2026-12-04 Fri>`
- **THEN** the answer is null

### Requirement: Find references on a journal

On a journal, or on a link to one, the server SHALL answer `textDocument/references` with the planning dates of the journal's day among the other locations, as the index gives them. The text of an open buffer SHALL count as the text of its file.

#### Scenario: From the text of a journal

- **WHEN** the garden holds `journals/2026_12_04.md` and a page with `  SCHEDULED: <2026-12-04 Fri 10:00 .+1w>`, and a client asks for references in the journal's text
- **THEN** the location is the range of `<2026-12-04 Fri 10:00 .+1w>`, after the start of the journal's file when the request sets `includeDeclaration`

#### Scenario: From a link to a journal without a file

- **WHEN** a page holds `  DEADLINE: <2026-12-09 Wed>` and `[[Dec 9th, 2026]]`, and a client asks for the references of the link
- **THEN** the locations are both ranges in source order

#### Scenario: An unsaved edit

- **WHEN** an open buffer changes `<2026-12-09 Wed>` to `<2026-12-04 Fri>` and a client asks for references in `journals/2026_12_04.md`
- **THEN** the list holds two locations

### Requirement: Find references on a planning date

When no link, tag, embed, block reference or property value is at the position, the server SHALL answer `textDocument/references` on a planning date, as the index reads one, as it answers on a link to the journal of its day: the links to that journal and every planning date of the day, the one at the position included. The keyword before the date SHALL count as ordinary text.

#### Scenario: A day with a journal and one without

- **WHEN** the garden holds `journals/2026_12_04.md`, a page with `[[Dec 4th, 2026]]`, and `pages/Garden.md` with `  SCHEDULED: <2026-12-04 Fri 10:00 .+1w>`, `  DEADLINE: <2026-12-09 Wed>` and `[[Dec 9th, 2026]]`, and a client asks for references on each date
- **THEN** the first answer is the start of the journal's file when the request sets `includeDeclaration`, `<2026-12-04 Fri 10:00 .+1w>` and `[[Dec 4th, 2026]]`, and the second is `<2026-12-09 Wed>` and `[[Dec 9th, 2026]]`

#### Scenario: The keyword

- **WHEN** a client asks for references on `DEADLINE` in `pages/Garden.md`, which nothing links to
- **THEN** the answer is empty

### Requirement: Hover on a planning date

When no link, tag, embed, block reference or property value is at the position, the server SHALL answer `textDocument/hover` on a planning date, as the index reads one, with the Markdown it shows on a link to the journal of its day, and the range of the date from `<` through `>`. The keyword before the date SHALL count as ordinary text.

#### Scenario: A day with a journal and one without

- **WHEN** the garden holds `journals/2026_12_04.md` with `- A Friday.`, a page with `[[Dec 4th, 2026]]`, and `pages/Garden.md` with `  SCHEDULED: <2026-12-04 Fri 10:00 .+1w>` and `  DEADLINE: <2026-12-09 Wed>`, and a client hovers each date
- **THEN** the first value is `**Dec 4th, 2026**`, `2 references` and `- A Friday.` below a horizontal rule, with a range over `<2026-12-04 Fri 10:00 .+1w>`, and the second value names `journals/2026_12_09.md` as the file go to definition opens

#### Scenario: The keyword

- **WHEN** a client hovers `DEADLINE` in `pages/Garden.md`
- **THEN** the answer is null

### Requirement: Document highlights

The server SHALL advertise `documentHighlightProvider` and answer `textDocument/documentHighlight` with the ranges in the requested document that the index lists as highlights at the position, each with the kind `Write` for a declaration and `Read` otherwise. In plain text the answer SHALL be null.

#### Scenario: A page, its alias and a journal

- **WHEN** `pages/Pear.md` writes `alias:: Pyrus`, `pages/Notes.md` writes `alias:: Jottings`, `[[Pear]]`, `#pyrus`, `[[Jottings]]`, `SCHEDULED: <2026-12-04 Fri>` and `[[Dec 4th, 2026]]`, and a client asks at each in `pages/Notes.md`
- **THEN** at `[[Pear]]` the answer marks `[[Pear]]` and `#pyrus` as `Read`; at `[[Jottings]]` it marks the `Jottings` of `alias::` as `Write` and the link as `Read`; and at the date or the journal link it marks both as `Read`

#### Scenario: Plain text

- **WHEN** a client asks in plain text
- **THEN** the answer is null

### Requirement: Semantic tokens

The server SHALL advertise `semanticTokensProvider` with `full` support and SHALL answer `textDocument/semanticTokens/full` with one token per syntax token: `class` for a page, `decorator` for a tag, `macro` for a block, `property` for a property key, `number` for a planning date, `keyword` for a task marker and `enumMember` for a priority. The legend SHALL list those types in that order. It SHALL leave out a token that spans lines, and SHALL answer null for a file the index does not hold.

#### Scenario: Links, a tag, a block reference, a property and a date

- **WHEN** `pages/Notes.md` writes `type:: note`, `[[Pear]]`, `#fruit`, a block reference and `SCHEDULED: <2026-12-04 Fri>`, and a client asks for its tokens
- **THEN** the answer marks `type` as `property`, `[[Pear]]` as `class`, `#fruit` as `decorator`, the reference as `macro` and `<2026-12-04 Fri>` as `number`, in that order

#### Scenario: A document the index does not hold

- **WHEN** a client asks for the tokens of a file the index does not hold
- **THEN** the answer is null

#### Scenario: A task marker and a priority

- **WHEN** the page writes `- DOING [#B] Pick`, and a client asks for its tokens
- **THEN** the answer marks `DOING` as `keyword` and `[#B]` as `enumMember`

### Requirement: Finished tasks in the semantic tokens

The semantic token legend SHALL add the type `comment` after `enumMember` and SHALL list one modifier, `deprecated`. The server SHALL send each `Text` syntax token as `comment` and SHALL give every finished token the `deprecated` modifier, so an editor strikes the first line of a finished task through. No other token SHALL have a modifier.

#### Scenario: A finished task and an open one

- **WHEN** `pages/Notes.md` writes `- DONE Pick [[Pear]]` and `- TODO Eat`, and a client asks for its tokens
- **THEN** `DONE` as `keyword`, ` Pick ` as `comment` and `[[Pear]]` as `class` have the `deprecated` modifier, and `TODO` has none

### Requirement: Highlights in the semantic tokens

The semantic token legend SHALL add the type `string` after `comment`, and the server SHALL send each `Highlight` syntax token as `string`. A highlight on the first line of a finished task SHALL have the `deprecated` modifier.

#### Scenario: Highlights with a link and on a finished task

- **WHEN** `pages/Notes.md` writes `- Eat ^^ripe [[Pear]] now^^ and ==soon==` and `- DONE ^^Pick^^`, and a client asks for its tokens
- **THEN** `^^ripe `, ` now^^` and `==soon==` are `string` tokens without modifiers, `[[Pear]]` is `class`, and `^^Pick^^` is `string` with the `deprecated` modifier

### Requirement: Macros in the semantic tokens

The semantic token legend SHALL add the type `function` after `string`, and the server SHALL send each `Macro` syntax token as `function`.

#### Scenario: A query and a page embed

- **WHEN** `pages/Notes.md` writes `- {{query (task TODO)}}`, `- {{embed [[Pear]]}}` and ``- `{{video x}}` ``, and a client asks for its tokens
- **THEN** `{{query`, `{{embed` and each `}}` are `function` tokens, `[[Pear]]` is `class`, and the inline code has no token

### Requirement: Hidden properties in the semantic tokens

The server SHALL send each `HiddenProperty` syntax token as `comment`, with no modifier.

#### Scenario: A folded block

- **WHEN** a block of `pages/Notes.md` writes `- Pick [[Pear]]`, then `collapsed:: true` and `colour:: [[red]]`, and a client asks for its tokens
- **THEN** `[[Pear]]` is `class`, `collapsed:: true` is `comment`, `colour` is `property` and `[[red]]` is `class`, in that order

### Requirement: Garden-hidden properties in the semantic tokens

The server SHALL pass the keys of the garden's `:block-hidden-properties` to the syntax tokens of a semantic tokens request, so a line whose key the garden hides is sent as `comment`, and SHALL use the setting as it was last read from `logseq/config.edn`.

#### Scenario: A key in the setting

- **WHEN** `logseq/config.edn` writes `:block-hidden-properties #{:secret}`, a block of `pages/Notes.md` writes `- Pick [[Pear]]`, then `secret:: 42` and `colour:: [[red]]`, and a client asks for its tokens
- **THEN** `[[Pear]]` is `class`, `secret:: 42` is `comment`, `colour` is `property` and `[[red]]` is `class`, in that order

### Requirement: Ask the client to fetch semantic tokens again

When a change to `logseq/config.edn` makes the server read the garden again and the garden's hidden properties differ from the ones before, the server SHALL send one `workspace/semanticTokens/refresh` request, provided a document is open. The server SHALL send the request only to a client whose `initialize` request announces `workspace.semanticTokens.refreshSupport`.

#### Scenario: A key added to the hidden properties

- **WHEN** a client has `pages/Notes.md` open, which writes `secret:: 42`, and `logseq/config.edn` changes to `{:block-hidden-properties #{:secret}}`
- **THEN** the server sends one `workspace/semanticTokens/refresh`, and the tokens of `pages/Notes.md` give `secret:: 42` as `comment`

#### Scenario: A change that leaves the hidden properties alone

- **WHEN** `logseq/config.edn` then changes in another setting only
- **THEN** the server sends no further `workspace/semanticTokens/refresh`

#### Scenario: A client that cannot fetch tokens again

- **WHEN** the client's `initialize` does not announce `workspace.semanticTokens.refreshSupport` and the hidden properties change
- **THEN** the server sends no `workspace/semanticTokens/refresh`

### Requirement: Block delimiters in the semantic tokens

The server SHALL send each `BlockDelimiter` syntax token as `keyword`, the type of a task marker, and the legend SHALL keep its types.

#### Scenario: A query and a code block

- **WHEN** `pages/Notes.md` writes a `#+BEGIN_QUERY` block whose map names `[[Pear]]` and a `#+BEGIN_SRC python` block, and a client asks for its tokens
- **THEN** `#+BEGIN_QUERY`, `#+END_QUERY`, `#+BEGIN_SRC` and `#+END_SRC` are `keyword` tokens and `[[Pear]]` is `class`

### Requirement: Drawer lines in the semantic tokens

The server SHALL send each `Drawer` syntax token as `comment`, the type of a hidden property line, and the legend SHALL keep its types.

#### Scenario: A task's logbook

- **WHEN** `pages/Notes.md` writes `- TODO Pick [[Pear]]` with a `:LOGBOOK:` drawer holding one `CLOCK:` line, and a client asks for its tokens
- **THEN** `:LOGBOOK:`, the `CLOCK:` line and `:END:` are `comment` tokens, `TODO` is `keyword` and `[[Pear]]` is `class`

### Requirement: Folding ranges for drawers

For `textDocument/foldingRange` the server SHALL also answer one range per drawer, such as `:LOGBOOK:` … `:END:`, that spans more than one line, from the drawer's opening line to its `:END:` line, with the opening line without its indentation as the collapsed text. The ranges SHALL be in order of their start lines.

#### Scenario: A task's logbook

- **WHEN** a document holds `- TODO Pick [[Pear]]` with a `:LOGBOOK:` drawer of one `CLOCK:` line, and a client asks for folding ranges
- **THEN** one range starts at the block's bullet and ends at `:END:`, and another starts at `:LOGBOOK:` and ends at `:END:` with the collapsed text `:LOGBOOK:`

#### Scenario: A drawer in a nested block

- **WHEN** a nested block holds a `:notes:` drawer
- **THEN** a range starts at `:notes:` and ends at that drawer's `:END:`, after the ranges of the blocks that hold it

### Requirement: The garden's comma-separated keys in the server

The server SHALL read the bare names in the values of the keys in the garden's `:property/separated-by-commas` as page names in every request, as it reads `tags::` values, using the setting as it was last read from `logseq/config.edn`. After it reads the settings again, the server SHALL send `workspace/semanticTokens/refresh` once when those keys changed, a document is open, and the client announces `workspace.semanticTokens.refreshSupport`.

#### Scenario: Definition and tokens of a listed key

- **WHEN** `logseq/config.edn` writes `:property/separated-by-commas #{:authors}`, a block of `pages/Notes.md` writes `authors:: Ann Lee, Bo Chen`, and `pages/Ann Lee.md` exists
- **THEN** the definition of `Ann Lee` is `pages/Ann Lee.md`, and the tokens of the line are `authors` as `property`, then `Ann Lee` and `Bo Chen` as `class`

#### Scenario: The setting changes while a page is open

- **WHEN** a client with `refreshSupport` has `pages/Notes.md` open and `logseq/config.edn` comes to write `:property/separated-by-commas #{:authors}`
- **THEN** the server sends `workspace/semanticTokens/refresh` once, and the next tokens of `authors:: Ann Lee` hold `Ann Lee` as `class`

### Requirement: Document links from YouTube timestamps

The server SHALL advertise a document link provider without resolve. For `textDocument/documentLink` it SHALL answer one link for each `{{youtube-timestamp …}}` macro whose argument Logseq reads as a time and that follows a YouTube `{{video …}}` or `{{youtube …}}` macro on the same page. The link SHALL cover the macro from `{{` through `}}`, target the watch URL of the last such video before it with `t=<seconds>s`, and have the tooltip `Play the video from <time>`.

#### Scenario: A timestamp under a video

- **WHEN** a page holds `- {{video https://www.youtube.com/watch?v=MAicJ6KKccU}}` with a nested block `- {{youtube-timestamp 99}} hello`, and a client asks for document links
- **THEN** one link covers `{{youtube-timestamp 99}}` with the target `https://www.youtube.com/watch?v=MAicJ6KKccU&t=99s` and the tooltip `Play the video from 01:39`

#### Scenario: A timestamp in hours, minutes and seconds

- **WHEN** the nested block holds `{{youtube-timestamp 1:02:03}}`
- **THEN** its link targets `t=3723s` with the tooltip `Play the video from 01:02:03`

#### Scenario: Two videos on a page

- **WHEN** a page holds `{{youtube MAicJ6KKccU}}`, then `{{video https://youtu.be/6cqVzgVQJfE}}`, then `{{youtube-timestamp 5}}`
- **THEN** the timestamp's link targets `https://www.youtube.com/watch?v=6cqVzgVQJfE&t=5s`

#### Scenario: No video before the timestamp

- **WHEN** a timestamp comes before every YouTube video on its page, follows only a Vimeo video, or writes an argument such as `soon` or `1:75`
- **THEN** the timestamp has no link

### Requirement: Hover on a namespace macro

`textDocument/hover` at a position inside a `{{namespace …}}` macro whose argument names a namespace SHALL answer with Markdown content that starts with `Namespace **<name>**`, where the name is the namespace page's title or the argument as written when no page has it, followed by a nested list of the pages under the namespace, each labelled by its last segment, in Logseq's order. A namespace parent without a file SHALL be listed. The range SHALL cover the macro from `{{` through `}}`. The argument SHALL be read without a link's brackets and in any letter case.

#### Scenario: A namespace with nested pages

- **WHEN** the garden holds `Fruit/Apple`, `Fruit/Apple/Red Delicious` and `Fruit/Pear`, and a client hovers `{{namespace Fruit}}`
- **THEN** the value is `Namespace **Fruit**`, a blank line, and `- Apple`, `  - Red Delicious`, `- Pear` on lines of their own

#### Scenario: A link in another letter case

- **WHEN** a client hovers `{{namespace [[fruit/apple]]}}`
- **THEN** the value is `Namespace **Fruit/Apple**`, a blank line, and `- Red Delicious`

#### Scenario: A namespace with no pages

- **WHEN** a client hovers `{{namespace Nuts}}` and no page starts with `Nuts/`
- **THEN** the value is `Namespace **Nuts**`, a blank line, and `No pages are under this namespace.`

#### Scenario: A macro without an argument

- **WHEN** a client hovers `{{namespace}}`
- **THEN** the answer is null

### Requirement: Find references on a namespace macro

`textDocument/references` at a position inside a `{{namespace …}}` macro whose argument names a namespace SHALL answer, in place of page references, with the start of the file of each page under the namespace, in the order hover lists them. A namespace parent without a file SHALL have no location.

#### Scenario: Pages under a namespace

- **WHEN** a client asks for references on `{{namespace Fruit}}` in the garden of the hover scenarios
- **THEN** the answer holds the starts of `pages/Fruit___Apple.md`, `pages/Fruit___Apple___Red Delicious.md` and `pages/Fruit___Pear.md`, in that order

#### Scenario: A namespace with no pages

- **WHEN** a client asks for references on `{{namespace Nuts}}`
- **THEN** the answer is an empty list

### Requirement: Namespace macro lists pages that only links name

Hover on a `{{namespace …}}` macro SHALL also list each page name under the namespace that a page link, tag or property value in the garden writes and that no page has as its title, and each namespace parent of that name below the namespace. Each such name SHALL take the spelling Logseq 0.10.15 keeps, as the requirement "Offer pages that only references create" in `garden-index` gives it, without the slash Logseq drops from each end. A name with a space at either end SHALL stay out. Find references SHALL give such a name no location unless it leads to a page's file, and SHALL list each file once.

#### Scenario: A linked page and its namespace parent

- **WHEN** the garden holds `Fruit/Apple`, `Fruit/Apple/Red Delicious` and `Fruit/Pear`, a page writes `#[[fruit/stone/Plum]]`, `[[Fruit/Quince]]` and `tags:: [[Fruit/Fig]]`, and a client hovers `{{namespace Fruit}}`
- **THEN** the value is `Namespace **Fruit**`, a blank line, and `- Apple`, `  - Red Delicious`, `- Fig`, `- Pear`, `- Quince`, `- stone`, `  - Plum` on lines of their own

#### Scenario: A namespace that only links name

- **WHEN** no page starts with `Nuts/`, a page writes `[[Nuts/Walnut/]]`, and a client hovers `{{namespace Nuts}}`
- **THEN** the value is `Namespace **Nuts**`, a blank line, and `- Walnut`

#### Scenario: A linked alias leads to its page's file once

- **WHEN** `Fruit/Pear` writes `alias:: Fruit/Perry`, a page writes `[[Fruit/Perry]]`, and a client asks for references on `{{namespace Fruit}}`
- **THEN** hover lists `Perry`, and the answer holds the start of `pages/Fruit___Pear.md` once

#### Scenario: References leave linked pages out

- **WHEN** a client asks for references on `{{namespace Fruit}}` in the garden of the first scenario
- **THEN** the answer holds the starts of `pages/Fruit___Apple.md`, `pages/Fruit___Apple___Red Delicious.md` and `pages/Fruit___Pear.md`, in that order

#### Scenario: Two files spell a linked page differently

- **WHEN** `journals/2025_01_01.md` writes `[[Fruit/Date]]`, `journals/2026_01_01.md` writes `[[fruit/date]]`, and a client hovers `{{namespace Fruit}}`
- **THEN** the list holds `- date`, the spelling of the newer journal, which Logseq reads first

### Requirement: Namespace macro spells a title's namespace parent as Logseq keeps it

Hover on a `{{namespace …}}` macro SHALL list each namespace parent of a page title that has no file in the spelling the `garden-index` requirement "Spell a title's namespace parent as Logseq keeps it" gives it, and label it with the last segment of that spelling. The namespace picker SHALL name such a parent the same way.

#### Scenario: A journal link respells a parent in the hover

- **WHEN** `pages/Claude___Code___How To___Install.md` exists, `journals/2026_01_02.md` writes `[[Claude/Code/How to/Install]]`, and a client hovers `{{namespace Claude/Code}}`
- **THEN** the list holds `- How to`, with `Install` under it

### Requirement: YouTube timestamps after an embedded video

For `textDocument/documentLink`, the server SHALL treat a `{{embed [[…]]}}` or `{{embed ((…))}}` on the page as the last YouTube video the embed shows: in the one page with a file that the name leads to, or in the block that writes the id and its nested blocks, counting the embeds inside it. A timestamp after the embed SHALL link to that video as it would to a video written at the embed. An embed that shows no YouTube video SHALL change no link.

#### Scenario: A timestamp under an embedded page

- **WHEN** the page `Talk` holds `- {{video https://www.youtube.com/watch?v=MAicJ6KKccU}}`, and another page holds `- {{embed [[Talk]]}}` with a nested block `- {{youtube-timestamp 99}}`
- **THEN** the timestamp links to `https://www.youtube.com/watch?v=MAicJ6KKccU&t=99s` with the tooltip `Play the video from 01:39`

#### Scenario: A timestamp under an embedded block

- **WHEN** a block that writes `id:: 6a0f…` holds a YouTube video in a nested block, and another page holds `{{embed ((6a0f…))}}` followed by `{{youtube-timestamp 5}}`
- **THEN** the timestamp links to that video with `t=5s`, and a video in a later sibling of the embedded block plays no part

#### Scenario: A video through two embeds

- **WHEN** a page embeds `Notes`, and `Notes` holds only `{{embed [[Talk]]}}`
- **THEN** a timestamp after the embed links to the video in `Talk`

#### Scenario: An embed without a YouTube video

- **WHEN** a page holds a YouTube video, then `{{embed [[Fruit]]}}` of a page with no video, then a timestamp
- **THEN** the timestamp links to the page's own video

#### Scenario: An embed that leads back to its page

- **WHEN** the page `Loop` holds `{{embed [[Loop]]}}` and a timestamp, and no YouTube video
- **THEN** the server answers with no link and does not loop

### Requirement: Answer completion of a block command

For `textDocument/completion` after a `<` that starts the text of a line, after its indent and any `- `, followed by nothing but letters up to the end of the line, the server SHALL answer with Logseq 0.10.15's block commands whose names match the letters, best first, and every command in Logseq's order when no letter follows. Each item SHALL have the kind `Snippet`, the block's first line as `detail`, and a `textEdit` that replaces the `<` and the letters with the block, each line after the first at the indent of the block's text. When the client takes snippets the item SHALL be a snippet with the cursor where Logseq puts it, whose later lines leave out the indent of the cursor's line, with `insertTextMode` `adjustIndentation`; otherwise plain text with `insertTextMode` `asIs`.

#### Scenario: Every command after a bare `<`

- **WHEN** a buffer holds `- <` with the cursor at its end and the client asks for completion
- **THEN** the items start with `Quote`, `Src` and `Query`, and `isIncomplete` is true

#### Scenario: A query block in a nested bullet

- **WHEN** a client that takes no snippets applies the item `Query` in `- Notes` followed by a line of a tab and `- <que`
- **THEN** the item's `detail` is `#+BEGIN_QUERY`, and the second line reads `\t- #+BEGIN_QUERY`, followed by a line of `\t  ` and the line `\t  #+END_QUERY`

#### Scenario: A snippet places the cursor

- **WHEN** a client that takes snippets asks for completion after `<src` on the second line of a block indented by two spaces, after `- <note`, and after `\t- <que`
- **THEN** the item `Src` inserts ```` ```$0 ````, an empty line and ```` ``` ````, the item `Note` inserts `#+BEGIN_NOTE`, a line of two spaces and `$0`, and a line of two spaces and `#+END_NOTE`, and the item `Query` inserts `#+BEGIN_QUERY`, a line of two spaces and `$0`, and a line of two spaces and `#+END_QUERY`

#### Scenario: A `<` inside a line

- **WHEN** a buffer holds `- 3 <q` with the cursor at its end and the client asks for completion
- **THEN** the answer holds no items

### Requirement: Answer completion of a slash command that writes text

For `textDocument/completion` after a `/` that starts a line's text or follows white space, followed by a letter and then letters and digits up to the cursor, the server SHALL offer Logseq 0.10.15's `/` commands whose names match, best first, or all in Logseq's order when nothing follows. A command that writes text SHALL be a `Snippet` item with that text as `detail`, replacing the `/`, the typed text and the rest of the word, with the cursor where Logseq puts it when the client takes snippets.

#### Scenario: Every command after a bare `/`

- **WHEN** a buffer holds `- /` with the cursor at its end and the client asks for completion
- **THEN** the items start with `Page reference` and `Page embed`, and `isIncomplete` is true

#### Scenario: Underline inside a line

- **WHEN** a client that takes no snippets applies the item `Underline` in `- see /under more` with the cursor after `/under`
- **THEN** the item's `detail` is `<ins></ins>`, and the line reads `- see <ins></ins> more`

#### Scenario: Today's journal

- **WHEN** a buffer holds `- /toda` with the cursor at its end and the client asks for completion
- **THEN** the item `Today` writes `[[`, the title of today's journal in the garden's format and `]]`

#### Scenario: The current time

- **WHEN** a buffer holds `- /curr` with the cursor at its end and the client asks for completion
- **THEN** the item `Current time` writes the local time as `HH:MM`

#### Scenario: A snippet places the cursor

- **WHEN** a client that takes snippets asks for completion after `- /query`
- **THEN** the item `Query` inserts the snippet `{{query $0\}\}`

#### Scenario: A `/` inside a word or a link

- **WHEN** a buffer holds `- and/or` or `- [[Fruit/Pe` with the cursor at its end and the client asks for completion
- **THEN** the answer holds no `/` command

### Requirement: Answer completion of the link slash commands

After a `/`, the server SHALL offer `Link` and `Image link` after `Block embed` and before `Underline`, in Logseq 0.10.15's order ([`commands-map` in `commands.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/commands.cljs#L229-L230)). Logseq asks for a URL and then a label and writes `[label](url)` or `![label](url)` ([`link-steps`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/commands.cljs#L55-L73), [`handle-command-input`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/editor.cljs#L1798-L1823)). `Link` SHALL write `[]()` and `Image link` SHALL write `![]()`, each as a command that writes text. For a client that takes snippets, the item SHALL put the cursor at the URL first, then at the label, then after the link: `[$2]($1)$0`. For a client that takes no snippets, the cursor SHALL go at the URL. These commands write a link to a web page or a file and decide no page that `lsg` knows, so the page cases of Logseq parity do not apply.

#### Scenario: A link asks for the URL and then the label

- **WHEN** a client that takes snippets asks for completion after `- see /link`
- **THEN** the item `Link` has `detail` `[]()` and inserts the snippet `[$2]($1)$0`

#### Scenario: An image link

- **WHEN** a client that takes snippets asks for completion after `- /image`
- **THEN** the item `Image link` inserts the snippet `![$2]($1)$0`

#### Scenario: A link without snippets

- **WHEN** a client that takes no snippets applies the item `Link` in `- see /link` with the cursor after `/link`
- **THEN** the line reads `- see []()`

#### Scenario: Logseq's order after a bare slash

- **WHEN** a buffer holds `- pears /` with the cursor at its end and the client asks for completion
- **THEN** `Link` and `Image link` follow `Block embed`, and `Underline` follows `Image link`

### Requirement: Answer completion of a slash command that changes the block

The `/` commands `h1` to `h6`, the task markers `LATER`, `NOW`, `TODO`, `DOING`, `DONE`, `WAITING` and `CANCELED`, and the priorities `A`, `B` and `C` SHALL replace the typed command with nothing and change the first line of the block that holds it with `additionalTextEdits`, as Logseq does. On a first line with nothing else, the item SHALL write the change in the command's place. A marker or a priority SHALL be left out where the first line holds no text to mark.

#### Scenario: A task marker

- **WHEN** a client applies the item `TODO` with its additional edits in `- buy pears /todo`
- **THEN** the item's `detail` is `TODO`, and the line reads `- TODO buy pears `

#### Scenario: A priority after the marker

- **WHEN** a client applies the item `A` with its additional edits in `- TODO buy pears /a`
- **THEN** the line reads `- TODO [#A] buy pears `

#### Scenario: A heading from a later line of the block

- **WHEN** a client applies the item `h2` with its additional edits after `/h2` on the second line of a block whose first line is `- Pears`
- **THEN** the first line reads `- ## Pears`

#### Scenario: An empty block

- **WHEN** a client applies the item `DONE` in `- /done`
- **THEN** the line reads `- DONE `

#### Scenario: A first line that is a property

- **WHEN** a buffer holds `- id:: 1` and then `  /todo` with the cursor at its end, and the client asks for completion
- **THEN** the answer holds no item `TODO`

#### Scenario: The markers of the garden's workflow come first

- **WHEN** the garden's `logseq/config.edn` sets `:preferred-workflow :todo` and a buffer holds `- /`
- **THEN** the markers in the answer start with `TODO` and `DOING`, then `LATER` and `NOW`

### Requirement: Answer completion of a slash command that writes a planning line

After a `/`, the server SHALL offer `Deadline` and `Scheduled` after the task markers, in Logseq 0.10.15's order, when it knows the local date. A chosen command SHALL replace the typed command with nothing and write `DEADLINE: <…>` or `SCHEDULED: <…>` with today's date as `yyyy-MM-dd EEE` in place of the block's own line with that keyword, or after the block's first line, two spaces past the bullet. The item's `detail` SHALL be that line. The commands SHALL be left out on a block whose first line has no text.

#### Scenario: A new scheduled line

- **WHEN** a client applies the item `Scheduled` with its additional edits in `- buy pears /sched` on 2026-12-04
- **THEN** the item's `detail` is `SCHEDULED: <2026-12-04 Fri>`, and the buffer reads `- buy pears ` and then `  SCHEDULED: <2026-12-04 Fri>`

#### Scenario: The block's own deadline

- **WHEN** a client applies the item `Deadline` in `- buy pears /dead` followed by `  DEADLINE: <2020-01-01 Wed>`
- **THEN** the block holds one `DEADLINE:` line, with today's date

#### Scenario: A nested block

- **WHEN** a client applies the item `Scheduled` in `- pears /sched` above a nested block that has its own `SCHEDULED:` line
- **THEN** the new line goes after `- pears`, and the nested block's line stays as it was

#### Scenario: An empty block

- **WHEN** a buffer holds `- /sched` with the cursor at its end and the client asks for completion
- **THEN** the answer holds no item `Scheduled`

### Requirement: Answer completion of the slash command that numbers a block

After a `/`, the server SHALL offer `Number list` after `Current time`, in Logseq 0.10.15's order. A chosen command SHALL replace the typed command with nothing. On a block whose property lines hold no `logseq.order-list-type` key, it SHALL write `logseq.order-list-type:: number` after the last of them, or after the block's first line, two spaces past the bullet. A line of that key with the value `number` SHALL be removed, and one with another value SHALL get `number`. The command SHALL be left out on a block whose first line has no text.

#### Scenario: A block without the property

- **WHEN** a client applies the item `Number list` with its additional edits in `- step one /num` followed by `  id:: 1`
- **THEN** the buffer reads `- step one `, `  id:: 1` and then `  logseq.order-list-type:: number`

#### Scenario: A numbered block

- **WHEN** a client applies the item `Number list` in `- step one /num` followed by `  logseq.order-list-type:: number`
- **THEN** the buffer reads `- step one ` and the property line is gone

#### Scenario: A nested block

- **WHEN** a client applies the item `Number list` in `- step one /num` above a nested block that has its own `logseq.order-list-type:: number` line
- **THEN** the new line goes after `- step one`, and the nested block's line stays as it was

#### Scenario: An empty block

- **WHEN** a buffer holds `- /num` with the cursor at its end and the client asks for completion
- **THEN** the answer holds no item `Number list`

### Requirement: Answer completion of the slash commands that write a code block

After a `/`, the server SHALL offer `Calculator` after `Query function` and `Code block` after `Embed Twitter tweet`, in Logseq 0.10.15's order, when it has the buffer's text. A chosen command SHALL replace the typed command with the block's lines: `Code block` an opening and a closing fence, with the cursor after the opening backticks, and `Calculator` a `` ```calc `` fence, an empty line and a closing fence, with the cursor on the empty line. Each later line SHALL start at the block's indent. When text comes before the `/` on its line, the block SHALL start on the next line. Text after the typed command SHALL follow on the line after the block, at the block's indent.

#### Scenario: A code block in an empty block

- **WHEN** a client applies the item `Code block` in `- /code`
- **THEN** the buffer reads `` - ``` `` and then `` ``` `` two spaces past the bullet, with the cursor after the first backticks

#### Scenario: A calculator after text

- **WHEN** a client applies the item `Calculator` in `\t- sum /calc`
- **THEN** the buffer reads `\t- sum `, then `` \t  ```calc ``, an empty line at the block's indent with the cursor, and `` \t  ``` ``

#### Scenario: Text after the command

- **WHEN** a client applies the item `Code block` in `- /code tail`
- **THEN** the line after the closing fence reads `  tail`

### Requirement: Answer completion of the slash command that numbers a block's children

After a `/`, the server SHALL offer `Number children` after `Number list`, in Logseq 0.10.15's order, on a block that has child blocks. A chosen command SHALL replace the typed command with nothing and edit each child one level down with `additionalTextEdits`. When no child's `logseq.order-list-type` property has the value `number`, each child SHALL get the value `number`, written as `Number list` writes it. When any child has the value `number`, each child's line of that key SHALL be removed. The command SHALL be left out on a block without children.

#### Scenario: Children without the property

- **WHEN** a client applies the item `Number children` with its additional edits in `- steps /num` above the nested blocks `\t- one` and `\t- two`
- **THEN** the buffer reads `- steps `, `\t- one`, `\t  logseq.order-list-type:: number`, `\t- two` and `\t  logseq.order-list-type:: number`

#### Scenario: A numbered child

- **WHEN** a client applies the item `Number children` in `- steps /num` above `\t- one` with `\t  logseq.order-list-type:: number` and `\t- two`
- **THEN** the buffer reads `- steps `, `\t- one` and `\t- two`

#### Scenario: A grandchild

- **WHEN** a client applies the item `Number children` in `- steps /num` above `\t- one` and its nested block `\t\t- deep`
- **THEN** `\t- one` gets the property line, and `\t\t- deep` stays as it was

#### Scenario: A block without children

- **WHEN** a buffer holds `- steps /num` followed by `- next` with the cursor after `/num` and the client asks for completion
- **THEN** the answer holds no item `Number children`

### Requirement: Answer completion of the flashcard slash commands

After a `/`, the server SHALL offer `Cards` and `Cloze` after `Code block`, in the order Logseq 0.10.15 registers them after its built-in commands ([`srs.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/extensions/srs.cljs#L770-L777), appended through `*extend-slash-commands` in [`commands.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/commands.cljs#L307)). `Cards` SHALL write `{{cards }}` and `Cloze` SHALL write `{{cloze }}`, each as a command that writes text, with the cursor before the closing `}}`, where Logseq's `:backward-pos 2` puts it. These commands write a macro and decide no page that `lsg` knows, so the page cases of Logseq parity do not apply.

#### Scenario: A deck from the slash menu

- **WHEN** a client that takes snippets asks for completion after `- /cards`
- **THEN** the item `Cards` inserts the snippet `{{cards $0\}\}`

#### Scenario: A cloze inside a line

- **WHEN** a client that takes no snippets applies the item `Cloze` in `- Use /cloz to open a fold` with the cursor after `/cloz`
- **THEN** the item's `detail` is `{{cloze }}`, and the line reads `- Use {{cloze }} to open a fold`

#### Scenario: Logseq's order after a bare slash

- **WHEN** a buffer holds `- /` with the cursor at its end and the client asks for completion
- **THEN** `Cards` follows `Code block`, and `Cloze` follows `Cards`

### Requirement: A slash command that changes a task marker records the time

While the garden tracks time, a `/` task marker command SHALL also edit the block's `:LOGBOOK:` drawer with `additionalTextEdits` or with the item's own text, as Logseq 0.10.15 does when the block saves. `DOING` or `NOW` on a block without a marker, `DOING` on a `TODO` block and `NOW` on a `LATER` block SHALL write an open `CLOCK:` line, as `lsg.cycleTask` writes it. `DONE` on a `DOING` or `NOW` block, `TODO` on a `DOING` block and `LATER` on a `NOW` block SHALL close the logbook's open `CLOCK:` line. Other marker changes SHALL leave the logbook as it is.

#### Scenario: A task that starts

- **WHEN** a client applies the item `DOING` with its additional edits in `- buy pears /doing` followed by `- next`
- **THEN** the item's `detail` is `DOING`, and the buffer reads `- DOING buy pears `, `  :LOGBOOK:`, `  CLOCK: [<now>]`, `  :END:` and `- next`

#### Scenario: A task that ends

- **WHEN** a client applies the item `DONE` in `- DOING buy pears /done` whose logbook holds an open `CLOCK:` line
- **THEN** the first line reads `- DONE buy pears `, and the `CLOCK:` line gets `--[<now>] =>  ` and the time the task ran

#### Scenario: A marker change that Logseq does not time

- **WHEN** a client applies the item `DOING` in `- WAITING buy pears /doing`
- **THEN** the buffer reads `- DOING buy pears ` with no logbook

#### Scenario: A garden that tracks no time

- **WHEN** the garden's `logseq/config.edn` sets `:feature/enable-timetracking? false` and a client applies the item `DOING` in `- buy pears /doing`
- **THEN** the buffer reads `- DOING buy pears ` with no logbook

#### Scenario: The cursor stays on the first line

- **WHEN** a client that takes snippets applies the item `DOING` in `- buy pears /doing`
- **THEN** the cursor ends where the typed command was, before the logbook

### Requirement: Answer completion of the garden's templates after a slash

After a `/`, when it has the buffer's text, the server SHALL offer one item `Template: <name>` for each block of the garden that writes `template:: <name>`, after `Underline`, sorted by name and one per name in any case.

#### Scenario: A template follows Underline

- **GIVEN** a page holds a block that writes `template:: Weekly`
- **WHEN** a client asks for completion in `- /`
- **THEN** the item after `Underline` is `Template: Weekly`

#### Scenario: Templates need the buffer's text

- **WHEN** the server lacks the buffer's text
- **THEN** the answer holds no `Template:` item

### Requirement: Write a chosen template's blocks as Logseq does

A chosen `Template:` item SHALL remove the typed command and write the template block and its children, or only the children when the block writes `template-including-parent:: false`, without their `template::`, `template-including-parent::` and `id::` lines, and with the dynamic variables `<% today %>`, `<% yesterday %>`, `<% tomorrow %>`, `<% time %>` and `<% current page %>` replaced.

#### Scenario: A template's properties and variables

- **GIVEN** a page holds `- Weekly review`, `  template:: Weekly` and the child `\t- Notes for <% current page %>`
- **WHEN** a client applies the item `Template: Weekly` in `- /week` on the page `Draft`
- **THEN** the buffer reads `- Weekly review` and `\t- Notes for [[Draft]]`

#### Scenario: A template that leaves out its parent

- **GIVEN** a template block writes `template-including-parent:: false`
- **WHEN** a client applies its item
- **THEN** the buffer holds the template's children and not the template block

### Requirement: Place a chosen template's blocks as Logseq does

The blocks of a chosen `Template:` item SHALL take the place of a block that holds nothing but the typed command, go first among the children of a block with children, and go after the block otherwise.

#### Scenario: A template under a block with children

- **WHEN** a client applies the item `Template: Weekly` in `- pears /week` followed by `\t- pips`
- **THEN** the template's blocks are the first children of `- pears`, before `\t- pips`

#### Scenario: A template after a block with text

- **WHEN** a client applies the item `Template: Weekly` in `- pears /week` followed by `- plums`
- **THEN** the template's blocks follow `- pears` at its level, before `- plums`

### Requirement: Write the default journal template into a new journal of today or a later day

When `:default-templates {:journals "<name>"}` is set, `lsg.openJournal` on today or a later day, while that journal has no file or only white space, SHALL send one `workspace/applyEdit` before `window/showDocument`. It SHALL create a missing file with `ignoreIfExists` and write the blocks `/Template` writes for `<name>`, `<% current page %>` naming the journal. The answer's `template` SHALL name the template, or be `null` when no edit was sent.

#### Scenario: Today's new journal

- **GIVEN** the setting names `Daily`, whose block writes `template-including-parent:: false` and the child `\t- Notes for <% current page %>`
- **WHEN** a client runs `lsg.openJournal` with `today` and applies the edit
- **THEN** the answer holds `template` `Daily`, and the journal reads `- Notes for [[<today's title>]]`

#### Scenario: Another day or a journal with text

- **GIVEN** the setting names `Daily`
- **WHEN** a client runs `lsg.openJournal` with `yesterday`, or with `today` while today's buffer holds a block
- **THEN** the answer holds `template` `null` and the server sends no `workspace/applyEdit`

#### Scenario: A setting that names no template

- **GIVEN** the setting names `daily` and the only template writes `template:: Daily`
- **WHEN** a client runs `lsg.openJournal` with `today`
- **THEN** the answer holds `template` `null`

#### Scenario: Tomorrow's new journal

- **GIVEN** the setting names `Daily`
- **WHEN** a client runs `lsg.openJournal` with `tomorrow` and applies the edit
- **THEN** the answer holds `template` `Daily`, and the journal reads `- Notes for [[<tomorrow's title>]]`

### Requirement: Send today's journal template with the Journals view

When `:default-templates {:journals "<name>"}` names a template and today's journal has no file or only white space, `lsg.recentJournals` SHALL give today's journal a `template` holding the template's `name` and the `text` that `lsg.openJournal` writes into the journal, `<% current page %>` naming the journal. Every other journal SHALL have `template` `null`. A journal before today SHALL always have `null`, as Logseq 0.10.15's [`create-today-journal!`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/page.cljs#L823-L850) writes the template into today's journal only, when its file is missing or blank. The server SHALL write no file and send no edit for it.

This requirement keeps the journals the view shows, which the existing journal requirements decide, so the page cases of the Logseq parity rule do not apply.

#### Scenario: Today's journal has no file

- **GIVEN** the setting names `Daily`, whose block writes `template-including-parent:: false` and the child `\t- Notes for <% current page %>`, and today's journal has no file
- **WHEN** a client runs `lsg.recentJournals`
- **THEN** today's journal has `template` with `name` `Daily` and `text` `- Notes for [[<today's title>]]`, and no file is written

#### Scenario: Today's journal file is empty

- **GIVEN** the setting names `Daily` and today's journal file holds only a newline
- **WHEN** a client runs `lsg.recentJournals`
- **THEN** today's journal has `template` with `name` `Daily`

#### Scenario: A journal with text, or a past journal

- **GIVEN** the setting names `Daily`, today's journal holds `- Met Ana`, and yesterday's journal has no file and a link names it
- **WHEN** a client runs `lsg.recentJournals`
- **THEN** both journals have `template` `null`

#### Scenario: No template set

- **GIVEN** `logseq/config.edn` sets no `:default-templates`
- **WHEN** a client runs `lsg.recentJournals` and today's journal has no file
- **THEN** today's journal has `template` `null`

### Requirement: Open the journal after or before a document's journal

`lsg.openJournal` SHALL read `next` and `previous` in any letter case as its first argument, with an optional second argument holding a document's URI. The day SHALL be the one after or before the date of that document's journal, read from its file name in `:journal/file-name-format` whether or not the file exists. When the document is no journal or no URI is given, the day SHALL be the one after or before today.

#### Scenario: From a journal with a file

- **WHEN** a client runs `lsg.openJournal` with `next` and the URI of `journals/2026_01_02.md`
- **THEN** the answer's `uri` is that of `journals/2026_01_03.md`

#### Scenario: From a journal without a file

- **WHEN** a client runs `lsg.openJournal` with `previous` and the URI of `journals/2026_03_01.md`, which has no file
- **THEN** the answer's `uri` is that of `journals/2026_02_28.md`

#### Scenario: From a page

- **WHEN** a client runs `lsg.openJournal` with `next` and the URI of `pages/Recipes.md`
- **THEN** the answer equals the answer for `tomorrow`

### Requirement: Neovim steps to the next and previous journal

The plugin SHALL map `]j` and `[j` in a Logseq graph buffer to `:Lsg journal next` and `:Lsg journal previous`. `mise run lsp:nvim-check` SHALL fail unless those keys open the journal of the day after and before the one in the current buffer, including a journal without a file.

#### Scenario: Stepping from a journal without a file

- **GIVEN** the current buffer is `journals/2026_01_04.md`, which has no file
- **WHEN** the check presses `]j`, then `[j`
- **THEN** the current buffer is `journals/2026_01_05.md`, then `journals/2026_01_04.md`

### Requirement: List a page's unlinked references

`lsg lsp` SHALL list `lsg.unlinkedReferences` in `executeCommandProvider`. Given the URI of a page, the command SHALL answer with a list of locations: for each block of another document that writes the page's title or one of its aliases without regard to letter case, the range of the first such name, in path and then source order. A URI outside the garden or of a page with no file SHALL get an empty list.

#### Scenario: A plain mention and a link

- **GIVEN** `pages/Kitchen.md` writes `- A pear tart needs fruit/pear and [[Recipes]].`
- **WHEN** a client runs `lsg.unlinkedReferences` with the URI of `pages/Fruit___Pear.md`
- **THEN** the answer holds one location, in `pages/Kitchen.md`, over `fruit/pear`

#### Scenario: An alias

- **GIVEN** `pages/Fruit___Apple.md` writes `alias:: Malus` and `pages/Kitchen.md` writes `- Malus and FRUIT/APPLE`
- **WHEN** a client runs `lsg.unlinkedReferences` with the URI of `pages/Fruit___Apple.md`
- **THEN** the answer holds one location for that block, over `Malus`

#### Scenario: Only links

- **WHEN** a client runs `lsg.unlinkedReferences` with the URI of `pages/Recipes.md`, which other pages name only as `[[Recipes]]` and `#recipes`
- **THEN** the answer is an empty list

### Requirement: Count an unlinked mention as a whole name outside logbooks

`lsg.unlinkedReferences` SHALL count a name only when no letter, digit, `#` or `[[` comes before it and no letter or digit after it, as the published site's unlinked references do. Text inside a `:LOGBOOK:` drawer SHALL NOT count.

#### Scenario: Tags, links, longer words and logbooks

- **GIVEN** a page writes `#pyrus`, `xpyrus`, `[[Fruit/Pear]]`, `fruit/pears` and a `CLOCK:` line naming `tmux` inside `:LOGBOOK:`
- **WHEN** a client runs `lsg.unlinkedReferences` for the page `Fruit/Pear` with the alias `Pyrus`, or for the page `tmux`
- **THEN** none of those blocks is in the answer

### Requirement: Neovim lists unlinked references in the quickfix list

The page `lsg/How-To/Edit-a-Logseq-Graph-in-Neovim` SHALL give `:Lsg unlinked` and its key, which run `lsg.unlinkedReferences` with the current buffer's URI and put the answer in the quickfix list. `mise run lsp:nvim-check` SHALL fail unless `:Lsg unlinked` lists a block that writes the page's title as plain text in an unsaved buffer and leaves out a block that links the page.

#### Scenario: An unsaved buffer

- **GIVEN** an unsaved buffer of `pages/Kitchen.md` writes `- Bake fruit/pear tarts` and `- [[Fruit/Pear]] is a link`
- **WHEN** the check runs `:Lsg unlinked` in `pages/Fruit___Pear.md`
- **THEN** the quickfix list holds one item, line 1 column 8 of `pages/Kitchen.md`

### Requirement: Replay a garden's journals

`mise run lsp:replay <garden>` SHALL build the release binary and, for each page link, tag, `tags::` value and block reference in the garden's latest journals, ask `lsg lsp` for completion after the start of the name and after the whole name, and for definition and hover where the journal writes it. It SHALL report the misses by capability and kind of name, and the worst groups. It SHALL change no file of the garden, and with `--check` SHALL exit 1 on a miss. With `--logseq-menu` it SHALL read the Logseq 0.10.15 desktop app's `[[` menu for the text typed for each completion miss after `[[` or `#[[`, list each miss whose name that menu leaves out of its first `--top` items, with where the menu puts it, and SHALL NOT count such a miss.

#### Scenario: A name that only links write

- **WHEN** a journal links `[[Only/Linked]]`, no file holds that page, and the server offers no completion item for it
- **THEN** the report counts a completion miss under `link only` and lists `Only/Linked` in the worst groups

#### Scenario: Nothing missed

- **WHEN** a developer runs `mise run lsp:replay <garden> --check` and the server finds every name the garden's latest journals write
- **THEN** the task exits 0, and the garden's git status is the same as before the run

#### Scenario: A miss Logseq shares

- **WHEN** a developer runs `mise run lsp:replay <garden> --logseq-menu --check`, completion after `[[Ableton/Live/Keyshort/Move` leaves `Ableton/Live/Keyshort/Move-Focus-to-the-Device-View` out of its first ten items, and Logseq's menu for the same text lists it 12th
- **THEN** the report lists the name under the misses Logseq shares with `item 12`, does not count it, and the task exits 0 when nothing else is missed

### Requirement: Show a page without a file in completion

A completion item for a page that only links, tags or page-valued property values name SHALL have the kind File and the detail `linked, no file yet`. A link an open buffer writes SHALL count from the next completion request.

#### Scenario: A link-only page

- **WHEN** a client asks for completion after `- [[Quin` in the fixture garden
- **THEN** the only item is `Fruit/Quince`, with kind File, detail `linked, no file yet` and the edit `Fruit/Quince]]`

#### Scenario: A link in the unsaved buffer

- **WHEN** a buffer holds `- [[Brand New Thing]]` and a second line `- [[Brand`, and a client asks for completion at the end of the second line
- **THEN** the only item is `Brand New Thing`

### Requirement: Offer the pages Logseq makes for property keys in completion

Completion after `[[` and `#` SHALL offer each page in the garden index's list of pages for property keys, after page titles, aliases, namespace parents and link-only pages, as an item of kind File with the `detail` `property, no file yet`.

#### Scenario: Link a property key's page

- **WHEN** a block writes `rating:: 5`, no file is named `rating`, and the user types `[[rat`
- **THEN** completion offers `rating` with the `detail` `property, no file yet`

#### Scenario: Property pages off

- **WHEN** `logseq/config.edn` sets `:property-pages/enabled? false`
- **THEN** completion offers no page for a property key

### Requirement: Offer Logseq's built-in pages in completion

Completion after `[[` and `#` SHALL offer each page Logseq 0.10.15 creates in every graph (the task markers, the priorities `A`, `B` and `C`, `Favorites`, `Contents` and `card`) in Logseq's spelling, as an item of kind File with the `detail` `built-in page`. A page file with the same name SHALL take its place.

#### Scenario: A task marker nothing links to

- **WHEN** no file or link names `WAITING` and the user types `[[wait`
- **THEN** completion offers `WAIT` and `WAITING` with the `detail` `built-in page`

#### Scenario: A page file with a built-in name

- **WHEN** the garden has `pages/todo.md` and the user types `[[tod`
- **THEN** completion offers that page as a page with a file, once

### Requirement: Replay the encode garden in CI

CI SHALL run `mise run lsp:replay` on the encode garden commit that the benchmark jobs pin, on every pull request for which the benchmark jobs run. The job SHALL write the replay's Markdown report to the job summary and upload its JSON results. A miss SHALL NOT fail the job.

#### Scenario: A pull request changes the language server
- **WHEN** a pull request changes code under `crates/`
- **THEN** the `lsp-replay` job runs, and its summary shows the misses by capability and by kind of name

#### Scenario: A pull request changes only documentation
- **WHEN** a pull request changes only files under `logseq-gardener-docs/`
- **THEN** the `lsp-replay` job is skipped, as the benchmark jobs are

### Requirement: Run journeys in headless Neovim

`mise run lsp:journeys <garden>` SHALL build the release binary and run headless Neovim with the plugin loaded from the checkout on a copy of the garden. For each name it samples from the garden's latest journals, it SHALL open today's journal with `:Lsg journal`, type `[[` and the start of the name, keep typing until the page is in the first ten completion items, accept the item, and go to its definition. It SHALL report each step as passed or failed, and with `--check` SHALL exit 1 when a checked step fails.

#### Scenario: Link a page and follow the link

- **WHEN** a developer runs `mise run lsp:journeys tests/fixtures/lsp-garden --check`
- **THEN** each sampled name's line reads `- [[name]]` after the item is accepted, go to definition opens a file inside the garden, and the task exits 0

#### Scenario: The garden is left unchanged

- **WHEN** the task finishes on a garden
- **THEN** the garden's git status is the same as before the run

### Requirement: Show the pages under a page in its hover

The hover of a page SHALL end with `Hierarchy` and the pages under the page's title, or under the name as written for a page without a file, ignoring letter case, as the `{{namespace …}}` hover lists them: a nested list by the last part of each name, including pages that only links, tags and property values name, and their namespace parents. It SHALL list the first 20 and then say how many more there are. A journal, and a page with no page under it, SHALL show no list.

#### Scenario: A page with a file and pages that only links name
- **WHEN** `pages/Fruit.md` and `pages/Fruit___Apple.md` exist, a journal links `[[Fruit/Quince]]` and `[[Fruit/Pear/Asian]]`, and a client hovers `[[fruit]]`
- **THEN** the hover ends with `Hierarchy`, then `Apple`, `Pear` with `Asian` under it, and `Quince`

#### Scenario: A namespace parent with no file
- **WHEN** a client hovers `[[Fruit/Pear]]` in that garden
- **THEN** the hover says the page has no file and ends with `Hierarchy` and `Asian`

#### Scenario: A long hierarchy
- **WHEN** links name 22 pages under `Many` and a client hovers `[[Many]]`
- **THEN** the hover lists 20 of them and ends with `2 more pages`

#### Scenario: A page with nothing under it
- **WHEN** a client hovers `[[Fruit/Apple]]` in that garden
- **THEN** the hover has no `Hierarchy`

### Requirement: Count a property key as a reference to its page

`GardenIndex::references` for a page SHALL include the key of each property line whose key Logseq 0.10.15 makes that page for, in any letter case: every key except built-in keys and the keys and pages in `:property-pages/excludelist`, and no key when `:property-pages/enabled?` is neither `true` nor `nil`. The hover's reference count SHALL count them. Renaming a page SHALL leave property keys unchanged.

#### Scenario: Blocks that write the key
- **WHEN** a page writes `status:: open` before its first bullet, a block writes `Status:: done`, another block links `[[status]]`, and a client asks for references on `[[status]]`
- **THEN** the answer holds `status`, `Status` and `[[status]]`, and the hover on `[[status]]` says `3 references`

#### Scenario: A built-in key
- **WHEN** a block writes `collapsed:: true`
- **THEN** references on `[[collapsed]]` do not include that line

#### Scenario: Excluded keys and property pages off
- **WHEN** `logseq/config.edn` sets `:property-pages/excludelist [:status]`, or `:property-pages/enabled? false`
- **THEN** references on `[[status]]` hold only `[[status]]`

### Requirement: Run the namespace hierarchy journey

`mise run lsp:journeys <garden>` SHALL also sample namespaces that have pages under them and that the garden's latest journals link, or whose pages they link. For each one it SHALL write a link to the namespace in today's journal, hover the link and check that the hover shows `Hierarchy`, the first page under the namespace and, when one is among the rows the hover lists, a page that only links name; then type the namespace and a slash, find the first page among the first ten completion items, and go to its definition. When the garden sets `:lsg/hierarchy-rows :with-files`, the journey SHALL sample only namespaces with a page with a file under them, SHALL expect the hover to list the first of those pages, labelled by its path below the namespace, and SHALL NOT expect a page that only links name. The report SHALL name the setting.

#### Scenario: The fixture garden
- **WHEN** a developer runs `mise run lsp:journeys tests/fixtures/lsp-garden --check`, whose journal links `[[fruit/apple]]`
- **THEN** the journey samples `fruit`, every step passes, and the task exits 0

#### Scenario: A journal that links no namespace
- **WHEN** no name the latest journals link has pages under it or under one of its namespace parents
- **THEN** the journey has no results, and `--check` exits 1, as for a journey with no names

#### Scenario: A garden that lists only pages with a file
- **WHEN** a garden sets `:lsg/hierarchy-rows :with-files` and its journals link `Person/Andrew Huberman`, whose first row in Logseq is `book`, a level no file holds, and whose first page with a file is `Person/Andrew Huberman/Book/26/Protocols`
- **THEN** the journey expects the hover to list `Book/26/Protocols`, and the completion step still looks for `Person/Andrew Huberman/book`

### Requirement: Follow the Hierarchy rows setting in a hover

The Hierarchy list at the end of a page's hover SHALL follow the garden's `:lsg/hierarchy-rows` setting, as the published Hierarchy section does. With `:logseq`, the default, the list SHALL hold every page under the page as a nested list. With `:with-files`, the list SHALL hold only the pages under it that have a file, each by its full name after the page's own.

#### Scenario: Default hover lists every level
- **WHEN** a garden without `:lsg/hierarchy-rows` has files for `Show/Episode/Asset/Audio/Full/mp3` and `Show/Episode/Asset/Audio/Trimmed/mp3`, and the cursor is on `[[Show/Episode]]`
- **THEN** the hover's Hierarchy nests `Asset`, `Audio`, `Full`, `mp3`, `Trimmed` and `mp3`

#### Scenario: With files, the hover lists only pages with a file
- **WHEN** the same garden sets `:lsg/hierarchy-rows :with-files`
- **THEN** the hover's Hierarchy lists `Asset/Audio/Full/mp3` and `Asset/Audio/Trimmed/mp3`

### Requirement: Read a page link whose name holds an escape

The language server SHALL read a page link whose name holds a backslash escape as a link to the name the parser reads, as Logseq does, with the written text between the brackets as the name's range.

#### Scenario: An escaped underscore
- **WHEN** a block writes `[[¯\_(ツ)_/¯]]` and a page file is titled `¯_(ツ)_/¯`
- **THEN** the link leads to that page, and its namespace parent `¯_(ツ)_` is a link-only page, as the publisher finds it

### Requirement: Read a Markdown link to a file as a page link

The language server SHALL read a Markdown link to a file in block text as a link to the page named by the first plain text of its label, as Logseq 0.10.15's `get-page-reference` does ([`block.cljs` L37-L66](https://github.com/logseq/logseq/blob/0.10.15/deps/graph-parser/src/logseq/graph_parser/block.cljs#L37-L66)). A link in a property value SHALL name no page, and an asset path SHALL name no page for itself or its folders.

#### Scenario: A file link in a block
- **WHEN** a block writes `[terminology.md](terminology.md)`
- **THEN** completion, hover and references know the page `terminology.md`

#### Scenario: A file link in a property value
- **WHEN** a page writes `source-md:: [Report.md](../assets/Report.md)`
- **THEN** no page `Report.md` is known

#### Scenario: An asset path
- **WHEN** a block writes `[[../assets/report.pdf]]`
- **THEN** neither `../assets` nor `..` is a page

### Requirement: Run the task journey

`mise run lsp:journeys <garden>` SHALL also sample up to `--per-kind` texts of the tasks the garden's latest journals write, without their markers and leaving out texts with a slash, or one stand-in text when they write none. For each text it SHALL, in today's journal and with the plugin's `:Lsg task` command, write the text and `/todo`, check that completion offers `TODO` and that applying it writes `TODO` at the start of the block, run `:Lsg task` and check for `DOING`, run it again and check for `DONE`, and run it on a block without a marker and check for the first marker of the garden's workflow: `TODO` when `logseq/config.edn` sets `:preferred-workflow :todo`, otherwise `LATER`. When the garden tracks time, the block SHALL hold an open clock line after `DOING` and a closed one after `DONE`; when it sets `:feature/enable-timetracking? false`, the block SHALL hold no clock line. The report SHALL name the workflow and whether the garden tracks time.

#### Scenario: The fixture garden

- **WHEN** a developer runs `mise run lsp:journeys tests/fixtures/lsp-garden --check`, whose journals write no task and which tracks time
- **THEN** the task journey uses the stand-in text, finds an open clock line after `DOING` and a closed one after `DONE`, every step passes, and the task exits 0

#### Scenario: A garden with the TODO workflow and no time tracking

- **WHEN** the garden sets `:preferred-workflow :todo` and `:feature/enable-timetracking? false`
- **THEN** the journey expects no clock line after `DOING` or `DONE`, and `TODO` on a block without a marker

### Requirement: Run the rename journey

`mise run lsp:journeys <garden>` SHALL also sample up to `--per-kind` pages with a file that the garden's latest journals link and that the garden links at most fifty times, leaving out a page on the same namespace path as one already taken. For each page it SHALL, on its copy of the garden, write a link to the page in today's journal, check that go to definition opens a file, rename the page at the link with `vim.lsp.buf.rename` to its name and ` Renamed`, run `:wall`, and check that the old file is gone, that the journal's link holds the new name and leads to another file, that no page or journal writes `[[` and the old name followed by `]]` or `/`, in any letter case, and that the pages and journals write the new name in that way at least as often as they wrote the old one before the rename.

#### Scenario: The fixture garden
- **WHEN** a developer runs `mise run lsp:journeys tests/fixtures/lsp-garden --check`
- **THEN** the rename journey renames the sampled pages, every step passes, and the task exits 0

#### Scenario: A page under a sampled page
- **WHEN** the latest journals link both `Fruit` and `Fruit/Apple`, and the sample takes `Fruit`
- **THEN** the sample leaves out `Fruit/Apple`, which moves with the rename of `Fruit`

### Requirement: Run the tag journey

`mise run lsp:journeys <garden>` SHALL also sample up to `--per-kind` names that any file of the garden writes after `#` or in a `tags::` value, leaving out journals. For each name it SHALL, in today's journal, type `- Note #` and the start of the name, four characters at a time and never past its first space, until completion lists the page among its first ten items; check that accepting the item writes `#` and the name, or `#[[`, the name and `]]`, the bracketed form being the only one allowed for a name with a space; and check that go to definition leads inside the garden, to a file under `pages/` when the page has a file.

#### Scenario: A tag whose page has no file
- **WHEN** the garden writes `#Technical` and no file holds that page
- **THEN** go to definition leads to the file Logseq would create for it, which does not exist, and the step passes

### Requirement: Give each journey its own copy of the garden

`mise run lsp:journeys` SHALL run each journey on a fresh copy of the garden, so that the edits one journey makes, such as a rename, do not change the names another journey samples.

#### Scenario: A rename before the tag journey
- **WHEN** the rename journey renames `Recipes` and the tag journey then samples `recipes`
- **THEN** the tag journey finds `Recipes` in its copy and its steps pass

### Requirement: Count the pages under a namespace in a code lens

The server SHALL offer `textDocument/codeLens`. For a page that has rows in the Hierarchy its hover shows, it SHALL answer with one lens at the start of the first line, titled with the number of those rows, `page` or `pages`, `under` and the page's name, whose command is `lsg.namespacePages` with the page's URI as its argument. For a journal, a document with no title, or a page with no rows, it SHALL answer with no lens. The rows SHALL follow `:lsg/hierarchy-rows` as the hover does.

#### Scenario: A namespace page

- **WHEN** a client asks for the code lenses of `pages/Fruit.md` and the garden has `Fruit/Apple`, `Fruit/Apple/Red Delicious`, `Fruit/Pear` and a link to `Fruit/Quince`
- **THEN** the answer is one lens at 0:0 titled `4 pages under Fruit` that runs `lsg.namespacePages`

#### Scenario: A page with nothing under it

- **WHEN** a client asks for the code lenses of `pages/Fruit___Pear.md`
- **THEN** the answer is empty

### Requirement: List the pages under a namespace with a command

The server SHALL list `lsg.namespacePages` among its commands. Run with a page's URI, it SHALL answer with each page under that page, in the order of the Hierarchy, as an object with the page's `name`, the `uri` of its file or of the file Logseq would create for it, a `range` at the start of that file, and `exists`, which tells whether the file exists. For an unknown page or a page with nothing under it, it SHALL answer with an empty list.

#### Scenario: A linked page with no file

- **WHEN** a client runs `lsg.namespacePages` on `pages/Fruit.md` and only a link names `Fruit/Quince`
- **THEN** the answer includes `Fruit/Quince` with the URI of `pages/Fruit___Quince.md` and `exists` false

### Requirement: Pick a page under a namespace in Neovim

The plugin's `:Lsg hierarchy` and its key, and the code lens command `lsg.namespacePages`, SHALL offer the pages under the page in the buffer with `vim.ui.select` and open the one picked, and `mise run lsp:nvim-check` SHALL check them on the fixture garden.

#### Scenario: Pick Fruit/Pear

- **WHEN** `:Lsg hierarchy` runs in `pages/Fruit.md` of the fixture garden and `Fruit/Pear` is picked
- **THEN** it offered `Fruit/Apple`, `Fruit/Pear` and `Fruit/Quince (no file)`, and `pages/Fruit___Pear.md` is open

### Requirement: Check the namespace code lens in the namespace journey

The namespace journey of `mise run lsp:journeys` SHALL, for each sampled namespace with a file, go to the definition of its link, ask for the code lenses of that page, and check that the first is titled with the number of rows its hover's Hierarchy lists, counting under `:lsg/hierarchy-rows :with-files` only the rows that have a file or are an alias.

#### Scenario: A namespace with a namespaced alias under it

- **WHEN** the garden's `pages/gh-dash.md` declares `alias:: [[GitHub/CLI/Extension/gh-dash]]` and the journey samples `GitHub/CLI/Extension`
- **THEN** the expected count includes that alias, and the step passes

### Requirement: Match typed words without punctuation in block completion

After `((`, the server SHALL split the typed text into words of letters, digits and combining marks, leaving out punctuation, and SHALL offer each block whose text holds every one of those words, as Logseq's `((` menu does.

#### Scenario: Words written as links

- **WHEN** a block reads `[[apt]], [[pacman]], [[snap]]` and a client asks for completion after `((apt, pacman, snap,`
- **THEN** the answer offers that block

### Requirement: Run the block reference journey

`mise run lsp:journeys <garden>` SHALL also sample up to `--per-kind` blocks with an id that the garden references and that no other block writes, and up to `--per-kind` blocks of the latest journals without an id, each with at least three words of plain text. For each block it SHALL, in today's journal, type `- See ((` and the block's first three words, then one more word at a time, until completion lists the block among its first ten items; accept the item by applying its text edit and `additionalTextEdits` and running its command; check that the line then holds `((id))`, with the block's own id when it has one; for a block without an id, check that the block's file holds the new id under the block; and check that hover on the reference shows the block's text and that go to definition opens the block's file at the block. Finding the block after its first three words SHALL be reported, not checked. The journey SHALL write every step's detail as valid UTF-8.

#### Scenario: A block without an id in another file

- **WHEN** the journey samples a journal block without an id, in a file other than today's journal, and accepts its completion item
- **THEN** the item's `lsg.writeBlockId` command writes the reference and `id::` with the new id under the block, and hover and go to definition then find the block

#### Scenario: A block without an id in today's journal

- **WHEN** the journey samples a block without an id from the journal that is today's journal, and accepts its completion item
- **THEN** the item's command writes `id::` and the new id under the block in the buffer and the reference with that id, and hover and go to definition then find the block

### Requirement: Open a page by its name

The `initialize` response SHALL list `lsg.openPage` in `executeCommandProvider.commands`. For `workspace/executeCommand` with that command and a page name, the server SHALL answer with the `uri` of the page's file, the page's `title` and whether the file `exists`. A name that is a page's title or one of its aliases SHALL lead to that page's file, and the title SHALL be the page's title. Any other name SHALL lead to the file Logseq would create for it under the garden's `:file/name-format`, with the trimmed name as the title. When the name matches several files, the server SHALL answer with the first by path. The server SHALL create no file, and SHALL answer with an error for a name that is empty or not a string.

#### Scenario: A page with a file

- **WHEN** a client runs `lsg.openPage` with `fruit/pear` in the LSP fixture garden
- **THEN** the answer holds the URI of `pages/Fruit___Pear.md`, the title `Fruit/Pear` and `exists` true

#### Scenario: An alias

- **WHEN** a client runs `lsg.openPage` with `Malus`
- **THEN** the answer holds the URI of `pages/Fruit___Apple.md` and the title `Fruit/Apple`

#### Scenario: A new page

- **WHEN** a client runs `lsg.openPage` with `Fruit/Plum`
- **THEN** the answer holds the URI of `pages/Fruit___Plum.md` and `exists` false, and the garden holds no such file afterwards

#### Scenario: A namespace child of a page without a file

- **WHEN** a client runs `lsg.openPage` with `Fruit/Quince/Seed`, and `Fruit/Quince` has no file
- **THEN** the answer holds the URI of `pages/Fruit___Quince___Seed.md` and `exists` false

#### Scenario: A name that is empty

- **WHEN** a client runs `lsg.openPage` with `  `
- **THEN** the server answers with an error and sends no `window/showDocument`

### Requirement: Show the page in the editor

When the client supports `window/showDocument`, the server SHALL send that request for `lsg.openPage` with the page's `uri` and `takeFocus` set. For a client without that support it SHALL send no such request.

#### Scenario: A client that shows documents

- **WHEN** a client that supports `window/showDocument` runs `lsg.openPage` with `Fruit/Plum`
- **THEN** the server sends `window/showDocument` with the URI of `pages/Fruit___Plum.md` and `takeFocus` true

#### Scenario: A client that shows no documents

- **WHEN** the client's capabilities leave out `window.showDocument.support`
- **THEN** the server answers with the `uri` and sends no `window/showDocument`

### Requirement: Complete a page name

The `initialize` response SHALL list `lsg.pageNames` in `executeCommandProvider.commands`. For that command with an argument object holding `typed`, the server SHALL answer with `names`, the names that completion after `[[` offers for the same typed text, in the same order, at most 100 of them. When the object also holds `textDocument` with the URI of a page of the garden, the answer SHALL hold `namespace`, the part of that page's title up to and including its last `/`, or an empty string for a title without `/`.

#### Scenario: A namespace and a slash

- **WHEN** a client runs `lsg.pageNames` with `{"typed": "Fruit/"}` in the LSP fixture garden
- **THEN** `names` starts with `Fruit`, `Fruit/Pear` and `Fruit/Apple`, as Logseq's `[[` menu lists them

#### Scenario: An alias and a namespace parent

- **WHEN** a client runs `lsg.pageNames` with `{"typed": "mal"}` and then with `{"typed": "Fru"}`
- **THEN** the first answer's `names` holds `Malus`, and the second holds `Fruit`

#### Scenario: The namespace of the current page

- **WHEN** a client runs `lsg.pageNames` with `{"typed": "", "textDocument": {"uri": <pages/Fruit___Apple.md>}}`, and then with the URI of `pages/Recipes.md`
- **THEN** the first answer holds the namespace `Fruit/` and no names, as Logseq's menu offers none for blank typed text, and the second holds the namespace `""`

### Requirement: Neovim opens a page by its name

lsg's Neovim plugin SHALL give `:Lsg page`, which runs `lsg.openPage` with its argument, completes the argument with `lsg.pageNames`, and puts `-` in the empty buffer of a page without a file. In a Logseq graph buffer the plugin SHALL map `<localleader>p` to type `:Lsg page ` and `<localleader>P` to type `:Lsg page ` followed by the current page's namespace. `mise run lsp:nvim-check` SHALL run the command with the plugin's defaults on a copy of the fixture garden in a folder of a git repository. The check SHALL pass only when Neovim opens the file of a page, the file of the page an alias names, and buffers for the new pages `Fruit/Plum` and `Fruit/Quince/Seed`, where `Fruit/Quince` has no file either. Each new page's buffer SHALL hold `-`, with no file on disk. Command-line completion of `:Lsg page Fruit/` SHALL offer `Fruit/Apple`.

#### Scenario: The check opens a new page

- **WHEN** the task runs `:Lsg page Fruit/Plum` in the copy of the fixture garden
- **THEN** the current buffer is `pages/Fruit___Plum.md` and holds `-`, and the garden holds no such file

#### Scenario: The check opens an alias

- **WHEN** the task runs `:Lsg page Malus`
- **THEN** the current buffer is `pages/Fruit___Apple.md`

#### Scenario: The check completes a name

- **WHEN** the task asks for the command-line completion of `Lsg page Fruit/`
- **THEN** the list holds `Fruit/Apple`

### Requirement: Warn about a page name that is not URL-safe

A page name is URL-safe when each segment between `/` contains only letters, digits, `-`, `.`, `_` and `~`, does not start with `.`, and has no `_` next to a `/`. Logseq writes such a `_` as `%5F` in a `:triple-lowbar` file name, so that it cannot be read as part of the `___` that stands for `/`. A letter outside ASCII SHALL count as safe. When the garden's `logseq/config.edn` sets the top-level key `:lsg/url-safe-page-names` to `true`, the index SHALL list a `url-unsafe-page-name` warning for each page whose name is not URL-safe. A journal SHALL get no such warning. The warning's range SHALL be the value of the page's leading `title::` property, or the page's first line when it has none. Its message SHALL name the page and what makes the name unsafe. Without the key, or with `false`, the index SHALL list no such warning. The server SHALL publish the warning for an open document only, and SHALL publish it again when the setting or the page's name changes.

#### Scenario: A page with a space

- **WHEN** the key is `true` and a client opens `pages/Pear tart.md`, whose first line is `- Bake at 180`
- **THEN** it receives one warning with the code `url-unsafe-page-name` on `- Bake at 180`, whose message is `The page name Pear tart is not URL-safe: it has a space`

#### Scenario: A page with a percent escape

- **WHEN** the key is `true` and a client opens `pages/Music___Note___4___G%23.md`, which holds `title:: Music/Note/4/G#`
- **THEN** it receives one `url-unsafe-page-name` warning on `Music/Note/4/G#` after `title:: `, whose message ends `it has #`

#### Scenario: A garden without the key

- **WHEN** `logseq/config.edn` has no `:lsg/url-safe-page-names`, or sets it to `false`, and a client opens `pages/Pear tart.md`
- **THEN** it receives no `url-unsafe-page-name` warning

#### Scenario: Safe names and journals

- **WHEN** the key is `true` and a client opens `pages/Fruit___Pear-Tart.md` or a journal such as `journals/2026_12_05.md`
- **THEN** it receives no `url-unsafe-page-name` warning

#### Scenario: A garden in a folder of a repository

- **WHEN** the garden is the folder `docs/` of a git repository, the client's workspace folder is that garden, and the key is `true`
- **THEN** a page with a space gets the warning and its quick fix works as in a garden at the repository's root

#### Scenario: A comma that the URL encodes

- **WHEN** the key is `true` and a client opens the page `Link a Page, Follow It`
- **THEN** its warning's message ends `it has a space and ,`

#### Scenario: A letter outside ASCII

- **WHEN** the key is `true` and a client opens the page `Person/Grégory-Pakosz`
- **THEN** it receives no `url-unsafe-page-name` warning

### Requirement: Offer a rename to a URL-safe name as a quick fix

For `textDocument/codeAction`, the server SHALL answer for a `url-unsafe-page-name` warning when the requested range touches the warning's range or the start of the warning's line, so a cursor on `title::` finds the warning. The server SHALL suggest a name built from each segment of the page's name between `/`. In each segment, the server SHALL write a word made of a letter `A` to `G` and `#`, such as `G#`, as `G-sharp`; drop every `?`, `"`, `,`, `'`, `!`, `(` and `)`; drop a `:` that comes before white space or the end of the segment; and join the remaining words with `-`, after splitting at white space and leaving out words made only of hyphens. When the suggestion is not URL-safe or leaves a segment empty, the server SHALL offer no action for the warning.

Otherwise the server SHALL answer with one preferred action of the kind `quickfix`, titled `Rename page to <name>`, or `Merge page into <name>` when the rename merges the page into another page, whose `edit` is the workspace edit `textDocument/rename` gives for that page and name. When the rename is refused, or the client lacks a resource operation the edit needs, the server SHALL send the action with `disabled.reason` set to the rename's error message to a client that lists `codeAction.disabledSupport`, and SHALL leave it out for any other client. After a merge from the page's own document, the server SHALL show the page that received the blocks, as it does after a rename.

#### Scenario: Rename a page with a space

- **WHEN** a client that lists the `rename` resource operation asks for code actions on the warning of `pages/Pear tart.md`, which `pages/Recipes.md` links as `[[Pear tart]]`, and applies the action
- **THEN** the answer holds `Rename page to Pear-tart`, the file is `pages/Pear-tart.md`, and `pages/Recipes.md` links `[[Pear-tart]]`

#### Scenario: Spell out a sharp

- **WHEN** a client asks for code actions on the warning of the page `Music/Note/4/G#`
- **THEN** the answer holds `Rename page to Music/Note/4/G-sharp`, and the edit renames the file to `pages/Music___Note___4___G-sharp.md`

#### Scenario: A question

- **WHEN** a client asks for code actions on the warning of the page `Q/Can I record here?`
- **THEN** the answer holds `Rename page to Q/Can-I-record-here`

#### Scenario: A name the rule cannot suggest

- **WHEN** a client asks for code actions on the warning of the page `Plan *draft*`
- **THEN** the answer holds no action for the warning

#### Scenario: The suggested name is another page's title

- **WHEN** the garden holds the page `Pear-tart` and a client asks for code actions on the warning of `Pear tart`
- **THEN** the answer holds `Merge page into Pear-tart`, whose edit deletes `pages/Pear tart.md` and adds its blocks to `pages/Pear-tart.md`

#### Scenario: The suggested name is another page's alias

- **WHEN** another page writes `alias:: Pear-tart` and a client that lists `codeAction.disabledSupport` asks for code actions on the warning of `Pear tart`
- **THEN** the answer holds `Rename page to Pear-tart` with a `disabled.reason` that starts `cannot rename:`, and a client without `disabledSupport` gets no action for the warning

#### Scenario: Drop a comma

- **WHEN** a client asks for code actions on the warning of the page `Link a Page, Follow It`
- **THEN** the answer holds `Rename page to Link-a-Page-Follow-It`

### Requirement: Open a page by a name that is not URL-safe

In a garden whose `logseq/config.edn` sets `:lsg/url-safe-page-names true`, `lsg.openPage` with a name that leads to no file and that is not URL-safe SHALL show no document and SHALL answer with the page's `uri`, its `title`, `exists` false, `unsafe` true and `suggestion`, the URL-safe name the server suggests or null. With a second argument `{"keepName": true}`, the server SHALL show and answer for the typed name as for any new page. A name that leads to a file, an alias or a journal, and every name in a garden without the setting, SHALL open as before.

#### Scenario: A new name with a space asks first

- **WHEN** a client runs `lsg.openPage` with `Pear tart` in a copy of the LSP fixture garden that sets `:lsg/url-safe-page-names true`
- **THEN** the answer holds `unsafe` true and `suggestion` `Pear-tart`, the server sends no `window/showDocument`, and the garden holds no `pages/Pear tart.md`

#### Scenario: Keeping the typed name opens it

- **WHEN** the client runs `lsg.openPage` with `Pear tart` and `{"keepName": true}` in that garden
- **THEN** the server shows `pages/Pear tart.md` and writes no file

#### Scenario: An existing page with an unsafe name opens

- **WHEN** the client runs `lsg.openPage` with `multi word` in that garden
- **THEN** the server shows `pages/multi word.md` and the answer holds no `unsafe`

#### Scenario: A garden without the setting opens the name

- **WHEN** a client runs `lsg.openPage` with `Pear tart` in the LSP fixture garden
- **THEN** the server shows `pages/Pear tart.md`

### Requirement: Neovim asks which name to use for a page that is not URL-safe

When `lsg.openPage` answers with `unsafe`, lsg's Neovim plugin SHALL ask with `vim.ui.select` between the suggestion, when there is one, and the typed name, and SHALL run `lsg.openPage` with the choice and `{"keepName": true}`. The new page's buffer SHALL hold `-`, with no file on disk. `mise run lsp:nvim-check` SHALL run `:Lsg page` in a copy of the fixture garden that sets the key, once choosing the suggestion and once the typed name.

#### Scenario: Choosing the suggestion

- **WHEN** the check runs `:Lsg page Pear tart` and picks the first item
- **THEN** the items were `Pear-tart` and `Pear tart`, and the buffer is `pages/Pear-tart.md` holding `-`, with no file on disk

#### Scenario: Keeping the typed name

- **WHEN** the check runs `:Lsg page Plum jam` and picks the last item
- **THEN** the buffer is `pages/Plum jam.md` holding `-`

### Requirement: Block journey compares text with runs of spaces collapsed

The block reference journey of `mise run lsp:journeys` SHALL compare a block's text with each run of spaces collapsed to one space, both in the completion item's first line and in the block's file line, because the server collapses spaces in the text it offers.

#### Scenario: A block with two spaces in a row

- **WHEN** the journey samples a block written as `ensure the [[Page]]  for [[Other]]`, with two spaces before `for`
- **THEN** it finds the block's completion item, finds the block's `id::` line in its file, and checks that go to definition opens the block

### Requirement: Block journey types bracket-joined words apart

The words that `mise run lsp:replay` and `mise run lsp:journeys` type for a block SHALL split where one bracketed group meets the next before the brackets are removed, because a person types `[CTRL][2]` as `CTRL 2`. Logseq 0.10.15's `((` menu, read headless, shows nothing for `Widen Grid CTRL2` and shows the block `Widen Grid [CTRL][2] [CMD][2]` for `Widen Grid CTRL 2`.

#### Scenario: A block with bracketed key names

- **WHEN** the journey samples the block `Widen Grid [CTRL][2] [CMD][2]`
- **THEN** it types `Widen Grid CTRL 2 CMD 2`, one word at a time, and the menu lists the block

### Requirement: Name a pasted file and its link as Logseq does

The `initialize` response SHALL list `lsg.assetLink` in `executeCommandProvider.commands`. For `workspace/executeCommand` with that command and an argument object holding `textDocument` with the URI of a file of the garden and `fileName`, the name of the file being pasted, the server SHALL answer with:

- `path`: `assets/<name>` relative to the garden root, where `<name>` is the name Logseq 0.10.15's `save-assets!` gives the first file of a paste ([editor.cljs#L1405-L1419](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/editor.cljs#L1405-L1419)): the file name's stem with each space, `%` and `/` replaced by `_`, then `_`, the current time in milliseconds since the Unix epoch and `_0`, with each run of `_` collapsed into one, then the extension;
- `uri`: the URI of that file;
- `link`: the link Logseq's `upload-asset` inserts ([editor.cljs#L1515-L1559](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/editor.cljs#L1515-L1559), [assets.cljs#L117-L127](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/assets.cljs#L117-L127)): `[<fileName>](<path>)`, where `<path>` runs from the document's folder to the file and is not percent-encoded.

The link SHALL start with `!` when the file's extension, in any letter case, is `pdf` or one of Logseq 0.10.15's image, audio or video formats. Logseq's link test leaves out `mkv`, `wma` and `ogg`, so their links start without `!`.

The extension SHALL be the part of the name from its last `.` when that part is one of the formats Logseq lists in `extname-of-supported?` ([config.cljs#L112-L147](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/config.cljs#L112-L147), with the text formats of [graph_parser/config.cljs#L61-L64](https://github.com/logseq/logseq/blob/0.10.15/deps/graph-parser/src/logseq/graph_parser/config.cljs#L61-L64)), and otherwise the part from the first `.` after the name's first character. The server SHALL write no file and create no folder. It SHALL answer with an error when `fileName` is missing, empty or not a string, and when the URI is outside the garden.

The command creates no page: it names a file in `assets/`, and Logseq reads no page from that folder. The command always names a file in `assets/`, even when `:assets/alias-dirs` in `logseq/config.edn` sends that extension to another folder.

#### Scenario: A screenshot pasted into a journal

- **WHEN** a client runs `lsg.assetLink` with `{"textDocument": {"uri": <journals/2026_01_02.md>}, "fileName": "image.png"}` in the LSP fixture garden at a time `<ms>` milliseconds since the Unix epoch
- **THEN** the answer holds `path` `assets/image_<ms>_0.png`, the URI of that file, and `link` `![image.png](../assets/image_<ms>_0.png)`, and the garden has no new file

#### Scenario: A name with spaces and a non-image file

- **WHEN** a client runs `lsg.assetLink` from `pages/Recipes.md` with `fileName` `My  notes%2.txt`
- **THEN** `path` is `assets/My_notes_2_<ms>_0.txt` and `link` is `[My  notes%2.txt](../assets/My_notes_2_<ms>_0.txt)`, with no `!`

#### Scenario: A page in a subfolder of pages

- **WHEN** a client runs `lsg.assetLink` from `pages/archive/Old.md` with `fileName` `image.png`
- **THEN** `link` is `![image.png](../../assets/image_<ms>_0.png)`

#### Scenario: A missing file name

- **WHEN** a client runs `lsg.assetLink` with `{"textDocument": {"uri": <pages/Recipes.md>}, "fileName": ""}`
- **THEN** the server answers with an error

### Requirement: Link a file in assets/ for gx

For `textDocument/documentLink`, the server SHALL also answer one link for each link or image whose destination Logseq reads as a file of the garden's `assets/` folder and whose file exists. The link SHALL cover the whole link or image, target the file's `file:` URI and have the tooltip `Open assets/<path>`. A link whose file does not exist SHALL get no document link.

#### Scenario: A link and an image to the same file

- **WHEN** a page holds `[the report](../assets/report.pdf)` and `![](../assets/report.pdf)`, the file `assets/report.pdf` exists, and a client asks for document links
- **THEN** the answer holds one link for each, both targeting the URI of `assets/report.pdf`, the first with the tooltip `Open assets/report.pdf`

#### Scenario: A file that does not exist

- **WHEN** a page holds `[file](../assets/gone.pdf)` and `assets/gone.pdf` does not exist
- **THEN** the answer holds no link for it

### Requirement: Link a PDF highlight to its page for gx

For `textDocument/documentLink`, the server SHALL also answer a link for each PDF highlight block and for each block reference or block embed of one, as a click on either opens the PDF at the highlight's page in Logseq 0.10.15 ([`block.cljs` reference](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/block.cljs#L868-L922), [`block.cljs` prefix](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/block.cljs#L1975-L2000), [`open-block-ref!`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/extensions/pdf/assets.cljs#L220-L237)).

A PDF highlight block is a block whose `ls-type::` is `annotation` and whose `hl-page::` is a whole number of 1 or more. Its PDF is the one its page's `file-path::` property names: a file of the garden's `assets/` folder, an absolute path or a `file:` URI, either one with percent escapes, or an `http` or `https` URL. A page with no `file-path::` whose title starts with `hls__` names `assets/<rest of the title>.pdf`, as Logseq does. A highlight whose PDF is a local file that does not exist, or that has no PDF, SHALL get no link.

The link for the highlight block SHALL cover the text of the block's bullet line, after the `- `. The link for a reference or embed SHALL cover the whole reference or embed. Each link SHALL target the PDF's `file:` URI, or its URL, followed by `#page=<n>`, and have the tooltip `Open <file name> at page <n>`.

The links name no page, so the page cases of the Logseq parity rule do not apply.

#### Scenario: A highlight block on its hls__ page

- **WHEN** `pages/hls__paper_1700000000000_0.md` holds `file-path:: ../assets/paper_1700000000000_0.pdf` and a block `- The key sentence` with `ls-type:: annotation`, `hl-page:: 3` and an `id::`, the PDF exists, and a client asks for that page's document links
- **THEN** the answer holds a link over `The key sentence` targeting the PDF's URI with `#page=3`, with the tooltip `Open paper_1700000000000_0.pdf at page 3`

#### Scenario: A reference to a highlight from a journal

- **WHEN** a journal holds `- see ((<id>))` where `<id>` is that highlight block's id
- **THEN** the journal's document links hold one over `((<id>))` with the same target

#### Scenario: An hls__ page without file-path

- **WHEN** `pages/hls__paper.md` has no `file-path::` and `assets/paper.pdf` exists
- **THEN** each highlight block on it targets `assets/paper.pdf` with its page

#### Scenario: A PDF that does not exist

- **WHEN** a highlight's page names `../assets/gone.pdf` and the file does not exist
- **THEN** neither the block nor a reference to it gets a link

#### Scenario: A block without ls-type annotation

- **WHEN** a block has `hl-page:: 3` and no `ls-type:: annotation`, or a reference names a block that is not a highlight
- **THEN** the answer holds no highlight link for it

### Requirement: Copy a file into assets/ as Logseq does

The `initialize` response SHALL list `lsg.addAsset` in `executeCommandProvider.commands`. For `workspace/executeCommand` with that command and an argument object holding `textDocument`, the URI of a file of the garden, and `source`, the absolute path of a file anywhere on disk, the server SHALL copy the file into the garden's `assets/` folder, creating the folder when it is missing, as Logseq 0.10.15's `save-assets!` copies a file that `/Upload an asset`, a drop or a paste adds ([editor.cljs#L1405-L1419](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/editor.cljs#L1405-L1419), [`upload-asset`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/editor.cljs#L1530-L1559)). It SHALL answer with `path`, `uri` and `link` as `lsg.assetLink` answers for the source's file name, so the copy has the name Logseq gives it, `<stem>_<ms>_0<extension>`, and the link is `![name](path)` for an image, audio, video or PDF file and `[name](path)` for any other file ([assets.cljs#L117-L128](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/assets.cljs#L117-L128)).

The server SHALL answer with an error, and copy nothing, when `source` is missing, is not a string, is not an absolute path, or names something other than a readable regular file, or when the URI is outside the garden. A failed copy SHALL leave no partial file.

When a file in `assets/` already has the copy's name, as when the same file is added twice in one millisecond, the server SHALL raise the count at the end of the name, from `_0` to `_1` and on, and copy the file to the first name no file has. Logseq 0.10.15 writes over a file with the same name ([editor.cljs#L1405-L1451](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/editor.cljs#L1405-L1451)); the server SHALL keep the earlier file instead. The server SHALL create each name only when no file has it, so two copies at the same moment never write the same file.

The command creates no page: it adds a file to `assets/`, and Logseq reads no page from that folder. The link it answers names no page either, so the page cases of the Logseq parity rule do not apply.

#### Scenario: A PDF added to a journal

- **WHEN** a client runs `lsg.addAsset` with `{"textDocument": {"uri": <journals/2026_01_02.md>}, "source": "/elsewhere/report.pdf"}` in a copy of the LSP fixture garden, which has no `assets/` folder, at a time `<ms>` milliseconds since the Unix epoch
- **THEN** `assets/report_<ms>_0.pdf` holds the bytes of `/elsewhere/report.pdf`, the source is unchanged, and the answer holds that path, its URI and `link` `![report.pdf](../assets/report_<ms>_0.pdf)`

#### Scenario: A document that Logseq links without embedding

- **WHEN** a client runs `lsg.addAsset` from `pages/Recipes.md` with `source` naming `/elsewhere/My budget.xlsx`
- **THEN** `assets/My_budget_<ms>_0.xlsx` holds the file and `link` is `[My budget.xlsx](../assets/My_budget_<ms>_0.xlsx)`, with no `!`

#### Scenario: A source that is not a file

- **WHEN** a client runs `lsg.addAsset` with a `source` that does not exist, or that names a folder, or with a relative `source`, or from a document outside the garden
- **THEN** the server answers with an error and the garden has no new file

#### Scenario: The same file added twice in one millisecond

- **WHEN** a client adds `/elsewhere/My photo.png` to `assets/` three times at the same time `<ms>`
- **THEN** the copies are `assets/My_photo_<ms>_0.png`, `assets/My_photo_<ms>_1.png` and `assets/My_photo_<ms>_2.png`, each holds the bytes of the source, and no call answers with an error

### Requirement: Replace a block reference with the block's text or an embed

The `initialize` response SHALL list `refactor.inline` and `refactor.rewrite` among `codeActionProvider.codeActionKinds`. For `textDocument/codeAction`, when the requested range touches a `((id))` whose id a block writes, the server SHALL answer with an action titled `Replace with text`, of the kind `refactor.inline`, and an action titled `Replace with embed`, of the kind `refactor.rewrite`, as Logseq 0.10.15 offers on a reference ([`content.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/content.cljs#L319-L326)).

`Replace with text` SHALL put in place of `((id))` the block's lines without its children, its dash, its property lines and its `:LOGBOOK:` drawer, as Logseq's `mod+shift+r` does ([`editor.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/editor.cljs#L3752-L3765)). Each line after the first that holds text SHALL start with the indentation of the reference's bullet and two spaces. `Replace with embed` SHALL put `{{embed ((id))}}` in place of `((id))`.

The server SHALL offer neither action for a `((id))` inside an embed or a labelled link, or for an id that no block writes. The `only` list SHALL take each action as it takes any action of its kind. The request SHALL follow unsaved edits of the document.

#### Scenario: Replace a reference with a one-line block's text

- **WHEN** a client asks for code actions with the cursor on `((66f1a2b0-0000-4000-8000-000000000001))` in `- Compare with ((66f1a2b0-0000-4000-8000-000000000001)).`, and that block reads `- An apple is red or green.` with `id::` and `colour::` lines
- **THEN** the answer holds `Replace with text`, whose edit writes `An apple is red or green.` in place of the reference, and `Replace with embed`, whose edit writes `{{embed ((66f1a2b0-0000-4000-8000-000000000001))}}`

#### Scenario: A block with several lines stays in the reference's block

- **WHEN** the referenced block has a second line, a blank line and a third line after its properties and logbook, and the reference sits in a block indented with one tab
- **THEN** the text holds the first line, the second line after a tab and two spaces, an empty line, and the third line after a tab and two spaces

#### Scenario: The only list picks one action

- **WHEN** a client asks on the same reference with `only` set to `refactor.inline`, and then to `refactor.rewrite`
- **THEN** the first answer holds only `Replace with text` and the second only `Replace with embed`

#### Scenario: No action outside a plain reference

- **WHEN** a client asks on plain text, on the `((id))` of `{{embed ((id))}}` or `[label](((id)))`, or on a reference to an id no block writes
- **THEN** the answer holds neither action

### Requirement: Format a page

The server SHALL answer `textDocument/formatting` with the edits of the SDK's `format` module for the document's current text, in the negotiated position encoding, and with an empty list when nothing changes. It SHALL answer `textDocument/rangeFormatting` with the edits for each table that has a line in the range. The server SHALL ignore the request's formatting options, such as `tabSize` and `insertSpaces`, because a Logseq page keeps the indentation it was written with.

#### Scenario: Format an open page

- **WHEN** a client opens a page holding a ragged table inside a bullet and sends `textDocument/formatting` with `insertSpaces: true`
- **THEN** the server answers with one edit that replaces the table's lines with the aligned table, and the bullet's tab stays

#### Scenario: Format a range

- **WHEN** a page holds two ragged tables and the client sends `textDocument/rangeFormatting` for a range inside the second
- **THEN** the server answers with one edit, for the second table

### Requirement: `lsg.namespaceFiles` lists the files of a page and every page under it

The server SHALL list `lsg.namespaceFiles` among its commands. A client runs the command with either a page `name` or a `textDocument`. The answer's `name` SHALL be the page's title, or the name as the client wrote it when no file holds the page. The answer's `files` SHALL be the URIs of the files to search: the page's own file when it has one, then the file of each page under it at any depth, in the order of the Hierarchy, each file once. The pages under a page SHALL be the pages the hover's Hierarchy lists when `:lsg/hierarchy-rows` is `:logseq`. The command SHALL use that list whatever the garden sets `:lsg/hierarchy-rows` to: the setting's other value, `:with-files`, only hides pages that have no file, and the search reads only files. The name SHALL match without regard to letter case, and an alias SHALL answer for the page it names, with that page's title and the pages under that title. With `up`, a whole number, the command SHALL answer for the namespace that many levels above the page, dropping that many parts from the end of the page's title and keeping at least the first part. A journal, a document with no title, or a missing argument SHALL get null. Logseq 0.10.15 cannot limit its search to a namespace: its search filters are commands, pages, whiteboards, blocks, files, recents and the current page ([`cmdk.cljs` at 0.10.15](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/cmdk.cljs)). The pages the command counts as a namespace's are the ones Logseq's Hierarchy section shows ([`hierarchy.cljs` at 0.10.15](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/hierarchy.cljs)).

`lsg.namespaceFiles` SHALL handle each kind of page Logseq knows as follows. A page with a file adds its file. A page that only links, tags or a property value name has no file, so it adds none, and its own children with files are still found. A namespace parent with no file can be named, and answers with the files under it. A page whose file name differs from its title, through `title::` or `:file/name-format`, adds the file the index holds for it. A journal has no namespace and gets null. A page hidden by `:hidden` in `logseq/config.edn` is outside the index and adds nothing, as Logseq leaves it out of the graph; a page with `public:: false` is shown in Logseq's app and adds its file. The pages Logseq makes for property keys and the built-in pages, such as `TODO` and `Contents`, have no `/` in their names, so they sit under no namespace.

#### Scenario: A page and the pages under it

- **WHEN** a client runs `lsg.namespaceFiles` with the text document `pages/Fruit.md`, and the garden holds `pages/Fruit___Apple.md` and `pages/Fruit___Apple___Fuji.md`
- **THEN** the answer's `name` is `Fruit` and its `files` are the URIs of `pages/Fruit.md`, `pages/Fruit___Apple.md` and `pages/Fruit___Apple___Fuji.md`, in that order

#### Scenario: A namespace parent with no file

- **WHEN** a client runs `lsg.namespaceFiles` with `{ "name": "fruit/citrus" }`, no file holds `Fruit/Citrus`, and `pages/Fruit___Citrus___Lemon.md` exists while only a link names `Fruit/Citrus/Lime`
- **THEN** the answer's `files` are the URI of `pages/Fruit___Citrus___Lemon.md` alone

#### Scenario: A file name that differs from the title

- **WHEN** `pages/lemon-notes.md` holds `title:: Fruit/Citrus/Lemon Notes` and a client runs `lsg.namespaceFiles` with `{ "name": "Fruit/Citrus" }`
- **THEN** the answer's `files` hold the URI of `pages/lemon-notes.md`

#### Scenario: An alias

- **WHEN** `pages/Fruit.md` holds `alias:: Obst` and a client runs `lsg.namespaceFiles` with `{ "name": "Obst" }`
- **THEN** the answer's `name` is `Fruit` and its `files` start with the URI of `pages/Fruit.md`, followed by the files under `Fruit`

#### Scenario: A page whose alias is namespaced

- **WHEN** `pages/Granny.md` holds `alias:: Fruit/Apple/Granny Smith` and a client runs `lsg.namespaceFiles` with `{ "name": "Fruit/Apple" }`
- **THEN** the answer's `files` hold the URI of `pages/Granny.md`, as Logseq's Hierarchy lists the page under its alias

#### Scenario: A level up

- **WHEN** a client runs `lsg.namespaceFiles` with the text document `pages/Fruit___Apple___Fuji.md` and `up` 1
- **THEN** the answer's `name` is `Fruit/Apple` and its `files` are the URIs of `pages/Fruit___Apple.md` and `pages/Fruit___Apple___Fuji.md`

#### Scenario: A journal

- **WHEN** a client runs `lsg.namespaceFiles` with a journal's text document
- **THEN** the answer is null

### Requirement: `lsg.journalFiles` lists the journal files of a range of dates

The server SHALL list `lsg.journalFiles` among its commands. A client runs the command with either a `range` or a `textDocument`. A `range` SHALL be a year written `yyyy`, a month written `yyyy-MM`, a day written `yyyy-MM-dd`, or two of these joined by `..`, which runs from the first day of the first through the last day of the second; spaces around the range and around `..` SHALL be ignored. With a `textDocument` that holds a journal, the range SHALL be the journal's month; with `up` 1, its year; and with `up` 2 or more, every journal. The answer's `name` SHALL be `journals` followed by the range, written as the client wrote it without the spaces around it, or as the month or year of the journal, or `journals` alone for every journal. The answer's `files` SHALL be the URIs of the journal files whose date is in the range, newest first, each once. A range that is not one of these forms, a day that is not a real date, a range whose end comes before its start, a document that is not a journal, or a missing argument SHALL get null. Logseq 0.10.15 cannot limit its search to dates: its search filters are commands, pages, whiteboards, blocks, files, recents and the current page ([`cmdk.cljs` at 0.10.15](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/cmdk.cljs)).

`lsg.journalFiles` SHALL handle each kind of page Logseq knows as follows. A journal with a file in the range adds its file, whatever the garden's `:journal/file-name-format` names it. A journal that only a link names, with no file, has no text to search and adds nothing. A page that is not a journal, whether it has a file, is only linked, tagged or named by a property value, is an alias or a namespace parent, adds nothing, even when its title looks like a date. Letter case does not apply, because a range holds only digits, `-` and `..`. A journal hidden by `:hidden` in `logseq/config.edn` is outside the index and adds nothing; a journal with `public:: false` is shown in Logseq's app and adds its file. The pages Logseq makes for property keys and the built-in pages, such as `TODO` and `Contents`, are not journals and add nothing.

#### Scenario: A month

- **WHEN** a garden holds `journals/2026_11_30.md`, `journals/2026_12_01.md`, `journals/2026_12_28.md` and `journals/2027_01_01.md`, and a client runs `lsg.journalFiles` with `{ "range": "2026-12" }`
- **THEN** the answer's `name` is `journals 2026-12` and its `files` are `journals/2026_12_28.md` then `journals/2026_12_01.md`

#### Scenario: A year, a day and a span

- **WHEN** a client runs `lsg.journalFiles` in that garden with `{ "range": "2026" }`, then `{ "range": "2026-12-01" }`, then `{ "range": "2026-11-30 .. 2026-12-01" }`
- **THEN** the first answer lists the three journals of 2026, the second `journals/2026_12_01.md` alone, and the third `journals/2026_12_01.md` then `journals/2026_11_30.md`

#### Scenario: A journal's month, year and every journal

- **WHEN** a client runs `lsg.journalFiles` with the text document `journals/2026_12_01.md`, with `up` 0, then 1, then 2
- **THEN** the answers are named `journals 2026-12`, `journals 2026` and `journals`, and list the journals of December 2026, of 2026, and all four

#### Scenario: A garden's own file names

- **WHEN** the garden sets `:journal/file-name-format "yyyy-MM-dd"`, holds `journals/2026-12-28.md`, and a client runs `lsg.journalFiles` with `{ "range": "2026-12" }`
- **THEN** the answer's `files` hold `journals/2026-12-28.md`

#### Scenario: What is not a range

- **WHEN** a client runs `lsg.journalFiles` with `{ "range": "Fruit" }`, `{ "range": "2026-02-30" }`, `{ "range": "2026-12..2026-11" }`, or the text document of a page that is not a journal
- **THEN** each answer is null

#### Scenario: A page titled like a date

- **WHEN** `pages/2026-12-05.md` is a page, not a journal, and a client runs `lsg.journalFiles` with `{ "range": "2026-12" }`
- **THEN** the answer's `files` leave out `pages/2026-12-05.md`

### Requirement: The namespace command

The server SHALL list `lsg.namespace` among its commands. Run with an object that holds a page `name` or a `textDocument`, it SHALL answer with the page's `name` as Logseq shows it, its `parent`, or null for a page with no `/` in its name, and its `children`, the pages one level under it in the order of the Hierarchy. Each page in the answer SHALL carry `name`, the `uri` of its file or of the file Logseq would create, and `exists`; each child SHALL also carry `under`, the number of pages below it. The name SHALL match without regard to letter case, and a page whose first namespaced alias places it in a namespace SHALL be answered by that alias's place. A journal or a name the garden does not know SHALL get null.

#### Scenario: A namespace with no file

- **WHEN** a client runs `lsg.namespace` with `{ "name": "fruit/citrus" }` and only links name `Fruit/Citrus/Lemon` and `Fruit/Citrus/Lime`
- **THEN** the answer's `parent` is `Fruit`, its `children` are `Fruit/Citrus/Lemon` and `Fruit/Citrus/Lime` with `exists` false, and no file is written

#### Scenario: A page from its document

- **WHEN** a client runs `lsg.namespace` with the text document `pages/Fruit___Apple.md`
- **THEN** the answer's `name` is `Fruit/Apple` and its `parent` is `Fruit` with `exists` true

#### Scenario: A journal

- **WHEN** a client runs `lsg.namespace` with a journal's text document
- **THEN** the answer is null

### Requirement: Switch a task between to do and started

The `initialize` response SHALL list `lsg.switchTask` in `executeCommandProvider.commands`. The command SHALL take the argument `lsg.cycleTask` takes, SHALL send its edit as `lsg.cycleTask` does, with the index's plan for a click on a task's marker switch in place of the next task state, and SHALL answer as `lsg.cycleTask` does. For a position or a range the index refuses, the server SHALL answer with an error, send no `workspace/applyEdit` and send a `window/showMessage` warning that holds the reason.

#### Scenario: Read the capability

- **WHEN** a client reads the `initialize` response
- **THEN** `executeCommandProvider.commands` holds `lsg.switchTask`

#### Scenario: A TODO in a file that is not open

- **WHEN** a client runs `lsg.switchTask` twice on `- TODO Pear tart` in `pages/Recipes.md`, applying each edit
- **THEN** the answers hold the titles `Mark as DOING` and `Mark as TODO`, and the file ends as it began

#### Scenario: A range in an unsaved buffer

- **WHEN** a client that uses UTF-16 positions types `- TODO Plan 🍎` with the nested blocks `- DOING Sow`, `- DONE Rest` and `- NOW Reap` in an open buffer at version 2, and runs the command on a range over them
- **THEN** the server sends one edit that carries version 2, holds two replacements and is labelled `Mark 2 blocks as TODO`

#### Scenario: A DONE task

- **WHEN** a client runs the command on `- DONE Pie`
- **THEN** the server answers with an error and sends a warning that names `TODO`, `DOING`, `LATER` and `NOW`

### Requirement: Move blocks to another page

Logseq 0.10.15 moves a block to another page when a person drags the block's bullet onto a block of that page, such as one open in the right sidebar. The block takes its children, its properties and its `id::` with it, so references to it still work ([`block.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/block.cljs#L2659-L2671), [`dnd.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/dnd.cljs#L11-L58)).

The `initialize` response SHALL list `lsg.moveBlocks` in `executeCommandProvider.commands`. The command's one argument SHALL hold `textDocument`, `position` or `range`, and `page`, the name of the page that receives the blocks.

- For a position, the server SHALL move the deepest block whose lines hold the position, with its children.
- For a range, it SHALL move each block whose first line starts in the range and whose parent does not, each with its children, in source order. When no block starts in the range, it SHALL move the block that holds the range's start.
- It SHALL take the moved text out of the document, each block with the line break after it, and add it to the end of the receiving page, each block at the top level: every line loses the indentation of its block's first line. An empty bullet that ends the receiving page SHALL give its place to the blocks, as the "Turn into page" action does. The text of each block, its property lines and its `id::` line SHALL stay as they were.
- The page name SHALL lead to a page as `[[` does: a title or an alias leads to the page's file, a journal's title to the journal, and a name with outer `[[` and `]]` to the name inside them. A page or journal without a file SHALL get the file Logseq would create for the name, holding the moved blocks.

The server SHALL send one `workspace/applyEdit` that creates the receiving file when it has none and changes both documents, labelled with the title, carrying each open buffer's version and using the negotiated position encoding. It SHALL answer with `name`, the receiving page's title, `uri`, `created`, `blocks`, the number of blocks moved, and `title`: `Move the block to Fruit`, or `Move 2 blocks to Fruit`.

Of the page cases of the Logseq parity rule, the command receives blocks on a page with a file, on a page that only links, tags or a property value name, which has no file and so gets one, through an alias, on a namespace parent with no file, on a journal with or without a file, and through a name in another letter case. A page hidden by `public:: false` or `:hidden` still takes blocks, as Logseq's drag does. A property key's page and a built-in page such as `TODO` have no file, so they get one, as Logseq writes a file for any page that gets a block.

#### Scenario: Read the capability

- **WHEN** a client reads the `initialize` response
- **THEN** `executeCommandProvider.commands` holds `lsg.moveBlocks`

#### Scenario: Move a block with its children to a page with a file

- **WHEN** a client runs `lsg.moveBlocks` at `- Peel four` in `pages/Recipes.md` with page `fruit` and applies the edit
- **THEN** `pages/Recipes.md` no longer holds `- Peel four` or the embed under it, `pages/Fruit.md` ends with `- Peel four [[Malus]] from the cellar.` at the top level and the embed one level under it, and the answer's title is `Move the block to Fruit`

#### Scenario: Move through an alias

- **WHEN** a client runs the command at `- Ideas` with page `Pyrus`
- **THEN** the blocks go to the end of `pages/Fruit___Pear.md`

#### Scenario: Move two blocks to a new page

- **WHEN** a client runs the command on a range over `- Pear tart` and `- Ideas` with page `Kitchen/Later`
- **THEN** the edit creates `pages/Kitchen___Later.md` holding both blocks with their children, `pages/Recipes.md` keeps only `- Apple cake` and its children after its page properties, and the answer holds `created` true, `blocks` 2 and the title `Move 2 blocks to Kitchen/Later`

#### Scenario: Move to a journal without a file

- **WHEN** a client runs the command at `- Ideas` with page `Jan 5th, 2026`
- **THEN** the edit creates `journals/2026_01_05.md` holding `- Ideas` and its children

#### Scenario: A block keeps its id

- **WHEN** a client moves a block that has an `id::` line to another page
- **THEN** the receiving page holds the block's `id::` line under its first line, unchanged

### Requirement: Refuse a move with a reason

The server SHALL answer `lsg.moveBlocks` with an error, send no `workspace/applyEdit`, and send a `window/showMessage` warning that holds the reason, when the position or range holds no block, such as on the page properties above the first block, when the page name is empty, when the name leads to the page that holds the blocks, when several files answer to the name, and when it makes no file name. For a document outside the garden or a missing argument, it SHALL answer with an error and send no edit.

#### Scenario: Move to the same page

- **WHEN** a client runs the command at `- Ideas` in `pages/Recipes.md` with page `recipes`
- **THEN** the server answers with an error, sends a warning that says the block is already on Recipes, and sends no edit

#### Scenario: Above the first block

- **WHEN** a client runs the command on the line `type:: [[Category]]` of `pages/Recipes.md`
- **THEN** the server answers with an error, sends a warning that says no block is there, and sends no edit

### Requirement: Indent and outdent blocks with a server command

The `initialize` response SHALL list `lsg.indentBlocks` in `executeCommandProvider.commands`. The command's one argument SHALL hold `textDocument`, `position` or `range`, `indent`, and optionally `options` with `tabSize` and `insertSpaces`. The server SHALL send no `workspace/applyEdit` for it, and SHALL answer with the edit, as Logseq 0.10.15's `indent-outdent-blocks` makes it ([core.cljs#L802-L853](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/modules/outliner/core.cljs#L802-L853)):

- With `indent` true, the block on the position's line, or on the range's first line, moves with its children under the block above it at the same level, as that block's last child, and that block loses its `collapsed:: true` line. With no block above at its level, nothing moves.
- With `indent` false, the block moves with its children out of its parent. Unless the garden sets `:editor/logical-outdenting? true`, the block keeps its place and the blocks after it under the same parent become its children; with that setting, the block moves after its parent's other children. A top-level block stays.
- With a range, each following block at the first block's level, under the same parent, whose first line is at or above the range's last line, moves with the first block.
- Each moved line gains or loses one tab, or `tabSize` spaces when `insertSpaces` is true.

The answer SHALL hold `start` and `end`, the first replaced line and the line after the last, counted from 0, `lines`, the new text of those lines, `line`, the line that the position's line, or the range's first line, moves to, and `moved`, the number of lines the first block moved. The answer SHALL be `null` when the line is in no block, such as on the page properties above the first block, or inside a code fence. The live view's Tab and Shift+Tab SHALL make the same edit as the command does for one block with a tab.

#### Scenario: The server offers the command

- **WHEN** a client initializes `lsg lsp`
- **THEN** `executeCommandProvider.commands` holds `lsg.indentBlocks`

#### Scenario: Indent a block with its child

- **WHEN** a client runs `lsg.indentBlocks` with `indent` true at `- Pear` in a page that reads `- Apple`, `- Pear`, `\t- Asian`
- **THEN** the answer has `start` 1 and `end` 3 and `lines` `\t- Pear` and `\t\t- Asian`, and the server sends no `workspace/applyEdit`

#### Scenario: Indent under a collapsed block

- **WHEN** a client runs `lsg.indentBlocks` with `indent` true at `- Pear` in a page that reads `- Apple`, `  collapsed:: true`, `\t- Kiwi`, `- Pear`
- **THEN** the page after the answer reads `- Apple`, `\t- Kiwi`, `\t- Pear`, and `moved` is -1

#### Scenario: Outdent with logical outdenting

- **WHEN** the garden sets `:editor/logical-outdenting? true` and a client runs `lsg.indentBlocks` with `indent` false at `\t- Kiwi` in a page that reads `- Apple`, `\t- Kiwi`, `\t- Pear`
- **THEN** the page after the answer reads `- Apple`, `\t- Pear`, `- Kiwi`, and `line` is 2

#### Scenario: Indent the blocks of a range

- **WHEN** a client runs `lsg.indentBlocks` with `indent` true on the range from `- Pear` to `- Plum` in a page that reads `- Apple`, `- Pear`, `- Plum`
- **THEN** the page after the answer reads `- Apple`, `\t- Pear`, `\t- Plum`

#### Scenario: Indent with spaces

- **WHEN** a client runs `lsg.indentBlocks` with `indent` true and `options` `{ "tabSize": 2, "insertSpaces": true }` at `- Pear` in a page that reads `- Apple`, `- Pear`
- **THEN** the page after the answer reads `- Apple`, `  - Pear`

#### Scenario: No block on the line

- **WHEN** a client runs `lsg.indentBlocks` on the page property line above the first block, or on a `- ` line inside a code fence
- **THEN** the answer is `null`

### Requirement: Answer the page titles command

`workspace/executeCommand` with `lsg.pageTitles` and no argument SHALL answer with `titles`, an object that maps the URI of each page and journal file of the garden to its title: the title Logseq 0.10.15 shows, from the leading `title::` or the name the file name encodes, and for a journal its date in the garden's `:journal/page-title-format`. A file with no title, such as a journal whose file name is not a date, SHALL be left out. An open document's unsaved `title::` SHALL count. The command SHALL write nothing.

#### Scenario: Pages and journals by title

- **WHEN** a garden with `:journal/page-title-format "yyyy-MM-dd EEE"` holds `pages/Fruit___Citrus___Lemon.md`, `pages/lemon-notes.md` with `title:: Fruit/Citrus/Lemon Notes` and `alias:: Zitrone`, `pages/apple.md`, `journals/2026_12_22.md` and `journals/scratch.md`, and the client runs `lsg.pageTitles`
- **THEN** the answer maps the files to `Fruit/Citrus/Lemon`, `Fruit/Citrus/Lemon Notes`, `apple` and `2026-12-22 Tue`, and holds no entry for `journals/scratch.md` and none for the alias

#### Scenario: An unsaved title

- **WHEN** the client opens `pages/lemon-notes.md` with the text `title:: Lemon Diary` and runs `lsg.pageTitles`
- **THEN** the answer maps the file to `Lemon Diary`

### Requirement: List the blocks scheduled or due in the coming days

The `initialize` response SHALL list `lsg.scheduledDeadlines` in `executeCommandProvider.commands`. The command SHALL take no argument, or an object whose `date` is a `yyyy-MM-dd` day, and SHALL answer with the index's list for that day, or for the server's local date without one. Each item SHALL hold the `uri` of the block's file, the `range` of the block's first line from its bullet to the line's end, and a `text` made of the first line after the bullet and each planning date as written, separated by two spaces. The server SHALL read the text of open buffers before it is saved. An argument that is not an object, and a `date` that is not a `yyyy-MM-dd` day, SHALL get an error.

#### Scenario: Read the capability

- **WHEN** a client reads the `initialize` response
- **THEN** `executeCommandProvider.commands` holds `lsg.scheduledDeadlines`

#### Scenario: A task due this week

- **WHEN** a client runs `lsg.scheduledDeadlines` with `{"date": "2026-12-28"}` and `pages/Kitchen.md` holds `- TODO Pay rent` with `DEADLINE: <2026-12-30 Wed>` on the next line
- **THEN** the answer holds one item with the URI of `pages/Kitchen.md`, the range of line 0, and the text `TODO Pay rent  DEADLINE: <2026-12-30 Wed>`

#### Scenario: An unsaved buffer

- **WHEN** a client opens a buffer, types a task scheduled tomorrow without saving, and runs the command
- **THEN** the answer holds the task

#### Scenario: A date that is not a day

- **WHEN** a client runs the command with `{"date": "soon"}`
- **THEN** the server answers with an error

### Requirement: List the NOW and NEXT tasks

The `initialize` response SHALL list `lsg.nowAndNext` in `executeCommandProvider.commands`. The command SHALL take no argument, or an object whose `date` is a `yyyy-MM-dd` day, and SHALL answer with the results of the index's journal default queries for that day, or for the server's local date without one, query after query in config order. Each block or page a query matches SHALL give an item that holds the `uri` of its file, a `range`, and a `text` made of the query's title, a colon, a space and then the block's first line after the bullet, or the page's title. A block's `range` SHALL run from its bullet to its first line's end; a page's SHALL be the start of its file. A page without a file SHALL give no item. Each value a query finds SHALL give an item with only a `text`: the query's title, a colon, a space and the value. A query `lsg` can't run SHALL give one item with only a `text`: the title, a colon, a space, `lsg can't run this query yet: ` and the reason. The server SHALL read the text of open buffers before it is saved, and SHALL read `logseq/config.edn` again when it changes. An argument that is not an object, and a `date` that is not a `yyyy-MM-dd` day, SHALL get an error.

#### Scenario: Read the capability

- **WHEN** a client reads the `initialize` response
- **THEN** `executeCommandProvider.commands` holds `lsg.nowAndNext`

#### Scenario: A task in progress and a task for tomorrow

- **WHEN** a client runs `lsg.nowAndNext` with `{"date": "2026-12-28"}` in a garden whose config holds Logseq's template queries, `journals/2026_12_28.md` holds `- NOW Draft`, and `journals/2026_12_29.md` holds `- TODO Buy milk`
- **THEN** the answer holds an item with the URI of `journals/2026_12_28.md`, the range of line 0 and the text `🔨 NOW: NOW Draft`, and then an item with the URI of `journals/2026_12_29.md` and the text `📅 NEXT: TODO Buy milk`

#### Scenario: A query the server can't run

- **WHEN** the config's only default query is titled `Open` and its `:query` is a Datalog query that reads `:block/uuid`
- **THEN** the answer holds one item, with no `uri`, whose text starts `Open: lsg can't run this query yet: `

#### Scenario: A query that finds values

- **WHEN** the config's only default query is titled `Open tasks` and its `:query` is `[:find (count ?b) :where [?b :block/marker "TODO"]]`, and the garden holds two TODO blocks
- **THEN** the answer holds one item, with no `uri`, whose text is `Open tasks: 2`

#### Scenario: An unsaved buffer

- **WHEN** a client opens today's journal, types `- NOW Write` without saving, and runs the command
- **THEN** the answer holds the task

#### Scenario: A date that is not a day

- **WHEN** a client runs the command with `{"date": "soon"}`
- **THEN** the server answers with an error

### Requirement: Count the references to a block in a code lens

Logseq 0.10.15 shows, at the right of each block that other blocks reference, the number of blocks that reference it, `(count (:block/_refs block))`, and shows nothing when the number is zero ([`block-refs-count` in block.cljs](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/block.cljs#L2378-L2393)). A block's references are the blocks that write `((uuid))` or `{{embed ((uuid))}}` with its id, so a block that writes the reference twice counts once.

For each block of a document that gives a block its id, as `GardenIndex::block` reads the id, `textDocument/codeLens` SHALL answer with a lens on the block's first line when at least one block references the id. The lens SHALL be titled `1 reference` or `N references`, where N is the number of distinct blocks that hold a block reference or block embed of the id, the page properties before a page's first bullet counting as one block. Its command SHALL be `lsg.blockReferences` with the block's id as its argument. A block whose id no block references, and a block whose id an earlier block already gives, SHALL get no lens. The lens on a namespace page's first line SHALL stay as it is.

The lens counts references to blocks and decides no page that `lsg` knows, offers, shows or publishes, so the page cases of the Logseq parity rule do not apply.

#### Scenario: A block that two blocks reference

- **WHEN** a client asks for the code lenses of a page whose block has `id:: 66f1a2b0-0000-4000-8000-0000000000aa`, and one block of another page writes `((66f1a2b0-0000-4000-8000-0000000000aa))` twice while a third block embeds it
- **THEN** the answer holds a lens on that block's bullet line titled `2 references` whose command is `lsg.blockReferences` with the argument `66f1a2b0-0000-4000-8000-0000000000aa`

#### Scenario: A block no one references

- **WHEN** a client asks for the code lenses of a page whose only block has an `id::` that no block references
- **THEN** the answer is empty

#### Scenario: An unsaved reference

- **WHEN** an open buffer gains a block that writes a reference to a block of another open page
- **THEN** the lens of the referenced block counts one more block, and the server sends `workspace/codeLens/refresh` when the client supports it

### Requirement: List the references to a block with a command

`lsg lsp` SHALL list `lsg.blockReferences` in `executeCommandProvider`. Given a block id, the command SHALL answer with the location of every block reference and block embed of the id, in path and then source order, the same locations `textDocument/references` gives on the block's `id::` value without its declaration. An id that no block references SHALL get an empty list.

#### Scenario: Run the lens command

- **WHEN** a client runs `lsg.blockReferences` with the id of a block that one block references and another embeds
- **THEN** the answer holds two locations, the reference and the embed

### Requirement: Count the blocks that reference a block in its hover

The reference count of a block's hover SHALL count the blocks that reference it, as its code lens does, so a block that writes a reference twice counts once.

#### Scenario: A block that writes a reference twice

- **WHEN** a client hovers a reference to a block that only one block references, and that block writes the reference twice
- **THEN** the hover ends with `1 reference`


### Requirement: Answer a page's page graph

The server SHALL list `lsg.pageGraph` among its commands. Run with an object that holds a `textDocument` and an optional `journals` flag, it SHALL answer with the page's `name` and its `pages`: every page in the page's page graph other than the page itself, as Logseq 0.10.15's `build-page-graph` picks them ([`graph.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/graph.cljs)): the pages the page's blocks and properties name, with the namespace parents of those names, the pages in its `tags::`, and the pages whose blocks name it. Without `journals`, a journal that only names the page SHALL be left out, on a journal page too, as Logseq's Show Journals switch is off at first and `get-pages-that-mentioned-page` then leaves out every journal ([`model.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/db/model.cljs#L1201-L1225)). Each page SHALL carry `name`, the `uri` of its file or of the file Logseq would create, `exists`, `to` when the page names it, `from` when it names the page, `tag` when it is in the page's `tags::`, and `journal` for a journal. Pages SHALL be sorted by name without regard to letter case. A document outside the garden SHALL get null.

The pages Logseq parity names:

- a page with a file is listed with `exists` true;
- a page that only links name, a page that only tags name and a page that only a property value names are listed with `exists` false;
- an alias that the page links to is listed as the page it names;
- a namespace parent with no file is listed when the page names a page under it;
- a journal with a file and a journal without one are listed by their journal title;
- on a journal page, the journals that name it are listed only with `journals`;
- a name in a different letter case from the page's title is listed once, by the title;
- a page in a folder that `:hidden` in `logseq/config.edn` hides is not read, as Logseq does not read it, so a link to it lists it as a page that only links name; `public:: false` hides nothing in the app, so such a page is listed;
- property keys are listed as pages, as Logseq's graph draws them, and the built-in pages, such as `TODO`, are listed when a block names them.

#### Scenario: Both directions

- **WHEN** `pages/Apple.md` holds `- [[Fruit]] is sweet`, `pages/Pie.md` holds `- made of [[Apple]]`, and a client runs `lsg.pageGraph` on `pages/Apple.md`
- **THEN** the answer lists `Fruit` with `to` true and `from` false, and `Pie` with `from` true and `to` false

#### Scenario: A page only a link names

- **WHEN** `pages/Apple.md` holds `- [[Orchard]]` and no file is titled `Orchard`
- **THEN** the answer lists `Orchard` with `exists` false and the `uri` of `pages/Orchard.md`

#### Scenario: Tags

- **WHEN** `pages/Apple.md` starts with `tags:: Plant`
- **THEN** the answer lists `Plant` with `tag` true

#### Scenario: Journals that name the page

- **WHEN** `journals/2026_12_01.md` holds `- ate an [[Apple]]` and a client runs `lsg.pageGraph` on `pages/Apple.md`, first without `journals`, then with `journals` true
- **THEN** the first answer leaves out `Dec 1st, 2026`, and the second lists it with `from` and `journal` true

#### Scenario: A namespace parent with no file

- **WHEN** `pages/Apple.md` holds `- [[Fruit/Citrus]]` and no file is titled `Fruit`
- **THEN** the answer lists `Fruit/Citrus` and `Fruit`, each with `to` true

#### Scenario: Another letter case

- **WHEN** `pages/Pie.md` holds `- [[apple]]` and a client runs `lsg.pageGraph` on `pages/Apple.md`
- **THEN** the answer lists `Pie` once with `from` true

#### Scenario: A journal's page graph

- **WHEN** `journals/2026_12_02.md` holds `- after [[Dec 1st, 2026]]` and a client runs `lsg.pageGraph` on `journals/2026_12_01.md` without `journals`
- **THEN** the answer leaves out `Dec 2nd, 2026`

### Requirement: Answer a buffer the graph holds no file for

For `textDocument/hover`, `textDocument/definition`, `textDocument/references` and `textDocument/documentHighlight` on an open buffer the index holds no document for, such as the Journals view, or a buffer whose URI is not a `file:` URI under the garden root, the server SHALL read the buffer's current text as a page and answer as it does for a document of the index: the same summary, destinations, references and highlights for the same link, tag, embed, block reference, property key, `{{namespace …}}` macro, query or planning date. The buffer's text SHALL add no page, link or reference to the index. In ordinary text of such a buffer, find references SHALL answer null, because the buffer is no page. Logseq 0.10.15 draws each journal in its Journals view with the same block components as a page, so a link there shows the same preview on hover and opens the same page on a click ([`journal.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/journal.cljs#L26-L93)).

The pages a link leads to are the ones the existing definition, references and hover requirements decide, so the page cases of the Logseq parity rule are covered there and do not apply again here.

#### Scenario: Hover and definition in a buffer with no file

- **WHEN** a client opens `lsg://journals<root>` with `[[Fruit/Pear]]` and `((66f1a2b0-0000-4000-8000-000000000001))` in its text, and asks for hover and definition on them
- **THEN** the hover on `[[Fruit/Pear]]` holds the same Markdown as the hover on the same link in `pages/Recipes.md`, with the link's range in the buffer; the hover on the block reference shows the block with `1 reference`; and the definition of `[[Fruit/Pear]]` is the start of `pages/Fruit___Pear.md`

#### Scenario: References and highlights in a buffer with no file

- **WHEN** the same buffer names `[[Fruit/Pear]]` twice and the client asks for references and document highlights on it
- **THEN** the references are those of `[[Fruit/Pear]]` in `pages/Recipes.md`, none in the buffer, and the highlights mark both links in the buffer

#### Scenario: Plain text in a buffer with no file

- **WHEN** the client asks for hover, definition or references on plain text in the same buffer
- **THEN** each answer is null

### Requirement: Answer the garden's favorites

The server SHALL list `lsg.favorites` among its commands. Run with an optional object that holds a `textDocument`, it SHALL answer with `pages`, the favorites that Logseq 0.10.15's left sidebar lists ([`container.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/container.cljs#L202-L227)): the strings of the top-level `:favorites` vector in `logseq/config.edn`, in their order, each name once without regard to letter case, and only a name that names a page. Each page SHALL carry `name`, the `uri` of its file or of the file Logseq would create, and `exists`. With a `textDocument` of a page of the garden, the answer SHALL also hold `page`, with the page's `name` and `favorite`, true when `:favorites` holds the name without regard to letter case, as Logseq's `toggle-favorite!` compares them; for a document outside the garden `page` SHALL be null. The server SHALL read the editor's buffer of `logseq/config.edn` when the editor has it open, and the file otherwise. The command SHALL write nothing.

The pages Logseq parity names:

- a page with a file is listed by its title, with `exists` true;
- a page that only links name, a page that only tags name and a page that only a property value names are listed with `exists` false, because Logseq keeps a page for each;
- an alias is listed under the alias's own spelling, with the `uri` of the page it names;
- a namespace parent with no file is listed, because Logseq keeps a page for it;
- a journal with a file is listed by its journal title, and a journal without a file only when a page names it;
- a name in a different letter case from the page's title is listed once, by the title;
- a page in a folder that `:hidden` in `logseq/config.edn` hides is not read, as Logseq does not read it, so it is listed only when a page names it; `public:: false` hides nothing in the app, so such a page is listed;
- a property key is listed, and so is a page Logseq creates in every graph, such as `Contents`, because Logseq keeps both pages;
- a name that names no page is left out, as Logseq leaves out a favorite with no page, and so is an entry that is not a string.

#### Scenario: List each kind of page

- **WHEN** `:favorites` holds `"fruit/apple"`, a name only a link writes, an alias, a namespace parent, a journal title, `"Contents"`, a property key, `"Nowhere"` and `"FRUIT/APPLE"`
- **THEN** the answer lists `Fruit/Apple` once, the linked name with `exists` false, the alias in its own spelling, the namespace parent, the journal, `Contents` and the property key, in the setting's order, and leaves out `Nowhere`

#### Scenario: Say whether the page is a favorite

- **WHEN** `lsg.favorites` runs with the document of `Fruit/Apple` and `:favorites` holds `"fruit/apple"`
- **THEN** `page` is `{"name": "Fruit/Apple", "favorite": true}`

### Requirement: Add the page to the favorites or take it out

The server SHALL list `lsg.toggleFavorite` among its commands. Run with an object that holds the `textDocument` of a page of the garden, it SHALL send the editor one `workspace/applyEdit` to `logseq/config.edn`, with the open buffer's version when the editor has the file open, and answer with the page's `name` and `favorite`, whether the page is now a favorite. The edit SHALL do what Logseq 0.10.15's `toggle-favorite!` does ([`page.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/page.cljs#L312-L350)): when an entry of `:favorites` equals the page's title without regard to letter case, it SHALL take out every such entry; otherwise it SHALL put the title first in the vector, where `favorite-page!` puts it. When the setting is missing, or is not a vector, the edit SHALL write `:favorites ["title"]`, at the end of the map or in place of the old value. The edit SHALL leave the rest of the file as written, comments and other entries included. A document outside the garden, and a `logseq/config.edn` that does not read as one EDN map, SHALL get an error and no edit.

#### Scenario: Add a page

- **WHEN** `:favorites` is `["Pie"]` and `lsg.toggleFavorite` runs in `pages/Fruit___Apple.md`
- **THEN** `:favorites` becomes `["Fruit/Apple" "Pie"]`, the comments in the file stay, and the answer is `{"name": "Fruit/Apple", "favorite": true}`

#### Scenario: Take a page out

- **WHEN** `:favorites` is `["apple" "Pie" "APPLE"]` and the command runs in the page `Apple`
- **THEN** `:favorites` becomes `["Pie"]` and the answer's `favorite` is false

#### Scenario: Add the setting

- **WHEN** `logseq/config.edn` has no `:favorites` and the command runs in the page `Apple`
- **THEN** `:favorites ["Apple"]` is added at the end of the map

### Requirement: Answer completion of a query filter name

For `textDocument/completion` on a word typed right after a `(` inside a `{{query` that is open on the cursor's line, outside `[[`, `]]` and double quotes, the server SHALL answer with the filter names of Logseq 0.10.15's query builder and query parser, as the query text spells them, in this order when nothing is typed: `property`, `task`, `priority`, `page`, `between`, `sample`, `all-page-tags`, `namespace`, `page-tags`, `page-property`, `and`, `or`, `not`, `sort-by` ([`builder.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/query/builder.cljs#L11-L25), [`query_dsl.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/db/query_dsl.cljs#L377-L450)). Typed letters SHALL rank them as Logseq's fuzzy search does. Each item SHALL have the kind `Keyword`, an example of the filter as `detail`, and documentation that says what the filter matches. Its text edit SHALL replace the typed word with the name and a space, and a `)` when nothing but `}}` or the end of the line follows the word, with the cursor after the space when the client takes snippets; for `all-page-tags`, with no space and the cursor after the `)`. The page cases of the Logseq parity rule do not apply: filter names are not pages.

#### Scenario: Every filter after a bare parenthesis

- **WHEN** a buffer holds `- {{query (}}` with the cursor after the `(` and the client asks for completion
- **THEN** the items start with `property`, `task` and `priority`, end with `sort-by`, and the item `task` has the kind `Keyword` and the detail `(task TODO DOING)`

#### Scenario: A typed filter and its closing parenthesis

- **WHEN** a client that takes snippets applies the item `task` in `- {{query (ta}}` with the cursor after `ta`
- **THEN** the item inserts `task $0)`, and in `- {{query (ta)}}` it inserts `task `

#### Scenario: A nested filter

- **WHEN** a buffer holds `- {{query (and (task TODO) (pa}}` with the cursor after `pa` and the client asks for completion
- **THEN** the items include `page`, `page-tags` and `page-property`

#### Scenario: Outside a query

- **WHEN** a buffer holds `- See (ta` or `- {{query (task TODO)}} (ta` with the cursor at its end and the client asks for completion
- **THEN** the answer holds no query filter

### Requirement: Answer completion of a query filter's values

For `textDocument/completion` on a word typed after a filter name and a space inside that filter's parentheses in a `{{query`, the server SHALL answer with the values Logseq 0.10.15's query builder lists for the filter ([`query-filter-picker`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/query/builder.cljs#L120-L215)):

- `task` and `todo`: the markers `NOW`, `LATER`, `DOING`, `DONE`, `CANCELED`, `CANCELLED`, `IN-PROGRESS`, `TODO`, `WAIT`, `WAITING`, without those the clause already writes, in any letter case;
- `priority`: `A`, `B`, `C`, without those the clause already writes;
- `property`, `page-property` and `sort-by`, first value: the property keys the property key menu offers, written as the bare key;
- `property` and `page-property`, second value: the values the garden writes for that key, as Logseq's `get-property-values` lists them, each page a value names on its own and without `[[`, `]]` or `#`, written in double quotes when a value holds white space, `(`, `)` or `"`;
- `sort-by`, second value: `asc` and `desc`;
- `page`: the page names that `[[` offers for the typed text, written `[[name]]`;
- `namespace`: the namespace parents of the garden's page names, written `[[parent]]`;
- `page-tags`: the names pages write in their own `tags::`, the properties that open a page, as Logseq's `get-all-tagged-pages` lists them, written `[[name]]`, without those the clause already writes;
- `between`: `today`, `yesterday`, `tomorrow`, `-7d`, `-30d`, `-1y`, `+7d`, and, as the first value, also `created-at` and `last-modified-at`; after `created-at` or `last-modified-at`, also `now`;
- `sample`: the numbers 1 to 100.

`and`, `or`, `not` and `all-page-tags` SHALL get no values. Typed text SHALL rank the values as Logseq's fuzzy search does, except page names, which rank as after `[[`. A text edit SHALL replace the typed word.

For the pages it offers, `page` SHALL follow the page completion after `[[`, so the parity cases are those of that completion: a page with a file, a page only links, tags or a property value name, an alias, a namespace parent with no file, journals with and without a file, a name in a different letter case, hidden pages and Logseq's built-in and property pages each appear exactly as after `[[`. `namespace` lists a parent with no file and one with a file alike, because Logseq lists every page that is a namespace of another. `page-tags` lists only names a page's own `tags::` writes; a page that only a link or a block's `tags::` names is not a page tag.

#### Scenario: The task markers

- **WHEN** a buffer holds `- {{query (task TODO d}}` with the cursor after `d` and the client asks for completion
- **THEN** the items start with `DONE` and `DOING`, and `TODO` is not among them

#### Scenario: A property key and its value

- **WHEN** a garden writes `type:: book club`, `type:: novel` and `type:: [[Category]]`, and a buffer holds `- {{query (property ty}}`, then `- {{query (property type }}` with the cursor before `}}`
- **THEN** the first answer holds `type`, which inserts `type`, and the second holds `"book club"`, `novel` and `Category`

#### Scenario: Pages and namespace parents

- **WHEN** a garden has the pages `Fruit/Apple` and `Garden`, and a buffer holds `- {{query (page Gar}}`, then `- {{query (namespace Fr}}`
- **THEN** the first answer's item `Garden` inserts `[[Garden]]`, and the second's item `Fruit` inserts `[[Fruit]]`

#### Scenario: Dates and samples

- **WHEN** a buffer holds `- {{query (between -7d tod}}`, then `- {{query (between created-at }}`, then `- {{query (sample 1}}`
- **THEN** the first answer starts with `today`, the second holds `created-at`'s values `today` and `now`, and the third starts with `1`

#### Scenario: An operator takes clauses

- **WHEN** a buffer holds `- {{query (and ta}}` with the cursor after `ta` and the client asks for completion
- **THEN** the answer holds no items

### Requirement: Search the text of every block

`lsg lsp` SHALL answer `workspace/executeCommand` for `lsg.searchBlocks`, whose argument is an object with `query`, the typed text, and an optional `textDocument`, the page the search starts from. It SHALL answer with the blocks of every page and journal with a file whose text holds every word of the query, matched as the `((` menu matches a block: on any line of the block, without the dash and the properties Logseq hides, punctuation left out. Logseq 0.10.15's search box finds blocks this way and asks for at most 100 ([`cmdk.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/cmdk.cljs#L275-L311)), so the answer SHALL hold at most 100 blocks, best match first, with the blocks of the `textDocument`'s page before the rest, as Logseq's "Current page" group comes before "Blocks". Each block SHALL carry `uri`, the `range` of its first line, `page`, the title of its page, `parents`, the first line of each block above it with the outermost first, `text`, its lines without the properties Logseq hides, and `currentPage`. A query with no word, such as `#` alone, SHALL find nothing, and an argument without `query` SHALL be an error. The command SHALL read an open buffer's text in place of its file.

A block lives in a file, so only a page or journal with a file can hold one: a page that only links, tags, property values, aliases or a namespace name, and a journal without a file, hold no block and have no results. A page hidden by `:hidden` is not in the index and has no results. `public:: false` hides a page only from publishing, so its blocks are found, as in Logseq's app. The pages Logseq makes for property keys and in every graph, such as `TODO` and `Contents`, hold blocks only when they have a file, and then they are searched like any page. The letter case of a page's name does not apply, since the search matches block text, not page names.

#### Scenario: A word on a block's later line

- **WHEN** `pages/Roof.md` holds `- Plans` with a child block whose lines are `Meeting notes` and `We chose the zinc roof.`, and the client runs `lsg.searchBlocks` with `{ "query": "chose zinc" }`
- **THEN** the answer holds that block with `page` `Roof`, `parents` `["Plans"]` and `text` `Meeting notes\nWe chose the zinc roof.`

#### Scenario: The current page comes first

- **WHEN** `pages/Shed.md` and `pages/Roof.md` both hold a block with `zinc`, and the client runs `lsg.searchBlocks` with `query` `zinc` and the `textDocument` of `pages/Shed.md`
- **THEN** the first block is on `Shed`, with `currentPage` true, and the next has `currentPage` false

#### Scenario: Hidden properties don't match

- **WHEN** a block writes `id:: 66f1a2b0-…` and the query is `66f1a2b0`
- **THEN** the answer is empty

### Requirement: Write an image's size

`lsg lsp` SHALL offer the command `lsg.resizeImage`, which takes a text document, a position, and either a `width` and a `height` in pixels or neither. It SHALL find the Markdown image link `![label](target)` whose text, with any `{…}` written right after it, holds the position. With a width and a height, it SHALL write the size after the link as Logseq 0.10.15's `resize-image!` does: it merges the size into the map already there and writes the map back as ClojureScript prints it ([`resize-image!`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/editor.cljs#L1836-L1844)). A map with `:height` and `:width` keeps its order and gets the new values; other keys stay as written; a link with no map gets `{:height H, :width W}`, the order Logseq's saved sizes show. Without a width and height, it SHALL take `:height` and `:width` out of the map, and take the map away when nothing is left. It SHALL send the edit with `workspace/applyEdit` and answer with the size written, or `null` when it took the size away.

The command SHALL refuse, with a message the editor shows, a position that holds no image link, a document outside the garden, and a map it can't read as keys and values, such as `{:a {:b 1}, :width 3}`, which the parser ends at the first `}`, so no key is lost. The command works on any image link, whether its target is in `assets/` or a URL, as Logseq resizes both. A link inside a code span or a code block is text, not an image, and SHALL be refused.

The command acts on a position in a document, not on a page name, so the page cases that decide which pages `lsg` knows do not apply: a page, a journal, a page with no file yet and a hidden page each answer the same way when their document holds the link.

#### Scenario: Resize an image with no saved size

- **WHEN** `pages/Recipes.md` holds `- ![cake](../assets/cake.png)` and the client runs `lsg.resizeImage` with a position inside the link, width 400 and height 300
- **THEN** the line becomes `- ![cake](../assets/cake.png){:height 300, :width 400}` and the answer is `{"width": 400, "height": 300}`

#### Scenario: Resize an image with a saved size

- **WHEN** the line is `- ![cake](../assets/cake.png){:height 331, :width 397}` and the client sends width 500 and height 417 with the position on the `{`
- **THEN** the line becomes `- ![cake](../assets/cake.png){:height 417, :width 500}`

#### Scenario: Keep other keys

- **WHEN** the line is `- ![cake](https://example.com/cake.png){:width 397, :title "Cake"}` and the client sends width 200 and height 150
- **THEN** the line becomes `- ![cake](https://example.com/cake.png){:width 200, :title "Cake", :height 150}`

#### Scenario: Take the size away

- **WHEN** the line is `- ![cake](../assets/cake.png){:height 331, :width 397}` and the client sends no width and height
- **THEN** the line becomes `- ![cake](../assets/cake.png)` and the answer is `null`

#### Scenario: No image at the position

- **WHEN** the position is on `[[Cake]]` or on a link with no `!`, such as `[paper](../assets/paper.pdf)`
- **THEN** the command changes nothing and answers with an error that says no image is there

### Requirement: Share one server between the editors of a garden

On Linux and macOS, `lsg lsp` SHALL serve each editor through one shared server for the garden, unless it runs with `--alone`. After reading the editor's `initialize` request and finding the garden root, `lsg lsp` SHALL connect to the Unix socket `lsg-<version>-<key>.sock`, where `<version>` is the running `lsg`'s version and `<key>` is the 64-bit FNV-1a hash of the garden root's real path and the real path of the running `lsg` executable, written as 16 hexadecimal digits, in `$XDG_RUNTIME_DIR/lsg/`, or when `$XDG_RUNTIME_DIR` is unset in `lsg-<uid>/` in the system's temporary folder, a folder only its user can open. Before it forwards `initialize`, it SHALL name the garden root and its executable to the server, and SHALL serve the editor alone when the server answers that it serves another garden. It SHALL then pass messages between the editor and the server unchanged, and exit with status 0 after the session ends with `shutdown` and `exit`, and with status 1 otherwise. When no server answers, `lsg lsp` SHALL hold an exclusive lock on a lock file beside the socket while it starts one, in a new session so the server outlives the editor, so two editors that start together start one server. When the server cannot start, `lsg lsp` SHALL serve the editor alone and log the reason to the editor.

#### Scenario: Two editors share one server

- **WHEN** two clients each run `lsg lsp` with a root inside the fixture garden
- **THEN** both sessions answer `lsg/status` with the same server process id and `sessions` 2, and one process has loaded the garden

#### Scenario: Two editors start together

- **WHEN** two clients run `lsg lsp` on a garden with no running server at the same moment
- **THEN** one shared server starts, and both sessions are served by it

#### Scenario: A symbolic link to the garden

- **WHEN** one client's root is the garden folder and another's is a symbolic link to it
- **THEN** both sessions are served by one server

#### Scenario: A worktree of the garden

- **WHEN** one client's root is a garden and another's is a copy of it in another folder, as a Git worktree is
- **THEN** each folder has its own server

#### Scenario: Two versions of lsg

- **WHEN** a client runs `lsg lsp` of one version and another client runs `lsg lsp` of another version on the same garden
- **THEN** each version has its own server

### Requirement: Keep each editor's unsaved text apart

The shared server SHALL keep each session's open documents, their versions, and the diagnostics, inlay hints and code lenses it sent, apart from every other session's. For each path, the garden index SHALL hold the text of the latest `didOpen` or `didChange` from any session, a `didOpen` of saved text included, and the file's text when no session has the path open; when a session closes a path that another session holds open, the index SHALL take that session's text. A request at a position in a session's document SHALL be answered from that session's text. Answers about the whole garden, such as references, SHALL come from the index. Completion's page names SHALL leave out the pages that the asking session has open, and only those. A command whose edit would change a page whose text in the index came from another session SHALL refuse with an error that names the page and says another editor has unsaved changes there. The server's own requests and every edit that a session's command produces SHALL go to that session only. A change that affects every session, such as a change to `logseq/config.edn` or to a file on disk, SHALL reach every session.

#### Scenario: Two editors with different unsaved text

- **WHEN** two sessions open `pages/Recipes.md`, and one changes a link to `[[Malus]]` into `[[Pear]]` without saving
- **THEN** `lsg/occurrence` at that link answers `Pear` to the session that changed it and `Malus` to the other

#### Scenario: Garden-wide answers follow the latest change

- **WHEN** one session adds `[[Plum]]` to an open page without saving, no page is named `Plum`, and the other session does not have that page open
- **THEN** completion in the other session offers `Plum` among the page names, and completion in the session that typed it leaves `Plum` out, as it does today

#### Scenario: Closing one editor's buffer

- **WHEN** two sessions hold different unsaved text for `pages/Recipes.md`, the other session's text links to `[[Pear]]`, and the session that changed it last closes the page
- **THEN** references to `Pear` sent from a third session include `pages/Recipes.md`

#### Scenario: A rename edits only its own editor

- **WHEN** one session renames a page
- **THEN** that session's answer holds the edit, and the other session receives no `workspace/applyEdit` request

#### Scenario: A rename that would edit another editor's unsaved page

- **WHEN** one session holds unsaved text in `pages/Recipes.md`, and another session renames `Fruit/Apple`, which that page links to
- **THEN** the rename answers an error that names `pages/Recipes.md`, and no session receives a `workspace/applyEdit` request

#### Scenario: Diagnostics reach each editor

- **WHEN** two sessions have the same page open, it holds a block reference `((uuid))`, and the file that holds the referenced block is deleted on disk
- **THEN** both sessions receive the page's new diagnostic about the missing block

### Requirement: Stop the shared server when its editors leave

The shared server SHALL exit 60 seconds after its last session ends, or after the number of seconds in `LSG_LSP_IDLE_EXIT_SECONDS` when that variable is set, removing its socket. A session that connects within those 60 seconds SHALL cancel the exit. When the server's socket file is removed or replaced, the server SHALL accept no new session and SHALL exit when its last session ends. A `shutdown` and `exit` from one session SHALL end that session only.

#### Scenario: The last editor leaves

- **WHEN** the only session sends `shutdown` and `exit`
- **THEN** the shared server keeps running for 60 seconds, then exits and removes its socket

#### Scenario: An editor returns within the wait

- **WHEN** a session connects 10 seconds after the last one ended
- **THEN** it is served by the same server, without loading the garden again

#### Scenario: One editor of two leaves

- **WHEN** two sessions are connected and one sends `shutdown` and `exit`
- **THEN** the other session's next request is answered

### Requirement: Serve one editor alone

`lsg lsp --alone` SHALL serve the editor over standard input and output in its own process, connect to no socket and start no shared server. On Windows `lsg lsp` SHALL always serve alone. `lsg lsp help` SHALL describe the shared server and `--alone`.

#### Scenario: Two editors alone

- **WHEN** two clients each run `lsg lsp --alone` on the fixture garden
- **THEN** each session answers `lsg/status` with its own process id and `sessions` 1

### Requirement: Answer a page's linked references as lines to edit

The `lsg.linkedReferences` command SHALL take the URI of a page's file and answer with the page's `title`, the `count` of blocks that name the page, and its `blocks`. These are the blocks Logseq 0.10.15 lists in the page's linked references: each block of another file that names the page by its title or an alias, as a link, a tag or a page name in a property value, grouped by page with journals newest first and the blocks at the top of their page first ([`reference.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/reference.cljs#L189-L245)). The page's own blocks SHALL be left out. Each block SHALL give its file's `uri`, its page's title as `page`, the first line of each of its nearest three parent blocks as `breadcrumb`, after `…` when older ones come before them, its first line counted from 0 as `start`, and its `lines` and all its children's lines as its file holds them. A name before a page's first bullet SHALL give the page's properties as the block. A block that sits inside another block of the answer SHALL show only inside that one, and SHALL still count.

The page cases of the Logseq parity rule:

- A page with a file, an alias, a name written in another letter case, and names from tags and property values all follow the page references `gr` already finds, and the scenarios below cover them.
- A journal with a file follows the same rule. A journal with no file SHALL answer with the blocks that name its date, as Logseq lists them for a journal that only links name.
- A page that only links, tags or a property value name, and a namespace parent with no file, have no file to open in an editor, so no editor asks for them; a URI that is not a journal's and has no file SHALL answer with no blocks.
- `public:: false` hides a page only from publishing, so its linked references still show, as in the Logseq app. A file under `:hidden` in `logseq/config.edn` is not part of the graph, so it gives no linked references and has none.
- The pages Logseq makes for property keys and creates in every graph, such as `TODO`, have no file unless the person writes one, and then follow the first case.

#### Scenario: A block with its children under its parent

- **WHEN** `pages/Orchard.md` holds `- Trees` with a child `- Plant [[Apple]]` that has children, and the editor asks for `pages/Apple.md`
- **THEN** the answer's block has `page` `Orchard`, `breadcrumb` `["Trees"]`, the child's line as `start`, and the child's lines with all its children's, collapsed ones included

#### Scenario: Journals first, an alias, a tag and a property value

- **WHEN** `pages/Apple.md` writes `alias:: Malus`, two journals name `[[apple]]` and `#Apple`, a page block names `[[Malus]]` and a page writes `tags:: Apple`
- **THEN** the journals come first, newest first, then the page block, then the page's `tags::` line as its block

#### Scenario: A nested reference shows once

- **WHEN** a block names `[[Malus]]` and its child names `[[Apple]]`
- **THEN** the answer has one block with both lines, and `count` counts both blocks

#### Scenario: A journal with no file

- **WHEN** a page names `[[Dec 24th, 2026]]` and no file holds that journal, and the editor asks for `journals/2026_12_24.md`
- **THEN** the answer's title is `Dec 24th, 2026` and its block is that page's block

#### Scenario: A URI outside the garden

- **WHEN** the editor asks for a file outside the garden
- **THEN** the answer has an empty title, a count of 0 and no blocks

### Requirement: Delete a page

The server SHALL list `lsg.deletePage` among its commands. Run with an object that holds the `textDocument` of a page of the garden, it SHALL do what Logseq 0.10.15's `delete!` does to the page's file and to the favorites ([`page.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/page.cljs#L352-L385)):

- It SHALL move the page's file to `logseq/.recycle/`, under its path in the garden with each `/` turned into `_`, such as `logseq/.recycle/pages_Fruit___Apple.md`, replacing a file of that name, as the desktop app's `unlink` does ([`handler.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/electron/electron/handler.cljs)). A page with no file on disk SHALL keep nothing to move.
- When an entry of `:favorites` in `logseq/config.edn` equals the page's title without regard to letter case, it SHALL send the editor one `workspace/applyEdit` that takes out every such entry, as `unfavorite-page!` does, and SHALL send no edit otherwise.
- It SHALL answer with the page's `name`, `recycled`, the moved file's path in the garden or null, and `unfavorited`, whether it took the page out of the favorites.
- It SHALL write nothing in any page that links to the page, so the links stay and the page stays as a page with no file once the editor closes the buffer.
- The Contents page, a document outside the garden and a file that cannot be moved SHALL get an error and no change, as Logseq's page menu offers no Delete page on Contents.

The pages Logseq parity names: the command acts on the page of an open document, so it applies to a page with a file, a journal with a file and a page in a different letter case from its file's title, by the document's title. A page that only links, tags or a property value name, a namespace parent with no file and a journal with no file have no file to move, and a buffer of one with no file keeps nothing to move and only leaves the favorites. An alias is not a document of its own. A page hidden by `public:: false` is deleted like any other; a folder `:hidden` hides has no page the server reads. A property key's page and a page Logseq creates in every graph have no file unless a person writes one, and Contents is refused.

#### Scenario: Delete a favorite page that a journal links to

- **WHEN** `journals/2026_12_31.md` links `[[Fruit/Apple]]`, `:favorites` is `["fruit/apple" "Pie"]` and `lsg.deletePage` runs with the document of `pages/Fruit___Apple.md`
- **THEN** `pages/Fruit___Apple.md` is gone, `logseq/.recycle/pages_Fruit___Apple.md` holds its text, `:favorites` becomes `["Pie"]`, the journal is unchanged, and the answer is `{"name": "Fruit/Apple", "recycled": "logseq/.recycle/pages_Fruit___Apple.md", "unfavorited": true}`

#### Scenario: Delete a page with no file

- **WHEN** `lsg.deletePage` runs with the document of a page the editor opened without a file
- **THEN** no file moves, no edit goes to the editor, and `recycled` is null

#### Scenario: Refuse the Contents page

- **WHEN** `lsg.deletePage` runs with the document of `pages/contents.md`
- **THEN** the answer is an error and the file stays
