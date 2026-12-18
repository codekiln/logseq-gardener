## MODIFIED Requirements

### Requirement: Warn about a page name that is not URL-safe

When the garden's `logseq/config.edn` sets the top-level key `:lsg/url-safe-page-names` to `true`, the index SHALL list a `url-unsafe-page-name` warning for each page, not journal, whose name contains white space, a character that Logseq's `:triple-lowbar` file name writes as a `%` escape (`: * ? " < > | # \`, a `%` before two hexadecimal digits, a leading `.`, or an `_` that Logseq escapes beside a namespace `/`), or any other ASCII character that the readable page URL percent-encodes, which is every ASCII character other than a letter, a digit, `-`, `.`, `_`, `~` and the `/` between segments. A letter outside ASCII SHALL count as safe. The warning's range SHALL be the value of the page's leading `title::` property, or the page's first line when it has none. Its message SHALL name the page and what makes the name unsafe. Without the key, or with `false`, the index SHALL list no such warning. The server SHALL publish the warning for an open document only, and SHALL publish it again when the setting or the page's name changes.

#### Scenario: A page with a space

- **WHEN** the key is `true` and a client opens `pages/Pear tart.md`, whose first line is `- Bake at 180`
- **THEN** it receives one warning with the code `url-unsafe-page-name` on `- Bake at 180`, whose message is `The page name Pear tart is not URL-safe: it has a space`

#### Scenario: A page with a percent escape

- **WHEN** the key is `true` and a client opens `pages/Music___Note___4___G%23.md`, which contains `title:: Music/Note/4/G#`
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

For `textDocument/codeAction`, the server SHALL answer for a `url-unsafe-page-name` warning when the requested range touches the warning's range or the start of the warning's line, so a cursor on `title::` finds the warning. The server SHALL suggest a name built from each segment of the page's name between `/`: `#` after a letter `A` to `G` that starts a word and ends it becomes `-sharp`, `?`, `"`, `,`, `'`, `!`, `(` and `)` are dropped, a `:` before white space or the segment's end is dropped, and the remaining words, split at white space and without words made only of hyphens, are joined with `-`. When the suggestion is not URL-safe or leaves a segment empty, the server SHALL offer no action for the warning.

Otherwise the server SHALL answer with one preferred action of the kind `quickfix`, titled `Rename page to <name>`, or `Merge page into <name>` when the rename merges the page into another page, whose `edit` is the workspace edit `textDocument/rename` gives for that page and name. When the rename is refused, or the client lacks a resource operation the edit needs, the server SHALL send the action with `disabled.reason` set to the rename's error message to a client that lists `codeAction.disabledSupport`, and SHALL leave it out for any other client. After a merge from the page's own document, the server SHALL show the page that received the blocks, as it does after a rename.

#### Scenario: Rename a page with a space

- **WHEN** a client that lists the `rename` resource operation asks for code actions on the warning of `pages/Pear tart.md`, which `pages/Recipes.md` links as `[[Pear tart]]`, and applies the action
- **THEN** the answer contains `Rename page to Pear-tart`, the file is `pages/Pear-tart.md`, and `pages/Recipes.md` links `[[Pear-tart]]`

#### Scenario: Spell out a sharp

- **WHEN** a client asks for code actions on the warning of the page `Music/Note/4/G#`
- **THEN** the answer contains `Rename page to Music/Note/4/G-sharp`, and the edit renames the file to `pages/Music___Note___4___G-sharp.md`

#### Scenario: A question

- **WHEN** a client asks for code actions on the warning of the page `Q/Can I record here?`
- **THEN** the answer contains `Rename page to Q/Can-I-record-here`

#### Scenario: A name the rule cannot suggest

- **WHEN** a client asks for code actions on the warning of the page `Plan *draft*`
- **THEN** the answer contains no action for the warning

#### Scenario: The suggested name is another page's title

- **WHEN** the garden has the page `Pear-tart` and a client asks for code actions on the warning of `Pear tart`
- **THEN** the answer contains `Merge page into Pear-tart`, whose edit deletes `pages/Pear tart.md` and adds its blocks to `pages/Pear-tart.md`

#### Scenario: The suggested name is another page's alias

- **WHEN** another page writes `alias:: Pear-tart` and a client that lists `codeAction.disabledSupport` asks for code actions on the warning of `Pear tart`
- **THEN** the answer contains `Rename page to Pear-tart` with a `disabled.reason` that starts `cannot rename:`, and a client without `disabledSupport` gets no action for the warning

#### Scenario: Drop a comma

- **WHEN** a client asks for code actions on the warning of the page `Link a Page, Follow It`
- **THEN** the answer contains `Rename page to Link-a-Page-Follow-It`
