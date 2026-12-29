## ADDED Requirements

### Requirement: Show the server's messages

The plugin SHALL show each `window/showMessage` notification from `lsg lsp` with `vim.notify`, at the level of its type: an error as `ERROR`, a warning as `WARN`, information as `INFO` and a log message as `DEBUG`, titled `lsg`. It SHALL do so through the client's own handler, so a message reaches the person when another plugin replaces Neovim's global handler. noice.nvim, which LazyVim turns on, sets that handler to a function it never defines, and Neovim then drops every message, such as the values `gr` shows for a Datalog query that counts.

#### Scenario: Values from gr

- **WHEN** a person presses `gr` on a `#+BEGIN_QUERY` block whose query is `[:find (count ?b) :where [?b :block/marker "TODO"]]` in LazyVim, and the garden holds three TODO blocks
- **THEN** a notification titled `lsg` shows `The query found:` and `3`

#### Scenario: Another plugin replaced the global handler

- **WHEN** `vim.lsp.handlers["window/showMessage"]` is `nil` and the server sends an information message
- **THEN** `vim.notify` gets the message at the `INFO` level
