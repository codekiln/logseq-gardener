## ADDED Requirements

### Requirement: Tab and Shift+Tab move blocks through the server

In a Logseq graph buffer with `editing` on, `<Tab>` and `<S-Tab>` in insert, normal and visual mode SHALL run `lsg.indentBlocks` in the buffer's `logseq_gardener` client, with `position` at the cursor's line, or `range` over the selected lines in visual mode, `indent` true for `<Tab>`, and `options` from `shiftwidth()` and `expandtab`. They SHALL wait for the answer, replace the answer's lines in the buffer, and keep the cursor on the same text, as the outline keys requirement describes. On a line above the first block or in a code fence, and when the answer is `null`, the key SHALL keep its LazyVim meaning. They SHALL wait up to a second for the buffer's client to attach. When no `logseq_gardener` client is attached by then, when the client does not offer `lsg.indentBlocks`, or when no answer comes within a second, the key SHALL leave the buffer unchanged and say why with `vim.notify`.

#### Scenario: Tab asks the server

- **WHEN** the cursor is in insert mode on `- Pear` in a page that reads `- Apple`, `- Pear`, `\t- Asian`, and the user presses `<Tab>`
- **THEN** Neovim runs `lsg.indentBlocks`, and the buffer reads `- Apple`, `\t- Pear`, `\t\t- Asian`

#### Scenario: Logical outdenting comes from the server

- **WHEN** the garden sets `:editor/logical-outdenting? true` and the user presses `<S-Tab>` in normal mode on `\t- Kiwi` in a page that reads `- Apple`, `\t- Kiwi`, `\t- Pear`
- **THEN** the buffer reads `- Apple`, `\t- Pear`, `- Kiwi`, and the cursor is on `- Kiwi`

#### Scenario: No server to ask

- **WHEN** no `logseq_gardener` client is attached to the buffer and the user presses `<Tab>` in normal mode on a block
- **THEN** the buffer is unchanged and a notice says that `lsg lsp` is not attached
