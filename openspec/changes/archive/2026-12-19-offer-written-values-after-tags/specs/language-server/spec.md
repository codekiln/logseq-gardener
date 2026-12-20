## MODIFIED Requirements

### Requirement: Answer completion requests

For `textDocument/completion` the server SHALL read the open buffer's current text, or the indexed file's text when the document is not open, find the completion context at the position, and answer with the index's candidates for it on the local date of the computer the server runs on. It SHALL answer with an empty list where there is no context and for a document it has no text for.

Each item SHALL carry:

- a `label`: the page name, alias, block text, property key or property value;
- a `textEdit` whose range is the context's replaced range in the negotiated position encoding and whose text is the candidate's inserted text;
- a `filterText` that is the typed text, the text from the start of the context's replaced range to the cursor, so that a client that ranks or filters the items again finds every item an equal match and keeps the order of `sortText`;
- a `sortText` that orders the items by rank;
- a `kind`, a description naming the page for an alias and for a block, and the `detail` `today`, `tomorrow` or `yesterday` for a journal offered for that day.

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
