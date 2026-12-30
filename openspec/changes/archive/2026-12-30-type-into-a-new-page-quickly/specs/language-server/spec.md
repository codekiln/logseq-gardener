## MODIFIED Requirements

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
