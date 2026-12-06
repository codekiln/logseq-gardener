## ADDED Requirements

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

#### Scenario: Names beneath a namespace

- **WHEN** a client runs `lsg.pageNames` with `{"typed": "Fruit/"}` in the LSP fixture garden
- **THEN** `names` starts with `Fruit/Apple` and `Fruit/Pear`

#### Scenario: An alias and a namespace parent

- **WHEN** a client runs `lsg.pageNames` with `{"typed": "mal"}` and then with `{"typed": "Fru"}`
- **THEN** the first answer's `names` holds `Malus`, and the second holds `Fruit`

#### Scenario: The namespace of the current page

- **WHEN** a client runs `lsg.pageNames` with `{"typed": "", "textDocument": {"uri": <pages/Fruit___Apple.md>}}`, and then with the URI of `pages/Recipes.md`
- **THEN** the first answer holds the namespace `Fruit/`, and the second the namespace `""`

### Requirement: Neovim opens a page by its name

The page `lsg/How To/Edit a Garden in Neovim` SHALL give a Neovim user command, `:LsgPage`, that runs `lsg.openPage` with its argument, completes the argument with `lsg.pageNames`, and puts `-` in the empty buffer of a page without a file. The page SHALL suggest a key for the command and a key that types `:LsgPage` followed by the current page's namespace. `mise run lsp:nvim-check` SHALL run the command with the documented configuration on a copy of the fixture garden in a folder of a git repository. The check SHALL pass only when Neovim opens the file of a page, the file of the page an alias names, and buffers for the new pages `Fruit/Plum` and `Fruit/Quince/Seed`, where `Fruit/Quince` has no file either. Each new page's buffer SHALL hold `-`, with no file on disk. Command-line completion of `:LsgPage Fruit/` SHALL offer `Fruit/Apple`.

#### Scenario: The check opens a new page

- **WHEN** the task runs `:LsgPage Fruit/Plum` in the copy of the fixture garden
- **THEN** the current buffer is `pages/Fruit___Plum.md` and holds `-`, and the garden holds no such file

#### Scenario: The check opens an alias

- **WHEN** the task runs `:LsgPage Malus`
- **THEN** the current buffer is `pages/Fruit___Apple.md`

#### Scenario: The check completes a name

- **WHEN** the task asks for the command-line completion of `LsgPage Fruit/`
- **THEN** the list holds `Fruit/Apple`
