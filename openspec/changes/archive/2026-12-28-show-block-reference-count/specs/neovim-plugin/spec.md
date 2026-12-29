## ADDED Requirements

### Requirement: List a block's references from its code lens

The plugin SHALL answer the lens command `lsg.blockReferences` by running the command on the server and putting the locations in the quickfix list titled `References`, then opening the list, as a click on Logseq's count lists the references below the block. LazyVim's `<leader>cc` runs the lens on the cursor's line. `lsg_codelens` and the `codelens` option SHALL switch these counts as they switch the page counts on namespace pages. `mise run lsp:nvim-check` SHALL check that running the lens on a referenced block of the fixture garden fills the quickfix list.

#### Scenario: Run the lens on a referenced block

- **WHEN** the cursor is on the bullet line of a block of the fixture garden that one block references and `vim.lsp.codelens.run()` runs
- **THEN** the quickfix list is titled `References` and holds the location of that reference
