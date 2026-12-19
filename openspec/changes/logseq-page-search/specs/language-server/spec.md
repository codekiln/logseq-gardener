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

- **WHEN** `mise run nvim:lazyvim-check` types `- [[mise file task`, `- #[[mise file task`, `tags:: mise file task` and `- ((executable file task` one character at a time in a headless LazyVim, on the LSP fixture garden with a page `mise/Task/File` whose alias is `mise File Tasks`, and reads blink.cmp's menu
- **THEN** the menu lists the server's items in the order of their `sortText`, and after `[[`, `#[[` and `tags::` the first item is `mise File Tasks`

#### Scenario: A time budget for each keystroke

- **WHEN** `mise run lsp:typing` types after `[[`, `#[[`, `#`, `tags::` and `((` in an unsaved page of the encode garden at the commit CI pins, one character at a time, and times the completion request after each keystroke
- **THEN** the task fails when the 95th percentile of page name requests is over 20 ms or one is over 50 ms, or when the 95th percentile of block requests is over 50 ms or one is over 100 ms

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
