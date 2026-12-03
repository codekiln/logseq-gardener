## MODIFIED Requirements

### Requirement: Advertise completion

The `initialize` response SHALL advertise a completion provider with the trigger characters `[`, `#`, `(`, `:` and `/`.

#### Scenario: Read the capabilities

- **WHEN** a client reads the `initialize` response
- **THEN** `completionProvider.triggerCharacters` is `[`, `#`, `(`, `:` and `/`

## ADDED Requirements

### Requirement: Answer completion in a link to an asset file

For `textDocument/completion` in an asset file context, the server SHALL answer with the index's asset file candidates, read from `assets/` for that request. Each item SHALL carry the path as its `label`, the kind `File`, the `detail` `asset file`, the candidate's filter text as `filterText`, and a `textEdit` that replaces the context's range with the candidate's inserted text. The limit, `sortText` and `isIncomplete` SHALL be those of every completion answer.

#### Scenario: The files after the folder

- **WHEN** `assets/` holds `photo.png`, `Papers/paper one.pdf`, `Papers/paper one.pdf.dvc` and `.gitignore`, and a client asks for completion at the end of `- ![photo](../assets/`
- **THEN** the items are `Papers/paper one.pdf` and `photo.png`, and `isIncomplete` is false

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

The page `lsg/How To/Edit a Garden in Neovim` SHALL list `](../assets/` among the texts that open the completion menu. `mise run lsp:nvim-check` SHALL ask for completion after `- ![photo](../assets/pho` in a fixture page with the documented configuration, and SHALL fail unless the first item is a file of the garden's `assets/` folder and its text edit completes the link.

#### Scenario: Run the Neovim check

- **WHEN** a developer runs `mise run lsp:nvim-check`
- **THEN** the task prints the completed link
