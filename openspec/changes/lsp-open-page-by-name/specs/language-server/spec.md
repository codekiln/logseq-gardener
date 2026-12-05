## ADDED Requirements

### Requirement: Open a page by its name

The `initialize` response SHALL list `lsg.openPage` in `executeCommandProvider.commands`. For `workspace/executeCommand` with that command and a page name, the server SHALL answer with the `uri` of the page's file, the page's `title` and whether the file `exists`. A name that is a page's title or one of its aliases SHALL lead to that page's file, and the title SHALL be the page's title. Any other name SHALL lead to the file Logseq would create for it under the garden's `:file/name-format`, with the trimmed name as the title. When several files answer to the name, the server SHALL answer with the first by path. The server SHALL create no file, and SHALL answer with an error for a name that is empty or not a string.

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

When the client supports `window/showDocument`, the server SHALL send that request for `lsg.openPage` with the page's `uri` and `takeFocus` set, unless the answer marks the name unsafe. For a client without that support it SHALL send no such request.

#### Scenario: A client that shows documents

- **WHEN** a client that supports `window/showDocument` runs `lsg.openPage` with `Fruit/Plum`
- **THEN** the server sends `window/showDocument` with the URI of `pages/Fruit___Plum.md` and `takeFocus` true

#### Scenario: A client that shows no documents

- **WHEN** the client's capabilities leave out `window.showDocument.support`
- **THEN** the server answers with the `uri` and sends no `window/showDocument`

### Requirement: Check a new page's name in a garden that asks for URL-safe names

When the garden's `logseq/config.edn` sets `:lsg/url-safe-page-names true`, and the name given to `lsg.openPage` leads to no file and is not URL-safe, the server SHALL answer with `exists` false, `unsafe` true and `suggestion`, the URL-safe name the server suggests for it or null when it has none, and SHALL send no `window/showDocument`. With a second argument `{"keepName": true}`, or in a garden without the setting, the server SHALL open the page as for any other name. A name that leads to a file SHALL open whatever its spelling.

#### Scenario: A name with a space

- **WHEN** a garden sets `:lsg/url-safe-page-names true` and a client runs `lsg.openPage` with `Fruit/Blood orange`
- **THEN** the answer holds `unsafe` true and the suggestion `Fruit/Blood-orange`, and the server sends no `window/showDocument`

#### Scenario: Keep the typed name

- **WHEN** the client runs `lsg.openPage` with `Fruit/Blood orange` and `{"keepName": true}`
- **THEN** the answer holds the URI of `pages/Fruit___Blood orange.md`, and the server sends `window/showDocument`

#### Scenario: A garden without the setting

- **WHEN** the garden leaves out `:lsg/url-safe-page-names` and a client runs `lsg.openPage` with `Fruit/Blood orange`
- **THEN** the answer holds no `unsafe` field, and the server sends `window/showDocument`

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

The page `lsg/How To/Edit a Garden in Neovim` SHALL give a Neovim user command, `:LsgPage`, that runs `lsg.openPage` with its argument, completes the argument with `lsg.pageNames`, puts `-` in the empty buffer of a page without a file, and asks with `vim.ui.select` between the suggested and the typed name when the answer marks the name unsafe. The page SHALL suggest a key for the command and a key that types `:LsgPage` followed by the current page's namespace. `mise run lsp:nvim-check` SHALL run the command with the documented configuration on a copy of the fixture garden in a folder of a git repository, and fail unless Neovim shows a page with a file, the page of an alias, and a new page and a namespace child of a page without a file as buffers that hold `-` and have no file on disk, and unless command-line completion of `:LsgPage Fruit/` offers `Fruit/Apple`.

#### Scenario: The check opens a new page

- **WHEN** the task runs `:LsgPage Fruit/Plum` in the copy of the fixture garden
- **THEN** the current buffer is `pages/Fruit___Plum.md` and holds `-`, and the garden holds no such file

#### Scenario: The check opens an alias

- **WHEN** the task runs `:LsgPage Malus`
- **THEN** the current buffer is `pages/Fruit___Apple.md`

#### Scenario: The check completes a name

- **WHEN** the task asks for the command-line completion of `LsgPage Fruit/`
- **THEN** the list holds `Fruit/Apple`
